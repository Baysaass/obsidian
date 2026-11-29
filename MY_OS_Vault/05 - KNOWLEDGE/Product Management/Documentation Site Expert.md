---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/documentation-site-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Documentation Site Expert

## Гол санаа
Техникийн баримт бичгийн сайт (technical documentation site) болон UI компонентийн санг бүтээхдээ бүтээгдэхүүний төрөл, үзэгчдийн хэрэгцээнд нийцсэн зөв framework сонгох нь урт хугацааны арчилгаа ба хөгжүүлэгчийн туршлагыг (DX) тодорхойлдог. Орчин үеийн баримт бичгийн системүүд нь зөвхөн статик текст бус харин OpenAPI 3.1-ээс автоматаар үүсэх интерактив API playground, AI-д суурилсан хайлт, хувилбарчлал (versioning), олон хэлний дэмжлэг (i18n), болон Chromatic харааны регресс тест зэргийг нэг дор багтаах ёстой. Тиймээс SaaS API-д **Mintlify**, нээлттэй эхийн төсөлд **Docusaurus 3**, UI сангийн туршилтад **Storybook 8**, Vue төсөлд **VitePress 2**, агуулга ихтэй олон хэлний сайтад **Astro Starlight** гэсэн ялгаатай шийдлүүдийг зөв ангилан хэрэглэдэг.

## Дэлгэрэнгүй

### 1. Framework сонголтын матриц (`Framework Selection Matrix`)

| Framework | Стек (`Stack`) | Хайлт (`AI Search`) | Хувилбарчлал (`Versioning`) | Олон хэл (`i18n`) | Хамгийн тохиромжтой хэрэглээ |
|---|---|---|---|---|---|
| **Mintlify** | React / MDX | ✅ AI Native | ✅ | ✅ | SaaS API баримт, арилжааны бүтээгдэхүүн |
| **Docusaurus 3** | React / MDX | ✅ Algolia | ✅ | ✅ | Open-source (OSS) төслүүд |
| **Storybook 8** | Дурын framework | ❌ | ❌ | ❌ | UI компонентийн сан ба playground |
| **VitePress 2** | Vue / Markdown | ✅ Built-in | ❌ | ✅ | Vue экосистем болон сангийн баримт |
| **Astro Starlight** | Astro / MDX | ✅ Pagefind | ✅ | ✅ | Агуулга ихтэй, i18n тэргүүтэй баримт |

**Шийдвэр гаргах дүрэм (`Decision Rule`)**:
- SaaS бүтээгдэхүүн → **Mintlify** (zero-config, AI хайлт, API playground)
- OSS сан/төсөл → **Docusaurus** (versioning + Algolia DocSearch + олон нийтийн plugin)
- UI компонентийн сан → **Storybook** (visual testing + interactions + Chromatic)
- Vue төсөл → **VitePress** (Vue-тэй шууд нийцтэй, маш хурдан)
- Агуулга ихтэй / i18n-first → **Astro Starlight** (Pagefind хайлт, i18n routing)

### 2. Mintlify үндсэн тохиргоо (`mint.json`)
Mintlify нь `mint.json` файлаар навигаци, өнгөний палитр, API playground болон OpenAPI холболтыг тодорхойлдог:
- `openapi`: `"https://api.acme.com/openapi.json"` зааснаар endpoint баримтууд автоматаар үүснэ.
- `api`: `baseUrl`, `auth.method` (жишээ нь `"bearer"`), болон `playground.mode: "show"` тохируулснаар уншигч шууд хүсэлт илгээж турших боломжтой.
- `navigation`: `group` болон `pages` бүтцээр (Getting Started, Guides, API Reference) шаталсан цэс үүсгэнэ.
- `feedback`: `thumbsRating`, `suggestEdit` тохируулж хэрэглэгчийн саналыг цуглуулна.

### 3. Чанар ба нэгтгэх стандартууд
- **API баримт**: `OpenAPI 3.1` спецификациас reference хуудас автоматаар үүсгэнэ.
- **Хайлт ба SEO**: Algolia DocSearch, Pagefind эсвэл Typesense холбох; canonical URL, `sitemap.xml`, structured data болон GEO (Generative Engine Optimization) тохируулах.
- **Хүртээмж ба i18n**: WCAG стандарт, олон хэлний чиглүүлэлт (`i18n` routing), тодорхой кодын жишээ ба маркетинг хоосон үггүй (anti-slop) бичвэр.
- **Түгээлт ба харааны аудит**: Vercel, Cloudflare Pages, эсвэл GitHub Pages рүү CI/CD-ээр байршуулах, UI компонентийн дүрсийг Chromatic болон `vibes visual-audit`-аар шалгах.

## Практикт хэрэглэх нь
- API, SDK, сан эсвэл SaaS бүтээгдэхүүнд шинэ баримт бичгийн сайт эхлүүлэх үед.
- UI компонентийн сан үүсгэж Storybook болон харааны регресс тест (Chromatic) тохируулах үед.
- GitBook, Confluence, readme.io зэрэг хуучин платформоос орчин үеийн статик/MDX сайт руу шилжих (migrate) үед.
- Одоо байгаа баримтын сайтад OpenAPI reference, хувилбарчлал (versioning), хайлт эсвэл олон хэл (i18n) нэмэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[OpenAPI Swagger Codegen Expert]]
- [[Design System Architect]]
- [[Astro Framework Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\documentation-site-expert\SKILL.md`
