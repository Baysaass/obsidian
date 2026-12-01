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
    if any(k in low for k in ["эм", "витамин", "монос", "ази фарм", "таблет", "дусал", "маск", "эмнэлэг"]):
        return "Эрүүл мэнд"
    if any(
        k in low
        for k in [
            "живх",
            "памперс",
            "хүүхэд",
            "тоглоом",
            "шампунь",
            "саван",
            "шүдний оо",
            "сойз",
            "цаас",
            "угаалгын",
            "дэвтэр",
            "бал",
            "үзэг",
            "харандаа",
            "алчуур",
            "гэр ахуй",
        ]
    ):
        return "Хүүхэд & Гэр"
    if any(k in low for k in ["бензин", "шатахуун", "петровис", "магнай", "штс", "дизель"]):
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

    if total == 0 and raw_lines:
        # Handle amounts like "2500.00₮" or "2500.007" (where ₮ is misread as 7)
        candidates: List[int] = []
        for line_t in raw_lines:
            for m_dec in re.finditer(r"(\d[\d,]*)\.\d{2,3}\b", line_t):
                val_str = m_dec.group(1).replace(",", "")
                if val_str.isdigit():
                    v = int(val_str)
                    if 100 <= v <= 50_000_000:
                        candidates.append(v)
        if candidates:
            total = max(candidates)

    return OcrResponse(
        source="RapidOCR (Cyrillic+EN)",
        merchant=merchant or "Баримт",
        total=total,
        items=items,
        raw_lines=raw_lines,
    )


class StatementTxOut(BaseModel):
    tx_type: str  # "income" or "expense"
    date: str     # YYYY-MM-DD
    time: str     # HH:MM
    branch: str
    account_id: str
    account_name: str
    counterparty_account: str
    amount: int   # MNT integer
    amount_cents: int
    comment: str
    category_id: str
    category_name: str


def detect_account_from_row(branch: str, desc: str) -> tuple[str, str]:
    low = desc.lower()
    if any(k in low for k in ["mobbin", "gemini", "domain", "claude", "vercel"]):
        return ("4", "4. Growth (Өсөлт & Багаж)")
    if any(k in low for k in ["бэлтгэлийн төлбөр", "zen", "medimpex", "барааны төлбөр", "nema", "logo"]):
        return ("3", "3. Contract & Studio")
    if branch == "5557" or "хадгаламж" in low:
        return ("2", "2. Vault (Хөрөнгө & Хамгаалалт)")
    return ("1", "1. Living (Өрхийн Суурь)")


def categorize_khanbank_tx(desc: str, is_income: bool) -> tuple[str, str]:
    low = desc.lower()
    if is_income:
        if any(k in low for k in ["цалин", "salary", "практикал"]):
            return ("101", "Үндсэн цалин")
        if any(k in low for k in ["бэлтгэлийн төлбөр", "zen", "medimpex", "барааны төлбөр", "nema", "gulgaanii", "logo"]):
            return ("102", "Гэрээт & Бизнес")
        return ("103", "Бусад орлого")

    if any(
        k in low
        for k in [
            "данс хөтлөлт",
            "хөтлөлтийн хураамж",
            "үйлчилгээний хураамж",
            "сарын хураамж",
            "шимтгэл",
            "хураамж",
            "sms үйлчилгээ",
            "картны",
        ]
    ):
        return ("207", "Банкны шимтгэл & Хураамж")
    if any(k in low for k in ["эм", "фарм", "нил фарм", "витамин", "medimpex", "шүүдэргэнэ"]):
        return ("203", "Эрүүл мэнд")
    if any(k in low for k in ["cabpay", "taksi", "taxi", "хүргэлт", "khurgeltiin", "bus"]):
        return ("205", "Тээвэр & Машин")
    if any(k in low for k in ["mobbin", "gemini", "domain", "subs", "subsc", "claude", "vercel"]):
        return ("206", "AI & Багаж")
    if any(k in low for k in ["сөх", "байр", "тог", "ус", "дулаан", "зээл"]):
        return ("204", "Байр & Коммунал")
    if any(k in low for k in ["kid toys", "хобби", "хувцас", "хүүхэд"]):
        return ("202", "Хүүхэд & Гэр")
    if any(k in low for k in ["кофе", "coffee", "рамен", "бургер", "хүнс", "дэлгүүр", "emart", "emar", "цант", "миний", "hool"]):
        return ("201", "Хүнс")
    return ("201", "Хүнс")


KHAN_ROW_RE = re.compile(
    r"^\s*(\d+)\s+(\d{4}/\d{2}/\d{2})\s+(\d{2}:\d{2})\s+(\d+)\s+([\d,]+\.\d{2})\s+(-?[\d,]+\.\d{2})\s+([\d,]+\.\d{2})\s*(.*)$"
)
TRAILING_ACCT_RE = re.compile(r"^(.*?)\s+(\d{9,12})\s*$")


def parse_khanbank_lines(lines: List[str]) -> List[StatementTxOut]:
    results: List[StatementTxOut] = []
    current = None

    for raw in lines:
        line = raw.strip()
        if not line or line.startswith("Банк энэхүү") or line.startswith("Хуудас ") or line.startswith("Нийт дүн"):
            continue
        m = KHAN_ROW_RE.match(line)
        if m:
            if current is not None:
                results.append(current)
            date_str = m.group(2).replace("/", "-")
            time_str = m.group(3)
            branch = m.group(4)
            amt_raw = float(m.group(6).replace(",", ""))
            is_income = amt_raw > 0
            abs_cents = int(round(abs(amt_raw) * 100))
            abs_int = int(round(abs(amt_raw)))
            raw_desc = m.group(8).strip()
            cp_acct = ""
            m_acct = TRAILING_ACCT_RE.match(raw_desc)
            if m_acct:
                raw_desc = m_acct.group(1).strip()
                cp_acct = m_acct.group(2)
            cat_id, cat_name = categorize_khanbank_tx(raw_desc, is_income)
            acc_id, acc_name = detect_account_from_row(branch, raw_desc)
            current = StatementTxOut(
                tx_type="income" if is_income else "expense",
                date=date_str,
                time=time_str,
                branch=branch,
                account_id=acc_id,
                account_name=acc_name,
                counterparty_account=cp_acct,
                amount=abs_int,
                amount_cents=abs_cents,
                comment=raw_desc,
                category_id=cat_id,
                category_name=cat_name,
            )
        elif current is not None:
            # Continuation of multi-line description
            combined = (current.comment + " " + line).strip()
            m_acct = TRAILING_ACCT_RE.match(combined)
            if m_acct:
                combined = m_acct.group(1).strip()
                current.counterparty_account = m_acct.group(2)
            current.comment = combined
            cat_id, cat_name = categorize_khanbank_tx(current.comment, current.tx_type == "income")
            acc_id, acc_name = detect_account_from_row(current.branch, current.comment)
            current.category_id = cat_id
            current.category_name = cat_name
            current.account_id = acc_id
            current.account_name = acc_name

    if current is not None:
        results.append(current)

    # Detect monthly recurring transactions (appearing in >= 2 distinct YYYY-MM months)
    month_map: dict[str, set[str]] = {}
    for tx in results:
        ym = tx.date[:7]
        # Normalize key: strip digits/ids from qpay descriptions
        clean_key = re.sub(r"\b\d{5,}\b", "", tx.comment).strip()[:35].lower()
        if len(clean_key) >= 4:
            month_map.setdefault(clean_key, set()).add(ym)

    for tx in results:
        clean_key = re.sub(r"\b\d{5,}\b", "", tx.comment).strip()[:35].lower()
        if clean_key in month_map and len(month_map[clean_key]) >= 2:
            if "[Сар бүр]" not in tx.comment:
                tx.comment = f"[Сар бүр] {tx.comment}"

    return results


@app.post("/parse_statement")
async def parse_statement_pdf(file: UploadFile = File(...)):
    raw_bytes = await file.read()
    if PdfReader is None:
        return {"items": [], "error": "pypdf not installed"}
    reader = PdfReader(io.BytesIO(raw_bytes))
    all_lines: List[str] = []
    for page in reader.pages:
        txt = page.extract_text() or ""
        all_lines.extend(txt.splitlines())
    items = parse_khanbank_lines(all_lines)
    return {"items": [i.model_dump() for i in items], "total": len(items)}
