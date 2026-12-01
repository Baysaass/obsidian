#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

# 1. Start RapidOCR (Cyrillic + English ONNX) if venv exists
if [ -d "ocr-service/.venv" ]; then
  echo "Starting RapidOCR service on 127.0.0.1:8001..."
  (cd ocr-service && .venv/bin/uvicorn main:app --host 127.0.0.1 --port 8001 --workers 1) &
  OCR_PID=$!
  trap "kill $OCR_PID 2>/dev/null || true" EXIT
fi

# 2. Start Pure Rust ezbookkeeping-rust server (serves UI + API + SQLite)
echo "Starting ezbookkeeping-rust on http://0.0.0.0:8080..."
./target/release/ezbookkeeping-rust
