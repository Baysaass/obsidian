---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/htmx-hypermedia-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# HTMX 2.0 Hypermedia Architecture

## Гол санаа
**Hypermedia-Driven Application (HDA)** буюу **HTMX 2.0+** архитектур нь хүнд JavaScript SPA (Single Page Application) фреймворкгүйгээр серверээс бэлтгэсэн HTML хэсгүүдийг (**HTML-over-the-wire**) шууд DOM руу сольж, орчин үеийн динамик интерфэйс бүтээх арга барил юм. JSON дамжуулж клиент талд state давхардуулахын оронд HTML өөрөө аппликейшний төлөвийн хөдөлгүүр (HATEOAS) болж ажилладаг тул архитектурын нарийн төвөгтэй байдал эрс багасдаг. Express, FastAPI, Go, Rails, Django, Laravel, Hono зэрэг ямар ч сервер талын технологитой шууд нийцэж, SEO болон хурдны өндөр үзүүлэлтийг хадгалдаг.

## Дэлгэрэнгүй

### 1. Суулгалт ба HTMX 2.0-ийн гол шинэчлэлтүүд
Хуучин 1.x хувилбарыг бус үргэлж сүүлийн **HTMX 2.x** болон **Alpine.js 3.14+** хувилбарыг ашиглана:
```bash
npm install htmx.org@latest alpinejs@latest
```

**HTMX 2.0-ийн гол шинэ боломжууд:**
- **WebSocket Extension (Stable):** Бодит цагийн хоёр талын холболтод зориулсан `hx-ext="ws"` ба `ws-connect`.
- **SSE Extension (Stable):** Server-Sent Events урсгалд зориулсан `hx-ext="sse"`, `sse-connect`, `sse-swap`.
- **View Transitions API:** `hx-swap="transition:true"` ашиглан хөтчийн уугуул шилжилтийн анимаци хийх.
- **Enhanced History:** `hx-push-url` болон `hx-replace-url` ашиглан хөтчийн Back/Forward түүхийг нарийн удирдах.
- **Response Targets:** Алдааны статус код тус бүрд тусгай хэсэг шинэчлэх `hx-target-error`, `hx-target-4xx`, `hx-target-5xx`.
- **Дагалдах экосистем:** Alpine.js 3.14+ (клиент талын бичил төлөв), `_hyperscript`, Tailwind CSS v4, болон Jinja2 / Go `html/template` / EJS / Pug зэрэг загвар хөдөлгүүрүүд.

### 2. Гол архитектурын хэв маягууд (Core Patterns)
- **Хэсэгчилсэн шинэчлэл (Partial Page Update):** Сервер JSON бус HTML фрагмент буцаана.
```html
<button hx-get="/api/search?q=flutter" hx-target="#results" hx-swap="innerHTML" hx-indicator="#loading">
  Search
</button>
<div id="loading" class="htmx-indicator">Loading...</div>
<div id="results"></div>
```
- **Live Search (Debounce):** `hx-trigger="input changed delay:300ms, search"` ашиглан хэрэглэгч бичиж дууссаны дараа сервер рүү хүсэлт илгээнэ.
- **Inline Editing:** `hx-trigger="dblclick"` ба `hx-swap="outerHTML"` ашиглан харагдах горимыг засах формтой шууд солино.
- **Infinite Scroll:** Жагсаалтын төгсгөлд sentinel элемент тавьж `hx-trigger="revealed"` болон `hx-swap="outerHTML"`-ээр дараагийн хуудсыг ачаална.
- **Формын баталгаажуулалт:** Оролтын талбарт `hx-trigger="blur changed"` ба `hx-target="next .error"` өгч сервер талд шууд шалгана.
- **Alpine.js + HTMX хослол:** Клиентийн UI төлөв (жишээ нь цэс нээх/хаах `x-data`, `x-show`)-ийг Alpine.js удирдаж, өгөгдөл татах ба URL шинэчлэхийг HTMX (`hx-get`, `hx-push-url="true"`) гүйцэтгэнэ.

### 3. Хэзээ HTMX, хэзээ SPA сонгох вэ?
| Хэрэглээний тохиолдол | HTMX (HDA) | React / Vue SPA |
| :--- | :---: | :---: |
| Динамик хэсэгтэй контент сайтууд | ✅ Тохиромжтой | ⚠️ Илүүц хүнд |
| Админ хяналтын самбар (Dashboard) | ✅ Тохиромжтой | ✅ Мөн сайн |
| И-коммерс бүтээгдэхүүний жагсаалт | ✅ Тохиромжтой | ✅ Мөн сайн |
| SEO чухал интерактив хуудсууд | ✅ Тохиромжтой | ⚠️ SSR шаардана |
| Бодит цагийн хамтын редактор (Figma/Docs шиг) | ❌ SPA ашиглах | ✅ Тохиромжтой |
| Клиент талын нарийн төлөв (drag-drop, canvas) | ❌ SPA ашиглах | ✅ Тохиромжтой |

### 4. Зайлсхийх алдаа ба Хатуу инвариантууд (Hard Guardrails)
1. **HTML Fragment Response Invariant:** `hx-get`, `hx-post` endpoint-ууд зөвхөн хүчинтэй HTML фрагмент эсвэл хоосон `200`/`204` хариу буцаана; JSON буцаахыг хориглоно.
2. **Mandatory CSRF Protection:** Төлөв өөрчлөх бүх хүсэлт (`hx-post`, `hx-put`, `hx-delete`, `hx-patch`) нь `hx-headers='{"X-CSRF-Token": "..."}'` эсвэл форм доторх CSRF токенийг заавал агуулна.
3. **Target & Indicator Invariant:** `hx-target` бүр DOM дээр бодитоор оршин байгаа детерминист селектор заана; мутацийн үйлдэл бүр ачаалж буй төлөвийг харуулах `hx-indicator`-тэй байна. `outerHTML` хэтрүүлж ашиглахаас зайлсхийж (`innerHTML` давуу), event listener алдахгүй байх.
4. **XSS Sanitization:** Серверийн HTML загвар бүр хэрэглэгчийн оролтыг автоматаар escape хийнэ (цэвэрлээгүй тэмдэгт мөрийг шууд интерполяц хийхгүй).
5. **Гүйцэтгэлийн зорилт:** Сервер талын HTML рендэрийн хугацаа `< 20ms`, бүх интерактив элементэд `hx-push-url` ашиглан хуваалцаж болох URL-ийг хадгалах.

## Практикт хэрэглэх нь
- **Шинэ вэб апп эхлүүлэхэд:** FastAPI, Go (`net/http`), Express, Hono, Django зэрэг сервер талын суурь дээр тусдаа React/Vue build pipeline угсралгүйгээр хурдан интерактив UI босгох үед ашиглана.
- **Хүнд SPA-аас хөнгөвчлөх үед:** Хэт их клиент state, синхрончлолын алдаа, удаан ачааллаас салж HTML-over-the-wire загвар руу шилжихэд тохиромжтой.
- **Шуурхай UI функцүүдэд:** Live search, infinite scroll, inline editing, WebSocket/SSE шууд мэдэгдэл хийхэд хэдхэн HTML атрибутаар шийдэл гаргана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[JS Backend Expert]]
- [[Modern Web Guidance]]
- [[API Design & Hypermedia]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\htmx-hypermedia-expert\SKILL.md`
