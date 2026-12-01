#!/usr/bin/env bash
set -euo pipefail
mkdir -p "$(dirname "$0")/models"
cd "$(dirname "$0")/models"

echo "Downloading RapidOCR / PaddleOCR Cyrillic + English ONNX models (~15-25MB)..."
# Detection model (PP-OCRv5 ONNX)
curl -fL -o det.onnx "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/detection/v5/det.onnx"
# Cyrillic + English recognition model & dictionary (supports А-Я, Ө, Ү, A-Z, 0-9)
curl -fL -o rec_cyrillic.onnx "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/eslav/rec.onnx"
curl -fL -o cyrillic_dict.txt "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages/eslav/dict.txt"

echo "Done! Models saved in $(pwd)"
