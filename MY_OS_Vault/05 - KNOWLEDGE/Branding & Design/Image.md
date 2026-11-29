---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/image)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Image

## Гол санаа
Маркетингийн зураг (blog hero, social graphic, product mockup, banner, OG image) бүтээх нь зөвхөн AI генератор ашиглах биш, тухайн зорилго ба байрлалд тохирсон арга замыг (AI генераци, AI засвар, дизайн хэрэгсэл, бодит screenshot, stock зураг) оновчтой сонгох цогц процесс юм. Зургийн хэмжээ, брэндийн тууштай байдал, вэб хурд ба SEO-ийн оновчлолыг (WebP/AVIF, хэмжээ багалт, CLS сэргийлэлт) анхнаас нь зөв төлөвлөснөөр харааны чанар ба хуудасны гүйцэтгэлийг зэрэг хангана.

## Дэлгэрэнгүй

### 1. Эхлэхээс өмнөх контекст ба 5 үндсэн арга зам
Эхлээд `.agents/product-marketing.md` болон `.agents/brand.md` (эсвэл `.agents/design.md`) файлуудаас брэндийн өнгө, фонт, лого, хэв маягийг уншина (логог шинээр зуруулахын оронд бэлэн файлыг байрлуулна).

| Арга зам | Тохирох хэрэглээ | Хэрэгслүүд |
| :--- | :--- | :--- |
| **AI Generation** | Текст промптоос шинэ зураг үүсгэх | Gemini ("Nano Banana"), Flux, Ideogram |
| **AI Editing** | Байгаа зургийг өөрчлөх, арын дэвсгэр арилгах | Gemini image, Flux, GPT Image |
| **Design Tools** | Брэндийн загвар, олон хэмжээтэй шаблон | Canva (Magic Resize), Figma (Design system/MCP) |
| **Screenshot + Overlay** | Бүтээгдэхүүний бодит UI харуулах | 2x screenshot + төхөөрөмжийн хүрээ / код overlay |
| **Stock Photography** | Хурд чухал ерөнхий бизнес/амьдралын зураг | Unsplash, Pexels |

### 2. AI зураг үүсгэх загваруудын харьцуулалт (2026-11-19 байдлаар)
| Загварын бүлэг | Давуу тал ба онцлог | Тэмдэглэл |
| :--- | :--- | :--- |
| **Gemini image** (Google / "Nano Banana") | Засварлалт, нэг хүсэлтэд 14 хүртэлх лавлах зураг (reference image), текст бичилт | Lite-аас Pro хүртэлх шатлалтай (`gemini-2.5-flash-image` legacy болсон) |
| **Flux** (Black Forest Labs) | Фото бодит байдал, 10 хүртэлх лавлах зураг (FLUX 3 Image) | FLUX 3 нь үндсэн бүлэг; FLUX.2 [dev] нээлттэй жинтэй (арилжааны бус) |
| **Ideogram** | Зураг доторх текст ба типографи, 10 хүртэлх хэв маягийн лавлах зураг | 4.x загварууд одоогийн стандарт; 3.0 мөн байгаа |
| **GPT Image** (OpenAI) | Ерөнхий зориулалт, засварлалт | DALL-E 2/3 ба `gpt-image-1` хаагдсан; шинэ интеграци `gpt-image-2.6-sunburst` эсвэл `gpt-image-2.6-flare` руу чиглэнэ |
| **Midjourney** | Уран сайхны, art-directed дүрслэл | Албан ёсны нийтийн API байхгүй (Discord ба веб) |
| **Recraft** | Вектор (**SVG**) гаралт, иллюстрац, брэндийн хэв маяг | V4.1 үндсэн хувилбар; V3 нарийн текст байрлал, засвар хадгална |
| **Stable Diffusion 3.5** | Өөрөө байршуулах (self-hosting), fine-tuning | Жилийн орлого $1M-ээс доош үед Community License-ээр үнэгүй |

**Сонголтын мод:** Зураг дотор текст хэрэгтэй бол -> Ideogram / Gemini / GPT Image / Recraft; олон зурагт брэнд тууштай байдал хэрэгтэй бол -> Flux / Gemini (multi-reference) / Recraft; бодит UI mockup бол -> AI ашиглахгүй (AI нь UI-г зохиож гажуудуулдаг тул заавал **бодит 2x screenshot** авна); вектор лого/дүрс бол -> Figma эсвэл Recraft SVG.

### 3. Промптийн томьёо ба Платформын хэмжээнүүд
**Промптийн бүтэц:** `Subject + Setting + Style + Lighting + Composition + Technical`
- Жишээ нь: `"A laptop on a minimal white desk showing a dashboard UI, soft directional lighting from the left, shallow depth of field, clean commercial photography style, 16:9 aspect ratio, 4K"`

**Стандарт хэмжээнүүд:**
- **Blog Hero & OG Image:** `1200x630` (эсвэл өргөн дэлгэцэд `1920x1080`), `< 200KB`.
- **Сошиал медиа:** Twitter/X post `1200x675` (16:9), LinkedIn feed `1200x627` (1.91:1), Instagram Feed `1080x1080` (1:1) эсвэл `1080x1350` (4:5), Instagram Stories `1080x1920` (9:16), Facebook `1200x630`.
- **Профайл ба жагсаалтын баннер:** LinkedIn хувийн cover `1584x396`, LinkedIn компани `1128x191` (4200x700 хүртэл), X header `1500x500`, Product Hunt gallery `1270x760`, G2 `1280x720`, GitHub social preview `1280x640`, Google Play feature graphic `1024x500`.

**OG Meta Tags шаардлага:**
```html
<meta property="og:image" content="https://yoursite.com/og/page-name.jpg" />
<meta property="og:image:width" content="1200" />
<meta property="og:image:height" content="630" />
<meta name="twitter:card" content="summary_large_image" />
<meta name="twitter:image" content="https://yoursite.com/og/page-name.jpg" />
```
Динамик OG зурагт **Vercel OG** (`@vercel/og`), **Satori**, **Cloudinary** ашиглаж болно.

### 4. Вэб гүйцэтгэлийн оновчлолын шалгах жагсаалт
- **Формат:** Фото ба графикт **WebP** (~96% дэмжлэг) эсвэл **AVIF** (~94% дэмжлэг, хамгийн сайн шахалт), хуучин хөтөчдөд JPEG/PNG fallback, тунгалаг/screenshot-д PNG, лого/дүрсэд SVG.
- **Хяналтын жагсаалт:** Дэлгэцийн хэмжээнд тааруулж resize хийх; фото зургийг 75–85% чанараар шахах; fold-оос доош зургийг `loading="lazy"` болгох; CLS-ээс сэргийлж `width` ба `height` атрибут тавих; CDN (Cloudflare, Vercel, Imgix, Cloudinary) болон түлхүүр үгэнд нийцсэн тайлбар `alt` текст оруулах.
```bash
cwebp -q 80 input.png -o output.webp
mogrify -format webp -quality 80 *.png
jpegoptim --max=80 --strip-all *.jpg
```

## Практикт хэрэглэх нь
- **Шинэ контент/нийтлэл гаргах үед:** Сэдвийн харааны зүйрлэлийг тодорхойлж `1200x630` хэмжээтэй hero/OG зураг үүсгээд, `< 200KB` WebP болгон шахаж ашиглана.
- **Бүтээгдэхүүн танилцуулах үед:** AI-аар хуурамч UI зурахын оронд бодит аппликейшний 2x screenshot авч төхөөрөмжийн хүрээ, тайлбартай хослуулна.
- **Давтагддаг маркетинг материалд:** AI-аас илүү Figma эсвэл Canva Magic Resize ашиглан брэндийн өнгө, фонтын тууштай байдлыг хадгална.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Human Interface Guidelines (Apple HIG 2026 & Material 3)]]
- [[SEO & Core Web Vitals Optimization]]
- [[Product Marketing Context]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\image\SKILL.md`
