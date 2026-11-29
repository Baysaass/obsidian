---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-competitor-pages)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Competitor Pages

## Гол санаа
**SEO Competitor Pages** нь худалдан авалтын шийдвэр гаргах шатанд яваа хэрэглэгчдийн өндөр хөрвүүлэлттэй (BOFU / commercial intent) хайлтуудад зориулсан өрсөлдөгчийн харьцуулалт болон орлуулах бүтээгдэхүүний хуудас бүтээх аргачлал юм. Ийм хуудсууд нь зөвхөн түлхүүр үг онохоос гадна баталгаатай баримт, ил тод үнийн мэдээлэл, шударга тэнцвэртэй үнэлгээ, бүтэцлэгдсэн Schema markup-аар итгэлцэл бий болгож өндөр conversion авчирдаг. Хэт түрэмгий эсвэл өрсөлдөгчийг үндэслэлгүй муулсан контент нь хэрэглэгчийн итгэлийг алддаг тул баримт нотолгоо болон шударга байдал гол тулгуур болдог.

## Дэлгэрэнгүй

### 1. Өрсөлдөгчийн хуудасны 4 үндсэн төрөл
1. **"X vs Y" Comparison Pages:** Хоёр бүтээгдэхүүнийг функц бүрээр шууд харьцуулж, үндэслэлтэй дүгнэлт өгнө (Зорилтот түлхүүр үг: `[Product A] vs [Product B]`).
2. **"Alternatives to X" Pages:** Тодорхой бүтээгдэхүүний оронд ашиглах боломжтой хувилбаруудын жагсаалт — товч хураангуй, давуу/сул тал, хэнд тохирох (`[Product] alternatives`, `best alternatives to [Product]`).
3. **"Best [Category] Tools" Roundup Pages:** Тодорхой ангиллын шилдэг хэрэгслүүдийг ил тод шалгуураар эрэмбэлсэн хуудас (`best [category] tools [year]`).
4. **Comparison Table Pages:** Олон бүтээгдэхүүнийг баганаар харьцуулах, боломжтой бол шүүх/эрэмбэлэх боломжтой матрицын хуудас (`[category] comparison chart`).

### 2. Харьцуулах хүснэгт ба Өгөгдлийн үнэн зөв байдал
Харьцуулах матрицад тэмдэглэгээ (`✅`, `⚠️ Partial`, `❌`), эхлэх үнэ (`$X/mo`), үнэгүй багц (`Free Tier`) зэргийг тодорхой харуулна:
- Бүх функцийн мэдэгдэл нийтийн эх сурвалжаар баталгаажсан байх.
- Үнийн мэдээлэл шинэ бөгөөд `"as of [date]"` тэмдэглэгээтэй байх.
- Улирал тутам эсвэл өрсөлдөгч томоохон шинэчлэл хийх бүрд шинэчилж, эх сурвалж руу холбох.
- Өгөгдөл нь ил биш бол таамаглахын оронд `"Not publicly available"` гэж тэмдэглэнэ.

### 3. Түлхүүр үг, Title болон H1 томьёолол
| Хайлтын загвар | Жишээ | Эрэлтийн дохио |
|---|---|---|
| `[A] vs [B]` | "Slack vs Teams" | Өндөр |
| `[A] alternative` / `alternatives [year]` | "Notion alternatives 2026" | Өндөр |
| `best [category] tools` | "best project management tools" | Өндөр |
| `[A] vs [B] for [use case]` | "AWS vs Azure for startups" | Дунд |
| `[A] vs [B] pricing` | "HubSpot vs Salesforce pricing" | Дунд |
| `is [A] better than [B]` | "is Notion better than Confluence" | Дунд |

- **Title Tag томьёо:**
  - X vs Y: `[A] vs [B]: [Key Differentiator] ([Year])`
  - Alternatives: `[N] Best [A] Alternatives in [Year] (Free & Paid)`
  - Roundup: `[N] Best [Category] Tools in [Year], Compared & Ranked`
- **H1 дүрэм:** Title-ийн зорилготой нийцсэн, үндсэн түлхүүр үгийг байгалийн жамаар агуулсан, **70 тэмдэгтээс богино** байна.

### 4. Schema Markup зөвлөмж (JSON-LD)
- **`Product` + `AggregateRating`:** Бүтээгдэхүүний нэр, брэнд, 1–5 онооны үнэлгээ ба сэтгэгдлийн тоог харуулах.
- **`SoftwareApplication`:** Програм хангамжийн харьцуулалтад `applicationCategory`, `operatingSystem`, `offers` (`price`, `priceCurrency`) талбаруудтай.
- **`ItemList`:** Шилдэг хэрэгслийн жагсаалт (roundup) хуудсанд `itemListOrder: "https://schema.org/ItemListOrderDescending"`, `numberOfItems` болон `ListItem` (`position`, `name`, `url`) ашиглана.

### 5. Хөрвүүлэлт оновчлох бүтэц (Conversion & Trust Signals)
- **CTA байршил:**
  1. *Above fold:* Товч дүгнэлт болон үндсэн CTA.
  2. *Харьцуулах хүснэгтийн дараа:* `"Try [Your Product] free"` CTA.
  3. *Хуудасны төгсгөлд:* Эцсийн зөвлөмжтэй CTA.
  *(Анхаар: Өрсөлдөгчийг тайлбарлах хэсэг дундуур түрэмгий CTA оруулах нь итгэл бууруулдаг.)*
- **Social Proof:** Харьцуулж буй шалгууртай нийцэх хэрэглэгчийн сэтгэгдэл, G2/Capterra/TrustPilot оноо (эх сурвалжтай), өрсөлдөгчөөс шилжсэн `"Switched from [Competitor]"` кейсүүд.
- **Үнийн онцлох хэсэг:** Зөвхөн хамгийн хямд үнэ биш үнэ цэнийн давуу талыг тодруулж, нуугдмал зардлыг (setup fee, per-user pricing, overage charges) багтаан бүрэн үнийн хуудас руу холбоно.
- **Шударга байдал ба Итгэлийн дохио (Fairness & Trust):**
  - `"Last updated [date]"` огноо, мэргэжлийн зохиогчийн мэдээлэл, туршилтын аргачлал, өөрийн бүтээгдэхүүний хамаарлыг (affiliation) ил тод мэдэгдэнэ.
  - Гүтгэлэг, худал мэдээлэл гаргахгүй; өрсөлдөгчийн бодит давуу талыг шударгаар хүлээн зөвшөөрнө.
- **Дотоод холбоос:** Breadcrumb (`Home > Comparisons > [This Page]`), ижил төстэй харьцуулалтууд (`A vs B` ↔ `A vs C`), функцийн хуудас, кейс судалгаа руу холбоно.
- **Гарах үр дүн:** `COMPARISON-PAGE.md` (доод тал нь `1,500` үгийн бүтэц), `comparison-schema.json`, түлхүүр үгийн стратеги болон оновчлолын зөвлөмж.

## Практикт хэрэглэх нь
- **Өрсөлдөөнт зах зээлд шинэ бүтээгдэхүүн гаргах үед:** Том өрсөлдөгчдийг хайж буй хэрэглэгчдийг татахын тулд эхлээд `[Top Competitor] alternatives` болон `[Your Product] vs [Competitor]` хуудсуудыг бүтээнэ.
- **Худалдан авалтын хөрвүүлэлт (conversion) нэмэгдүүлэх үед:** Одоо байгаа харьцуулалтын хуудсанд далд зардлын харьцуулалт, шилжсэн хэрэглэгчийн кейс, баталгаажсан үнэлгээний `AggregateRating` schema нэмж сайжруулна.
- **Өрсөлдөгчийн бүтээгдэхүүн давхцалгүй үед:** Шууд "X vs Y" хийхийн оронд илүү ойр өрсөлдөгчийг сонгох эсвэл ангиллын roundup (`Best [Category] Tools`) формат руу шилжинэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Audit]]
- [[SEO Content Brief]]
- [[SEO Cluster]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-competitor-pages\SKILL.md`
