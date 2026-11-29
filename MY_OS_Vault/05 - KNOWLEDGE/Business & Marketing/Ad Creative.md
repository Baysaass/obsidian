---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/ad-creative)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Ad Creative

## Гол санаа
**Ad Creative** нь Google Ads, Meta, LinkedIn, TikTok, Twitter/X зэрэг сувгуудад өндөр гүйцэтгэлтэй зар сурталчилгааны гарчиг, үндсэн текст болон хувилбаруудыг үүсгэх, гүйцэтгэлийн бодит өгөгдөл дээр үндэслэн тасралтгүй сайжруулах стратеги юм. AI-ийн зохиомол ерөнхий текстээс зайлсхийж, бодит амжилттай зар, хэрэглэгчийн сэтгэгдэл, брэндийн өнгө аяст суурилсан **Grounded Inputs** аргачлалаар хөрвүүлэлтийг нэмэгдүүлдэг.

## Дэлгэрэнгүй

### Эхлэхийн өмнө цуглуулах 5 контекст
*(Юуны өмнө `.agents/product-marketing.md` — түүний дотор **Learnings** хэсгийг — болон `.agents/brand.md` / `.agents/design.md` файлуудыг уншиж, өмнө туршсан өнцгүүдийг давхардуулахгүй.)*

1. **Platform & Format**: Платформ (Google Ads, Meta, LinkedIn, TikTok, Twitter/X), формат (Search RSAs, display, social feed, stories, video), шинэ эсвэл давтан сайжруулах эсэх.
2. **Product & Offer**: Бүтээгдэхүүн/санал (free trial, demo, lead magnet), үндсэн үнэ цэнэ, өрсөлдөгчөөс ялгарах давуу тал.
3. **Audience & Intent**: Зорилтот хэрэглэгч, мэдлэгийн түвшин (*Problem-aware*, *Solution-aware*, *Product-aware*), өвдөлтийн цэг ба хүсэл.
4. **Performance Data**: Одоо ажиллаж буй зар, хамгийн сайн/муу гүйцэтгэлтэй хувилбар (`CTR`, `conversion rate`, `ROAS`), өмнө туршсан өнцгүүд.
5. **Constraints**: Брэндийн дуу хоолой, хориглох үгс, хууль ба платформын зохицуулалт, заавал оруулах элементүүд.

### Ажиллагааны 4 горим (Operating Modes)

| Горим | Зорилго | Гол процесс / Онцлог |
|---|---|---|
| **Mode 1: Generate from Scratch** | Тэгээс эхлэн зар бүтээх | Бүтээгдэхүүний контекст, хэрэглэгчийн ойлголт, платформын стандартаар бүтэн багц үүсгэх |
| **Mode 2: Iterate from Performance Data** | Гүйцэтгэлийн өгөгдлөөр сайжруулах | `Pull performance data → Identify winning patterns → Generate new variations → Validate specs → Deliver` |
| **Mode 3: Scaled Static Batches (Grounded)** | Бөөнөөр статик зар үйлдвэрлэх (~50 концепц) | Бодит эх сурвалжид (`Grounded Inputs`) суурилж, awareness шатны гарчиг, review хуудас гаргах |
| **Mode 4: Creative Strategy Loop** | Ямар зар хийх нь зүйтэйг урьдчилан шийдэх | Account гүйцэтгэл + Хэрэглэгчийн хэллэг + Гадаад органик дохиог нэгтгэн эрэмбэлэх, exploration vs scaling холимог багц барих |

### Grounded Inputs Corpus-ийн бүтэц
AI зар зохиолтын дийлэнх алдаа нь гаралтын чанарт бус, харин бодит баримтаар баталгаажаагүй оролтод (ungrounded generation) оршдог. Масштабтай үйлдвэрлэлд дараах хавтасны бүтцийг хадгална:
```text
inputs/
  winning-ads/   Сүүлийн 90 хоногийн хамгийн өндөр гүйцэтгэлтэй 10-20 зарын screenshot
  reviews/       50-100 хэрэглэгчийн үнэлгээ (Trustpilot, G2, Amazon, App Store) .md/.txt хэлбэрээр
  comments/      Одоогийн зарын шилдэг сэтгэгдлүүд — эсэргүүцэл, магтаал, хэрэглэгчийн гаргасан өнцөг
brand/           Брэндийн дуу хоолой, өнгөний hex код, лого, бүтээгдэхүүний зураг
outputs/         Огноолсон багц хавтас (outputs/YYYY-MM-DD/)
```

### Чанар ба Туршилтын стандарт
- **Тест таамаглалын дүрэм**: Аль ч зарын туршилтын таамаглал нь хэмжүүр (metric), харьцуулалт (comparison) болон хүлээгдэж буй чиглэлийг (expected direction) тодорхой нэрлэнэ.
- **Хэвшмэл AI хэллэг хориглох**: `"it's not X, it's Y"` гэх мэт AI-ийн танигдахуйц загвар хэллэг ашиглахгүй; тоон баримт бүр өөрийн эх сурвалжтай байна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Google, Meta, LinkedIn, TikTok зар сурталчилгааны гарчиг/үндсэн текст бичих, хуучирсан зарыг (creative fatigue) шинэ өнцгөөр сэргээх, эсвэл аль зарын хувилбар, hook-ийг үлдээх/зогсоох шийдвэр гаргах үед.
- **Хамтран ажиллах урсгал**: Кампанит ажлын ерөнхий стратеги бол `ads`, landing page-ийн текст бол `copywriting`, статистик тест бол `ab-testing`, сэтгэгдэл/үнэлгээ олборлох бол `customer-research`-тэй уялдуулна. Дата татахад Supermetrics, Coupler эсвэл Composio, Cogny, Magister зэрэг MCP gateway ашиглаж болно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[05 - KNOWLEDGE/Product Management/A-B Testing & Experimentation Design]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\ad-creative\SKILL.md`
