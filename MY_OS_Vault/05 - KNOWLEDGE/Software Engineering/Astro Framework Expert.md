---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/astro-framework-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Astro Framework Expert

## Гол санаа
Astro Framework Expert нь контент төвтэй (блог, техникийн баримт бичиг, маркетингийн хуудас, портфолио) өндөр хурдтай вебсайтуудыг **Astro 7+** дээр бүтээхэд зориулсан архитектур ба хэрэгжүүлэлтийн гарын авлага юм. Орчин үеийн олон SPA/SSR фреймворк нь бүхэлдээ статик хуудсанд ч хэрэглэгчийн хөтөч рүү том JavaScript runtime илгээдэг сул талтай бол Astro нь **Zero-JS-by-default** болон **Islands Architecture** зарчмаар зөвхөн интерактив хэсгүүдийг л хэсэгчлэн гидраци (*partial hydration*) хийдэг. Мөн Zod схемээр баталгаажсан Type-Safe Content Collections, Live Content Collections, Server Islands (`server:defer`), View Transitions болон олон UI фреймворк (React, Vue, Svelte, Solid) зэрэгцүүлэн ашиглах боломжоор хурд ба SEO-г дээд түвшинд хүргэдэг.

## Дэлгэрэнгүй

### 1. Astro 7+ vs Next.js 16 шийдвэр гаргалтын матриц

| Шалгуур | Astro 7+ | Next.js 16 |
|---|---|---|
| **Үндсэн чиглэл** | Контент төвтэй сайтууд | Full-stack интерактив аппликейшн |
| **Анхдагч JS хэмжээ** | `0 KB` (Zero-JS default) | React runtime |
| **Rendering загвар** | Static-first, сонголтоор SSR | SSR-first, сонголтоор static |
| **Олон фреймворк** | React, Vue, Svelte, Solid бүгд боломжтой | Зөвхөн React |
| **Content Collections** | Суурилагдсан, Zod-оор type-safe | MDX / гадаад шийдлээр гар аргаар |
| **Server Islands** | Хойшлуулсан сервер рендер (`server:defer`) | Partial Prerendering (PPR) |
| **Хэзээ сонгох вэ** | Контент, SEO, ачаалах хурд нэн чухал үед | Нарийн төвөгтэй client state & апп логиктой үед |

### 2. Суурилуулалт ба Төслийн тохиргоо
Шинэ төслийг үргэлж `@latest` хувилбараар (Vite Environment API, Live Content Collections, суурилагдсан Fonts API, CSP дэмжлэгтэй) эхлүүлнэ:
```bash
npm create astro@latest ./my-site -- --template blog --typescript strict
npx astro add tailwind react mdx sitemap
# Одоо байгаа төслийг шинэчлэх:
npx @astrojs/upgrade
```

### 3. Архитектурын гол тулгуур хэсгүүд

1. **Content Collections & Content Layer API (`src/content.config.ts` / `src/content/config.ts`):**
   - Markdown/MDX (`type: 'content'`), JSON/YAML (`type: 'data'`) эсвэл Astro 7+-ийн алсын болон санах ойн custom `loader` функцээр өгөгдөл татаж, заавал хатуу `z.object({...})` Zod схемээр төрлийг баталгаажуулна.
   ```typescript
   import { defineCollection, z } from 'astro:content';

   export const collections = {
     docs: defineCollection({
       loader: async () => [{ id: 'overview', title: 'Overview', publishedAt: new Date() }],
       schema: z.object({ id: z.string(), title: z.string(), publishedAt: z.coerce.date() }),
     }),
   };
   ```
2. **Islands Architecture (Хэсэгчилсэн гидраци):**
   - Статик HTML хэсэгт 0 JS илгээх ба зөвхөн интерактив компонент дээр гидрацийн директив тавина:
     - `client:load` — хуудас ачаалагдахад шууд гидраци хийнэ.
     - `client:visible` — хэрэглэгч гүйлгэж харагдах хэсэгт орж ирэхэд (lazy) гидраци хийнэ.
     - `client:idle` — хөтөч сул болсон үед ачаална.
     - `client:media="(max-width: 768px)"` — зөвхөн тодорхой дэлгэцийн хэмжээнд ачаална.
3. **Server Islands (`server:defer`):**
   - Статик хуудасны CDN кэшийг эвдэлгүйгээр хувь хүнд зориулсан (*personalized*) хэсгийг сервер дээр хойшлуулан рендерлэж, ачаалах зуур `slot="fallback"` харуулна.
4. **View Transitions ба `ClientRouter`:**
   - `<ViewTransitions />` болон `transition:persist`, `transition:animate="slide"` ашиглан хуудас хоорондын зөөлөн шилжилт хийнэ. Хэрэв GSAP/Lenis/OGL зэрэг motion engine-тэй хослуулах бол `astro:before-preparation` эвент дээр `event.loader`-ийг дарж `Promise.all([leave(), originalLoader()])` байдлаар гарах анимэйшн болон сүлжээний таталтыг зэрэг ажиллуулна.

### 4. Хатуу хязгаарлалт ба Production шалгах хуудас
- **Шаардлагагүй `client:*` хориглох:** Статик текст болон layout wrapper-т хэзээ ч гидрацийн директив тавихгүй.
- **Хатуу Zod схем:** Бүх коллекц `src/content.config.ts`-д хатуу Zod `schema`-тай байна.
- **Tabular Numerals & UI чанар:** Огноо, унших хугацаа, хувилбарын дугаар, тоолуур дээр `tabular-nums` заавал ашиглаж; 1px тод хүрээ, 6px/8px/12px radius, 5-төлөвт интерактив гэрээг мөрдөнө.
- **Гүйцэтгэлийн зорилт (NFR):** LCP < 1.8s, INP < 100ms, CLS < 0.05; `@astrojs/sitemap`, `astro:assets` зураг оновчлол болон Vercel/Cloudflare/Node deploy adapter тохируулсан байна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Блог, баримт бичгийн сайт, маркетингийн landing page, портфолио зэрэг контент давамгайлсан сайт барих, Astro ба Next.js-ийн хооронд сонголт хийх, эсвэл нэг төсөл дотор React + Vue + Svelte компонентуудыг хослуулан хамгийн бага JS-ээр өндөр SEO гүйцэтгэл авах үед ашиглана.
- **Хэрэгжүүлэх арга:** `npm create astro@latest`-аар хатуу TypeScript-тэй эхлүүлж, контентоо Zod-оор баталгаажсан Content Collections-д зохион байгуулан, интерактив бус бүх UI-г цэвэр `.astro` компонент хэлбэрээр үлдээж зөвхөн шаардлагатай Island-д `client:visible` / `client:idle` онооно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Performance Web Vitals]]
- [[Modern CSS Native Expert]]
- [[Tailwind Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\astro-framework-expert\SKILL.md`
