#!/bin/bash
# Installs everything into /home/claude/g (all scripts use that path)
set -e
mkdir -p /home/claude/g && cp "$(dirname "$0")"/{*.py,*.js,*.html,*.sh,photo.jpg,voice_eq.json,huss_p.json} /home/claude/g/ && cd /home/claude/g
pip install --break-system-packages -q kokoro-onnx soundfile librosa sherpa-onnx scipy pyworld playwright pillow 2>&1 | grep -v WARN || true
B=https://github.com/thewh1teagle/kokoro-onnx/releases/download/model-files-v1.0
[ -f voices.bin ] || curl -fsSL -o voices.bin $B/voices-v1.0.bin
[ -f kokoro.onnx ] || curl -fsSL -o kokoro.onnx $B/kokoro-v1.0.onnx
[ -d sherpa-onnx-whisper-base.en ] || curl -fsSL https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-whisper-base.en.tar.bz2 | tar xj
[ -d node_modules/three ] || { npm init -y >/dev/null; npm i three@0.188.0 esbuild >/dev/null 2>&1; }
[ -f theme.wav ] || python3 theme.py
echo READY
