---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-maps)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Maps

## Гол санаа
`seo-maps` нь орон нутгийн бизнесийн Google Maps, Bing Places, Apple Maps болон OpenStreetMap зэрэг газрын зургийн платформууд дээрх бодит харагдацыг гадны API-аар хэмжих Maps Intelligence систем юм. Вэбсайтын HTML шинжилдэг `seo-local`-аас ялгаатай нь энэ чадвар нь газарзүйн торлосон эрэмбэ (geo-grid rank tracking ба SoLV), 25 талбартай GBP аудит, үнэлгээний хурд ба хуурамч үнэлгээ илрүүлэлт, өрсөлдөгчийн радиусын зураглалыг гүйцэтгэдэг. Боломжтой API эрхээс хамааран 3 түвшний (Tier 0 үнэгүй, Tier 1 DataForSEO, Tier 2 DataForSEO + Google Maps Platform) горимоор автоматаар ажиллана.

## Дэлгэрэнгүй

### 1. Гурван түвшний чадамжийн илрүүлэлт (Three-Tier Detection)
| Түвшин | Илрүүлэх нөхцөл | Боломжууд | Анхаарах хязгаар |
|---|---|---|---|
| **Tier 0 (Үнэгүй)** | DataForSEO MCP байхгүй | Overpass API (өрсөлдөгч), Geoapify POI, Nominatim geocoding, статик GBP чеклист, JSON-LD үүсгэлт, NAP гарын авлага | Шууд эрэмбэ, амьд GBP/үнэлгээний API өгөгдөл байхгүй |
| **Tier 1 (DataForSEO)** | `business_data_business_listings_search` MCP идэвхтэй | Tier 0 + Geo-grid (7x7), амьд GBP аудит, Review intelligence (Google, Tripadvisor, Trustpilot), GBP post/Q&A | DataForSEO кредит зарцуулна (өмнө нь үнийн тооцоо анхааруулна) |
| **Tier 2 (DataForSEO + Google)** | Tier 1 + Google Maps API key | Tier 1 + Google Places дэлгэрэнгүй, бодит цагийн төлөв, AI place summary, зургийн шинжилгээ | Google ToS: зөвхөн `place_id` хадгална; `lat/lng` дээд тал нь 30 хоног cache хийнэ |

### 2. Гол командууд ба Модулиуд
- **Geo-Grid Rank Tracking (`/seo maps grid <keyword> <location>`)** *(Tier 1+)*:
  1. Хаягийг geocode хийж төв координат олно.
  2. Haversine томьёогоор анхдагч `7x7` (49 цэг, 5км радиус) тор үүсгэж, кредит зарцуулалтын анхааруулга өгөн зөвшөөрөл авна.
  3. Цэг бүр дээр DataForSEO Maps SERP дуудаж эрэмбийг олно.
  4. **SoLV (Share of Local Voice)** тооцно: `(top_3_count / total_points) * 100`.
  5. ASCII heatmap болон `geo-grid-{keyword-slug}-{YYYY-MM-DD}.json` (хойд-баруунаас өмнөд-зүүн тийш row-major `ranks` массив) үүсгэнэ.
- **GBP Profile Audit (`/seo maps gbp`)**: 25 талбарыг шалгаж (Present + Optimized = 2 оноо, Present = 1, Missing = 0) салбарын жингээр үржүүлэн 0–100 оноо гаргана. 2026 оны нэмэлтээр Ask Maps, AI Mode, agentic booking/calling болон шинэ GBP API талбарууд (review media URLs, recurring post scheduling, reply-state) орсон.
- **Review Intelligence (`/seo maps reviews`)** *(Tier 1+)*: Сүүлийн 6 сарын сар тутмын хурд (review velocity), 18+ хоногийн тасалдал, 5 одтой жигд бус өсөлт, эзэмшигчийн хариу өгөх хувийг тооцно. **Хуурамч үнэлгээний дохио** (2+ шинж давхцвал сэжиглэнэ): ижил цаг/өдрийн бөөгнөрөл, түүх багатай хаяг, газарзүйн зөрүү, гэнэтийн 5 одтой огцом өсөлт, ижил текст, маркетингийн идэвхгүй үеийн огцом өсөлт.
- **Competitor Radius Mapping (`/seo maps competitors`)**: Tier 0 нь Overpass API-аар ижил OSM tag-тай бизнесийг зайн дарааллаар гаргах бол Tier 1 нь Maps SERP-ийн шилдэг 20 өрсөлдөгч болон өрсөлдөөний нягтралыг (`competitors per km^2`) тооцно.
- **Cross-Platform NAP Verification (`/seo maps nap`)**: Google, Bing Places, Apple Maps, OSM дээрх Нэр (Critical), Хаяг (High), Утас (Medium) зөрүүг харьцуулна.
- **LocalBusiness Schema Generation (`/seo maps schema`)**: Салбарын зөв дэд төрөлтэй JSON-LD үүсгэнэ; өөрийн сайтаас өөрөө үүсгэсэн self-serving review markup хийхгүй (зөвхөн гуравдагч талын харагдахуйц үнэлгээг тэмдэглэнэ).

### 3. Хил хязгаар ба Бусад чадвартай уялдах нь
- Вэбсайт доторх on-page локал дохио: `/seo local <url>` (`seo-local`)
- Бүрэн AI хайлтын харагдац: `/seo geo <url>`
- Schema засах: `/seo schema <url>`
- Амьд SERP ба түлхүүр үг: `/seo dataforseo [command]`

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Бизнесийн Google Maps дээрх харагдах хүрээ (SoLV) хотын аль хэсэгт унаж байгааг харах, өрсөлдөгчдийн нягтрал ба үнэлгээний хурдыг шинжлэх, эсвэл Google/Bing/Apple/OSM дээрх хаягийн зөрүүг шалгах үед.
- **Хэрэгжүүлэх зарчим**:
  1. Анализ эхлэхийн өмнө илэрсэн чадамжийн түвшинг (Tier 0 / 1 / 2) заавал мэдээлж, DataForSEO кредит ашиглах Geo-Grid скан хийхээс өмнө зардлын тооцоог баталгаажуулах.
  2. Үнэлгээний давтамжид 2–3 долоо хоногоос урт тасалдал үүсгэхгүй байх стратеги зөвлөх.
  3. Гаргасан `MAPS-ANALYSIS-{domain}.md` тайланг `seo-local`-ийн вэбсайт аудиттай хослуулан бодит сайжруулалт хийх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Local]]
- [[SEO Hreflang]]
- [[SEO Images]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-maps\SKILL.md`
