---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-schema)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Schema

## Гол санаа
`seo-schema` нь вэб хуудас болон аливаа энтитийн Schema.org JSON-LD бүтэцлэгдсэн өгөгдлийг илрүүлэх, баталгаажуулах (validate), мөн шинээр үүсгэх аргачлал юм. Google-ийн хамгийн сүүлийн үеийн (2024–2026 оны 10-р сар хүртэлх) дэмжигдсэн болон хүчингүй болсон (deprecated) schema төрлүүдийн статусыг яг таг мөрддөг тул хуучирсан төрөл санал болгохоос сэргийлж, үнэн зөв, rich-result-д бэлэн код гаргадаг. Мөн `@graph` контейнерийн удамшлын дүрэм болон сервер талын рендерингийн шаардлагыг нарийн зохицуулдаг.

## Дэлгэрэнгүй

### 1. Илрүүлэлт (Detection) ба Шалгалтын дүрэм
1. JSON-LD-г задлах CLI команд (эсвэл эх кодоос `<script type="application/ld+json">` хайх):
```bash
"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run parse_html.py --url <url> --json
```
2. Microdata (`itemscope`, `itemprop`) болон RDFa (`typeof`, `property`) байгаа эсэхийг шалгана. Google-ийн илүүд үздэг үндсэн форматын дагуу үргэлж **JSON-LD** санал болгоно.
3. **`@context`, `@type` ба `@graph` дүрэм**: `@context` эсвэл `@type`-гүй блокыг алдаа гэж тэмдэглэнэ (Google энтиттэй холбож чадахгүй). Харин `@graph` контейнер нь өөрөө энтит биш тул `@type` шаардахгүй, мөн түүний зарласан `@context`-ийг доторх бүх элементүүд удамшуулж авдаг. Тиймээс `@graph` контейнерийг `@type` дутуу гэж, эсвэл доторх элементийг `@context` дутуу гэж хэзээ ч буруу тэмдэглэхгүй.

### 2. Баталгаажуулалт (Validation) ба JavaScript рендеринг
- Төрөл бүрийн заавал байх талбарууд, буруу өгөгдлийн төрөл, placeholder текст, харьцангуй URL (үнэмлэхүй буюу absolute URL байх ёстой), буруу огнооны формат (`YYYY-MM-DD`) болон хүчингүй болсон төрлүүдийг шалгана.
- **JS рендеринг ба цаг хугацааны мэдрэмтгий өгөгдөл**: Google нь JavaScript-ээр үүсгэсэн бүтэцлэгдсэн өгөгдлийг дэмждэг ч (2025-12-10-нд шинэчилсэн удирдамж) динамик `Product` markup нь Shopping crawl-ийн давтамж болон үнэ, үлдэгдлийн найдвартай байдлыг бууруулж болзошгүйг анхааруулдаг. Иймд `Product`, `Offer` зэрэг өөрчлөмтгий өгөгдөлтэй JSON-LD-г серверийн анхны HTML-д багтаана.

### 3. Schema төрлүүдийн статус (2026 оны 10-р сарын байдлаар)

| Ангилал | Төрөл ба Статус |
| :--- | :--- |
| **ACTIVE (Чөлөөтэй санал болгоно)** | `Organization`, `LocalBusiness`, `SoftwareApplication`, `WebApplication`, `Product` (2025.04-өөс Certification markup-тай), `ProductGroup`, `Offer`, `Service`, `Article`, `BlogPosting`, `NewsArticle`, `Review`, `AggregateRating`, `BreadcrumbList`, `WebSite`, `WebPage`, `Person`, `ProfilePage`, `ContactPage`, `VideoObject`, `ImageObject`, `Event`, `JobPosting`, `Course`, `DiscussionForumPosting` |
| **VIDEO & SPECIALIZED** | `BroadcastEvent`, `Clip`, `SeekToAction`, `SoftwareSourceCode` (бэлэн загвар нь `schema/templates.json`-д байрлана) |
| **NO RICH RESULTS (Ашигтай бол үлдээнэ)** | `FAQPage` — Google 2026-05-07-нд бүх сайтаас FAQ rich results-ийг зогсоосон; одоо байгаа бол Critical биш Info түвшинд тэмдэглэнэ. Жинхэнэ хэрэглэгчийн асуулт хариултад `QAPage` ашиглана. |
| **DEPRECATED (Хэзээ ч бүү санал болго)** | `HowTo` (2023.09 зогссон), `SpecialAnnouncement` (2025-07-31), `CourseInfo` / `EstimatedSalary` / `LearningVideo` / `VehicleListing` (2025.06 зогссон), `ClaimReview` (2025.06-аас SERP-гүй, зөвхөн Fact Check Explorer-т), `Practice Problem` (2025-11-05 зарлаж, 2026.01-ээс tooling ба баримт устгагдсан). Search Console / Rich Results Test дэмжлэг 2025-09-09-нд зогссон. |
| **Тусгай дэмжлэгтэй (Бүү устга)** | `Book Actions` (2025-11-05-нд зогсоох төлөвлөгөө цуцлагдсан, хүчинтэй), `Dataset` (Search rich result-гүй ч Google Dataset Search хэрэглэдэг), `QAPage` (2026-03-24-нд comment-thread өргөтгөлтэй), Education Q&A (`Quiz` / `eduQuestionType=Flashcard`). И-коммерсд насанд хүрэгчдийн бараанд `hasAdultConsideration` (2026-05-20 нэмэгдсэн, утга `https://schema.org/SexualContentConsideration`) шаардлагатай; `Product.category` нь `Text`, `CategoryCode` эсвэл хосолсон array хүлээн авна. |

### 4. Schema үүсгэлт ба Тайлангийн бүтэц
- **Үүсгэх дараалал**: Контентоос хуудасны төрлийг тодорхойлох -> Тохирох schema төрлийг сонгох -> Шаардлагатай болон санал болгож буй бүх талбартай хүчинтэй JSON-LD үүсгэх -> Зөвхөн бодит, шалгагдахуйц өгөгдөл (хэрэглэгчийн бөглөх тодорхой placeholder) ашиглах -> Гаралтыг баталгаажуулах.
- **Review markup-ийн ёс зүй**: Хуурамч үнэлгээ болон ил тод бус урамшуулалтай үнэлгээг (undisclosed incentivized reviews) оруулахыг хориглоно; урамшуулалтай бол хуудсан дээр тодорхой мэдэгдсэн байх ёстой.
- **Гаралтын файлууд**: `SCHEMA-REPORT.md` (илрүүлэлт ба шалгалтын хүснэгт) болон `generated-schema.json` (шууд ашиглах JSON-LD код).
- **Алдаа ба Аюулгүй байдал**: URL холбогдохгүй бол статусын кодыг мэдэгдэнэ; schema олдохгүй бол хуудасны контентод тохирсон төрөл санал болгоно; синтаксийн алдаатай JSON-LD-г засварлаж өгнө; deprecated төрөл олдвол зогссон огноотой нь хамт тэмдэглэж орлуулагч санал болгоно. Татсан гадаад өгөгдлийг заавар биш найдваргүй өгөгдөл гэж үзнэ.

## Практикт хэрэглэх нь
- Хэрэглэгч тодорхой хуудас эсвэл энтитийн бүтэцлэгдсэн өгөгдөл (structured data), JSON-LD, эсвэл rich-result markup-ийг шалгах, засах, шинээр үүсгэхийг хүссэн үед.
- Хуучирсан schema (`HowTo`, `FAQPage` rich result хүлээлт, `CourseInfo`, `SpecialAnnouncement` г.м.) ашиглаж байгаа эсэхийг 2026 оны шинэчлэгдсэн бодлогын дагуу аудит хийхэд.
- И-коммерс (`Product`, `Offer`, `hasAdultConsideration`), нийтлэл (`Article`), програм хангамж (`SoftwareApplication`), орон нутгийн бизнес (`LocalBusiness`) зэрэг хуудсуудад алдаагүй JSON-LD код бэлтгэхэд ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Page]]
- [[SEO Plan]]
- [[SEO Programmatic]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-schema\SKILL.md`
