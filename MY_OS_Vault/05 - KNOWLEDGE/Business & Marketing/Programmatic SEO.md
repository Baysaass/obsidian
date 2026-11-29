---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/programmatic-seo)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Programmatic SEO

## Гол санаа
**Programmatic SEO (pSEO)** нь өгөгдөл ба загвар (templates) ашиглан олон зуу, мянган хайлтын системд оновчлогдсон хуудсыг системтэйгээр бүтээх аргачлал юм. Гол зорилго нь зөвхөн хувьсагч сольж "нимгэн" (thin content) хуудас олшруулах бус, хуудас бүрд хэрэглэгчийн хайлтын зорилгод (search intent) нийцсэн бодит, давтагдашгүй үнэ цэнэ өгч, Google-ийн шийтгэлээс зайлсхийн органик урсгал татахад оршино.

## Дэлгэрэнгүй

### 6 Үндсэн зарчим (Core Principles)
1. **Unique Value Per Page:** Хуудас бүр зөвхөн нэр/хот сольсон загвар биш, өгөгдөлд суурилсан ялгаатай дүн шинжилгээ, үнэ цэнэтэй байх.
2. **Өгөгдлийн хамгаалагдах шатлал (Data Defensibility Hierarchy):**
   1. **Proprietary** (өөрөө бүтээсэн — хамгийн хүчтэй)
   2. **Product-derived** (хэрэглэгчдийн дата дээр суурилсан)
   3. **User-generated** (коммьюнитигаас бүрдсэн)
   4. **Licensed** (онцгой эрхтэй авсан)
   5. **Public** (хүн бүр ашиглах боломжтой — хамгийн сул)
3. **Clean URL Structure:** Subdomain (`templates.yoursite.com/resume/`) ашиглахаас илүү **subfolder** (`yoursite.com/templates/resume/`) ашиглах нь үндсэн сайтын дотоод холбоос ба эрхийг (authority) өвлөх давуу талтай.
4. **Genuine Search Intent Match:** Хэрэглэгчийн яг хайж буй асуулт, хэрэгцээнд шууд хариулах.
5. **Quality Over Quantity:** 10,000 нимгэн хуудаснаас 100 өндөр чанартай хуудас хамаагүй илүү.
6. **Avoid Penalties:** Doorway pages, keyword stuffing, давхардсан контент (duplicate content) үүсгэхгүй байх.

### 12 Сонгодог Playbook
| Playbook | Хайлтын загвар (Pattern) | Жишээ | Тохирох нөхцөл |
| :--- | :--- | :--- | :--- |
| **Templates** | `[Type] template` | `resume template` | Дизайн, бүтээлч бүтээгдэхүүн |
| **Curation** | `best [category]` | `best website builders` | Мэргэжлийн контент/туршлага |
| **Conversions** | `[X] to [Y]` | `$10 USD to GBP` | Хэрэгсэл (tool/utility) бүтээгдэхүүн |
| **Comparisons** | `[X] vs [Y]` | `webflow vs wordpress` | Өрсөлдөөнт зах зээл |
| **Examples** | `[type] examples` | `landing page examples` | Дизайн, жишээ цуглуулга |
| **Locations** | `[service] in [location]` | `dentists in austin` | Орон нутгийн бизнес/салбарууд |
| **Personas** | `[product] for [audience]` | `crm for real estate` | Олон сегменттэй хэрэглэгчид |
| **Integrations** | `[A] [B] integration` | `slack asana integration` | Интеграцитай SaaS бүтээгдэхүүн |
| **Glossary** | `what is [term]` | `what is pSEO` | Салбарын тайлбар толь |
| **Translations** | Олон хэл дээрх хувилбар | Localized content | Олон улсын зах зээл |
| **Directory** | `[category] tools` | `ai copywriting tools` | Proprietary дата, каталог |
| **Profiles** | `[entity name]` | `stripe ceo` | Хувь хүн/байгууллагын дата |

*(Анхаар: "Best coworking spaces in San Diego" гэх мэтээр олон playbook-ийг давхарлан ашиглаж болно.)*

### Хэрэгжүүлэх 6 шатлалт хүрээ (Implementation Framework)
1. **Keyword Pattern Research:** Давтагдах бүтэц, хувьсагчид, боломжит хослолын тоо болон хайлтын эрэлтийг (head vs. long-tail, чиг хандлага) баталгаажуулах.
2. **Data Requirements:** Эх сурвалж (first-party, scraped, licensed, public) болон шинэчлэх давтамжийг тодорхойлох.
3. **Template Design:** Түлхүүр үгтэй гарчиг, давтагдаагүй оршил, өгөгдлөөс хамаарсан нөхцөлт блокууд (conditional content), дотоод холбоос, зорилгод нийцсэн CTA оруулах.
4. **Internal Linking (Hub-and-Spoke):** Үндсэн категори (Hub) болон салангид хуудсууд (Spokes) хооронд хоёр талын холбоос үүсгэж, XML sitemap болон breadcrumb schema-аар өнчин хуудас (orphan pages) гаргахгүй байх.
5. **Indexation Strategy:** Өндөр эрэлттэй хувилбаруудыг тэргүүнд тавьж, хэт нимгэн хувилбаруудад `noindex` өгч crawl budget-ийг хэмнэх, төрлөөр нь салангид sitemap үүсгэх.
6. **Build Platform:** Сервер талд HTML render хийдэг, өгөгдлөөр нөхцөлт хэсэг гаргаж, хуудас бүрээр indexation удирддаг платформ (эсвэл үндсэн домэйны subpath) сонгох.

### Нийтлэг алдаа ба Шалгах хуудас
- **Зайлсхийх алдаанууд:** Зөвхөн хотын нэр сольсон *Thin content*, олон хуудас ижил түлхүүр үгээр өрсөлдөх *Keyword cannibalization*, хайлтын эрэлтгүй *Over-generation*, хуучирсан өгөгдөл, хэрэглэгчийн UX-ийг үл тоомсорлох.
- **Pre-Launch Checklist:** Өвөрмөц title/meta, зөв heading, Schema markup, хурд, orphan page-гүй байдал, XML sitemap ба crawlable бүтэц, зөрчилдсөн `noindex` байхгүй эсэх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Олон зуун ижил бүтэцтэй хайлтын эрэлт (интеграци, байршил, харьцуулалт, загвар, лавлах) байгаа бөгөөд түүнийг дүүргэх чанартай дата бэлэн үед; эсвэл одоогийн pSEO хуудсууд index-лэгдэхгүй, "thin content" эрсдэлтэй байгаа эсэхийг үнэлэх үед.
- **Эхлэх алхам:** Эхлээд `.agents/product-marketing.md` байвал уншиж, бизнесийн контекст, хөрвүүлэлтийн зорилго, өрсөлдөгчдийн хуудсыг шинжилсний дараа тохирох playbook ба өгөгдлийн эх сурвалжийг сонгоно.
- **Хяналт:** Гаргасны дараа indexation rate, ranking, traffic, engagement, conversion болон thin content/manual action анхааруулгыг тасралтгүй хянана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[Prospecting]]
- [[Content Strategy]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\programmatic-seo\SKILL.md`
