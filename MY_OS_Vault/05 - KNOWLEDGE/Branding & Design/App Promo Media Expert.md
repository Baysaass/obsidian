---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/app-promo-media-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# App Promo Media Expert

## Гол санаа
App Promo Media Expert нь аппликейшний хөрвүүлэлтийг (*conversion*) өсгөх сурталчилгааны статик график (App Store / Google Play скриншот, Product Hunt болон сошиал карт, динамик Open Graph зураг) болон программчилсан видео тизер (Remotion, Playwright автоматжуулалт) бүтээх инженерийн цогц стандарт юм. Дэлгүүрийн жагсаалт болон сошиал хуваалцалтад буруу хэмжээтэй зураг, бүдэг mockup эсвэл удаан ачаалагддаг OG карт ашиглах нь хэрэглэгчийн анхны сэтгэгдэл ба таталтын хувийг шууд унагадаг. Иймд платформ бүрийн яг тохирсон нягтаршил, тодорхой харааны шатлал болон детерминистик код-суурьтай видео рендерингийг нэгтгэх нь бүтээгдэхүүний нээлтийг (*launch*) хурдасгаж чанарыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. App Store ба Google Play скриншотын матриц (2026 стандарт)

| Зорилтот платформ | Дэлгэцийн хэмжээ | Натив нягтаршил (*Native Resolution*) | Харьцаа | Форматын шаардлага |
|---|---|---|---|---|
| **Apple iOS (iPhone 16 Pro Max)** | 6.9" Super Retina | `1320 × 2868 px` | 19.5:9 | 24-bit PNG, RGB, alpha-гүй, max 10MB |
| **Apple iOS (iPhone 16 / 15 Pro)** | 6.7" Super Retina | `1290 × 2796 px` | 19.5:9 | 24-bit PNG, RGB, alpha-гүй, max 10MB |
| **Apple iPadOS (iPad Pro 13")** | 13.0" Liquid Retina | `2064 × 2752 px` | 4:3 | 24-bit PNG, RGB, alpha-гүй |
| **Google Play Phone** | Standard Flagship | `1080 × 2400 px` (эсвэл `1080 × 1920`) | 20:9 / 16:9 | PNG/JPEG, богино тал нь min 1080px |
| **Google Play Feature Graphic** | Hero Banner | `1024 × 500 px` | ~2:1 | 24-bit PNG/JPEG, alpha-гүй, max 1MB |
| **App Store Promo Video** | Preview Video | `1080 × 1920 px` / `1920 × 1080` | 9:16 / 16:9 | MP4/ProRes, max 30s, хуурамч OS давхаргагүй |

#### Өндөр хөрвүүлэлттэй скриншотын 4 хэсэгт бүтэц (*Composition Formula*)
1. **Headline (Punchy Benefit):** Дээд тал нь 4–6 үг; техникийн функц биш, хэрэглэгчид өгөх өөрчлөлт/үр өгөөжид төвлөрнө (жишээ нь *"Automate Bills in 3 Seconds"*).
2. **Subheadline (Contextual Anchor):** Ажлын урсгалыг тодруулсан 1 богино өгүүлбэр.
3. **Floating UI / Framed Mockup:** Хүрээний доод 65%-д төвлөрүүлсэн, 5°–12° налуу эсвэл эгц харсан өндөр тодосголттой төхөөрөмжийн mockup.
4. **Ambient Canvas / Gradient:** Брэндийн сэдэвт тохирсон зөөлөн OKLCH дэвсгэр градиент.

### 2. Сошиал нээлтийн графикийн хэмжээсүүд (*Social Launch Specs*)
- **Product Hunt Launch Kit:** Gallery зураг `1270 × 760 px` (5:3), хөдөлгөөнт thumbnail `240 × 240 px` GIF/MP4 (< 3MB).
- **Twitter / X:** Feed карт `1200 × 675 px` (16:9) эсвэл `1200 × 630 px` (1.91:1), profile banner `1500 × 500 px` (3:1).
- **Instagram & TikTok:** Carousel слайд `1080 × 1350 px` (4:5), Story & босоо тизер `1080 × 1920 px` (9:16).

### 3. Динамик Open Graph (`@vercel/og` / Satori) ба Remotion видео
- **Next.js Dynamic OG:** `next/og`-ийн `ImageResponse` (`runtime = 'edge'`, `1200 × 630`) ашиглан хуваалцсан холбоос бүрт брэндлэсэн OG карт үүсгэнэ. Render хугацаа $\le 300\text{ms}$ байх ба font ачаалалт эсвэл render timeout $> 1,500\text{ms}$ үед заавал статик fallback зураг буцаана.
- **Remotion Programmatic Video:** React компонент дээр `useCurrentFrame()`, `useVideoConfig()`, `spring()`, `interpolate()` ашиглан MP4 тизер бэлтгэнэ.
  ```bash
  npx remotion render src/remotion/index.ts AppPromoTeaser out/promo-teaser.mp4 --props='{"headline":"Ship Apps in Minutes","subheadline":"Autonomous Swarm Intelligence","screenshotUrl":"/assets/screen.png"}'
  ```
  - **Хатуу дүрэм:** Remotion timeline нь зөвхөн input props болон `useCurrentFrame()`-ээс хамаарах цэвэр функц (*pure function*) байх ёстой (`Math.random()`, `Date.now()` хориотой).

### 4. 30 секундийн өндөр хөрвүүлэлттэй тизер видеоны томьёо
| Хугацаа | Үе шат | Харааны чиглэл | Аудио / Тайлбар |
|---|---|---|---|
| **00:00–00:04** | **The Hook** | Асуудал руу хурдан zoom хийх, анхааруулга | Гар ажиллагааны цаг алдалтыг онцолсон эхлэл |
| **00:04–00:12** | **The Reveal** | 3D төхөөрөмжийн шилжилт, аппийн үндсэн самбар | Бүтээгдэхүүний гол шийдлийг танилцуулах |
| **00:12–00:20** | **Key Superpowers** | Гол 3 боломжийг харуулсан 3 хурдан огтлол | 1-click setup, live analytics, instant sync |
| **00:20–00:26** | **Social Proof** | 5 одтой үнэлгээ, Product Hunt / G2 тэмдэг, сэтгэгдэл | Хэрэглэгчдийн итгэлцэл, тоон баталгаа |
| **00:26–00:30** | **Call-to-Action** | Тод CTA товч, App Store & Google Play тэмдэг, URL | Татах болон үнэгүй эхлэх уриалга |

### 5. Автомат скриншот авалт ба чанарын хязгаарлалт
- **Playwright Multi-Device Capture:** `devices['iPhone 15 Pro Max']` болон `deviceScaleFactor: 3` (Retina) тохиргоотойгоор UI дэлгэцүүдийг автоматаар буулгаж авна.
- **Хязгаарлалт ба NFR:** Device mockup хүрээ нь вектор SVG эсвэл 3x retina байх ба Android/iOS холилдсон алдаагүй байна; шахсан скриншотын хэмжээ $\le 1.5\text{MB}$, видео рендер нь кадр алдалгүй 60fps/30fps байна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Apple App Store болон Google Play Store-д апп нийтлэх скриншот бэлтгэх, Product Hunt / X / LinkedIn / TikTok нээлтийн график хийх, Satori / `@vercel/og`-оор динамик OG карт үүсгэх, Remotion ашиглан программчилсан 30 секундийн видео тизер рендерлэх, эсвэл Playwright-аар олон нягтаршлын скриншот автоматжуулах үед ашиглана.
- **Хэрэгжүүлэх арга:** Эхлээд зорилтот дэлгүүрийн матрицын дагуу яг натив хэмжээсийг сонгож, Playwright-аар UI-ийн бодит зургийг 3x масштабаар авсны дараа Headline + Subheadline + Mockup + Ambient Canvas бүтэцтэй композицид оруулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[App Store Optimization (ASO)]]
- [[UI UX Pro Max]]
- [[Visual UI Auditor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\app-promo-media-expert\SKILL.md`
