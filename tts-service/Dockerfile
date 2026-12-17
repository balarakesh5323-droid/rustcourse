FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1 \
    HF_HOME=/data/hf \
    AUDIO_CACHE_DIR=/data/audio-cache \
    QWEN_TTS_MODEL=Qwen/Qwen3-TTS-12Hz-0.6B-CustomVoice \
    QWEN_TTS_DEVICE=cpu \
    PRELOAD_MODEL=false

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    ffmpeg \
    libsndfile1 \
    sox \
    libsox-fmt-all \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Install CPU-only PyTorch and torchaudio together so torchaudio never pulls CUDA wheels
RUN pip install --index-url https://download.pytorch.org/whl/cpu torch torchaudio

COPY tts-service/requirements.txt /app/requirements.txt
RUN pip install --extra-index-url https://download.pytorch.org/whl/cpu -r /app/requirements.txt && \
    python -c "import torch, torchaudio; from qwen_tts import Qwen3TTSModel; print('OK:', torch.__version__, torchaudio.__version__)"

COPY tts-service/app.py /app/app.py

RUN mkdir -p /data/hf /data/audio-cache

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8000/health || exit 1

CMD ["uvicorn", "app:app", "--host", "0.0.0.0", "--port", "8000", "--workers", "1"]
