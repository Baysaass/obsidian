---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/svg-animation-motion-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# SVG Animation Motion Expert

## Гол санаа
**SVG & Web Animation Motion Expert** нь вэб хөдөлгөөн ба микро-интеракцийг **60fps ($16.6\text{ ms}$ төсөв)** хурдтай, Layout Thrashing буюу дэлгэцийн шилжилтгүй (zero CLS) бүтээх инженерийн стандарт юм. Үндсэн зарчим нь зөвхөн GPU compositor давхарга дээр ажилладаг `transform` ба `opacity` шинж чанаруудыг хөдөлгөх, `prefers-reduced-motion` хүртээмжийг хатуу мөрдөх, болон Framer Motion 12+, GSAP 3, CSS Scroll-Driven Animations, Material Design 3 токенуудыг зорилготойгоор сонгон ашиглахад оршино.

## Дэлгэрэнгүй

### 1. Хатуу хязгаарлалт ба NFR гэрээ (Hard Guardrails)
- **GPU-Composited Transform инвариант**: Тасралтгүй хөдөлгөөнд `top`, `left`, `margin`, `padding`, `width`, `height` зэрэг layout өдөөгч шинж чанар анимэйт хийхийг хатуу хориглоно. Зөвхөн `transform` (`translate3d`, `scale`, `rotate`) болон `opacity` ашиглана.
- **SVG `viewBox` ба харьцаа**: Дотор талын (inline) хөдөлгөөнт `<svg>` бүр тогтвортой масштаб, CLS-гүй байх үүднээс `viewBox="0 0 w h"` болон `preserveAspectRatio` заавал зарлана. Анимэйт хийхээс өмнө **SVGO**-оор илүү кодыг цэвэрлэнэ.
- **Хүртээмж (`prefers-reduced-motion`)**: WCAG 2.2 AA стандартын дагуу `@media (prefers-reduced-motion: reduce)` эсвэл Framer Motion-ийн `useReducedMotion()`-ийг заавал дэмжинэ. Pre-paint үед JS ажиллахгүй эсвэл reduced motion үед дэлгэц хоосон үлдэхээс сэргийлж `<head>` дотор `.js` ба `.motion` класс шалгана.
- **Compositor-Threaded Scroll**: Түүхий `window.addEventListener('scroll', ...)`-ийг реактив төлөвт холбохыг хориглоно. Оронд нь уугуул CSS Scroll-Driven Animations эсвэл Single-Clock RAF ашиглана.
- **Гүйцэтгэлийн SLA**: Тасралтгүй 60fps ($16.6\text{ ms}$), клиент анимэйшн сангийн багц $< 35\text{ KB}$ gzipped, LCP < 1.8s, INP < 100ms, CLS < 0.05.

### 2. Технологийн сонголт ба хэрэгжүүлэлт

| Хэрэгсэл | Хэрэглэх тохиолдол | Гол техник |
|---|---|---|
| **Framer Motion 12+** | React/Next.js компонент, layout ба gesture хөдөлгөөн | `layout`, `layoutId`, `useScroll` + `useTransform` (`style={{ y, opacity }}` — React state шинэчлэхгүй) |
| **GSAP 3** | Нарийн дараалсан timeline, SVG path зурах, Vanilla JS | `ScrollTrigger`, `Flip`, `CustomEase`, `SplitText`, `DrawSVG`/`MorphSVG` |
| **CSS Scroll-Driven** | Zero-JS, compositor дээрх scroll хөдөлгөөн | `animation-timeline: view()` / `scroll()`, `animation-range: entry 25% cover 50%` |
| **View Transitions API** | Хуудас хоорондын уугуул шилжилт | Shared element шилжилт |

### 3. Material Design 3 (M3) Motion Токен ба Anti-Slop дүрэм
- **M3 Easing ба Хугацаа**:
  - `--md-sys-motion-easing-emphasized`: `cubic-bezier(0.2, 0.0, 0, 1.0)`
  - `--md-sys-motion-easing-emphasized-decelerate`: `cubic-bezier(0.05, 0.7, 0.1, 1.0)`
  - `--md-sys-motion-easing-emphasized-accelerate`: `cubic-bezier(0.3, 0.0, 0.8, 0.15)`
  - Хугацаа: `short-4` (`200ms`), `medium-2` (`300ms`), `medium-4` (`400ms`), `long-2` (`600ms`).
- **Anti-Slop Motion**: UI удирдлага дээр хэтрүүлсэн үсэрдэг пүрш (`damping: 5, stiffness: 500`) ашиглахгүй; оронд нь цэвэр, зорилготой easing (`cubic-bezier(0.16, 1, 0.3, 1)`) хэрэглэнэ. Дэлгэцээс гадуур батерей идэх орхигдсон хязгааргүй давталтыг `IntersectionObserver` эсвэл `content-visibility`-ээр зогсооно.

### 4. Single-Clock Motion Engine (`gsap.ticker` + Lenis)
Олон хуудастай (Astro, Next.js, SvelteKit, Vite) цогц хөдөлгөөнд бүх таймерыг `src/engine/` дотор нэгтгэнэ:
1. **Single-Clock инвариант**: Lenis smooth scroll, GSAP timeline, ScrollTrigger, WebGL shader бүгд ганц `gsap.ticker` дээр ажиллаж, давхар `requestAnimationFrame` үүсгэхгүй.
2. **4 шаттай Router Lifecycle**: `boot(setup)` (нэг удаа) -> `leave()` (route prefetch-тэй зэрэгцэн) -> `cleanup()` (`ctx.revert()` + `unmountGL()`) -> `enter({ transition, scrollTop })`.

## Практикт хэрэглэх нь
- Landing page-ийн scroll reveal эсвэл микро-интеракц бичихдээ эхлээд zero-JS CSS `animation-timeline: view()` боломжтой эсэхийг шалгаж, илүү төвөгтэй үед Framer Motion `useTransform` эсвэл GSAP ашигла.
- Интерактив SVG диаграмм эсвэл лого анимэйшн хийхдээ SVGO-оор оновчилж, `viewBox` ба `preserveAspectRatio` заавал тавь.
- Хөдөлгөөн бүр дээр `prefers-reduced-motion` унтраалга болон зөвхөн `transform`/`opacity` ашиглагдсан эсэхийг шалга.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[05 - KNOWLEDGE/Software Engineering/Svelte SvelteKit Expert]]
- [[05 - KNOWLEDGE/Software Engineering/State Management Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\svg-animation-motion-expert\SKILL.md`
