---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-hreflang)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Hreflang

## Гол санаа
`hreflang` нь олон хэл (multi-language) болон олон бүс нутгийн (multi-region) хувилбартай вэбсайтын хуудсуудыг Google зэрэг хайлтын системд зөв таниулах олон улсын SEO (International SEO) дохио юм. Энэ нь шууд эрэмбэ өсгөх захирамж (directive) биш, харин хэрэглэгчийн хэл, байршилд тохирох хувилбарыг хайлтын илэрцэд харуулахад туслах зөвлөмж (hint) хэлбэрээр ажилладаг. Буруу тохируулсан буюу эргэх холбоосгүй (return tag) `hreflang` багцыг Google бүхэлд нь үл тоомсорлодог тул кодын стандарт, каноник URL-ийн таарамжийг хатуу шалгах шаардлагатай.

## Дэлгэрэнгүй

### 1. Техникийн 8 үндсэн шалгуур (Validation Checks)
1. **Self-Referencing Tags**: Хуудас бүр өөр рүүгээ заасан `hreflang` таг агуулж, URL нь тухайн хуудасны `rel=canonical` URL-тай яг таарах ёстой.
2. **Return Tags (Bidirectional / Full Mesh)**: А хуудас В хуудас руу заасан бол В хуудас мөн А хуудас руу буцаан заах ёстой (A→B ба B→A). Бүх хэлний хувилбар хоорондоо бүрэн сүлжээ (full mesh) үүсгэхгүй бол хоёр талын дохио хүчингүй болно.
3. **`x-default` Tag**: Хэрэглэгчийн хэл/бүс нутаг таарахгүй үед харуулах үндсэн буюу хэл сонгох хуудсыг (fallback/selector URL) заана. Нэг багцад зөвхөн ганц `x-default` байх ба бусад бүх хэлний хувилбаруудаас эргэх холбоостой байна.
4. **Language Code (ISO 639-1)**: Хоёр үсэгт код ашиглана (`en`, `fr`, `de`, `ja`). Бичгийн систем ялгах бол **ISO 15924** дэд таг (`zh-Hans`, `zh-Hant`, `zh-Hans-US`) ашиглана. `eng` (ISO 639-2) болон `jp` (зөв нь `ja`) зэрэг алдаанаас зайлсхийнэ.
5. **Region Code (ISO 3166-1 Alpha-2)**: Заавал `language-REGION` (жижиг хэл - том бүс нутаг, жишээ нь `en-US`, `en-GB`, `pt-BR`) форматаар бичнэ. Дан улсын код ашиглах боломжгүй (`be` нь Бельги биш, Беларусь хэлний код). Түгээмэл алдаа: `en-uk` (зөв нь `en-GB`), `EU`/`UN`, `es-LA`.
6. **Canonical URL Alignment**: `hreflang` нь зөвхөн каноник URL дээр байрлана. Хуудас өөр URL руу `rel=canonical` заасан бол `hreflang` үл хэрэгсэгдэнэ; төгсгөлийн налуу зураас (trailing slash) хүртэл яг ижил байх ёстой.
7. **Protocol Consistency**: Багц доторх бүх URL ижил протоколтой (бүгд HTTPS эсвэл HTTP) байна.
8. **Cross-Domain Support**: Өөр өөр домэйн хооронд (`example.com` ба `example.de`) ажиллах ба хоёр домэйн дээр хоёуланд нь эргэх таг заавал байна (XML sitemap ашиглах нь тохиромжтой).

### 2. Бүс нутгийн дохионы шатлал ба хайлтын нэгжүүд
- **Практик дохионы дараалал (ranking order биш)**: `ccTLD > hreflang annotations > server location/IP > addresses/language/currency/Business Profile`. Google нь HTML geotargeting аттрибут болон байршлын мета тагуудыг үл тоомсорлодог; Search Console-ийн International Targeting тайлан 2022 онд хасагдсан тул `hreflang` нь үндсэн хэрэгсэл хэвээр үлдсэн.
- **Бүс нутгийн тусгай Search units (2026-09-08 шинэчлэл)**: **EEA**-д aggregator/supplier нэгжүүд (зочид буудал, нислэг, тээвэр, бараа, 2026-09-18-аас local businesses, 2026-11-09-өөс things to do), ecosystem carousel, job-site; **Турк (Türkiye)**-д places-site; **Өмнөд Африк (South Africa)**-т badge ба refinement chip; мөн гурвууланд нь бүтэцлэгдсэн өгөгдлийн карусель гардаг (энэ нь эрэмбийн дохио биш, харагдах байдлын нэгж).

### 3. Түгээмэл алдаанууд ба хүндийн зэрэг
| Асуудал (Issue) | Хүндийн зэрэг | Засах арга |
|---|---|---|
| Self-referencing таг дутуу | Critical | Тухайн хуудас өөр рүүгээ заасан `hreflang` нэмэх |
| Return tag дутуу (A→B байвч B→A үгүй) | Critical | Бүх хувилбар дээр хоёр чиглэлийн таг нэмэх |
| Буруу хэл/бүс нутгийн код (`eng`, `en-uk`) | High | ISO 639-1 болон ISO 3166-1 Alpha-2 код ашиглах |
| Non-canonical URL дээр `hreflang` тавих | High | Зөвхөн каноник URL дээр байрлуулах |
| `x-default` дутуу / HTTP-HTTPS зөрүү / trailing slash зөрүү | Medium | Fallback заах, HTTPS болгох, каноник URL-тай тааруулах |
| HTML болон Sitemap-д давхар оруулах | Low | Нэг аргыг сонгох (том сайтад XML sitemap) |

### 4. Хэрэгжүүлэх 3 арга (Implementation Methods)
| Арга | Тохиромжтой үе | Давуу ба сул тал |
|---|---|---|
| **HTML `<link>` tags** | Хуудас бүрд <50 хувилбартай жижиг сайт | Хэрэгжүүлэхэд хялбар боловч `<head>` хэсгийг томруулдаг |
| **HTTP Headers (`Link:`)** | HTML бус файл (PDF, баримт бичиг) | PDF зэрэгт ажиллана, серверийн тохиргоо шаардлагатай |
| **XML Sitemap (`xmlns:xhtml`)** | Том сайт (50+ хуудас), олон домэйн | Төвлөрсөн удирдлагатай; файл бүрд дээд тал нь 50,000 URL эсвэл 50MB (шахаагүй) |

```xml
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
        xmlns:xhtml="http://www.w3.org/1999/xhtml">
  <url>
    <loc>https://example.com/page</loc>
    <xhtml:link rel="alternate" hreflang="en-US" href="https://example.com/page" />
    <xhtml:link rel="alternate" hreflang="fr" href="https://example.com/fr/page" />
    <xhtml:link rel="alternate" hreflang="x-default" href="https://example.com/page" />
  </url>
</urlset>
```

### 5. Соёлын дасан зохицол, Контентын тэнцвэр ба Локал формат
- **Cultural Adaptation Assessment (0–100 оноо)**: DACH, Francophone, Hispanic, Japanese профайлаар CTA өнгө аяс (шууд/шууд бус), итгэлийн тэмдэглэгээ, гадаад брэндийн илүүдэл дурдалт, хууль эрх зүйн хуудсыг шалгана.
- **Content Parity Audit (`/seo hreflang audit`)**: Хэл бүрийн хуудасны оршин тогтнол, H2/H3 бүтэц, title/meta/schema орчуулга, үгийн тооны харьцаа (DE нь EN-ээс 25–35% урт, JA нь 10–25% богино байх хандлагатай), шинэчлэлийн хугацаа болон хянаагүй машин орчуулгыг (Google-ийн scaled content abuse бодлогоор спамд тооцогдох эрсдэлтэй) шалгана.
- **Locale Format Validation**: Тоо (`1,000.00` vs `de-DE` дээр `1.000,00`), огноо, мөнгөн тэмдэгт, утасны олон улсын форматыг тухайн хэлний стандартад нийцүүлнэ.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Олон хэл эсвэл олон улс орны зах зээлд чиглэсэн вэбсайт бүтээх, домэйн/URL бүтэц (`ccTLD`, subdomain, subdirectory) өөрчлөх, Google хайлтын илэрцэд буруу хэлний хуудас гарч ирэх үед.
- **Ажлын дараалал**:
  1. Сайтын хэлний илэрцүүдийг (URL path, subdomain, TLD, `<html lang>`) илрүүлж, хоорондын харгалзах хуудсуудыг зураглах.
  2. Бүх хэлний кодыг ISO 639-1 болон ISO 3166-1-ээр баталгаажуулж, каноник URL болон HTTPS протоколыг жигдлэх.
  3. Хувилбарын тоо болон домэйны бүтцээс хамааран HTML `<link>`, HTTP Header, эсвэл XML Sitemap-ийн аль нэгийг сонгон `self-referencing`, `return tags`, `x-default`-ийг бүрэн үүсгэх.
  4. Техникийн аудит хийсний дараа Content Parity болон Locale Format шалгалтаар орчуулга, соёлын нийцлийг баталгаажуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Local]]
- [[SEO Images]]
- [[SEO Maps]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-hreflang\SKILL.md`
