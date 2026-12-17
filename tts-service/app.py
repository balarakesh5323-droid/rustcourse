from __future__ import annotations

import asyncio
import hashlib
import io
import os
import re
import threading
import time
import uuid
from contextlib import asynccontextmanager
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import soundfile as sf
import torch
from fastapi import FastAPI, HTTPException, Response
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel, Field

MODEL_ID = os.getenv("QWEN_TTS_MODEL", "Qwen/Qwen3-TTS-12Hz-0.6B-CustomVoice")
DEVICE = os.getenv("QWEN_TTS_DEVICE", "cpu")
CACHE_DIR = Path(os.getenv("AUDIO_CACHE_DIR", "/data/audio-cache"))
PRELOAD_MODEL = os.getenv("PRELOAD_MODEL", "false").lower() in {"1", "true", "yes"}
DEFAULT_SPEAKERS = [
    "Ryan",
    "Vivian",
    "Serena",
    "Aiden",
    "Dylan",
    "Eric",
    "Uncle_Fu",
    "Ono_Anna",
    "Sohee",
]
DEFAULT_LANGUAGES = ["English", "Chinese", "Japanese", "Korean"]


@dataclass
class SynthJob:
    job_id: str
    cache_path: Path
    speaker: str
    spoken_text: str
    language: str
    instruct: str
    status: str = "queued"
    cache_status: str = "MISS"
    error: str | None = None
    created_at: float = field(default_factory=time.time)
    finished_at: float | None = None


class EngineState:
    def __init__(self) -> None:
        self.model: Any | None = None
        self.loading: bool = False
        self.loading_started_at: float | None = None
        self.load_error: str | None = None
        self.speakers: list[str] = list(DEFAULT_SPEAKERS)
        self.languages: list[str] = list(DEFAULT_LANGUAGES)
        self._thread_lock = threading.Lock()
        self._synth_lock: asyncio.Lock | None = None
        self.jobs: dict[str, SynthJob] = {}

    @property
    def synth_lock(self) -> asyncio.Lock:
        if self._synth_lock is None:
            self._synth_lock = asyncio.Lock()
        return self._synth_lock

    def load_model_sync(self) -> Any:
        if self.model is not None:
            return self.model

        with self._thread_lock:
            if self.model is not None:
                return self.model

            self.loading = True
            self.loading_started_at = time.time()
            self.load_error = None
            try:
                from qwen_tts import Qwen3TTSModel

                dtype = torch.float32 if DEVICE == "cpu" else torch.bfloat16
                loaded = Qwen3TTSModel.from_pretrained(
                    MODEL_ID,
                    device_map=DEVICE,
                    dtype=dtype,
                )

                try:
                    discovered_speakers = loaded.get_supported_speakers()
                    if discovered_speakers:
                        self.speakers = [str(s) for s in discovered_speakers]
                except Exception:
                    pass

                try:
                    discovered_languages = loaded.get_supported_languages()
                    if discovered_languages:
                        self.languages = [str(l) for l in discovered_languages]
                except Exception:
                    pass

                self.model = loaded
                return loaded
            except Exception as exc:
                self.load_error = str(exc)
                raise
            finally:
                self.loading = False
                self.loading_started_at = None


def get_download_telemetry() -> dict[str, Any]:
    hf_home = Path(os.getenv("HF_HOME", "/data/hf"))
    model_dir_name = "models--" + MODEL_ID.replace("/", "--")
    blobs_dir = hf_home / "hub" / model_dir_name / "blobs"

    downloaded_bytes = 0
    if blobs_dir.exists():
        for entry in blobs_dir.iterdir():
            if entry.is_file():
                downloaded_bytes += entry.stat().st_size

    stall_detail: str | None = None
    xet_logs_dir = hf_home / "xet" / "logs"
    if xet_logs_dir.exists():
        log_files = sorted(xet_logs_dir.glob("*.log"), key=lambda p: p.stat().st_mtime, reverse=True)
        if log_files:
            try:
                tail = log_files[0].read_text(encoding="utf-8", errors="ignore")[-8000:]
                if ("us.aws.cdn.hf.co" in tail or "cas-server.xethub.hf.co" in tail) and (
                    "TimedOut" in tail or "No more retries" in tail
                ):
                    stall_detail = (
                        "Hugging Face CDN (us.aws.cdn.hf.co / cas-server.xethub.hf.co) is timing out from this network, "
                        "so Qwen3-TTS 0.6B weights (~2.5 GB) could not finish downloading yet."
                    )
            except Exception:
                pass

    loading_seconds = (
        int(time.time() - state.loading_started_at)
        if state.loading and state.loading_started_at is not None
        else 0
    )

    return {
        "loadingSeconds": loading_seconds,
        "downloadedBytes": downloaded_bytes,
        "downloadStallDetail": stall_detail,
    }


state = EngineState()


def trigger_background_warmup() -> None:
    if state.model is not None or state.loading:
        return

    def _runner() -> None:
        try:
            state.load_model_sync()
        except Exception as exc:
            if not state.load_error:
                state.load_error = str(exc)
            print(f"[qwen-tts] Warmup failed: {exc}", flush=True)

    thread = threading.Thread(target=_runner, name="qwen-tts-warmup", daemon=True)
    thread.start()


@asynccontextmanager
async def lifespan(_: FastAPI):
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    if PRELOAD_MODEL:
        trigger_background_warmup()
    yield


app = FastAPI(
    title="RustVault Qwen3-TTS 0.6B Service",
    version="1.0.0",
    lifespan=lifespan,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)


class SynthesizeRequest(BaseModel):
    text: str = Field(..., min_length=1, max_length=4000)
    speaker: str = Field(default="Ryan", min_length=1, max_length=64)
    language: str = Field(default="English", min_length=1, max_length=64)
    instruct: str = Field(
        default="Speak clearly, calmly, and naturally like a senior software engineer explaining a technical concept.",
        max_length=300,
    )
    max_chars: int = Field(default=1200, ge=80, le=2500)


def normalize_spoken_text(raw: str, max_chars: int) -> str:
    cleaned = re.sub(r"\s+", " ", raw).strip()
    if len(cleaned) <= max_chars:
        return cleaned

    slice_candidate = cleaned[:max_chars]
    last_period = max(
        slice_candidate.rfind(". "),
        slice_candidate.rfind("! "),
        slice_candidate.rfind("? "),
    )
    if last_period >= int(max_chars * 0.55):
        return slice_candidate[: last_period + 1].strip()
    return slice_candidate.rsplit(" ", 1)[0].strip() + "."


def cache_key_for(text: str, speaker: str, language: str, instruct: str) -> str:
    payload = f"{MODEL_ID}|{speaker}|{language}|{instruct.strip()}|{text}"
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def resolve_speaker_and_language(speaker: str, language: str) -> tuple[str, str]:
    speaker_map = {s.lower(): s for s in state.speakers}
    language_map = {l.lower(): l for l in state.languages}
    selected_speaker = speaker_map.get(speaker.strip().lower(), state.speakers[0])
    selected_language = language_map.get(language.strip().lower(), language_map.get("english", state.languages[0]))
    return selected_speaker, selected_language


def _run_tts_sync(text: str, speaker: str, language: str, instruct: str) -> bytes:
    model = state.load_model_sync()
    selected_speaker, selected_language = resolve_speaker_and_language(speaker, language)

    kwargs: dict[str, Any] = {
        "text": text,
        "language": selected_language,
        "speaker": selected_speaker,
    }
    if instruct.strip():
        kwargs["instruct"] = instruct.strip()

    wavs, sample_rate = model.generate_custom_voice(**kwargs)
    buf = io.BytesIO()
    sf.write(buf, wavs[0], sample_rate, format="WAV")
    return buf.getvalue()


@app.get("/health")
def health() -> dict[str, Any]:
    telemetry = get_download_telemetry()
    return {
        "status": "ok",
        "model": MODEL_ID,
        "device": DEVICE,
        "modelLoaded": state.model is not None,
        "loading": state.loading,
        "loadError": state.load_error,
        "speakers": state.speakers,
        "languages": state.languages,
        **telemetry,
    }


@app.get("/speakers")
def speakers() -> dict[str, Any]:
    return {
        "model": MODEL_ID,
        "modelLoaded": state.model is not None,
        "speakers": state.speakers,
        "languages": state.languages,
    }


@app.post("/warmup")
def warmup() -> dict[str, Any]:
    trigger_background_warmup()
    return {
        "status": "loaded" if state.model is not None else "loading",
        "model": MODEL_ID,
        "device": DEVICE,
        "modelLoaded": state.model is not None,
        "loading": state.loading,
        "loadError": state.load_error,
    }


@app.post("/tts")
async def synthesize(req: SynthesizeRequest) -> Response:
    spoken_text = normalize_spoken_text(req.text, req.max_chars)
    if not spoken_text:
        raise HTTPException(status_code=400, detail="Text must contain spoken characters.")

    if state.model is None:
        if state.loading:
            telemetry = get_download_telemetry()
            detail = telemetry.get("downloadStallDetail") or (
                "Qwen3-TTS 0.6B weights are still downloading/loading in the background. Please wait until status shows Ready."
            )
            raise HTTPException(status_code=503, detail=detail, headers={"Retry-After": "5"})
        if state.load_error:
            raise HTTPException(status_code=503, detail=f"Qwen3-TTS 0.6B model failed to load: {state.load_error}")
        trigger_background_warmup()
        raise HTTPException(
            status_code=503,
            detail="Started downloading Qwen3-TTS 0.6B weights (~1.8 GB) in the background. Wait until Ready or use Browser Speech meanwhile.",
            headers={"Retry-After": "5"},
        )

    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    digest = cache_key_for(spoken_text, req.speaker, req.language, req.instruct)
    cache_path = CACHE_DIR / f"{digest}.wav"

    if cache_path.exists():
        return Response(
            content=cache_path.read_bytes(),
            media_type="audio/wav",
            headers={
                "X-Cache": "HIT",
                "X-Model": MODEL_ID,
                "X-Speaker": req.speaker,
            },
        )

    try:
        async with state.synth_lock:
            if cache_path.exists():
                audio_bytes = cache_path.read_bytes()
                cache_status = "HIT"
            else:
                loop = asyncio.get_running_loop()
                audio_bytes = await loop.run_in_executor(
                    None,
                    _run_tts_sync,
                    spoken_text,
                    req.speaker,
                    req.language,
                    req.instruct,
                )
                cache_path.write_bytes(audio_bytes)
                cache_status = "MISS"
    except HTTPException:
        raise
    except Exception as exc:
        raise HTTPException(status_code=500, detail=f"Qwen3-TTS synthesis failed: {exc}") from exc

    return Response(
        content=audio_bytes,
        media_type="audio/wav",
        headers={
            "X-Cache": cache_status,
            "X-Model": MODEL_ID,
            "X-Speaker": req.speaker,
        },
    )


def _prune_old_jobs() -> None:
    if len(state.jobs) <= 100:
        return
    ordered = sorted(state.jobs.values(), key=lambda j: j.created_at)
    for old in ordered[:-80]:
        if old.status in {"done", "error"}:
            state.jobs.pop(old.job_id, None)


async def _execute_synth_job(job: SynthJob) -> None:
    job.status = "running"
    try:
        async with state.synth_lock:
            if job.cache_path.exists():
                job.cache_status = "HIT"
            else:
                loop = asyncio.get_running_loop()
                audio_bytes = await loop.run_in_executor(
                    None,
                    _run_tts_sync,
                    job.spoken_text,
                    job.speaker,
                    job.language,
                    job.instruct,
                )
                job.cache_path.write_bytes(audio_bytes)
                job.cache_status = "MISS"
        job.status = "done"
        job.finished_at = time.time()
    except Exception as exc:
        job.status = "error"
        job.error = f"Qwen3-TTS synthesis failed: {exc}"
        job.finished_at = time.time()


def _serialize_job(job: SynthJob) -> dict[str, Any]:
    end_time = job.finished_at if job.finished_at is not None else time.time()
    return {
        "jobId": job.job_id,
        "status": job.status,
        "cache": job.cache_status,
        "speaker": job.speaker,
        "error": job.error,
        "elapsedSeconds": max(0, int(end_time - job.created_at)),
    }


@app.post("/tts/jobs")
async def create_tts_job(req: SynthesizeRequest) -> dict[str, Any]:
    spoken_text = normalize_spoken_text(req.text, req.max_chars)
    if not spoken_text:
        raise HTTPException(status_code=400, detail="Text must contain spoken characters.")

    if state.model is None:
        if state.loading:
            telemetry = get_download_telemetry()
            detail = telemetry.get("downloadStallDetail") or (
                "Qwen3-TTS 0.6B weights are still downloading/loading in the background. Please wait until status shows Ready."
            )
            raise HTTPException(status_code=503, detail=detail, headers={"Retry-After": "5"})
        if state.load_error:
            raise HTTPException(status_code=503, detail=f"Qwen3-TTS 0.6B model failed to load: {state.load_error}")
        trigger_background_warmup()
        raise HTTPException(
            status_code=503,
            detail="Started downloading Qwen3-TTS 0.6B weights in the background. Wait until Ready or use Browser Speech meanwhile.",
            headers={"Retry-After": "5"},
        )

    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    selected_speaker, selected_language = resolve_speaker_and_language(req.speaker, req.language)
    digest = cache_key_for(spoken_text, selected_speaker, selected_language, req.instruct)
    cache_path = CACHE_DIR / f"{digest}.wav"

    _prune_old_jobs()
    job_id = uuid.uuid4().hex
    if cache_path.exists():
        job = SynthJob(
            job_id=job_id,
            cache_path=cache_path,
            speaker=selected_speaker,
            spoken_text=spoken_text,
            language=selected_language,
            instruct=req.instruct,
            status="done",
            cache_status="HIT",
            finished_at=time.time(),
        )
        state.jobs[job_id] = job
        return _serialize_job(job)

    job = SynthJob(
        job_id=job_id,
        cache_path=cache_path,
        speaker=selected_speaker,
        spoken_text=spoken_text,
        language=selected_language,
        instruct=req.instruct,
        status="queued",
        cache_status="MISS",
    )
    state.jobs[job_id] = job
    asyncio.create_task(_execute_synth_job(job))
    return _serialize_job(job)


@app.get("/tts/jobs/{job_id}")
def get_tts_job(job_id: str) -> dict[str, Any]:
    job = state.jobs.get(job_id)
    if job is None:
        raise HTTPException(status_code=404, detail="TTS synthesis job not found.")
    return _serialize_job(job)


@app.get("/tts/jobs/{job_id}/audio")
def get_tts_job_audio(job_id: str) -> Response:
    job = state.jobs.get(job_id)
    if job is None:
        raise HTTPException(status_code=404, detail="TTS synthesis job not found.")
    if job.status == "error":
        raise HTTPException(status_code=500, detail=job.error or "Synthesis failed.")
    if job.status != "done" or not job.cache_path.exists():
        raise HTTPException(status_code=409, detail="Audio is not ready yet.")
    return Response(
        content=job.cache_path.read_bytes(),
        media_type="audio/wav",
        headers={
            "X-Cache": job.cache_status,
            "X-Model": MODEL_ID,
            "X-Speaker": job.speaker,
        },
    )
