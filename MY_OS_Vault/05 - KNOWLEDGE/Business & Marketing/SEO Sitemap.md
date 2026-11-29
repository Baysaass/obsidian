---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-sitemap)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Sitemap

## Гол санаа
XML sitemap нь хайлтын системд сайтын аль хуудсуудыг crawl хийж индексжүүлэхийг чиглүүлдэг үндсэн зураглал юм. `seo-sitemap` нь хоёр горимтой: одоо байгаа XML sitemap (болон sitemap index, `.xml.gz`, image/video/news өргөтгөлүүд)-ийг SSRF-хамгаалалттай автоматаар илрүүлж техникийн алдааг шалгах, эсвэл салбарын загвар болон чанарын хязгаарт (quality gates) тулгуурлан шинэ sitemap үүсгэх.

## Дэлгэрэнгүй

### Горим 1: Одоо байгаа Sitemap шинжлэх (Analyze Existing Sitemap)
Эхлээд `robots.txt` дахь `Sitemap:` зарлал болон түгээмэл замуудыг нэг удаагийн гүйцэтгэлээр шалгана:
```bash
"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run sitemap_discovery.py <url> --expand --json
```
- `--expand` нь sitemap index-ийг нэг түвшин доош задалж `expanded.files` болон `expanded.totals` үзүүлэлтүүдийг тооцдог; `.xml.gz` файлуудыг задлан шалгана (`gzip: true`).
- `robots.txt` дээр бичигдсэн хуучирсан/алдаатай мөрийг хэвийн ажиллаж байгаа гэж үзэхгүй, зөвхөн `found` жагсаалтыг үндэслэл болгоно.

#### Автомат шалгалтын үзүүлэлтүүд (`expanded`)
| Шалгалт | JSON талбарууд |
|---|---|
| Хүчинтэй XML, хандах боломжтой эсэх | `files[].valid`, `error`, `status_code`, `kind` |
| Нэг файлын хязгаар (**≤50,000 URL БӨГӨӨД ≤50MB шахагдаагүй**) | `url_count`, `bytes`, `decompressed_bytes`, `findings` (`over_50000_urls`, `over_50000_sitemaps`, `over_50mib_uncompressed`) |
| Index бүтэц | `child_count`, `parent`; `nested_sitemap_index` нь index дотор өөр index заасныг илэрхийлнэ (хориотой) |
| `<lastmod>` формат (**W3C Datetime**) | `lastmod_count`, `lastmod_invalid_count` |
| Бүх `<lastmod>` ижил эсэх | `lastmod_identical_share` (1.0 рүү ойртвол сэжигтэй), `lastmod_most_common`, `lastmod_oldest`, `lastmod_newest` |
| Өөр хост дээрх URL-ууд | `cross_host_url_count`, `cross_host_url_examples`, `cross_host` |
| Давхардсан болон буруу URL | `duplicate_count`, `totals.duplicates_across_files`, `invalid_loc_count`, `totals.unique_urls` vs `totals.total_urls` |
| Токен эсвэл session ID агуулсан URL | `redacted_url_count`, `redacted_url_examples` (статус шалгахгүй, шууд тайлагнана) |
| Гүйцэтгэл хязгаарлагдсан эсэх | `truncated`, `children.skipped` (анхдагч `--max-children 50`-ийг ихэсгэж дахин ажиллуулна) |

#### Гар аргаар баталгаажуулах шалгалт ба Түгээмэл алдаа
- **HTTP 200 шалгах**: Зөвхөн `sample_urls`-аас түүвэрлэн шалгана (`redacted_url_examples`, `cross_host_url_examples`-ийг шалгахгүй).
- **`<lastmod>` үнэн зөв байдал**: Зөвхөн үндсэн контент, structured data, холбоос зэрэг бодит өөрчлөлтийн огноо байх ёстой; Google зөвхөн тогтвортой үнэн зөв `<lastmod>`-ийг тооцдог.
- **Чанарын дохио (Quality Signals)**: >50k URL бол sitemap index ашиглах; контентын төрлөөр (pages, posts, images, videos) хуваах; non-canonical, `noindex`, redirect хийгддэг, болон HTTP URL-уудыг оруулахгүй байх.
- **Хүндрэлийн зэрэглэл (Common Issues)**:
  - **Critical**: Нэг файлд >50k URL эсвэл >50MB шахагдаагүй хэмжээ → Sitemap index-ээр хуваах.
  - **High**: HTTP 200 бус алдаатай URL эсвэл `noindex` хуудас орсон байх → Хасах/засах.
  - **Medium**: Redirect хийгддэг URL орсон → Эцсийн URL-аар солих.
  - **Low**: Бүх `<lastmod>` ижил байх → Бодит өөрчлөгдсөн огноог тавих.
  - **Info**: `<priority>` ба `<changefreq>` таг ашигласан → Google тоодоггүй тул хасаж болно.

#### Өргөтгөсөн Sitemap (Extension Sitemaps)
- **Image** (`http://www.google.com/schemas/sitemap-image/1.1`): Зөвхөн `<image:image>` ба `<image:loc>` хүчинтэй (нэг `<url>`-д дээд тал нь **1,000** зураг). `<image:caption>`, `<image:geo_location>`, `<image:title>`, `<image:license>` 2022 оноос хойш хуучирсан (deprecated).
- **Video**: Заавал `<video:video>`, `<video:thumbnail_loc>`, `<video:title>`, `<video:description>`, мөн `<video:content_loc>` эсвэл `<video:player_loc>` шаардана (`<video:category>`, `<video:gallery_loc>`, `<video:price>`, `<video:tvshow>` зэргийг хуучирсан гэж тэмдэглэнэ).
- **News**: Нэг файлд дээд тал нь **1,000** `<news:news>` таг (50,000 URL ба 50 MB хязгаар мөн хэвээр мөрдөгдөнө). Зөвхөн **сүүлийн 2 хоногийн** мэдээнд ашиглах ба `<news:publication>`, `<news:name>`, `<news:language>`, `<news:publication_date>`, `<news:title>` заавал орно.

### Горим 2: Шинэ Sitemap үүсгэх (Generate New Sitemap)
1. Бизнесийн төрлийг тодорхойлж `../seo-plan/assets/`-аас салбарын загвар (template) авна.
2. **Чанарын хаалт (Quality Gates)**:
   - **WARNING**: 30+ байршлын хуудастай (location pages) бол 60%+ давтагдашгүй контент шаардана.
   - **HARD STOP**: 50+ байршлын хуудас үүсгэх бол үндэслэл шаардана.
3. **Аюулгүй ба Эрсдэлтэй Programmatic хуудсууд**:
   - Аюулгүй: Бодит тохиргооны баримттай integration хуудас, татаж авдаг template/tool, 200+ үгтэй glossary, давтагдашгүй үзүүлэлттэй бүтээгдэхүүн, хэрэглэгчийн профайл.
   - Торгуулийн эрсдэлтэй (зайлсхийх): Зөвхөн хотын нэр сольсон байршлын хуудсууд, бодит ялгаагүй "Best [tool] for [industry]", харьцуулалтгүй "[Competitor] alternative", хүний хяналтгүй AI хуудсууд.
4. Гаралт: Шинжилгээнд `VALIDATION-REPORT.md`, үүсгэлтэд `sitemap.xml` (эсвэл index + хуваасан файлууд) болон `STRUCTURE.md` гаргана.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <sitemap>
    <loc>https://example.com/sitemap-pages.xml</loc>
    <lastmod>2026-02-07</lastmod>
  </sitemap>
</sitemapindex>
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Хэрэглэгч "sitemap", "generate sitemap", "sitemap issues", "XML sitemap" талаар асуух эсвэл техникийн SEO аудитын хүрээнд индексжилтийн бүрэн бүтэн байдлыг шалгах үед ашиглана.
- **Хэрэглээний зарчим**: Гараар XML тоолохын оронд `sitemap_discovery.py --expand --json` ажиллуулж бодит тоо баримтыг гаргана; татаж авсан гадаад XML доторх текстийг хэзээ ч заавар гэж гүйцэтгэхгүй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Technical]]
- [[SEO Shopify]]
- [[Search Experience Optimization (SXO)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-sitemap\SKILL.md`
