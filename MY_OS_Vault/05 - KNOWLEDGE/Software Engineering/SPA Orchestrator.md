---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/spa-orchestrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# SPA Orchestrator

## Гол санаа
`spa-orchestrator` нь орчин үеийн **Single-Page Application (SPA)** архитектурыг төлөвлөх, клиент болон серверийн төлөвийг (state) тодорхой зааглах, мөн салангид API backend-тэй төгс төрлийн аюулгүй байдалтайгаар (end-to-end type-safe) холбох цогц удирдамж юм. Энэ нь **React 19**, **TanStack Router**, **TanStack Query v5**, **Vite 8+**, болон **Hono RPC / tRPC**-г хослуулан өндөр интерактив хянах самбар, админ системүүдийг бүтээхэд ашиглагддаг.

## Дэлгэрэнгүй

### 1. SPA vs SSR vs MPA — Архитектурын сонголт
| Загвар | Хэзээ сонгох вэ? |
| :--- | :--- |
| **SPA** | Өндөр интерактив апп (dashboard, editor, admin panel), хуудас хооронд хадгалагдах баялаг client state, нэвтрэлтээр хамгаалагдсан (SEO чухал биш) систем, бэлэн салангид API-тай үед |
| **SSR (Next.js)** | SEO нэн чухал (маркетинг хуудас, нийтийн контент), нэвтрээгүй хэрэглэгчид хурдан анхны ачаалалт шаардлагатай, эсвэл нийтийн ба хаалттай хуудас холилдсон үед |
| **MPA (Astro, Django, Laravel)** | Голчлон статик контенттой, бага JS интерактивтай, SEO тэргүүлэх зорилготой жижиг багийн төслүүдэд |

### 2. Санал болгож буй 2026 оны SPA Stack
| Давхарга | Технологи | Шалтгаан |
| :--- | :--- | :--- |
| **Build** | Vite 8+ (Rolldown) / TanStack Start | Шуурхай HMR, ES modules, Rust суурьтай хурдан build |
| **Routing** | TanStack Router | Бүрэн type-safe зам, search params, өгөгдөл урьдчилан ачаалагч (`loader`) |
| **Server State** | TanStack Query v5 | Кэшлэлт, mutation, автоматаар дахин татах (`useSuspenseQuery`) |
| **Client State** | Zustand / Jotai | Хөнгөн, илүүц кодгүй UI төлөв |
| **API Layer** | Hono RPC / tRPC | Код үүсгэх (codegen) шаардлагагүй end-to-end type safety |
| **Forms** | React Hook Form + Zod | Өндөр гүйцэтгэлтэй, төрлийн баталгаажуулалттай форм |
| **Styling & UI** | Tailwind CSS v4, shadcn/ui + Base UI, GSAP | Runtime-гүй загварчлал, headless хүртээмжтэй компонент, timeline анимейшн |

### 3. Төлөвийн (State) 4 давхар архитектур
1. **Server State (TanStack Query v5)**: API-аас ирэх өгөгдөл (`workspaces`, `users`, `projects`), кэш болон авто-шинэчлэлт.
2. **Client State (Zustand)**: Зөвхөн UI төлөв (sidebar нээлттэй эсэх, theme, modal).
3. **Form State (React Hook Form)**: Тухайн форм доторх оролт, баталгаажуулалт.
4. **URL State (TanStack Router)**: Хуваалцаж болох хуудасны төлөв (`search params`, `page`, `status` — Zod схемээр `validateSearch` хийнэ).

### 4. Чиглүүлэлт, Өгөгдөл урьдчилан ачаалах ба Hono RPC холболт
- **File-based Type-Safe Routing (`src/routes/`)**: `__root.tsx` (RootContext бүхий үндсэн layout), `_auth.tsx` (нэвтрэлтийн хамгаалалттай бүлэг), `_public.tsx` (нийтийн хуудсууд).
- **Preloading Pattern**: `_auth/dashboard.tsx` дотор `beforeLoad` нь нэвтрэлтийг шалгаж шаардлагатай бол `/login` руу шилжүүлнэ, харин `loader` нь `queryClient.ensureQueryData(workspacesQueryOptions())` дуудсанаар анхны render дээр loading spinner-гүйгээр `useSuspenseQuery` шууд өгөгдлийг харуулна.
- **Hono RPC**: Backend дээр `export type AppType = typeof app;` гэж экспортлоод, frontend дээр `hc<AppType>(import.meta.env.VITE_API_URL)` ашиглан бүрэн төрөлжсөн дуудалт хийнэ.
- **Build & Deployment**: `vite.config.ts` дотор `TanStackRouterVite()` болон `manualChunks` (`vendor-react`, `vendor-query`, `vendor-router`) тохируулан Cloudflare Pages эсвэл Vercel CDN дээр байршуулна; backend API-г Railway/Fly.io дээр тусад нь ажиллуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Өгөгдөл ихтэй хянах самбар, SaaS ажлын талбар, админ удирдлагын самбар бүтээх эсвэл SPA/SSR/MPA хооронд сонголт хийх үед.
- **Заавал баримтлах дараалал**: Бүх HTML/CSS болон клиент талын JS ажилд эхлээд `senior-frontend` чадварыг ажиллуулж, орчин үеийн вэб стандартыг хангана.
- **Ажлын чанарын шалгуур**: Хэт олон loading spinner болон дутуу stub-уудаас зайлсхийж (`anti-slop`), P99 API Gateway хоцрогдол < 85ms, OpenAPI 3.1/TypeSpec нийцэл, RFC 9457 алдааны гэрээг хангана. CLI: `vibes skill exec spa-orchestrator <audit|eval|verify|generate|blueprint>`.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Senior Frontend]]
- [[TanStack Query Expert]]
- [[MPA Orchestrator]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\spa-orchestrator\SKILL.md`
