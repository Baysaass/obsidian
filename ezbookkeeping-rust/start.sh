#!/usr/bin/env bash
# Local run without Docker: optional OCR service + the Rust server (reads .env).
set -euo pipefail
cd "$(dirname "$0")"

if [ -d "ocr-service/.venv" ]; then
  echo "Starting OCR service on 127.0.0.1:8001..."
  (cd ocr-service && .venv/bin/uvicorn main:app --host 127.0.0.1 --port 8001 --workers 1) &
  OCR_PID=$!
  trap "kill $OCR_PID 2>/dev/null || true" EXIT
fi

cargo run --release
