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
    receipt_date: Optional[str] = None


def guess_category(text: str) -> str:
    low = text.lower()
    if any(k in low for k in ["ундаа", "шүүс", "шyс", "шус", "сүү", "талх", "үзэм", "yзэм", "кофе", "cola", "coca"]):
        return "Хүнс"
    if re.search(r"(?:^|\s)эм(?:\s|$)", low) or any(k in low for k in ["витамин", "монос", "ази фарм", "таблет", "дусал", "маск", "эмнэлэг", "фарм"]):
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

    # Step 1: Resize image to save CPU on small VPS (keep QR text if present, but always run OCR for merchant/items/total)
    img_small = resize_for_cpu(img, max_width=1280)
    buf = io.BytesIO()
    img_small.save(buf, format="JPEG", quality=88)

    result, _ = ocr_engine(buf.getvalue())
    raw_lines: List[str] = []
    confs: List[float] = []
    if result:
        for line in result:
            text = str(line[1]).strip()
            conf = float(line[2]) if len(line) > 2 else 0.9
            if text:
                raw_lines.append(text)
                confs.append(conf)

    # Filter out bank watermarks & tax/header metadata when picking merchant name
    bank_noise = ("голомт", "гопомт", "сголомт", "топомт", "хаан банк", "сайн сайхны", "ххк", "ддтд", "aatд", "ттд", "tt1i", "огноо", "касс", "талон", "orhoo", "kacc", "6apaa")
    merchant: Optional[str] = None
    for text in raw_lines:
        low = text.lower()
        if len(text) >= 3 and not text.replace(" ", "").replace(".", "").isdigit():
            if (
                not any(b in low for b in bank_noise)
                and not re.match(r"^\d{4}[/\-]\d{2}", text)
                and not re.match(r"^[\d:]+$", text)
            ):
                merchant = text
                break

    vat_or_noise_kw = (
        "нөат",
        "нат-гй",
        "нөат-гүй",
        "hat",
        "vat",
        "ддтд",
        "aatд",
        "ттд",
        "сугалаа",
        "суг:",
        "cyr:",
        "rrn",
        "card",
        "карт",
        "талон",
        "касс",
        "wifi",
        "password",
    )
    total_label_kw = (
        "ebarimt",
        "еbarimt",
        "илгээх",
        "им3",
        "иm3",
        "нийт дүн",
        "төлөх",
        "amount",
        "total",
        "нийт",
    )

    def clean_tugrik_7(s: str) -> str:
        # RapidOCR often reads trailing '₮' right after digits as '7' (e.g. "2,4507" -> "2,450", "222.737" -> "222.73")
        s2 = re.sub(r"(\d,\d{3})7\b", r"\1", s)
        s2 = re.sub(r"(\d\.\d{2})7\b", r"\1", s2)
        return s2

    def extract_money(s: str) -> Optional[int]:
        s_clean = clean_tugrik_7(s)
        # Prefer comma-formatted thousands (5,000 or 7,200) or decimals (7200.00)
        for m_num in re.finditer(r"\b(\d{1,3}(?:,\d{3})+|\d{3,7})(?:\.\d{1,3})?\b", s_clean):
            val_str = m_num.group(1).replace(",", "")
            if val_str.isdigit():
                v = int(val_str)
                if 100 <= v <= 50_000_000:
                    return v
        return None

    def is_vat_or_noise(s: str) -> bool:
        low = s.lower()
        return any(k in low for k in vat_or_noise_kw)

    # Detect timestamp anywhere in receipt if present (e.g. "2026-11-30 17:52:27" or "2026/12/01 14:09")
    receipt_date: Optional[str] = None
    for text in raw_lines:
        m_dt = re.search(r"(20\d{2})[/\-](\d{2})[/\-](\d{2})\s+(\d{2}:\d{2})", text)
        if m_dt:
            receipt_date = f"{m_dt.group(1)}-{m_dt.group(2)}-{m_dt.group(3)} {m_dt.group(4)}"
            break

    # Pass 0: eBarimt mobile app "Баримтын жагсаалт" card layout ("Нэгж дүн:" / "Борлуулагч:")
    has_ebarimt_cards = any("нэгж д" in l.lower() for l in raw_lines) and (
        any("баримтын жагсаалт" in l.lower() for l in raw_lines)
        or any("борлуулагч" in l.lower() for l in raw_lines)
    )
    if has_ebarimt_cards:
        card_items: List[LineItemOut] = []
        seller_name: Optional[str] = None
        card_indices = [i for i, l in enumerate(raw_lines) if "нэгж д" in l.lower()]
        for c_pos, start_idx in enumerate(card_indices):
            end_idx = card_indices[c_pos + 1] if c_pos + 1 < len(card_indices) else len(raw_lines)
            # Item name is the nearest descriptive line above "Нэгж д..."
            item_name = "Бараа"
            for back in range(start_idx - 1, max(-1, start_idx - 4), -1):
                cand = raw_lines[back].strip()
                cand_low = cand.lower()
                if (
                    len(cand) >= 3
                    and not cand.isdigit()
                    and not any(k in cand_low for k in ("хайх", "баримтын жагсаалт", "борлуулагч", "хэрэглээний", "нийт д", "огноо", "хhc"))
                ):
                    item_name = cand
                    break

            unit_price = 0
            qty_v = 1
            for scan in range(start_idx, min(end_idx, start_idx + 12)):
                line_s = raw_lines[scan].strip()
                low_s = line_s.lower()
                if unit_price == 0 and scan > start_idx:
                    p = extract_money(line_s)
                    if p is not None:
                        unit_price = p
                        continue
                if unit_price > 0 and line_s.isdigit() and 1 <= int(line_s) <= 999:
                    qty_v = int(line_s)
                    continue
                if "борлуулагч" in low_s and scan + 1 < end_idx:
                    seller_cand = raw_lines[scan + 1].strip()
                    if len(seller_cand) >= 2 and not seller_cand.isdigit():
                        seller_name = seller_cand

            if unit_price > 0:
                card_items.append(
                    LineItemOut(
                        name=item_name,
                        qty=qty_v,
                        price=unit_price,
                        category=guess_category(item_name),
                        lowConf=False,
                    )
                )

        if card_items:
            cards_total = sum(i.qty * i.price for i in card_items)
            return OcrResponse(
                source="eBarimt Жагсаалт (RapidOCR)",
                merchant=seller_name or merchant or "И-Баримт",
                total=cards_total,
                items=card_items,
                raw_lines=raw_lines,
                receipt_date=receipt_date,
            )

    total = 0
    items: List[LineItemOut] = []

    # Pass 1: Extract explicit total labels (same line or next line)
    for idx, text in enumerate(raw_lines):
        low = text.lower()
        if is_vat_or_noise(text):
            continue
        if any(lbl in low for lbl in total_label_kw) and "тоо/д" not in low:
            amt = extract_money(text)
            if amt is None and idx + 1 < len(raw_lines) and not is_vat_or_noise(raw_lines[idx + 1]):
                amt = extract_money(raw_lines[idx + 1])
            if amt is not None:
                # Prefer ebarimt / илгээх / нийт дүн over generic amount
                if total == 0 or any(p in low for p in ("ebarimt", "еbarimt", "илгээх", "нийт")):
                    total = amt

    # Pass 2: Extract line items (e.g. "7,200 * 1 = 7,200" or "Name 4,500")
    for idx, text in enumerate(raw_lines):
        conf = confs[idx]
        low = text.lower()
        if is_vat_or_noise(text) or any(lbl in low for lbl in total_label_kw):
            continue

        # Pattern A: "7,200~1=7,200" or "7,200 * 1 = 7,200"
        m_mul = re.search(r"(\d[\d,]*)\s*[*xX×~]\s*(\d+)\s*=\s*(\d[\d,]*)", text)
        if m_mul:
            unit_p = int(m_mul.group(1).replace(",", ""))
            qty_v = max(1, int(m_mul.group(2)))
            line_tot = int(m_mul.group(3).replace(",", ""))
            if 100 <= line_tot <= 50_000_000:
                if total == 0:
                    total = line_tot
                item_name = "Бараа"
                if idx > 0 and not is_vat_or_noise(raw_lines[idx - 1]) and not raw_lines[idx - 1].replace(".", "").isdigit():
                    item_name = raw_lines[idx - 1]
                items.append(
                    LineItemOut(
                        name=item_name,
                        qty=qty_v,
                        price=unit_p,
                        category=guess_category(item_name),
                        lowConf=conf < 0.80,
                    )
                )
            continue

        # Pattern B: "Product Name   5,000" on same line (ignore header IDs like "MEPKYPИ 7609252" or dates)
        m_line = re.search(r"^([A-Za-zА-Яа-яӨөҮүЁё][A-Za-zА-Яа-яӨөҮүЁё0-9\s\-\.\*]{1,40})\s+(\d{1,3}(?:,\d{3})+|\d{3,6}(?:\.\d{2})?)$", text)
        if m_line:
            name = m_line.group(1).strip()
            name_low = name.lower()
            if any(b in name_low for b in bank_noise) or name_low in ("mepkypи", "меркури", "no", "cyr", "суг", "им3 4yн", "иm3 4yн"):
                continue
            price_str = m_line.group(2).replace(",", "").split(".")[0]
            if price_str.isdigit():
                price = int(price_str)
                if 100 <= price <= 50_000_000:
                    items.append(
                        LineItemOut(
                            name=name,
                            qty=1,
                            price=price,
                            category=guess_category(name),
                            lowConf=conf < 0.80,
                        )
                    )

    # Pass 3: Fallback total from comma-formatted integers or decimals (excluding VAT/noise lines)
    if total == 0 and items:
        total = sum(i.qty * i.price for i in items)

    if total == 0 and raw_lines:
        candidates: List[int] = []
        for idx, line_t in enumerate(raw_lines):
            if is_vat_or_noise(line_t):
                continue
            if idx > 0 and is_vat_or_noise(raw_lines[idx - 1]):
                continue
            for m_num in re.finditer(r"\b(\d{1,3}(?:,\d{3})+)\b|\b(\d[\d,]*)\.\d{2,3}\b", line_t):
                raw_val = (m_num.group(1) or m_num.group(2) or "").replace(",", "")
                if raw_val.isdigit():
                    v = int(raw_val)
                    if 100 <= v <= 50_000_000:
                        candidates.append(v)
        if candidates:
            total = max(candidates)

    # Pass 4: If total > 0 but items is empty, try to pick descriptive product line for single-item receipt
    if total > 0 and not items:
        for text in raw_lines:
            low = text.lower()
            if any(k in low for k in ["лааз", "ундаа", "сүү", "талх", "кофе", "цай", "шампунь", "саван", "дэвтэр", "живх", "sugar", "zero"]):
                items.append(
                    LineItemOut(
                        name=text,
                        qty=1,
                        price=total,
                        category=guess_category(text),
                        lowConf=False,
                    )
                )
                break

    return OcrResponse(
        source="RapidOCR (Cyrillic+EN)",
        merchant=merchant or "Баримт",
        total=total,
        items=items,
        raw_lines=raw_lines,
        receipt_date=receipt_date,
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
