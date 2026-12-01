import io
import os
import re
from typing import List, Optional

# Limit CPU threads for low-resource VPS
os.environ.setdefault("OMP_NUM_THREADS", "2")
os.environ.setdefault("OPENBLAS_NUM_THREADS", "2")

from fastapi import FastAPI, File, UploadFile
from PIL import Image
from pydantic import BaseModel

try:
    from pyzbar.pyzbar import decode as qr_decode
except Exception:
    qr_decode = None

try:
    from pypdf import PdfReader
except Exception:
    PdfReader = None

from rapidocr_onnxruntime import RapidOCR

app = FastAPI(title="Family Finance RapidOCR Service (Cyrillic + English)")

MODELS_DIR = os.path.join(os.path.dirname(__file__), "models")
DET_PATH = os.path.join(MODELS_DIR, "det.onnx")
REC_PATH = os.path.join(MODELS_DIR, "rec_cyrillic.onnx")
DICT_PATH = os.path.join(MODELS_DIR, "cyrillic_dict.txt")

if os.path.exists(DET_PATH) and os.path.exists(REC_PATH) and os.path.exists(DICT_PATH):
    ocr_engine = RapidOCR(
        det_model_path=DET_PATH,
        rec_model_path=REC_PATH,
        rec_keys_path=DICT_PATH,
    )
else:
    # Fallback to default built-in RapidOCR models if custom cyrillic models aren't downloaded yet
    ocr_engine = RapidOCR()


class LineItemOut(BaseModel):
    name: str
    qty: int = 1
    price: int
    category: str = "Хүнс"
    lowConf: bool = False


class OcrResponse(BaseModel):
    source: str
    merchant: str
    total: int
    items: List[LineItemOut]
    raw_lines: List[str]


def guess_category(text: str) -> str:
    low = text.lower()
    if any(k in low for k in ["эм", "витамин", "монос", "ази фарм", "таблет"]):
        return "Эрүүл мэнд"
    if any(k in low for k in ["живх", "хүүхэд", "тоглоом", "оо", "саван"]):
        return "Хүүхэд & Гэр"
    if any(k in low for k in ["бензин", "шатахуун", "петровис", "магнай", "шТС", "дизель"]):
        return "Тээвэр & Машин"
    if any(k in low for k in ["claude", "vercel", "openai", "figma", "aws", "server"]):
        return "AI & Багаж"
    return "Хүнс"


def resize_for_cpu(img: Image.Image, max_width: int = 1280) -> Image.Image:
    if img.width > max_width:
        ratio = max_width / float(img.width)
        new_h = int(img.height * ratio)
        return img.resize((max_width, new_h), Image.Resampling.LANCZOS)
    return img


@app.get("/health")
def health():
    return {"status": "ok", "cyrillic_loaded": os.path.exists(REC_PATH)}


@app.post("/parse", response_model=OcrResponse)
async def parse_receipt(file: UploadFile = File(...)):
    raw_bytes = await file.read()

    # Step 0: PDF text extraction (bank statement / e-barimt PDF / invoice)
    if (file.filename and file.filename.lower().endswith(".pdf")) or raw_bytes[:4] == b"%PDF":
        if PdfReader is None:
            return OcrResponse(source="PDF", merchant="PDF алдаа", total=0, items=[], raw_lines=[])
        reader = PdfReader(io.BytesIO(raw_bytes))
        raw_lines: List[str] = []
        items: List[LineItemOut] = []
        merchant: Optional[str] = None
        total = 0
        for page in reader.pages:
            txt = page.extract_text() or ""
            for line_raw in txt.splitlines():
                line_t = line_raw.strip()
                if not line_t:
                    continue
                raw_lines.append(line_t)
                if merchant is None and len(line_t) >= 3 and not line_t.replace(" ", "").isdigit():
                    merchant = line_t
                m = re.search(r"([A-Za-zА-Яа-яӨөҮүЁё0-9\s\-\.\*]{2,40})\s+(\d[\d,\.]{2,})$", line_t)
                if m:
                    name = m.group(1).strip()
                    price_str = m.group(2).replace(",", "").split(".")[0]
                    if price_str.isdigit():
                        price = int(price_str)
                        if 100 <= price <= 50_000_000:
                            if any(t in name.lower() for t in ["нийт", "дүн", "total", "төлөх"]):
                                total = price
                            else:
                                items.append(LineItemOut(name=name, qty=1, price=price, category=guess_category(name), lowConf=False))
        if total == 0:
            nums = re.findall(r"\d[\d,]{2,}", "\n".join(raw_lines))
            parsed_nums = [int(n.replace(",", "")) for n in nums if n.replace(",", "").isdigit()]
            if parsed_nums:
                total = max(p for p in parsed_nums if p <= 50_000_000) if any(p <= 50_000_000 for p in parsed_nums) else 0
        return OcrResponse(source="PDF Parser", merchant=merchant or "PDF Баримт", total=total, items=items, raw_lines=raw_lines[:30])

    img = Image.open(io.BytesIO(raw_bytes)).convert("RGB")

    # Step 1: Fast QR check (e-Barimt QR, 0% OCR CPU)
    if qr_decode is not None:
        decoded_qrs = qr_decode(img)
        for qr in decoded_qrs:
            qr_text = qr.data.decode("utf-8", errors="ignore")
            nums = re.findall(r"\d+(?:\.\d+)?", qr_text)
            if qr_text and nums:
                return OcrResponse(
                    source="e-Barimt QR",
                    merchant="И-Баримт QR",
                    total=int(float(nums[-1])) if nums else 0,
                    items=[],
                    raw_lines=[qr_text],
                )

    # Step 2: Resize image to save CPU on small VPS
    img_small = resize_for_cpu(img, max_width=1280)
    buf = io.BytesIO()
    img_small.save(buf, format="JPEG", quality=88)

    result, _ = ocr_engine(buf.getvalue())
    raw_lines: List[str] = []
    items: List[LineItemOut] = []
    merchant: Optional[str] = None
    total = 0

    if result:
        for line in result:
            text = str(line[1]).strip()
            conf = float(line[2]) if len(line) > 2 else 0.9
            if not text:
                continue
            raw_lines.append(text)
            if merchant is None and len(text) >= 3 and not text.replace(" ", "").isdigit():
                merchant = text

            # Extract trailing price on receipt line
            m = re.search(r"([A-Za-zА-Яа-яӨөҮүЁё0-9\s\-\.\*]{2,40})\s+(\d[\d,\.]{2,})$", text)
            if m:
                name = m.group(1).strip()
                price_str = m.group(2).replace(",", "").split(".")[0]
                if price_str.isdigit():
                    price = int(price_str)
                    if 100 <= price <= 50_000_000:
                        if any(t in name.lower() for t in ["нийт", "дүн", "total", "төлөх"]):
                            total = price
                        else:
                            items.append(
                                LineItemOut(
                                    name=name,
                                    qty=1,
                                    price=price,
                                    category=guess_category(name),
                                    lowConf=conf < 0.80,
                                )
                            )

    if total == 0 and items:
        total = sum(i.qty * i.price for i in items)

    return OcrResponse(
        source="RapidOCR (Cyrillic+EN)",
        merchant=merchant or "Баримт",
        total=total,
        items=items,
        raw_lines=raw_lines,
    )
