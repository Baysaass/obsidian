---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/performance-web-vitals)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Performance Web Vitals

## Гол санаа
**Core Web Vitals** (**LCP**, **INP**, **CLS**) нь веб аппликейшний ачаалах хурд, харилцан үйлдлийн хариу үйлдэл болон дэлгэцийн тогтвортой байдлыг бодит хэрэглэгчийн туршлага дээр үндэслэн хэмждэг стандарт юм. React 19, Next.js 16 болон орчин үеийн хөтчийн API-уудыг ашиглан эдгээр хэмжүүрийг ногоон түвшинд (Lighthouse 95+) барих нь хэрэглэгчийн сэтгэл ханамж төдийгүй хайлтын системийн (SEO) эрэмбэд шууд нөлөөлдөг. Гол аргачлал нь эхний ачааллын JS багцыг хязгаарлах, LCP зургийг тэргүүлэх дарааллаар урьдчилан татах, үндсэн thread-ийг урт даалгавраар гацаахгүй байх, мөн бүх элементийн зайг урьдчилан нөөцлөхөд оршино.

## Дэлгэрэнгүй

### 1. Core Web Vitals зорилтот хэмжүүрүүд (2026 Standards)

| Хэмжүүр | Сайн (Good) | Сайжруулах (Needs Improvement) | Муу (Poor) | Хэмждэг зүйл |
| :--- | :--- | :--- | :--- | :--- |
| **LCP** (Largest Contentful Paint) | $\le 2.5\text{s}$ | $2.5\text{–}4.0\text{s}$ | $> 4.0\text{s}$ | Ачаалах гүйцэтгэл |
| **INP** (Interaction to Next Paint) | $\le 200\text{ms}$ | $200\text{–}500\text{ms}$ | $> 500\text{ms}$ | Интерактив байдал (FID-ийг орлосон) |
| **CLS** (Cumulative Layout Shift) | $\le 0.1$ | $0.1\text{–}0.25$ | $> 0.25$ | Харагдах байдлын тогтвортой байдал |
| **FCP** (First Contentful Paint) | $\le 1.8\text{s}$ | $1.8\text{–}3.0\text{s}$ | $> 3.0\text{s}$ | Мэдрэгдэх ачаалал |
| **TTFB** (Time to First Byte) | $\le 800\text{ms}$ | $800\text{–}1800\text{ms}$ | $> 1800\text{ms}$ | Серверийн хариу өгөх хурд |

### 2. Хатуу хязгаарлалтууд (Hard Guardrails & Invariants)
1. **LCP Hero Image Priority**: Эхний дэлгэцийн (Above-The-Fold) гол зураг заавал `priority` эсвэл `fetchpriority="high"` болон `<link rel="preload" as="image">` ашиглана. Гол LCP зурагт `loading="lazy"` тавихыг хатуу хориглоно.
2. **CLS Dimension Reservation**: Бүх `img`, `video` болон динамик сурталчилгааны хэсэг нь ачаалахаас өмнө байрлал шилжилт ($\text{CLS} > 0.1$) үүсгэхгүйн тулд тодорхой `width`/`height` эсвэл CSS `aspect-ratio` / `min-height` зарлана.
3. **Initial JS Bundle Ceiling**: Эхний нэвтрэх цэгийн JavaScript багц gzipped хэлбэрээр $\le 200\text{KB}$ байна. Three.js, ECharts, Quill зэрэг $>50\text{KB}$ хүнд сангуудыг `next/dynamic` (`ssr: false`) эсвэл `React.lazy`-ээр салгана.
4. **INP Long-Task Yielding**: $50\text{ms}$-ээс дээш үргэлжлэх тооцооллууд үндсэн thread-ийг гацаахгүй байхын тулд `scheduler.yield()`, `requestAnimationFrame()`, эсвэл Web Worker руу шилжүүлнэ ($\text{INP} \le 200\text{ms}$).

### 3. Гол оновчлолын арга техникүүд

- **LCP оновчлол**:
  - `web-vitals` сангийн `onLCP`-ээр LCP элементийг илрүүлж, `<head>` дотор `imagesrcset`, `imagesizes`, `fetchpriority="high"`-тэй `preload` хийнэ.
  - Next.js `<Image>` дээр hero зурганд `priority` ба `fetchPriority="high"`, доогуурх зургуудад анхдагч `loading="lazy"` ашиглана.
- **INP оновчлол**:
  - Том массивын боловсруулалтыг хэсэгчлэн (`if (i % 50 === 0) await scheduler.yield()`) тасална.
  - **React 19 Concurrent**: Яаралтай оролт (input)-ийг шууд шинэчилж, хүнд шүүлтийг `useTransition` болон `useDeferredValue`-аар хойшлуулна.
  - $100+$ мөр бүхий урт жагсаалтыг `@tanstack/react-virtual`-аар виртуалчилна.
- **CLS оновчлол**:
  - Фонтыг `font-display: optional` (эсвэл `swap` + `rel="preload"`) горимоор дуудаж, мэдэгдлийн banner зэрэгт дээрээс нь контент түлхэхгүйн тулд тогтмол өндөр эсвэл `position: fixed` хэрэглэнэ.
- **Bundle & Tree-Shaking**:
  - `ANALYZE=true npm run build` ажиллуулж шинжилнэ.
  - `lodash` бүтнээр биш `import { debounce } from 'lodash-es'`, `moment.js`-ийн оронд `date-fns` эсвэл `dayjs` сонгоно.
- **Real User Monitoring (RUM)**: `onCLS`, `onINP`, `onLCP`, `onFCP`, `onTTFB` функцүүдээс `keepalive: true` бүхий `fetch('/api/analytics/vitals', ...)` ашиглан бодит хэрэглэгчийн хэмжүүрийг цуглуулна.

### 4. Lighthouse 95+ Шалгах хуудас
- [ ] LCP зураг `priority` / `fetchpriority="high"` + preload холбоостой, бусад зураг `loading="lazy"`.
- [ ] Фонт `font-display: optional` эсвэл `rel="preload"`-оор ачаалагдсан.
- [ ] Render-blocking `<script>` байхгүй (`defer` эсвэл `async`).
- [ ] Эхний JS багц $< 200\text{KB}$ gzipped; зураг WebP/AVIF + `srcset` форматтай.
- [ ] TTFB $< 600\text{ms}$ (CDN edge caching, HTTP/2 эсвэл HTTP/3).
- [ ] Урт даалгавар ($> 50\text{ms}$) хуваагдсан, $> 100$ элементтэй жагсаалт виртуалчлагдсан.
- [ ] Илүүдэл CSS цэвэрлэгдсэн, гуравдагч этгээдийн домэйнд `dns-prefetch`, `preconnect` тавигдсан.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Lighthouse гүйцэтгэлийн оноо $< 90$ байх; LCP, INP, CLS муудсан шалтгааныг оношлох; JS багцын хэмжээг багасгах; React дээрх удаан рендер (memo, `useTransition`, `useDeferredValue`, виртуалчлал)-ийг засах; эсвэл бодит хэрэглэгчийн хяналт (RUM) тохируулах үед.
- **Хэрэглээний зөвлөмж**: Код бичсэний дараа заавал production build дээр `@next/bundle-analyzer` болон `web-vitals` RUM хэмжилтээр шалгаж, локал хөгжүүлэлтийн горимын хурдаар дүгнэхээс зайлсхийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Senior Frontend]]
- [[SEO]]
- [[PDF Document Generation Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\performance-web-vitals\SKILL.md`
