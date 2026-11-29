---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/senior-frontend)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Senior Frontend

## Гол санаа
`senior-frontend` нь **React 19**, **Next.js 16+ (latest)**, **TypeScript**, болон **Tailwind CSS v4** дээр суурилсан үйлдвэрлэлийн түвшний (production-grade) веб аппликейшн хөгжүүлэх иж бүрэн стандарт юм. Энэ нь **React 19 Compiler**, **Partial Prerendering (PPR)**, **View Transitions API** зэрэг орчин үеийн чадваруудыг анхдагчаар ашиглаж, гүйцэтгэлийг (Core Web Vitals) дээд зэрэгт барихын зэрэгцээ AI-аас үүдэлтэй хэвшмэл загварыг (AI slop) халж Linear/Apple-ийн түвшний цэвэр харааны шатлал бүтээхэд чиглэдэг. Мөн SPA/MPA эрлийз архитектур, WCAG 2.2 хүртээмж болон Vitest + `autonomous-tdd-debugger` автомат засах тестийн мөчлөгийг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. Next.js 16+ (latest) ба React 19 стандарт
- **Шинэ төсөл үүсгэх**: Үргэлж `npx create-next-app@latest` (`next@latest`, `react@latest`, `react-dom@latest`) ашиглана; хуучирсан Next.js 14/15 хувилбарыг хэзээ ч бэхлэхгүй (pin хийхгүй).
- **Анхдагч Server Components**: Бүх компонент анхдагчаар Server Component байна. Зөвхөн `useState`, `useEffect`, `onClick` зэрэг эвент болон хөтчийн API шаардлагатай үед л `'use client'` ашиглана.
- **Next.js 16+ тохиргоо**: Анхдагч **Turbopack**, `next.config.ts` (`cacheComponents: true`, `reactCompiler: true`), `proxy.ts` (`middleware.ts`-ийг орлоно), `Promise` хэлбэрийн `params` / `searchParams`-ийг `await` хийх, мөн динамик хэсгийг `<Suspense>`-ээр бүрхсэн **Partial Prerendering (PPR)** ашиглана.
- **React 19 Compiler & Hooks**: Compiler ажиллаж байгаа тул `useMemo`, `useCallback`, `React.memo`-г шаардлагагүй бол бичихгүй. Оронд нь дараах дэгээг (hooks) ашиглана:
  - `useActionState`: Server Actions-ийн формын төлөв, хүлээгдэж буй төлөв болон үр дүнг удирдах.
  - `useOptimistic`: Серверийн хариу ирэхээс өмнө UI-г агшин зуур шинэчлэх.
  - `useFormStatus`: Хүү компонент дотроос форм илгээлтийн төлөвийг унших.
  - `use(promise)`: Render дотор Suspense-тэй хамт Promise эсвэл Context задлах.
- **View Transitions API**: Next.js 16+ `<Link viewTransition>` ашиглан хуудас хоорондын шилжилтийг гүйцэтгэнэ.

### 2. Tailwind CSS v4, Material Design 3 ба UI шатлал
- **CSS-first тохиргоо**: `tailwind.config.js` файл үүсгэхгүй; үндсэн CSS файл дотор `@theme` ашиглан токенуудыг, `@plugin` ашиглан өргөтгөлүүдийг тодорхойлно.
- **Material Design 3 (M3)**: `@material/web` (`@material/web/button/filled-button.js` гэх мэт) компонентуудыг React 19-ийн native custom element дэмжлэгтэйгээр эсвэл динамик CSS хувьсагчидтай хослуулан ашиглаж болно.
- **Харааны шатлал (Sovereign Visual Hierarchy)**:
  - *Typographic Cadence*: Eyebrow (`text-[11px] font-semibold tracking-wider uppercase`) → Hero Title (`text-3xl md:text-5xl font-bold tracking-tight leading-[1.1]`) → Section Heading (`text-xl md:text-2xl font-semibold tracking-tight`) → Body (`text-sm md:text-base leading-relaxed`).
  - *Tabular Figures*: Тоон үзүүлэлт, мөнгөн дүн, тоолуурт үргэлж `tabular-nums` ашиглана.
  - *Single Focal CTA & Gestalt Proximity*: Нэг дэлгэцэнд ганц тод үндсэн товч; холбоотой удирдлагууд `gap-1.5` (6px), бүлгүүд `space-y-4` (16px), хэсгүүд `py-16 md:py-24`.
  - *Crisp 1px Layering*: Бүрсгэр том сүүдрийн оронд `border border-neutral-200/80 dark:border-neutral-800` + `shadow-xs` ашиглана.
  - *Навигаци*: Дэлгэц дүүрэн наалдсан энгийн navbar-ийн оронд **Floating Island Capsule Header** болон **Flyout Card Mega Menu** ашиглахыг зөвлөнө.

### 3. Архитектур, хүртээмж ба чанарын шаардлага (NFRs)

| Чиглэл | Шаардлага ба хэрэглэгдэх стандарт |
| :--- | :--- |
| **SPA / MPA интеграци** | SPA дээр **TanStack Router** + **TanStack Query v5** (дан `useEffect`-ээр fetch хийхгүй); MPA дээр **Alpine.js** эсвэл **HTMX** |
| **Хүртээмж (WCAG 2.2)** | Semantic HTML (`<button>`, `<nav>`, `<main>`, `<article>`), гарын бүрэн удирдлага, зөв `aria-*` шошго |
| **Гүйцэтгэлийн босго** | **LCP < 1.8s**, **INP < 100ms**, **CLS < 0.05**, 3 шатлалт radius (`6px/8px/12px`), 5 төлөвт интерактив гэрээ |
| **Тест ба баталгаажуулалт** | `tsc --noEmit` (0 алдаа), **Vitest** + **React Testing Library**, алдаа гарвал `autonomous-tdd-debugger` идэвхжүүлэх, `vibes visual-audit`, `node scripts/check-anti-slop.js --strict` |

## Практикт хэрэглэх нь
- Шинэ React 19 эсвэл Next.js 16+ төсөл эхлүүлэх, шинэ компонент, custom hook эсвэл Server Action бичих бүрд энэ удирдамжийг суурь болгон ашиглана.
- Форм боловсруулахдаа `useEffect` + олон `useState` бичихийн оронд `useActionState`, `useOptimistic`, `useFormStatus` ашиглан кодыг хялбарчилж, хэрэглэгчийн мэдрэмжийг хурдасгана.
- Код бичиж дууссаны дараа `tsc --noEmit`, Vitest тест болон `vibes visual-audit` шалгалтыг заавал давж, хуурамч загвар (placeholder) болон `tailwind.config.js` гэх мэт хуучин хэв маягаас зайлсхийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Tailwind Expert]]
- [[Design System Architect]]
- [[Autonomous TDD Debugger]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\senior-frontend\SKILL.md`
