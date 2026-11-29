---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ui-ux-pro-max)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# UI-UX Pro Max Design System Intelligence

## Гол санаа
UI/UX Pro Max нь **11 технологийн стек** болон **12 домэйн өгөгдлийн сан (CSV)** дээр офлайн **BM25 хайлтын систем** ашиглан дизайн системийн цогц зөвлөмж гаргадаг оюун ухааны хөдөлгүүр юм. Энэ нь өнгөний палитр, фонтын хослол, Material Design 3 (M3), UX-ийн эсрэг хэв маяг (anti-patterns), болон чанарын хатуу шалгуурыг нэг дор өгч, нэгэн хэвийн AI загваруудын (AI slop) оронд үйлдвэрлэлийн түвшний UI бүтээх боломжийг олгодог.

## Дэлгэрэнгүй

### Python BM25 Хайлтын CLI (`scripts/search.py`)

1. **Бүрэн Дизайн Системийн Спецификаци Үүсгэх:**
```bash
python scripts/search.py "<project/topic query>" --design-system -p "Project Name" -f markdown
```
*(Жишээ: `python scripts/search.py "SaaS analytics dashboard" --design-system -p "MetricsApp" -f markdown`)*

2. **Домэйн Тусгай Хайлт (12+ Домэйн ба Preset):**
```bash
python scripts/search.py "<query>" --domain <domain> --max-results 3
```
| Домэйн (`--domain`) | Агуулга ба Зориулалт |
| :--- | :--- |
| `style` | Визуал хэв маяг (Minimalism, Glassmorphism, Dark Mode, Aurora, Brutalism, Bento Grid, Spatial UI, WebGL 3D) |
| `prompt` | Шууд хуулж ашиглах AI prompt ба CSS хэрэгжүүлэлтийн шалгах хуудас |
| `color` | Бүтээгдэхүүний төрөлд тохирсон Hex өнгөний палитр (Primary, Secondary, CTA, Background, Text) |
| `chart` | Графикийн төрөл, сангийн зөвлөмж, хүртээмж ба өнгөний заавар |
| `landing` | Өндөр хөрвүүлэлттэй landing page бүтэц, хэсгийн дараалал ба CTA байрлал |
| `product` | Бүтээгдэхүүний төрлөөр ангилсан дизайн систем (SaaS, E-commerce, Fintech, Crypto, AI-Native Chat) |
| `ux` | UX anti-patterns, usability best practices, эрсдэлийн түвшин, сайн/муу кодын жишээ |
| `typography` | Google фонтын хослол, гарчиг/үндсэн текстийн зөвлөмж, CSS import |
| `icons` | SVG icon сангууд (Lucide, Heroicons) ба кодын import |
| `react` | React ба Next.js гүйцэтгэлийн оновчлол (re-render засах, dynamic import) |
| `web` | Web интерфэйсийн дүрэм (ARIA, focus trap, virtual list, form input) |
| `m3` | Material Design 3 токен, өнгөний үүрэг, elevation болон компонентын үзүүлэлт |
| `preset-monday` | Monday.com хэв маяг: `#0073ea` тод цэнхэр, `#FFFFFF` / `#F9F9F9` / `#F5F6F8` саарал дэвсгэр, `#111111` хар footer, Figtree/Inter фонт, 12–16px радиус, 80–120px босоо зай |
| `preset-niubigeo` | NiubiGEO Cosmic Evidence: `#080a0f` гүн хар, `#11141e`/`#181b29` давхарга, `#272b3c` hairline хүрээ, `#b7a0ff` (Electric Lavender) + `#7ce4b0` (Emerald Jade) хос акцент, `#f5f4fa` текст |

3. **Стек Тусгай Хайлт (`--stack`):**
```bash
python scripts/search.py "<query>" --stack <stack> --max-results 3
```
Дэмждэг стекүүдэд `html-tailwind`, `react`, `nextjs`, `vue`, `nuxtjs`, `nuxt-ui`, `svelte`, `swiftui` зэрэг багтдаг (нийт 11 стек).

### Холбогдох Скилл ба Чанарын Хатуу Стандарт (NFR & Anti-Slop)
- **Хамтран ажиллах скиллүүд:** `design-system-architect` (OKLCH tokens, L0–L4 surface, Base UI/Radix), `tailwind-expert` (60-30-10 layering), `modern-css-native-expert` (`@starting-style`, anchor positioning), `visual-ui-auditor` (20-point audit, Playwright), `anti-slop` (Pillar 7).
- **Anti-Commodity Mandate:** Ердийн AI загвараас татгалзаж, **5 төлөвт интерактив гэрээ (5-state interactive contract)**, `tabular-nums`, нарийн **1px crisp borders**, **3 түвшний радиус (6px/8px/12px)** болон `vibes visual-audit`-аар баталгаажуулна.
- **Гүйцэтгэлийн инвариант:** LCP < 1.8s, INP < 100ms, CLS < 0.05; диск рүү бичихээс өмнө `vibes verify-gate` болон `node scripts/check-anti-slop.js --strict` шалгалтаар оруулна.

## Практикт хэрэглэх нь
- Шинэ UI компонент, landing page эсвэл dashboard зохион бүтээхээс өмнө `--design-system` командаар суурь дизайн спецификаци үүсгэх үед.
- Өнгөний схем, фонтын хослол, дизайн токен сонгох эсвэл тодорхой URL-аас вэб дизайн хуулбарлаж/инженерчлэл хийх (`website-design-cloner`-тэй хамт) үед.
- UX, хүртээмж (a11y) болон React/Next.js/Vue/Nuxt/Svelte/Tailwind/SwiftUI/Flutter/React Native/Shadcn стекийн гүйцэтгэлийг аудит хийх үед хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Design Systems & Tokens]]
- [[Anti-Slop UI Craft]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ui-ux-pro-max\SKILL.md`
