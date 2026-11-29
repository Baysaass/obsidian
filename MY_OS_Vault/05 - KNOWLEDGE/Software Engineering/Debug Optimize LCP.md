---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/debug-optimize-lcp)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Debug Optimize LCP

## Гол санаа
**Largest Contentful Paint (LCP)** нь хуудас ачаалж эхэлснээс хойш дэлгэцийн харагдах хэсэгт (viewport) хамгийн том зураг эсвэл текстийн блок дүрслэгдэх хүртэлх хугацааг хэмждэг **Core Web Vital** үзүүлэлт юм. LCP нь хэрэглэгчийн туршлага болон хайлтын системийн эрэмбэд (search ranking) шууд нөлөөлдөг бөгөөд гар утасны хуудсуудын 73%-д LCP элемент нь зураг байдаг. Үүнийг үр дүнтэй оновчлохын тулд LCP-г 4 дараалсан дэд хэсэгт (subparts) задалж, Chrome DevTools MCP хэрэгслээр жинхэнэ гацааны цэгийг (bottleneck) тодорхойлох шаардлагатай.

## Дэлгэрэнгүй

### 1. LCP-ийн жишиг босго ба тооцогдох элементүүд
- **Good (Сайн):** $\le 2.5$ секунд
- **Needs improvement (Сайжруулах шаардлагатай):** $2.5$–$4.0$ секунд
- **Poor (Муу):** $> 4.0$ секунд

**LCP-д тооцогдох элементүүд (`elements-and-size.md`):**
- `<img>` элементүүд (GIF зэрэг хөдөлгөөнт контентын хувьд эхний фрейм гарсан хугацаа).
- `<svg>` доторх `<image>` элементүүд.
- `<video>` элементүүд (poster зураг ачаалагдсан эсвэл эхний фрейм гарсан хугацааны аль түрүүнд нь).
- CSS `url()` ашигласан background зураг бүхий элементүүд.
- Текст зангилаа эсвэл inline текст элемент агуулсан block-level элементүүд.

**Алдаа гаргахгүйгээр хасагдах элементүүд (Heuristics):** `opacity: 0` элемент, бүтэн viewport-г бүрхсэн (background магадлалтай) элемент, болон placeholder / low-entropy зургуудыг Chromium хөтөч автоматаар LCP-ээс хасдаг. Хэмжээ тооцоход margin, padding, border орохгүй ба зөвхөн viewport дотор харагдаж буй талбайг (зургийн хувьд харагдах эсвэл intrinsic хэмжээний аль бага нь) тооцдог.

### 2. LCP Subparts Breakdown (4 дэд хэсэг)
LCP нь хоорондоо зай, давхцалгүй 4 дараалсан дэд хэсгээс бүрдэнэ:

| Дэд хэсэг (Subpart) | Зохимжит хувь | Юуг хэмждэг вэ? |
| :--- | :--- | :--- |
| **Time to First Byte (TTFB)** | ~40% | Navigation start → HTML-ийн эхний байт ирэх хүртэл |
| **Resource load delay** | <10% | TTFB → хөтөч LCP нөөцийг татаж эхлэх хүртэл |
| **Resource load duration** | ~40% | LCP нөөцийг татаж дуусах хугацаа |
| **Element render delay** | <10% | LCP нөөц татагдсанаас → элемент дэлгэцэд зурагдах хүртэл |

> **Анхаарах урхи (Common Pitfall):** Жишээ нь element render delay гол гацаа болж байхад зургийг шахаж load duration-г багасгах нь нийт LCP-г сайжруулахгүй — хэмнэсэн хугацаа зүгээр л render delay рүү шилжинэ. Хоёр "delay" хэсгийг аль болох тэг рүү ойртуулах нь эхний алхам юм.

### 3. Chrome DevTools MCP ашиглан оношлох 5 алхамт урсгал
1. **Performance Trace бичих:** `navigate_page` (`pageId`) → `performance_start_trace` (`pageId`, `reload: true`, `autoStop: true`) дуудаж, trace үр дүнгээс LCP хугацаа ба insight set ID-г авна.
2. **LCP Insights шинжлэх:** `performance_analyze_insight` дуудаж дараах 4 insight-ийг шалгана:
   - `LCPBreakdown` — 4 дэд хэсгийн нарийвчилсан хугацаа.
   - `DocumentLatency` — TTFB-д нөлөөлж буй серверийн хариу өгөх хугацаа.
   - `RenderBlocking` — LCP элемент зурагдахад саад болж буй нөөцүүд.
   - `LCPDiscovery` — LCP нөөц эрт илрэх (discoverable) боломжтой эсэх.
3. **LCP элементийг тодорхойлох:** `evaluate_script` (`pageId`) болон `references/lcp-snippets.md` дахь *"Identify LCP Element"* snippet-ийг ашиглан элементийн tag, нөөцийн `url`, түүхий хугацааг гаргана (`url` хоосон бол текстэд суурилсан LCP).
4. **Network Waterfall шалгах:** `list_network_requests` (`resourceTypes: ["image", "font"]`) болон `get_network_request` ашиглан HTML ба эхний нөөцтэй харьцуулсан **Start Time** (хоцорч эхэлсэн бол resource load delay) ба **Duration** (том файл эсвэл удаан сервер) зэргийг шалгана.
5. **HTML-ийн нийтлэг алдааг илрүүлэх:** `evaluate_script` болон *"Audit Common Issues"* snippet-ээр viewport доторх lazy-loaded зураг, дутуу `fetchpriority`, render-blocking скриптүүдийг илрүүлнэ.

### 4. Дэд хэсэг тус бүрийн оновчлолын стратеги
1. **Resource Load Delay-г арилгах (Зорилт: <10%):**
   - *Шалтгаан:* LCP зургийг JS/CSS-ээр дуудах, `data-src` ашиглах, эсвэл `loading="lazy"` тавих.
   - *Шийдэл:* Энгийн `<img>` + `src` ашиглах (LCP зурагт **хэзээ ч** lazy-load хийхгүй), `fetchpriority="high"` нэмэх, HTML-д шууд харагдахгүй бол `<link rel="preload" fetchpriority="high">` ашиглах.
2. **Element Render Delay-г арилгах (Зорилт: <10%):**
   - *Шалтгаан:* Том stylesheet, `<head>` доторх синхрон скриптүүд, main thread түгжрэл.
   - *Шийдэл:* Critical CSS-ийг inline болгох, бусад CSS/JS-ийг defer хийх, урт task-уудыг хуваах, эхний HTML дотор элемент байхын тулд **Server-Side Rendering (SSR)** ашиглах.
3. **Resource Load Duration-г багасгах (Зорилт: ~40%):**
   - *Шийдэл:* WebP/AVIF формат ба `srcset` ашиглах, CDN-ээр түгээх, `Cache-Control` header тохируулах, текст LCP нь вэб фонтоор түгжигдсэн бол `font-display: swap` ашиглах.
4. **TTFB-г багасгах (Зорилт: ~40%):**
   - *Шийдэл:* Redirect-үүдийг багасгах, серверийн хариу хугацааг оновчлох, HTML-ийг edge (CDN) дээр кэшлэх, back/forward cache (`bfcache`)-д нийцтэй болгох.

### 5. Баталгаажуулалт ба Эмуляци
- Засвар хийсний дараа `performance_start_trace` (`reload: true`)-ийг дахин ажиллуулж дэд хэсгүүдийн шинэ хуваарилалтыг харьцуулна.
- Бодит хэрэглэгчийн хязгаарлагдмал орчныг шалгахдаа `emulate` (`networkConditions: "Fast 3G"`, `cpuThrottlingRate: 4`) ашиглана.

## Практикт хэрэглэх нь
- Веб хуудасны ачаалалт удааширсан, hero зураг эсвэл үндсэн контент оройтож харагдаж байгаа, эсвэл **Core Web Vitals (LCP)** оноог $\le 2.5\text{s}$ болгох шаардлагатай үед ашиглана.
- Зураг шахах зэрэг таамаг засвар хийхийн өмнө заавал `LCPBreakdown`-аар аль 4 дэд хэсэг хамгийн их хувь эзэлж байгааг хэмжиж, зөвхөн тухайн гацааны эсрэг оновчлолыг эхлүүлэх нь хамгийн өндөр үр өгөөжтэй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Core Web Vitals]]
- [[Chrome DevTools MCP]]
- [[Performance Web Vitals]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\debug-optimize-lcp\SKILL.md`
