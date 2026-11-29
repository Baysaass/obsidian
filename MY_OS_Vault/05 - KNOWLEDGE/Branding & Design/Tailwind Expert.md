---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/tailwind-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Tailwind Expert

## Гол санаа
**Tailwind CSS v4** нь уламжлалт JavaScript тохиргооноос бүрэн салж, Lightning CSS хөдөлгүүр болон `@theme` директив дээр суурилсан **CSS-first** архитектурыг мөрддөг. **Tailwind Expert** нь дизайн токеныг (`OKLCH` өнгө, фонт, breakpoint) CSS дотор шууд тодорхойлох, v4-ийн шинэ native utility-уудыг ашиглах, v3 болон Bootstrap төслүүдийг цэвэр шилжүүлэх, мөн AI-ийн хэвшмэл градиент болон дур зоргын утгаас ангид мэргэжлийн UI стандарт баримтлахыг зааварчилдаг.

## Дэлгэрэнгүй

### 1. CSS-First архитектур ба `@theme` тохиргоо
`tailwind.config.js` файл үүсгэхгүй; бүх тохиргоог `app/globals.css` зэрэг CSS файлд `@import "tailwindcss";` болон `@theme` дотор бичнэ:
```css
@import "tailwindcss";

@theme {
  /* Wide-gamut OKLCH өнгө */
  --color-brand-50: oklch(97% 0.02 250);
  --color-brand-500: oklch(55% 0.2 250);

  /* Типографи ба breakpoint */
  --font-sans: "Inter Variable", system-ui, sans-serif;
  --breakpoint-3xl: 112rem;
}

@plugin "@tailwindcss/typography";
```

### 2. Tailwind v4 Native Utilities ба Гүйцэтгэлийн дүрэм
- **Advanced Utilities:** Custom CSS бичихийн оронд v4-ийн бэлэн боломжуудыг ашиглана:
  - *3D Transforms:* `perspective-1000`, `rotate-x-12`, `transform-3d`, `backface-hidden`
  - *Color Mix:* `text-[color-mix(in_oklch,blue_70%,white)]`
  - *Container Queries:* Эцэг элементэд `@container`, хүүхэд элементэд `@sm:grid-cols-2`
  - *Auto-sizing:* Текст талбар автоматаар сунахад `field-sizing-content`
- **Гүйцэтгэл ба Specificity:**
  - *Zero Configuration:* v4 content detection автоматаар ажиллах тул content зам гараар заахгүй.
  - Custom CSS-д Tailwind-ийн specificity түвшин хэрэгтэй үед зөвхөн `@layer utilities` ашиглана.
  - Давтагддаг компонент эсвэл давталт дотор `@apply` хэтрүүлэн ашиглахгүй; Lightning CSS-ийн tree-shaking-ийг дэмжихийн тулд HTML utility класс ашиглана.

### 3. Шилжүүлгийн стратеги (v3 → v4 ба Bootstrap → Tailwind)
- **Tailwind v3 → v4:** `npx @tailwindcss/upgrade` ажиллуулж, `tailwind.config.js`-ийн логик `@theme` CSS хувьсагчид руу бүрэн шилжсэнийг шалгана. Хуучин `addVariant` плагины кодыг `@variant` CSS директивээр солино:
```css
@variant hocus (&:hover, &:focus);
@variant dark (&:where(.dark, .dark *));
```
- **Bootstrap → Tailwind v4 + Alpine.js:**
  1. Хуучин Bootstrap хувилбар, override CSS, jQuery/Bootstrap JS-ээс хамааралтай интерактив компонентуудыг (modal, dropdown, tab, carousel) илрүүлнэ.
  2. Grid (`container`, `row`, `col-*`)-ийг `flex`/`grid` руу, зай ба типографийг (`m-3`, `p-4`, `font-weight-bold`) Tailwind-ийн масштаб руу (`m-4`, `p-6`, `font-bold`), өнгүүдийг (`primary`, `success`, `danger`) Tailwind palette эсвэл `@theme` хувьсагч руу хөрвүүлнэ.
  3. jQuery/Bootstrap JS-ийг устгаж, интерактив төлөвийг **Alpine.js**-ээр орлуулна (`x-data="{ open: false }"`, `@click="open = !open"`, `@click.outside`, `x-data="{ tab: 'home' }"`).

### 4. Чанар, Anti-Slop ба UI/UX шалгуур
- **Anti-Commodity & Anti-Slop:** Дур зоргын хак утга (`arbitrary value hacks`), div-soup, хэвшмэл AI цэнхэр-ягаан градиент хориотой. 5-state интерактив гэрээ, `tabular-nums`, 1px цэвэр хүрээ, 3 шатлалт радиус (`6px`/`8px`/`12px`) мөрдөнө.
- **Гүйцэтгэлийн NFR & Шалгах gate:** LCP < 1.8s, INP < 100ms, CLS < 0.05. Код хадгалахын өмнө `vibes verify-gate`, `vibes visual-audit`, `node scripts/check-anti-slop.js --strict` ашиглаж баталгаажуулна.
- **Оркестраци:** `modern-web-guidance`, `anti-slop`, `design-system-architect`, `modern-css-native-expert`, `visual-ui-auditor`, `senior-frontend`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:**
  - Шинэ Tailwind CSS v4 төсөл эхлүүлэх, `@theme` дизайн токен тодорхойлох үед.
  - Tailwind v3 эсвэл Bootstrap төслийг Tailwind v4 (+ Alpine.js) руу шилжүүлэх үед.
  - 3D transform, CSS `@container` query, эсвэл `field-sizing-content` зэрэг орчин үеийн CSS боломж нэвтрүүлэх үед.
- **Практик зөвлөмж:** Tailwind v4 дээр шинэ токен нэмэх бүрд `tailwind.config.js` руу буцахын оронд `@theme` дотор OKLCH өнгөөр тодорхойлсноор өргөн өнгөний хүрээтэй дэлгэц болон Lightning CSS tree-shaking-ийн ашиг тусыг зэрэг авна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[05 - KNOWLEDGE/AI & Automation]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\tailwind-expert\SKILL.md`
