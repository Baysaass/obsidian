---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/sms)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SMS Marketing & Lifecycle Compliance

## Гол санаа
SMS болон MMS/WhatsApp маркетинг нь өндөр оролцоотой DTC e-commerce, мобайл апп болон SaaS бүтээгдэхүүний хувьд орлого болон идэвхжүүлэлтийг шууд өсгөх яаралтай суваг (urgency channel) юм. Гэвч мессеж бүр бодит өртөгтэй бөгөөд TCPA, A2P 10DLC, GDPR, CASL зэрэг хуулийн хатуу зохицуулалттай (TCPA-ийн нэг ангийн нэхэмжлэл \$5M–\$40M хүрдэг) тул зөвшөөрөл (compliance)-ийг суурь болгож, имэйлийг орлох бус харин яаралтай мөчид нэмэлт давхарга болгон ашиглах шаардлагатай.

## Дэлгэрэнгүй

### 1. SMS vs. Email vs. WhatsApp — Сувгийн сонголт
- **Ерөнхий дүрэм:** Хэрэв мессеж 24 цаг хүлээж болох бол имэйлээр илгээ; яаралтай, шууд унших шаардлагатай үед SMS ашигла.

| Тохиолдол | Сонголт | Шалтгаан |
| :--- | :--- | :--- |
| Abandoned cart recovery | **SMS эхэндээ** | 3 минутад 98% open rate (имэйл 24 цагт 20%) |
| Захиалга / хүргэлтийн мэдээ | **SMS** | Хэрэглэгч утсан дээрээ шууд авахыг хүсдэг |
| Flash sale / хязгаарлагдмал санал | **SMS** | Яаралтай уншилт шаардах суваг |
| Auth codes / 2FA | **SMS** (эсвэл апп) | Хэдхэн секундэд хүрэх ёстой |
| Welcome series | **Email үндсэн, SMS нэмэлт** | Имэйл урт контентыг авч явна |
| Educational nurture / Newsletter | **Email** | SMS-д хэт урт, зардал өндөр |
| Win-back lapsed customers | **Хоёулаа** | SMS хүчтэй түлхэлт, Email дэлгэрэнгүй санал |
| Post-purchase upsell | **SMS** | Худалдан авалтын эрчийг ашиглах өндөр нээлт |

- **WhatsApp (АНУ-аас гаднах бүсэд — LATAM, EU, MEA, India, SEA):**
  - *24-hour window:* Хэрэглэгчийн сүүлийн мессежээс хойш 24 цагийн дотор чөлөөт мессеж, гадна нь Meta-approved template илгээнэ.
  - *Template төрлүүд:* `marketing`, `utility`, `authentication` (cart reminder ба урамшуулал нь `marketing`).
  - *Үнэ ба хязгаарлалт:* 2025 оны 7 сараас маркетингийн template бүр төлбөртэй; 2026 оны 10 сараас service reply ба in-window utility төлбөртэй болсон. Block/report нь quality rating ба өдрийн лимитийг бууруулна. Meta нь АНУ-ын дугаарт маркетингийн template хүргэдэггүй тул АНУ-д SMS ашиглана.

### 2. Хууль эрх зүйн зохицуулалт (Compliance — Read First)
- **US — TCPA (Telephone Consumer Protection Act):**
  1. Маркетингийн SMS-д **express written consent** заавал (implied consent хүчингүй).
  2. Opt-in дээр хөтөлбөрийн нэр, давтамж (`"up to 4 msgs/month"`), STOP/HELP заавар, `"Msg & data rates may apply"`, нөхцөлийн холбоос заавал ил байх.
  3. `STOP`, `END`, `CANCEL`, `UNSUBSCRIBE`, `QUIT` түлхүүр үг бүрийг хэдхэн секундын дотор таслах.
  4. `HELP` хариултад брэндийн нэр + STOP заавар + дэмжлэгийн холбоо багтаах.
  5. **Quiet hours:** Холбооны дүрмээр 8am–9pm боловч муж улсын хууль (FL, OK, WA) илүү чанга тул хүлээн авагчийн орон нутгийн цагаар **9am–8pm** баримтлах.
  6. Зөвшөөрлийн бичлэгийг (timestamp, эх сурвалж, яг харуулсан текст) аудит хийгдэхээр хадгалах.
- **US — A2P 10DLC (2022 оноос заавал):** The Campaign Registry (TCR)-д брэнд, кампанит ажлын төрөл, жишээ мессеж, opt-in/opt-out-ийг бүртгүүлэх ёстой; бүртгэлгүй бол оператор шүүж, хүргэгдэхгүй. Жишээ мессеж нь бодит илгээх мессежтэй таарах ёстой.
- **EU/UK (GDPR + ePrivacy):** Урьдчилан чагталсан хайрцаггүй (no pre-checked boxes) тодорхой opt-in, татгалзах нь зөвшөөрөхтэй адил хялбар байх.
- **Canada (CASL):** Express consent + илгээгчийг таних мэдээлэл + мессеж бүрд unsubscribe; зөрчил тутамд CAD \$10M хүртэл торгууль.

### 3. Утасны дугаарын төрөл (АНУ) ба Үндсэн зарчмууд
| Төрөл | Хурд (Throughput) | Өртөг | Тохиромжтой хэмжээ |
| :--- | :--- | :--- | :--- |
| **Short code (5–6 digit)** | 100+ msg/sec | \$500–\$1,000/сар + setup | List **100K+** |
| **Toll-free (1-8XX)** | ~3 msg/sec | \$10–\$30/сар | List **10K–100K** |
| **10DLC (long code)** | 1–250 msg/sec | \$2–\$10/сар | List **<10K** (A2P 10DLC бүртгэлтэй) |

- **Кодын тэмдэгтийн хязгаар ба өртөг:** 1 SMS илгээлт \$0.0075–\$0.04 тул хатуу сегментчил. **160 GSM-7 тэмдэгт** = 1 сегмент; 161–306 тэмдэгт = 2 сегмент (давхар төлбөр). Emoji эсвэл тусгай тэмдэгт нь **UCS-2** кодчилолд шилжүүлж, 1 сегментийг **70 тэмдэгт** болгодог. MMS нь энгийн SMS-ээс 3–5× үнэтэй.
- **Бичгийн бүтэц:** `Sender ID ("From Acme:")` → `Hook (эхний 5 үг)` → `Value` → `Нэг CTA + UTM-тэй богино линк` → `Compliance footer ("Reply STOP to opt out")`.

### 4. Автомат урсгал (Sequence Types) ба Түлхүүр KPI
- **Welcome:** Шууд баталгаажуулалт + урамшуулал; сонголтоор 24 цагийн дараа best-seller сануулга.
- **Abandoned Cart:** Send 1 (30 мин дараа сануулга, **хөнгөлөлтгүй** — эхний мессежид хөнгөлөлт өгвөл хэрэглэгч сагсаа орхиж сурдаг) → Send 2 (4 цаг) → Send 3 (24 цаг, маржин зөвшөөрвөл хөнгөлөлт).
- **Browse Abandonment:** 1 цагийн дараа. **Post-Purchase:** Шууд захиалгын ETA (transactional) + хүргэлтээс 2 хоногийн дараа үнэлгээ/cross-sell. **Win-Back:** 60–90 хоногт эхний сануулга → +14 хоногт хөнгөлөлт → +14 хоногт сүүлийн боломж.
- **DTC Ecom жишиг хэмжүүр (Benchmarks):**
  - Opt-in rate (имэйлээс): **5–25%**
  - CTR: **8–15%** (имэйл ~3%)
  - Conversion rate: **1–5%** / promo send
  - Revenue per send (RPS): **\$0.20–\$2.00**
  - Opt-out rate: **<2%** / send (**<0.5%** promotional)
  - Платформ: Klaviyo SMS, Postscript, Attentive (DTC); Twilio, Plivo, Customer.io (SaaS/dev); Brevo (EU).

## Практикт хэрэглэх нь
- Хэрэглэгч SMS, MMS эсвэл WhatsApp маркетингийн хөтөлбөр эхлүүлэх, мессежийн урсгал (abandoned cart, win-back, promo) зохиох, SMS ба имэйлийн алийг сонгох, эсвэл TCPA / A2P 10DLC / WhatsApp template зөвшөөрлийн шаардлага шалгах үед ашиглана.
- Төлөвлөгөө боловсруулахдаа заавал: (1) Compliance check (A2P 10DLC, opt-in, quiet hours), (2) ROI-ээр эрэмбэлсэн эхний урсгалууд, (3) Триггер, хүлээлгийн хугацаа, тэмдэгтийн тоо бүхий мессежийн загвар, (4) Платформын зөвлөмж, (5) Хэмжүүр ба STOP/HELP загвар гэсэн дарааллаар бэлдэнэ.
- Илүү урт имэйл урсгалд `emails`, утасны дугаар цуглуулах popup-д `popups`, A/B тестэд `ab-testing` мэдлэгийг давхар ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[05 - KNOWLEDGE/Business & Marketing/Emails|Emails]]
- [[05 - KNOWLEDGE/Business & Marketing/Popups|Popups]]
- [[05 - KNOWLEDGE/Business & Marketing/AB Testing|AB Testing]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\sms\SKILL.md`
