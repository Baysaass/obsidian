---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/website-design-cloner)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Website Design Cloner

## Гол санаа
`website-design-cloner` нь вэбсайтын дизайн, бүтэц болон дизайны токенуудыг системтэйгээр урвуу инженерчлэл (reverse-engineering) хийж, орчин үеийн цэвэр код болгон хөрвүүлэх, шинэчлэх аргачлал юм. Adobe Stardust олон хуудасны пайплайн (multi-page pipeline) архитектурт суурилан олон хуудсыг төлөөлж чадахуйц **Brand Surface** (`PRODUCT.md`, `DESIGN.md`, `DESIGN.json`, `inventory.json`) гарган авдаг. Ингэхдээ хуучирсан түүхий DOM болон vendor CSS-ийг хуулбарлах бус, OKLCH өнгөний систем, семантик HTML5, Tailwind CSS v4 болон React 19 / Next.js 16 бүтцээр дахин бичиж (re-authoring), хоёр шатлалт нарийвчлалын шалгалтаар баталгаажуулдгаараа өндөр ач холбогдолтой.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалт ба инвариантууд (Hard Guardrails)
- **Fluid Responsive Container Invariant**: `width: 1280px` эсвэл `1440px` зэрэг статик пиксел өргөн хатуу кодлохыг хориглоно; Tailwind `max-w-*`, fluid `clamp`, эсвэл container query ашиглана.
- **Semantic HTML5 Landmark Invariant**: `<header>`, `<nav>`, `<main>`, `<section>`, `<article>`, `<footer>` зэрэг семантик бүтцийг заавал мөрдөж, дан `<div>` давхарласан бүтцийг (div-soup) хориглоно.
- **Re-Authoring Invariant (Ban Raw DOM Dumping)**: Эх сайтын minified DOM эсвэл CMS-ийн хуучин class-уудыг шууд хуулахыг хориглож, авсан токенууд дээр суурилан цэвэр, модульчлагдсан кодоор дахин бичнэ.
- **Explicit Inconsistency Register Invariant**: Ижил загвараар шилжүүлэх (Replica) үед дур мэдэн дизайн өөрчлөхгүй; аливаа зөрүүг `cloner/inconsistency-register.json` файлд албан ёсоор бүртгэнэ.
- **Dual-Probe Fidelity Gate Invariant**: Хуулбарласан хуудсыг зөвхөн зурган diff-ээр бус, пиксел/байршлын шалгалт болон контент/типографийн үүргийн шалгалтын аль алинаар нь баталгаажуулна.
- **Verbatim Content Accounting Invariant**: Эх текст, `alt` тайлбар болон SEO мета өгөгдлийг үг үсэггүй хадгалж, хуудас бүрээр тоолно.
- **Resumable State Tracking Invariant**: Олон хуудасны явцыг `cloner/state.json` болон `cloner/status.jsonl`-д хадгалж, зогсоож үргэлжлүүлэх (idempotent/resumable) боломжийг хангана.
- **60-30-10 OKLCH Design Token Contract**: Өнгөний палитрыг Tailwind CSS v4 `@theme`-ийн OKLCH токен руу хөрвүүлнэ; inline hex код тараан бичихийг хориглоно.
- **Interactive 5-State Element Contract**: Бүх товч, линк, input нь `default`, `hover`, `focus-visible`, `active`, `disabled` гэсэн 5 төлөвтэй, WCAG 2.2 контраст $\ge 4.5:1$ байна.

### 2. Таван үе шаттай ажлын урсгал (5-Step Enterprise Methodology)

| Үе шат | Зорилго ба гол үйлдэл | Гаралтын артефактууд |
| :--- | :--- | :--- |
| **Phase 1: Extraction (`extract`)** | Playwright эсвэл Firecrawl ашиглан `--cap 5`–`8` гол хуудсыг (Home + IA тулгуур хуудсууд) crawl хийх, cookie/modal цэвэрлэх | `cloner/current/` дотор `PRODUCT.md`, `DESIGN.md`, `DESIGN.json`, `inventory.json` |
| **Phase 2: Topology Selection** | **Flow A: Replica** (дизайныг 1:1 хадгалах, субъектив өөрчлөлт хориотой) эсвэл **Flow B: Redesign / Uplift** (`cloner/direction.md`-д суурилан шинэчлэх) сонгох | `cloner/inconsistency-register.json` эсвэл `cloner/direction.md` |
| **Phase 3: Re-Authoring** | Verbatim текст, `@theme` OKLCH токен, семантик бүтцээр `HeaderNav`, `HeroSection`, `FeatureBento`, `TestimonialGrid`, `PricingSection`, `FooterNav` бичих | Tailwind CSS v4 `@theme` (`tokens.css`) + React 19 / Next.js 16 компонентууд |
| **Phase 4: Dual-Probe Gate (`diff`)** | 1440px ба 375px дээр **Pixel / Layout Probe** + **Structural Content & Typography Probe** (`eyebrow`, `heading`, `cta`, `body`) ажиллуулах | SSIM $\ge 0.95$, pixel diff $\le 1.5\%$ (дээд тал нь 3 калибровк), 0 дутуу зангилаа |
| **Phase 5: Dynamic Surface Triage & Rollout (`migrate`)** | Интерактив хэсгүүдийг Class (`api`, `search`, `form`, `modal`, `media`, `tag`), Disposition (`re-implement`, `embed`, `proxy`, `retire`), Reproducibility-ээр ангилах | `cloner/state.json` (`queued` $\rightarrow$ `extracted` $\rightarrow$ `re-authored` $\rightarrow$ `gated` $\rightarrow$ `deployed`) |

### 3. Токен ба загварын жишиг (Tailwind v4 `@theme` ба NFR)
- **Tailwind CSS v4 `@theme` бүтэц**:
```css
@import "tailwindcss";

@theme {
  --font-sans: "Outfit", "Inter", system-ui, sans-serif;
  --font-mono: "Fira Code", monospace;
  --color-brand-primary: oklch(58% 0.23 255);
  --color-brand-accent:  oklch(68% 0.19 160);
  --color-surface-dark:  oklch(14% 0.02 255);
  --color-surface-card:  oklch(18% 0.03 255 / 80%);
  --radius-card: 1.25rem;
}
```
- **Тусгай хэв маяг таних дүрэм**:
  - *Material Design 3 (M3)*: Drop shadow-оос илүү `surface-container-low`–`highest` тональ давхарга, FAB, Navigation Rail/Bar болон M3 өнгөний хослолыг танина.
  - *Dribbble-grade Hero*: 3D perspective (`rotateX`/`rotateY`), Bento grid (`grid-cols-3`/`grid-cols-4`), доод хязгаараас цухуйсан mockup (`-mb-24`–`-mb-40`), эсвэл интерактив урсгалтай floating micro-affordances (`animate-ping`, `flex -space-x-2`) гарган авна.
- **Гүйцэтгэл ба чанарын NFR**: SSIM $\ge 0.95$ (375px, 768px, 1440px), pixel diff $\le 1.5\%$, LCP $< 1.8\text{ s}$, INP $< 100\text{ ms}$, CLS $< 0.05$, 1px цэвэр хүрээ, 3 шатлалт radius (`6px/8px/12px`), `tabular-nums`, мөн `node scripts/check-anti-slop.js --strict` шалгалт.
- **CLI & MCP**: `vibes skill exec website-design-cloner <audit|eval|verify|generate|blueprint>`, MCP: `vibes_skill_dispatch`, `vibes_visual_audit`, `vibes_ast_query`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Зорилтот URL-аас вэбсайт, landing page эсвэл вэб аппликейшны layout болон UI бүрэлдэхүүнийг (Hero, Bento grid, Navbar drawer, Pricing table, Footer) дахин бүтээхэд ашиглана.
- Жишиг сайтын өнгөний палитр, типографийн шатлал, spacing ба container grid зэрэг design system-ийг салгаж авах үед хэрэглэнэ.
- Хуучин CMS/вэбсайтыг ижил загвараар нь (Replica) эсвэл шинэчилсэн загвараар (Redesign) React 19 / Next.js 16 + Tailwind v4 руу олон хуудасны системтэйгээр шилжүүлэхэд ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Design System Architect]]
- [[Tailwind CSS v4]]
- [[Visual UI Auditor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\website-design-cloner\SKILL.md`
