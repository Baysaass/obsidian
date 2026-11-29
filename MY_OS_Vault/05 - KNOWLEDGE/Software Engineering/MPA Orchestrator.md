---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/mpa-orchestrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# MPA Orchestrator

## Гол санаа
`MPA Orchestrator` нь нэг репозитор дотор серверээс HTML үүсгэдэг Multi-Page Application (MPA) архитектур болон статик ассетыг цэгцтэй удирдах нэгдсэн арга зүй юм. Монолит Single-Page Application (SPA) router-ийн оронд **Astro 7+** (Islands Architecture), уламжлалт backend + **HTMX 2** (HTML-over-the-wire), олон оролтын цэгтэй (multi-entry) bundler тохиргоо болон **Speculation Rules API** prerender-ийг ашигласнаар хурдан анхны дүрслэл, бага JS ачаалал болон 100% SEO индексжилтийг хангадаг.

## Дэлгэрэнгүй

### Нэг репозитор дахь MPA-ийн 7 үндсэн зарчим
1. **Төвлөрсөн архитектур (Centralized Architecture)**: Frontend харагдац, backend логик, чиглүүлэлтийг (routing) нэг кодын санд байрлуулж deployment ба танин мэдэхүйн ачааллыг бууруулна.
2. **Server-Side Routing & Rendering**: Front Controller хүсэлтийг хүлээн авч өгөгдөл татаад маршрут бүрд бүрэн HTML үүсгэнэ:
   - **Astro 7+**: Контент ихтэй сайтуудад хамгийн тохиромжтой (үндсэндээ 100% статик HTML, интерактив хэсгийг тусгайлан hydrate хийнэ).
   - **Next.js 16 (Pages Router)**: React компонент ашигласан уламжлалт MPA мэдрэмж.
   - **Backend-driven**: Laravel, Django, Go (Gin) зэрэг серверийн template хөдөлгүүрүүд.
3. **Islands Architecture (Astro 7+)**: Интерактив бус контентыг цэвэр статик HTML-ээр үлдээж, React/Vue/Svelte/Solid эсвэл vanilla JS арлуудыг зөвхөн шаардлагатай үед `client:load`, `client:idle`, `client:visible` директивээр идэвхжүүлнэ.
4. **HTMX 2 — HTML-First Interactivity**: JavaScript бичихгүйгээр `hx-get`, `hx-post`, `hx-target`, `hx-swap` атрибутаар серверийн хэсэгчилсэн HTML шинэчлэл (partial HTML swaps) хийнэ.
5. **Дундын UI бүтэц**: Суурь HTML бүтцийг `layouts/`, дахин ашиглагдах элементүүдийг `components/` хавтсанд тусгаарлана.
6. **Ассет удирдлага**: Статик файлуудыг `public/` хавтсанд төвлөрүүлж, production орчинд cache-busting хэрэгжүүлнэ.
7. **Session-д суурилсан төлөв**: Баталгаажуулалт (auth), tenant орчин болон flash мессежид HTTP-only cookie ба серверийн session ашиглана.

### Олон оролтын цэг ба Bundler тохиргоо (Multi-Entry Configuration)
Нийтийн сайт (`index.html`), админ самбар (`admin.html`), апп (`app.html`) тус бүрд салангид HTML entry point болон bundle үүсгэснээр энгийн хэрэглэгчийн татах JS/CSS хэмжээг эрс багасгана:
```javascript
import { defineConfig } from 'vite';
import { resolve } from 'path';

export default defineConfig({
  build: {
    rollupOptions: {
      input: {
        main: resolve(__dirname, 'index.html'),
        admin: resolve(__dirname, 'admin.html'),
        app: resolve(__dirname, 'app.html')
      }
    }
  }
});
```
Шалгах жагсаалт:
- [ ] Root/`public` хавтсанд тусдаа HTML entry point үүсгэх (`index.html`, `admin.html`).
- [ ] Bundler-ийг (Vite/Webpack) олон bundle гаргахаар тохируулах.
- [ ] URL замаас хамаарч тохирох HTML-ийг өгөх серверийн routing (Nginx эсвэл Node.js) тохируулах.
- [ ] Дундын компонент, utility-г tree-shake хийж common chunk болгон салгасан байх.

### Speculation Rules API Prerender Manifest
Уламжлалт SPA router-ийн оронд браузерын түвшинд хуудсыг урьдчилан бэлдэх (prerender/prefetch) JSON үүсгэгч загвар:
```typescript
export interface SpeculationRuleConfig {
  prerenderPaths: string[];
  prefetchPaths: string[];
  eagerness: 'immediate' | 'eager' | 'moderate' | 'conservative';
}

export function buildSpeculationRulesJson(config: SpeculationRuleConfig): string {
  return JSON.stringify({
    prerender: [{ source: 'list', urls: config.prerenderPaths, eagerness: config.eagerness }],
    prefetch: [{ source: 'list', urls: config.prefetchPaths, eagerness: config.eagerness }]
  }, null, 2);
}
```

### Функциональ бус шаардлага (NFR) болон Инвариантууд
- **First Contentful Paint (FCP)**: Серверээс үүссэн HTML эхний зуралт $\le 300\text{ms}$.
- **Public JS Bundle Footprint**: Интерактив бус нийтийн хуудасны анхны JS ачаалал $\le 20\text{KB}$.
- **SEO Indexability**: Үндсэн metadata болон бүтэцлэгдсэн JSON-LD нь серверийн анхны хариуд 100% агуулагдсан байх.
- **Уялдах чадварууд**: `modern-web-guidance`, `htmx-hypermedia-expert`, `astro-framework-expert`, `design-system-architect`, `tailwind-expert`, `ui-ux-pro-max`, `visual-ui-auditor`, `anti-slop`, `seo`.

## Практикт хэрэглэх нь
- Блог, баримт бичиг, маркетинг болон контент ихтэй вебсайтыг **Astro 7+**, MDX, Tailwind v4 ашиглан хэт хүнд JS-гүйгээр бүтээхэд.
- Laravel, Django, Go зэрэг уламжлалт серверт суурилсан системд **HTMX 2** эсвэл **Alpine.js** нэмж орчин үеийн динамик хэрэглэгчийн туршлага өгөхөд.
- Нийтийн вэб хуудас болон хүнд админ панелийг нэг репозитор дотор хадгалах мөртлөө bundle-ийг нь тусгаарлах, мөн Speculation Rules API-аар хуудас хоорондын шилжилтийг агшин зуурын болгоход.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Modern Web Guidance]]
- [[Monorepo Architect]]
- [[Islands Architecture]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\mpa-orchestrator\SKILL.md`
