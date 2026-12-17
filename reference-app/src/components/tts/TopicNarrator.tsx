import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  AudioLines,
  ChevronDown,
  ChevronUp,
  Download,
  EyeOff,
  Loader2,
  Play,
  RefreshCw,
  SlidersHorizontal,
  Sparkles,
  Square,
  Volume2,
} from 'lucide-react';
import type { TopicEntry } from '@/types/content';
import { buildTopicNarrationOptions } from '@/lib/ttsScript';
import { Badge } from '@/components/ui/Badge';
import { useVault } from '@/context/VaultContext';

interface TtsHealthResponse {
  status: string;
  model: string;
  device: string;
  modelLoaded: boolean;
  loading: boolean;
  loadError: string | null;
  speakers: string[];
  languages: string[];
  loadingSeconds?: number;
  downloadedBytes?: number;
  downloadStallDetail?: string | null;
}

interface TtsJobStatus {
  jobId: string;
  status: 'queued' | 'running' | 'done' | 'error';
  cache: string;
  speaker: string;
  error: string | null;
  elapsedSeconds: number;
}

interface GeneratedClip {
  url: string;
  cacheHeader: string;
  speaker: string;
  durationHint?: string;
}

const DEFAULT_INSTRUCT =
  'Speak clearly, calmly, and naturally like a senior software engineer explaining a technical concept.';

const STYLE_PRESETS = [
  {
    label: 'Senior Engineer',
    instruct:
      'Speak clearly, calmly, and naturally like a senior software engineer explaining a technical concept.',
  },
  {
    label: 'Concise Recap',
    instruct: 'Speak crisply at an upbeat pace like a focused engineering walkthrough.',
  },
  {
    label: 'Deep Teacher',
    instruct: 'Speak warmly, deliberately, and pause cleanly between key ideas.',
  },
];

const FALLBACK_SPEAKERS = ['Ryan', 'Vivian', 'Serena', 'Aiden', 'Dylan', 'Eric'];

export function TopicNarrator({ topic }: { topic: TopicEntry }) {
  const { updatePreferences } = useVault();
  const options = useMemo(() => buildTopicNarrationOptions(topic), [topic]);

  const [isExpanded, setIsExpanded] = useState(false);
  const [selectedOptionId, setSelectedOptionId] = useState<string>('summary');
  const [customScript, setCustomScript] = useState<string>('');
  const [showScriptEditor, setShowScriptEditor] = useState(false);

  const [health, setHealth] = useState<TtsHealthResponse | null>(null);
  const [healthChecked, setHealthChecked] = useState(false);
  const [speaker, setSpeaker] = useState<string>('Ryan');
  const [instruct, setInstruct] = useState<string>(DEFAULT_INSTRUCT);
  const [playbackRate, setPlaybackRate] = useState<number>(1);

  const [isGenerating, setIsGenerating] = useState(false);
  const [synthElapsedSec, setSynthElapsedSec] = useState(0);
  const [isWarmingUp, setIsWarmingUp] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [activeClip, setActiveClip] = useState<GeneratedClip | null>(null);
  const [isBrowserSpeaking, setIsBrowserSpeaking] = useState(false);

  const audioRef = useRef<HTMLAudioElement | null>(null);
  const clipCacheRef = useRef<Map<string, GeneratedClip>>(new Map());

  const activeOption = useMemo(
    () => options.find((opt) => opt.id === selectedOptionId) ?? options[0],
    [options, selectedOptionId],
  );

  // Reset per-topic selection when navigating between topics
  useEffect(() => {
    const first = options[0];
    setSelectedOptionId(first ? first.id : 'summary');
    setCustomScript(first ? first.text : '');
    setActiveClip(null);
    setErrorMessage(null);
    if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
      window.speechSynthesis.cancel();
    }
    setIsBrowserSpeaking(false);
  }, [topic.id, options]);

  // Sync script textarea when switching section preset
  useEffect(() => {
    if (activeOption) {
      setCustomScript(activeOption.text);
    }
  }, [activeOption]);

  // Clean up object URLs on unmount
  useEffect(() => {
    const cache = clipCacheRef.current;
    return () => {
      for (const clip of cache.values()) {
        URL.revokeObjectURL(clip.url);
      }
      cache.clear();
      if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
        window.speechSynthesis.cancel();
      }
    };
  }, []);

  const fetchHealth = useCallback(async (): Promise<TtsHealthResponse | null> => {
    try {
      const response = await fetch('/api/tts/health', { cache: 'no-store' });
      if (!response.ok) {
        setHealth(null);
        setHealthChecked(true);
        return null;
      }
      const data = (await response.json()) as TtsHealthResponse;
      setHealth(data);
      setHealthChecked(true);
      if (data.speakers.length > 0) {
        const matched = data.speakers.find((s) => s.toLowerCase() === speaker.toLowerCase());
        if (matched && matched !== speaker) {
          setSpeaker(matched);
        } else if (!matched) {
          const preferred = data.speakers.find((s) => s.toLowerCase() === 'ryan') ?? data.speakers[0];
          if (preferred) setSpeaker(preferred);
        }
      }
      return data;
    } catch {
      setHealth(null);
      setHealthChecked(true);
      return null;
    }
  }, [speaker]);

  useEffect(() => {
    void fetchHealth();
  }, [fetchHealth]);

  // Poll health while Qwen3-TTS weights are actively loading
  useEffect(() => {
    if (!health?.loading) return;
    const timer = window.setInterval(() => {
      void fetchHealth();
    }, 3000);
    return () => window.clearInterval(timer);
  }, [health?.loading, fetchHealth]);

  useEffect(() => {
    if (!isGenerating) {
      setSynthElapsedSec(0);
      return;
    }
    const timer = window.setInterval(() => {
      setSynthElapsedSec((prev) => prev + 1);
    }, 1000);
    return () => window.clearInterval(timer);
  }, [isGenerating]);

  useEffect(() => {
    if (audioRef.current) {
      audioRef.current.playbackRate = playbackRate;
    }
  }, [playbackRate, activeClip]);

  const handleWarmup = async () => {
    setErrorMessage(null);
    setIsWarmingUp(true);
    try {
      const response = await fetch('/api/tts/warmup', { method: 'POST' });
      if (!response.ok) {
        throw new Error(`Warmup returned HTTP ${response.status}`);
      }
      await fetchHealth();
    } catch (err) {
      setErrorMessage(err instanceof Error ? err.message : 'Failed to warm up Qwen3-TTS service.');
    } finally {
      setIsWarmingUp(false);
    }
  };

  const handleGenerateQwenTts = async () => {
    const scriptText = customScript.trim();
    if (!scriptText) {
      setErrorMessage('Spoken script cannot be empty.');
      return;
    }

    if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
      window.speechSynthesis.cancel();
      setIsBrowserSpeaking(false);
    }

    const cacheKey = `${topic.id}|${speaker}|${instruct.trim()}|${scriptText}`;
    const existing = clipCacheRef.current.get(cacheKey);
    if (existing) {
      setActiveClip(existing);
      setErrorMessage(null);
      if (audioRef.current) {
        audioRef.current.currentTime = 0;
        void audioRef.current.play().catch(() => undefined);
      }
      return;
    }

    setIsGenerating(true);
    setErrorMessage(null);

    try {
      const latestHealth = health?.modelLoaded ? health : await fetchHealth();
      if (!latestHealth) {
        throw new Error('Qwen3-TTS Docker sidecar is unreachable at /api/tts/health.');
      }

      if (!latestHealth.modelLoaded) {
        if (!latestHealth.loading && !latestHealth.loadError) {
          await fetch('/api/tts/warmup', { method: 'POST' });
          await fetchHealth();
          throw new Error(
            'Started downloading Qwen3-TTS 0.6B weights (~2.5 GB) in the background. Wait until the badge turns Ready, or click Browser Speech below right now.',
          );
        }
        throw new Error(
          latestHealth.downloadStallDetail ??
            latestHealth.loadError ??
            `Qwen3-TTS 0.6B weights are still downloading/loading (${latestHealth.loadingSeconds ?? 0}s elapsed). Wait until Ready or use Browser Speech below.`,
        );
      }

      const startResp = await fetch('/api/tts/tts/jobs', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          text: scriptText,
          speaker,
          language: 'English',
          instruct: instruct.trim(),
          max_chars: 1400,
        }),
      });

      if (!startResp.ok) {
        let detail = `HTTP ${startResp.status}`;
        try {
          const payload = (await startResp.json()) as { detail?: string };
          if (payload.detail) detail = payload.detail;
        } catch {
          // keep HTTP status fallback
        }
        throw new Error(detail);
      }

      let job = (await startResp.json()) as TtsJobStatus;
      const deadline = Date.now() + 300000;

      while (job.status === 'queued' || job.status === 'running') {
        if (Date.now() > deadline) {
          throw new Error('Qwen3-TTS CPU synthesis exceeded 5 minutes. Try a shorter script or Browser Speech fallback.');
        }
        await new Promise((resolve) => window.setTimeout(resolve, 2000));
        const pollResp = await fetch(`/api/tts/tts/jobs/${job.jobId}`, { cache: 'no-store' });
        if (!pollResp.ok) {
          throw new Error(`Polling job status failed with HTTP ${pollResp.status}`);
        }
        job = (await pollResp.json()) as TtsJobStatus;
        setSynthElapsedSec(job.elapsedSeconds);
      }

      if (job.status === 'error') {
        throw new Error(job.error ?? 'Qwen3-TTS synthesis failed.');
      }

      const audioResp = await fetch(`/api/tts/tts/jobs/${job.jobId}/audio`, { cache: 'no-store' });
      if (!audioResp.ok) {
        throw new Error(`Fetching generated audio failed with HTTP ${audioResp.status}`);
      }

      const blob = await audioResp.blob();
      const url = URL.createObjectURL(blob);
      const clip: GeneratedClip = {
        url,
        cacheHeader: audioResp.headers.get('X-Cache') ?? job.cache ?? 'GENERATED',
        speaker: job.speaker || speaker,
      };
      clipCacheRef.current.set(cacheKey, clip);
      setActiveClip(clip);
      void fetchHealth();
    } catch (err) {
      setErrorMessage(
        err instanceof Error
          ? err.message
          : 'Failed to synthesize audio with Qwen3-TTS.',
      );
    } finally {
      setIsGenerating(false);
    }
  };

  const handleToggleBrowserSpeech = () => {
    if (typeof window === 'undefined' || !('speechSynthesis' in window)) {
      setErrorMessage('Web Speech API is not supported in this browser.');
      return;
    }

    if (isBrowserSpeaking) {
      window.speechSynthesis.cancel();
      setIsBrowserSpeaking(false);
      return;
    }

    const scriptText = customScript.trim();
    if (!scriptText) return;

    window.speechSynthesis.cancel();
    const utterance = new SpeechSynthesisUtterance(scriptText);
    utterance.rate = playbackRate;
    utterance.onend = () => setIsBrowserSpeaking(false);
    utterance.onerror = () => setIsBrowserSpeaking(false);
    setIsBrowserSpeaking(true);
    window.speechSynthesis.speak(utterance);
  };

  const speakerOptions = health?.speakers.length ? health.speakers : FALLBACK_SPEAKERS;

  const statusBadge = !healthChecked ? (
    <Badge variant="neutral">Checking Qwen 0.6B...</Badge>
  ) : !health ? (
    <Badge variant="neutral">Qwen Optional (Sidecar Off)</Badge>
  ) : health.loadError ? (
    <Badge variant="advanced">Model Load Error</Badge>
  ) : health.loading ? (
    <Badge variant="intermediate">Downloading / Loading Weights...</Badge>
  ) : health.modelLoaded ? (
    <Badge variant="success">Qwen3-TTS 0.6B Ready ({health.device.toUpperCase()})</Badge>
  ) : (
    <Badge variant="accent">Qwen 0.6B Standby (Loads on Run)</Badge>
  );

  return (
    <section
      aria-label="Optional audio explanation"
      className="space-y-3 rounded-xl border border-slate-200 bg-slate-50/80 p-3.5 dark:border-slate-800 dark:bg-slate-900/60"
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <span className="inline-flex h-7 w-7 items-center justify-center rounded-lg bg-orange-500/15 text-orange-500">
            <AudioLines className="h-4 w-4" />
          </span>
          <div>
            <h2 className="text-xs font-semibold text-slate-900 dark:text-white sm:text-sm">
              Audio Narration (Optional)
            </h2>
            <p className="text-[11px] text-slate-500 dark:text-slate-400">
              {health
                ? 'Local Qwen3-TTS 0.6B neural voice or built-in Browser Speech'
                : 'Built-in Browser Speech ready (run Docker --profile tts for Qwen 0.6B)'}
            </p>
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-1.5">
          {statusBadge}
          {health && !health.modelLoaded && !health.loading ? (
            <button
              type="button"
              onClick={() => void handleWarmup()}
              disabled={isWarmingUp}
              className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              {isWarmingUp ? <Loader2 className="h-3 w-3 animate-spin" /> : <Sparkles className="h-3 w-3 text-orange-500" />}
              Preload Model
            </button>
          ) : null}
          <button
            type="button"
            onClick={() => void fetchHealth()}
            title="Refresh TTS engine status"
            className="inline-flex items-center rounded-lg border border-slate-200 bg-white p-1.5 text-slate-500 hover:text-orange-500 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-400"
          >
            <RefreshCw className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => setIsExpanded((v) => !v)}
            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
          >
            {isExpanded ? (
              <>
                <ChevronUp className="h-3.5 w-3.5" />
                Collapse
              </>
            ) : (
              <>
                <ChevronDown className="h-3.5 w-3.5" />
                Open Narrator
              </>
            )}
          </button>
          <button
            type="button"
            onClick={() => updatePreferences({ enableTts: false })}
            title="Hide audio narration (re-enable anytime in Settings)"
            className="inline-flex items-center gap-1 rounded-lg border border-slate-200 bg-white px-2 py-1 text-[11px] font-medium text-slate-500 hover:border-slate-300 hover:text-slate-800 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-400 dark:hover:text-slate-200"
          >
            <EyeOff className="h-3 w-3" />
            Hide
          </button>
        </div>
      </div>

      {isExpanded ? (
        <div className="space-y-3 border-t border-slate-200/80 pt-3 dark:border-slate-800">

      <div className="grid gap-2.5 sm:grid-cols-12">
        <label className="flex flex-col gap-1 sm:col-span-5">
          <span className="text-[11px] font-medium uppercase tracking-wider text-slate-500 dark:text-slate-400">
            Explanation Scope
          </span>
          <select
            value={selectedOptionId}
            onChange={(e) => setSelectedOptionId(e.target.value)}
            className="rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200"
          >
            {options.map((option) => (
              <option key={option.id} value={option.id}>
                {option.label}
              </option>
            ))}
          </select>
        </label>

        <label className="flex flex-col gap-1 sm:col-span-3">
          <span className="text-[11px] font-medium uppercase tracking-wider text-slate-500 dark:text-slate-400">
            Qwen Speaker
          </span>
          <select
            value={speaker}
            onChange={(e) => setSpeaker(e.target.value)}
            className="rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200"
          >
            {speakerOptions.map((item) => (
              <option key={item} value={item}>
                {item}
              </option>
            ))}
          </select>
        </label>

        <label className="flex flex-col gap-1 sm:col-span-2">
          <span className="text-[11px] font-medium uppercase tracking-wider text-slate-500 dark:text-slate-400">
            Speed
          </span>
          <select
            value={playbackRate}
            onChange={(e) => setPlaybackRate(Number(e.target.value))}
            className="rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200"
          >
            <option value={0.9}>0.9x</option>
            <option value={1}>1.0x</option>
            <option value={1.15}>1.15x</option>
            <option value={1.25}>1.25x</option>
          </select>
        </label>

        <div className="flex items-end sm:col-span-2">
          <button
            type="button"
            onClick={() => setShowScriptEditor((v) => !v)}
            className="inline-flex w-full items-center justify-center gap-1 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-slate-950 dark:text-slate-200"
          >
            <SlidersHorizontal className="h-3.5 w-3.5" />
            {showScriptEditor ? 'Hide Script' : 'Tune & Script'}
          </button>
        </div>
      </div>

      {showScriptEditor ? (
        <div className="space-y-2 rounded-lg border border-slate-200 bg-white p-3 dark:border-slate-800 dark:bg-slate-950/70">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-xs font-medium text-slate-700 dark:text-slate-200">
              Voice Style Instruction
            </span>
            <div className="flex flex-wrap gap-1.5">
              {STYLE_PRESETS.map((preset) => (
                <button
                  key={preset.label}
                  type="button"
                  onClick={() => setInstruct(preset.instruct)}
                  className="rounded border border-slate-200 px-2 py-0.5 text-[11px] text-slate-600 hover:border-orange-500 hover:text-orange-500 dark:border-slate-700 dark:text-slate-300"
                >
                  {preset.label}
                </button>
              ))}
            </div>
          </div>
          <input
            type="text"
            value={instruct}
            onChange={(e) => setInstruct(e.target.value)}
            placeholder="Delivery instruction for Qwen3-TTS..."
            className="w-full rounded-lg border border-slate-200 bg-transparent px-2.5 py-1.5 text-xs text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:text-slate-200"
          />
          <div className="flex items-center justify-between text-[11px] text-slate-500 dark:text-slate-400">
            <span>Narration Script (editable before synthesis)</span>
            <span>{customScript.length} chars</span>
          </div>
          <textarea
            value={customScript}
            onChange={(e) => setCustomScript(e.target.value)}
            rows={4}
            className="w-full rounded-lg border border-slate-200 bg-transparent p-2 text-xs leading-relaxed text-slate-800 outline-none focus:border-orange-500 dark:border-slate-700 dark:text-slate-200"
          />
        </div>
      ) : null}

      <div className="flex flex-wrap items-center gap-2">
        {health ? (
          <button
            type="button"
            onClick={() => void handleGenerateQwenTts()}
            disabled={isGenerating || !customScript.trim()}
            className="inline-flex items-center gap-1.5 rounded-lg bg-orange-500 px-3.5 py-1.5 text-xs font-semibold text-white transition hover:bg-orange-600 disabled:cursor-not-allowed disabled:opacity-60"
          >
            {isGenerating ? (
              <>
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                Synthesizing via Qwen 0.6B ({synthElapsedSec}s)...
              </>
            ) : (
              <>
                <Play className="h-3.5 w-3.5" />
                Explain with Qwen 0.6B
              </>
            )}
          </button>
        ) : null}

        <button
          type="button"
          onClick={handleToggleBrowserSpeech}
          className={`inline-flex items-center gap-1.5 rounded-lg px-3.5 py-1.5 text-xs font-medium ${
            health
              ? 'border border-slate-200 bg-white text-slate-700 hover:border-orange-500/50 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200'
              : 'bg-orange-500 font-semibold text-white hover:bg-orange-600'
          }`}
        >
          {isBrowserSpeaking ? (
            <>
              <Square className="h-3.5 w-3.5" />
              Stop Browser Speech
            </>
          ) : (
            <>
              <Volume2 className="h-3.5 w-3.5" />
              {health ? 'Browser Speech (Fallback)' : 'Explain with Browser Speech'}
            </>
          )}
        </button>

        <span className="ml-auto text-[11px] text-slate-500 dark:text-slate-400">
          {customScript.length} chars selected
        </span>
      </div>

      {health?.downloadStallDetail && !health.modelLoaded ? (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs text-amber-800 dark:text-amber-200">
          <span>{health.downloadStallDetail}</span>
          <button
            type="button"
            onClick={handleToggleBrowserSpeech}
            className="rounded-md bg-amber-500 px-2.5 py-1 text-[11px] font-semibold text-white hover:bg-amber-600"
          >
            {isBrowserSpeaking ? 'Stop Browser Speech' : 'Listen Now (Browser Speech)'}
          </button>
        </div>
      ) : null}

      {health?.loadError ? (
        <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-xs text-rose-700 dark:text-rose-300">
          Qwen3-TTS weight load error: {health.loadError}
        </div>
      ) : null}

      {errorMessage ? (
        <div className="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs text-amber-800 dark:text-amber-300">
          <span>{errorMessage}</span>
          {!health?.modelLoaded ? (
            <button
              type="button"
              onClick={handleToggleBrowserSpeech}
              className="rounded-md border border-amber-500/50 bg-white px-2.5 py-1 text-[11px] font-semibold text-amber-900 hover:bg-amber-50 dark:bg-slate-900 dark:text-amber-200"
            >
              {isBrowserSpeaking ? 'Stop Browser Speech' : 'Speak with Browser Voice'}
            </button>
          ) : null}
        </div>
      ) : null}

      {activeClip ? (
        <div className="flex flex-wrap items-center gap-3 rounded-lg border border-emerald-500/30 bg-emerald-500/5 p-2.5">
          <audio
            ref={audioRef}
            key={activeClip.url}
            src={activeClip.url}
            controls
            autoPlay
            onLoadedMetadata={(e) => {
              e.currentTarget.playbackRate = playbackRate;
            }}
            className="h-9 min-w-[240px] flex-1"
          />
          <div className="flex items-center gap-2 text-[11px] text-slate-600 dark:text-slate-300">
            <Badge variant="success">
              {activeClip.speaker} · {activeClip.cacheHeader}
            </Badge>
            <a
              href={activeClip.url}
              download={`${topic.id}-${selectedOptionId}-${activeClip.speaker}.wav`}
              className="inline-flex items-center gap-1 rounded-md border border-slate-200 bg-white px-2 py-1 font-medium text-slate-700 hover:border-orange-500 dark:border-slate-700 dark:bg-slate-900 dark:text-slate-200"
            >
              <Download className="h-3 w-3" />
              WAV
            </a>
          </div>
        </div>
      ) : null}
        </div>
      ) : null}
    </section>
  );
}
