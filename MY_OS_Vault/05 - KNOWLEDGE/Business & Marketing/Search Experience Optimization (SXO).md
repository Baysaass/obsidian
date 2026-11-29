---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-sxo)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Search Experience Optimization (SXO)

## Гол санаа
**SXO (Search Experience Optimization)** нь уламжлалт SEO (Google-ийн шагнах техникийн эрүүл мэнд) болон UX (хэрэглэгчийн бодит хэрэгцээ)-ийн хоорондох гүүр юм. Техникийн SEO оноо 95/100 байсан ч хэрэв тухайн түлхүүр үг дээр Google-ийн SERP-д харуулж буй хуудасны төрөл (жишээ нь product pages) болон хэрэглэгчийн хайлтын зорилготой (search intent) зөрвөл блог нийтлэл хэзээ ч дээгүүр эрэмбэлэгдэж чадахгүй. SXO нь SERP-ийн эсрэг урвуу шинжилгээ, хэрэглэгчийн түүх (user stories), 7 хэмжээст зөрүүний үнэлгээ, болон персона оноогоор (persona scoring) энэ асуудлыг оношилдог.

## Дэлгэрэнгүй

### Командууд (Commands)
| Команд | Зорилго |
|---|---|
| `/seo sxo <url>` | Бүрэн SXO шинжилгээ (хуудаснаас түлхүүр үгийг автоматаар тодорхойлно) |
| `/seo sxo <url> <keyword>` | Тодорхой түлхүүр үгээр бүрэн SXO шинжилгээ хийх |
| `/seo sxo wireframe <url>` | Одоогийн (IST) ба зорилтот (SOLL) wireframe-ийг тодорхой placeholder-тай үүсгэх |
| `/seo sxo personas <url>` | Зөвхөн персона оноо тооцох (SERP шинжилгээг алгасна) |

### Гүйцэтгэлийн 7 алхамт шугам (Execution Pipeline)
1. **Target Acquisition**: `render_page.py <URL> --mode auto` (SPA дэмжлэгтэй, SSRF-аюулгүй) болон `parse_html.py --url <URL> --json` ашиглан title, H1, мета тайлбар, гарчгийн шатлал, үгийн тоо, schema, CTA, медиаг гаргаж авна. Түлхүүр үг өгөөгүй бол title + H1 давхцлаас авна.
2. **SERP Backwards Analysis**: Google-ийн эхний 10 органик үр дүнг `references/page-type-taxonomy.md`-аар ангилж domain authority, хуудасны төрөл, контентын формат, үгийн тоо, дэмжигдсэн schema (FAQ/HowTo хасна), медиа болон SERP онцлогуудыг (Featured Snippet, PAA, Ads, Related Searches, AI Overview) бүртгэнэ. **SERP Consensus**: >60% бол хүчтэй зөвшилцөл (strong consensus), 40–60% холимог, <40% хуваагдмал (fragmented).
3. **Page-Type Mismatch Detection**: Зорилтот хуудасны төрлийг SERP-ийн давамгайлах төрөлтэй харьцуулна:
   | Зорилтот төрөл | SERP хүлээлт | Хүндрэл | Зөвлөмж |
   |---|---|---|---|
   | Blog Post | Product Pages | CRITICAL | Тусдаа бүтээгдэхүүний хуудас үүсгэх |
   | Blog Post | Comparison | HIGH | Харьцуулсан матриц бүтэц рүү хөрвүүлэх |
   | Product | Informational | HIGH | Боловсролын/тайлбар контентын давхарга нэмэх |
   | Landing Page | Tool/Calculator | HIGH | Интерактив тооцоолуур/хэрэгсэл нэмэх |
   | Service Page | Local Results | MEDIUM | Байршлын дохио + local schema нэмэх |
   | Тохирсон (Match) | - | ALIGNED | Контентын гүн ба UX-д төвлөрөх |
4. **User Story Derivation**: PAA асуулт (мэдлэгийн дутуу), зар сурталчилгааны текст (сэдэл/үнэ цэнэ), холбоотой хайлт (айлчлалын дараалал), Featured Snippet болон AI Overview дохионоос 3–5 user story үүсгэнэ:
   ```text
   As a [persona derived from signal],
   I want to [goal derived from query intent],
   because [emotional driver from ad copy / PAA tone],
   but I'm blocked by [barrier derived from PAA questions / related searches].
   ```
5. **Gap Analysis (7 хэмжээст 0–100 SXO оноо)**:
   | Хэмжээс | Харьцуулах зүйл | Оноо |
   |---|---|---|
   | Page Type | Зорилтот төрөл vs SERP давамгай төрөл | 0–15 |
   | Content Depth | Үгийн тоо, гарчгийн гүн, сэдвийн хамралт | 0–15 |
   | UX Signals | CTA тодорхой байдал, above-fold, гар утасны бүтэц | 0–15 |
   | Schema Markup | Байгаа vs хүлээгдэж буй structured data | 0–15 |
   | Media Richness | Зураг, видео, интерактив элементүүд | 0–15 |
   | Authority Signals | E-E-A-T дохио, social proof, баталгаа | 0–15 |
   | Freshness | Сүүлийн шинэчлэлт, огнооны дохио | 0–10 |
6. **Persona-Based Scoring**: SERP дохионоос 4–7 персона үүсгэж тус бүрийг **Relevance** (25), **Clarity** (10 секундэд хариугаа олох эсэх, 25), **Trust** (25), **Action** (тодорхой дараагийн алхам, 25) гэсэн 4 хэмжээсээр үнэлж, хамгийн сул персонагаас эхлэн сайжруулах санал эрэмбэлнэ.
7. **Wireframe Generation (IST / SOLL)**: `/seo sxo wireframe` үед одоогийн (IST) ба зорилтот (SOLL) бүтцийг тодорхой заавартай семантик HTML тойм хэлбэрээр гаргана (ж.нь: `"Add a CTA here"` биш `"Add pricing CTA with annual savings badge below hero, linking to /pricing#enterprise"`).

### SXO Оноо vs SEO Health Score & Холбогдох ур чадварууд
- **SEO Health Score** нь техникийн нийцлийг хэмждэг бол **SXO Gap Score** нь SERP-ийн хүлээлттэй хэр нийцэж байгааг хэмждэг (ж.нь: `95 SEO + 30 SXO` нь техникийн хувьд төгс боловч стратегийн хувьд буруу хуудас гэсэн үг). Боломжтой үед хоёуланг нь тусад нь тайлагнана.
- DataForSEO MCP боломжтой бол зардлын тооцоог хэрэглэгчээр баталгаажуулсны дараа `serp_organic_live_advanced`, `kw_data_google_ads_search_volume` ашиглана; үгүй бол WebSearch руу шилжинэ.
- Дутуу зүйлсийг дараах ур чадварууд руу шилжүүлнэ: E-E-A-T → `/seo content`, Schema → `/seo schema`, Local → `/seo local`, Контентын гүн → `/seo page`, Техник → `/seo technical`, Медиа → `/seo images`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Техникийн хувьд асуудалгүй хэрнээ хуудас эрэмбэлэгдэхгүй байх, SERP-ийн хайлтын зорилготой зөрчилдсөн байх, эсвэл хуудасны бүтэц/бүтээмжийг (conversion & UX) сайжруулах шаардлагатай үед ашиглана.
- **Чанарын хяналт (Quality Checklist)**: Хуудсыг заавал `render_page.py --mode auto`-аар татах (энгийн curl биш), хамгийн багадаа 5 SERP үр дүн шинжлэх, user story бүрийг бодит SERP дохиотой холбох, SXO оноог SEO Health Score-оос тусад нь тэмдэглэх, мөн хязгаарлалтын хэсгийг (Limitations) үнэн зөв бичнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Technical]]
- [[SEO Sitemap]]
- [[SEO Shopify]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-sxo\SKILL.md`
