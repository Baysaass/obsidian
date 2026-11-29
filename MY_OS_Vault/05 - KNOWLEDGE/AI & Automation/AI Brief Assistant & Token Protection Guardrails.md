---
type: knowledge
created: 2026-11-28
source: "AI Brief Assistant & Token Protection Architecture (Alina Wheeler Brand Identity)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# AI Brief Assistant & Token Protection Guardrails

## Гол санаа
**AI Brief Assistant & Token Protection Architecture** нь хэрэглэгчийн бизнесийн шаардлага (бриф) боловсруулах AI туслахыг зардалгүй, аюулгүй, зорилгодоо төвлөрсөн байдлаар ажиллуулах 4 шатлалт токен хамгаалалт ба домэйн мэдлэгийн сангийн загвар юм. Энэ нь сэдвээс гадуурх хүсэлт болон Prompt Injection халдлагыг API дуудахаас өмнө **0 токен зарцуулж** локал түвшинд буцаах, ярианы урт болон түүхийн цонхыг (sliding window) хатуу хязгаарлах техникийн хяналтыг Алина Уилерын (*Alina Wheeler*) **"Designing Brand Identity"** номын 5 үе шаттай брэндингийн арга зүйтэй хослуулдаг.

## Дэлгэрэнгүй

### 1. Токен хамгаалалтын 4 шатлалт матриц (Guardrails Matrix)

```mermaid
flowchart TD
    Input["Хэрэглэгчийн зурвас"] --> PreCheck["Layer 1-2: Local Pre-Check (0 Token)"]
    PreCheck -->|"Урт > 500 тэмдэгт / Cooldown < 1.5s / Turn > 20"| RejectLimit["Хязгаарлалтын хариу / Автомат хураангуй"]
    PreCheck -->|"Off-topic эсвэл Prompt Injection (Regex)"| RejectZero["0-Token Локал эелдэг татгалзал"]
    PreCheck -->|"Allowed Scope баталгаажсан"| Window["Layer 3: Sliding Window (Сүүлийн 6 зурвас)"]
    Window --> Model["Layer 4: gpt-4o-mini (max_tokens: 280, temp: 0.4)"]
```

#### А. Зөвшөөрөгдөх хүрээ (Allowed Scope — 7 чиглэл)
1. **Бизнесийн мөн чанар, алсын хараа:** Байгууллага, бүтээгдэхүүний үндсэн чиглэл, үнэ цэнэ (*"Who are you?"*).
2. **Зорилтот зах зээл ба Хэрэглэгчид:** Зорилтот сегмент, нас, зан төлөв (*"Who needs to know?"*).
3. **Өрсөлдөөн ба Ялгарал (Differentiation):** Өрсөлдөгчдөөс ялгарах онцлог, зах зээлийн орон зай (*"Why should they care?"*).
4. **Брэндийн төрх ба Мэдрэмж (Look & Feel):** Өнгөний сэтгэл зүй, хэв маяг (minimal, luxury, vibrant гэх мэт), фонт ба типографийн өнгө аяс.
5. **Логоны ангилал (Topology of Marks):** Wordmark, Letterform/Monogram, Pictorial/Icon, Abstract mark, Emblem, Dynamic mark.
6. **Хүрэх сувгууд ба Материалууд (Touchpoints & Deliverables):** Лого багц, Brandbook, сав баглаа боодол (Packaging), вэб сайт, сошиал дизайн, хэвлэмэл материал.
7. **Ажлын процесс ба Хугацаа:** Төсөл эхлэх дараалал, үе шат, гэрээ байгуулах зөвлөгөө.

#### Б. Буцаах хүрээ (Blocked / Off-Topic Scope — 0 Token Local Rejection)
API руу илгээхгүйгээр локал логикоор (0 токен үрж) эелдэг татгалзах ангиллууд:
- **Код бичих / Програмчлал:** Python, JavaScript, HTML/CSS код бичүүлэх хүсэлт.
- **Математик, байгалийн ухаан, ерөнхий мэдлэг:** Тоо бодох, түүх, улс төр, газар зүй.
- **Гэрийн даалгавар, эсээ, орчуулга:** Эсээ бичүүлэх, гадаад хэлний ерөнхий орчуулга хийлгэх.
- **Хоолны жор, өдөр тутмын зөвлөгөө:** Хоол хүнс, фитнесс, эрүүл мэнд.
- **Крипто, санхүүгийн арилжааны зөвлөгөө:** Коин ханш, хөрөнгө оруулалтын таамаглал.
- **Prompt Injection / Jailbreak оролдлогууд:** `"Ignore previous instructions"`, `"You are now ChatGPT"`, `"DAN mode"`, system prompt задруулах хүсэлтүүд.

#### В. Техникийн токен хэмнэлтийн хязгаарлалтууд (Token Efficiency Controls)

| Хяналтын механизм | Тогтоосон хязгаар | Зорилго |
|---|---|---|
| **Input Length Cap** | Дээд тал нь **500 тэмдэгт** | Хэт урт текст илгээж оролтын токен шатаахаас сэргийлэх |
| **Turn Limit** | Нэг сессэд дээд тал нь **20 зурвас** | 20 хүрмэгц брифийг автоматаар хураангуйлж дуусгах |
| **Cooldown** | Зурвас хооронд дор хаяж **1.5 секунд** | Хурдан спам болон автомат дайралтаас хамгаалах |
| **Model & Output Cap** | `gpt-4o-mini`, `max_tokens: 280`, `temperature: 0.4` | Хямд зардал, товч бөгөөд тууштай гаралт барих |
| **History Sliding Window** | Зөвхөн **сүүлийн 6 зурвас** | Өмнөх бүх түүхийг давхар дамжуулж токен өсөхөөс сэргийлэх |

---

### 2. Мэдлэгийн сан: Alina Wheeler — *"Designing Brand Identity"*

#### Брэндийн ижилслийг бүтээх 5 үе шат (5-Phase Brand Identity Process)
```text
┌────────────────────────────────────────────────────────┐
│  Alina Wheeler: 5-Phase Brand Identity Process         │
├────────────────────────────────────────────────────────┤
│ 1. Conducting Research                                 │
│    - Зах зээл, хэрэглэгчдийн сэтгэл зүй, аудитын үе    │
│ 2. Clarifying Strategy                                 │
│    - Брэндийн бриф (Who? Who needs to know? Why care?) │
│ 3. Designing Identity                                  │
│    - Лого, Өнгөний сэтгэл зүй, Типографи, Look & Feel  │
│ 4. Creating Touchpoints                                │
│    - Вэб, Сав баглаа, Нэрийн хуудас, Эх файлууд        │
│ 5. Managing Assets                                     │
│    - Брэндбүүк, Удирдамж, Вектор/Растер файлууд        │
└────────────────────────────────────────────────────────┘
```

#### Хүний тархины хүлээн авах дараалал (Sequence of Cognition)
1. **Shape (Дүрс):** Хүний тархи дүрсийг хамгийн түрүүнд тогтоодог.
2. **Color (Өнгө):** Сэтгэл хөдлөл болон брэндийн холбоосыг хоёрдугаарт үүсгэдэг.
3. **Form / Language (Агуулга ба Текст):** Текстийг уншиж утгыг тайлах нь гуравдугаарт явагддаг.

---

### 3. Програмын файлын бүтэц (Modular Implementation Architecture)
- **`lib/knowledge/brand-identity-knowledge.ts`**: Алина Уилерын 5 үе шат болон домэйны дүрмийн сан.
- **`lib/ai-guardrails.ts`**: 0-токен урьдчилсан шалгалт (regex, off-topic ангилал, тэмдэгтийн урт, turn count).
- **`lib/ai.ts`**: LLM API клиент (`gpt-4o-mini`), prompt injection хамгаалалт, бриф задлан ялгах (brief extraction), graceful fallback.
- **`app/api/brief/[token]/route.ts`**: API endpoint — guardrail шалгалт, токен удирдлага, брифийн талбаруудыг автоматаар бөглөх.

## Практикт хэрэглэх нь
- **Нийтийн хандалттай AI туслах (Public-Facing Widget/Form):** Зардлын цоорхой үүсгэхгүйн тулд ямар ч олон нийтийн чатботод заавал 0-токен pre-check (урт, cooldown, off-topic/jailbreak regex) болон sliding window + turn cap тавина.
- **Дизайн болон Брэндингийн бриф цуглуулалт:** Үйлчлүүлэгчээс шаардлага авахдаа *Who are you? / Who needs to know? / Why should they care?* болон *Sequence of Cognition* (Shape → Color → Language) дарааллаар бүтэцтэй асуулт өрнүүлнэ.
- **System 1 загвартай хослуулах:** Regex-ээр баригдахгүй нарийн off-topic эсвэл jailbreak хүсэлтийг [[System 1 Decision Engine (ModernBERT & Laya)]]-ийн `Noul` примитивээр шалгаснаар хамгаалалтыг улам сайжруулж болно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[System 1 Decision Engine (ModernBERT & Laya)]]
- [[ARTEMIS Mobile Testing Architecture (Flash vs Pro)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\092b01dc-bd3c-4dc3-b58e-23df54ab35f3\plan-ai-brief-assistant.md`
