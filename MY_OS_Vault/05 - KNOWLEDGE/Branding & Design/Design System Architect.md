---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/design-system-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Design System Architect

## Гол санаа
**Design System Architect** нь **OKLCH** өнгөний орон зай болон **Tailwind v4 `@theme`** дээр суурилсан дизайн токен, **Material Design 3 (M3)**-ийн 8 тулгуур зарчим, **Base UI 1.x / Radix UI** зэрэг headless primitive-үүд, **shadcn/ui v2 registry** түгээлт, мөн **WCAG 2.2** хүртээмжийн стандартыг нэгтгэж өргөтгөх боломжтой UI систем бүтээх цогц архитектур юм. Энэ нь хиймэл оюуны үүсгэдэг хэвшмэл, чанаргүй интерфэйсийг (AI slop) таслан зогсоож, семантик HTML, 5 төлөвтэй интерактив гэрээ болон гадаргуугийн нарийн шатлалыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Anti-Slop бүрэлдэхүүний дизайны гэрээ (Component Design Contract)
- **Zero Div-Soup Primitives:** Товчлуур, модаль, цэсэнд `<div>` + `onClick` ашиглахыг хориглоно; заавал Radix UI эсвэл Base UI 1.x дээрх семантик HTML5 (`<button>`, `<dialog>`, `<nav>`, `<input>`) ашиглана.
- **Гадаргуугийн шатлал (Surface Layering):** Canvas L0 → Card L1 → Raised L2 → Overlay L3 түвшинг тодорхой 1px цэвэр хүрээ (`border-border`) болон чиглэлтэй бичил сүүдэр (`shadow-xs`) ашиглаж ялгана; бүрсийсэн 30px хар сүүдэр ба үндэслэлгүй neon glow бөмбөлөг ашиглахгүй.
- **Нэг гол үйлдэл (Single Focal Primary Action):** Нэг дэлгэцэд зөвхөн нэг үндсэн CTA хувилбар байна; хоёрдогч ба гуравдагч үйлдлүүд нь outline, tonal эсвэл ghost байна.
- **Заавал байх 5 төлөв (Mandatory 5 States):** Интерактив элемент бүр `default`, `hover/active`, `focus-visible:ring-2`, `loading/skeleton`, `disabled/error` төлөвтэй байна.
- **Оптик типографи ба тоон тэгшитгэл:** Гарчиг `tracking-tight`, дээд жижиг гарчиг (eyebrow) `tracking-wider`, харин бүх тоо, үнэ, тоолуурт `tabular-nums` заавал хэрэглэнэ.
- **Навигацийн стандарт:** Дэлгэц дүүргэсэн хуучин navbar-ийн оронд хөвөгч капсул толгой (**Floating Island Capsule Header**: `rounded-full`, `top-4 md:top-6`, `backdrop-blur-xl`, 1px хүрээ) болон дэлгэрэнгүй Flyout карт ашиглана.
- **Тогтсон масштаб (Strict Scale):** `p-[13px]`, `w-[347px]` гэх мэт дурын пиксел утга хориотой; зөвхөн `@theme` токен болон 3 түвшний радиус (4px/6px, 8px, 12px) ашиглана.

### 2. Design Token суурь (Tailwind v4 + OKLCH)
- Wide-gamut P3 дэлгэцэд зориулсан `oklch(...)` өнгө, шингэн типографийн `clamp(...)` хэмжээ, гэрэл/харанхуй горимыг `@variant dark` ашиглан CSS-first `@theme` блок дотор тодорхойлно.
- Компонентын хувилбарыг `class-variance-authority` (`cva`) ашиглан type-safe хэлбэрээр зохион байгуулна.
- Дотоод бүтцэд `@media` query-ийн оронд **CSS Container Queries (`@container`, `@md:`, `@lg:`)** ашигласнаар компонент ямар ч wrapper дотор бие даан дасан зохицох чадвартай болно.

### 3. Material Design 3 (M3) 8 тулгуур зарчим
1. **3-Tier Token Architecture:** `md.ref.*` (анхдагч утга) → `md.sys.*` (контекст, light/dark) → `md.comp.*` (компонентын токен).
2. **HCT (Hue, Chroma, Tone) өнгөний орон зай:** `@material/material-color-utilities` (`argbFromHex`, `themeFromSourceColor`) ашиглан нэг үндсэн өнгөнөөс 5 tonal palette үүсгэнэ. Математик контрастын баталгаа:
   - $\Delta \text{Tone} \ge 40 \implies \ge 3:1$ контраст (том текст, график).
   - $\Delta \text{Tone} \ge 50 \implies \ge 4.5:1$ контраст (үндсэн текст).
3. **25+ семантик өнгө ба Surface Container Tiers:** `primary`/`on-primary`, `secondary`, `tertiary`, `error` дээр нэмээд сүүдэр ашиглахгүйгээр `surface-container-lowest` → `low` → `surface-container` → `high` → `highest` болон `outline`/`outline-variant` ашиглана.
4. **Elevation & Surface Tinting (Levels 0–5):** 0dp (0% tint) → 1dp (5%) → 3dp (8%) → 6dp (11% FAB) → 8dp (12%) → 12dp (14% Modal).
5. **Typography Scale:** Display, Headline, Title, Body, Label тус бүр Large/Medium/Small (15 суурь хэв маяг).
6. **Shape Scale:** `corner-none` (0px), `extra-small` (4px), `small` (8px), `medium` (12px), `large` (16px), `extra-large` (28px), `full` (9999px).
7. **Adaptive Window Size Classes:** Compact ($<600\text{dp}$, доод nav bar, 4 багана), Medium ($600\text{–}839\text{dp}$, nav rail, 8 багана), Expanded ($\ge 840\text{dp}$, persistent drawer, 12 багана).
8. **M3-ийг Tailwind v4 `@theme` рүү буулгах:** `--color-md-sys-*`, `--radius-md-sys-*`, `--shadow-md-sys-*` токенууд.

### 4. shadcn/ui v2 Registry & Base UI 1.x
- **shadcn/ui Registry:** `registry.json` тохиргоогоор бүрэлдэхүүн хэсгүүдийг багцалж, бусад төсөлд `npx shadcn add https://ui.myapp.com/registry.json button` хэлбэрээр шууд суулгагдахаар түгээнэ.
- **Base UI 1.x (`@base-ui-components/react`):** React 19-тэй шууд нийцтэй, загваргүй (unstyled) хүртээмжийн primitive-үүд (`Dialog.Root`, `Dialog.Trigger`, `Dialog.Portal`, `Dialog.Backdrop`, `Dialog.Popup`).
- **UI бүрэлдэхүүний 4 тулгуур:** Input Controls (React Hook Form + Zod + `aria-invalid`), Navigation (`cmdk` ашигласан `⌘K`, Next.js 16 `<Link viewTransition>`), Feedback (`Sonner` toast дээд тал нь 3 ширхэг, CLS-гүй Skeleton), Containers (focus trap + scroll lock).

### 5. WCAG 2.2 шалгах хуудас ба NFR зорилт
- Текстийн контраст $\ge 4.5:1$, UI элемент $\ge 3:1$; touch target $\ge 24\times 24\text{px}$ (WCAG 2.2) ба $44\times 44\text{px}$ (WCAG 2.5.8 / M3-д $48\times 48\text{px}$); гарын удирдлага (`Tab`, `Enter`, `Space`, `Escape`, Arrow), focus trap, зөвхөн өнгөөр мэдээлэл дамжуулахгүй байх.
- Гүйцэтгэлийн зорилт: LCP $< 1.8\text{s}$, INP $< 100\text{ms}$, CLS $< 0.05$.

## Практикт хэрэглэх нь
- Шинээр дундын UI компонентын сан (shared UI library) үүсгэх, Tailwind v4 `@theme` + OKLCH дизайн токен тохируулах, эсвэл **shadcn/ui registry**-ээр бүрэлдэхүүн түгээх үед ашиглана.
- Material Design 3-ийн өнгө, хэлбэр, сүүдэрлэлтийн системийг нэвтрүүлэх, Base UI / Radix UI ашиглан WCAG 2.2 хүртээмжийн аудит хийх, AI-ийн хэвшмэл UI алдааг (`anti-slop`) арилгахад шууд мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Tailwind Expert]]
- [[Visual UI Auditor]]
- [[Anti-Slop]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\design-system-architect\SKILL.md`
