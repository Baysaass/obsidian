---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/screenshot-to-code-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Screenshot To Code Expert

## Гол санаа
`screenshot-to-code-expert` нь UI дэлгэцийн зураг (screenshot), Figma frame, самбар дээрх ноорог болон PDF мокапыг цэвэр, семантик, responsive фронтенд код болгон хувиргах үйлдвэрлэлийн түвшний ажлын урсгал юм. Нэг удаагийн ("single-pass") хөрвүүлэлт нь хатуу пиксел утга, `<div>` давхарлалт болон хуурамч текст үүсгэх сул талтай тул олон үе шаттай (**Multi-Pass Extraction Pipeline**) бүтэц ашигласнаар байгууламж, design token болон хүртээмжийн шаардлагыг нарийн хадгалдаг. Мөн үүсгэсэн кодыг рендер хийсний дараа анхны зурагтай харьцуулах **Visual QA Comparison Loop** ашигласнаар пиксел болон зай завсрын зөрүүг арилгаж чадна.

## Дэлгэрэнгүй

### 1. Үндсэн хязгаарлалт ба чанарын шаардлага (Hard Guardrails & NFRs)
- **Pixel-Perfect Anti-Slop гэрээ**: "Lorem ipsum", "Title here" зэрэг хуурамч текст ашиглахыг хориглоно; зураг дээрх бодит текст, `tabular-nums`, цэвэр `1px` хүрээ болон **OKLCH** өнгөний палитрыг яг таг сэргээнэ.
- **5 төлөвт интерактив элемент (5-State Interactive Contract)**: Товчлуур, оролтын талбар, холбоос, dropdown бүр `default`, `hover`, `focus-visible`, `active/pressed`, `disabled` гэсэн 5 төлөвтэй байна.
- **Semantic HTML ба WCAG 2.2 AA**: `<header>`, `<nav>`, `<main>`, `<article>`, `<footer>` болон зөв `<button>` / `<a>` тег ашиглаж, хүрэх талбай (touch target) $\ge 44 \times 44\text{ px}$, энгийн текстийн ялгарал (contrast ratio) $\ge 4.5:1$ байлгана.
- **Responsive уян хатан бүтэц**: `width: 1440px` мэт хатуу өргөн ашиглахгүй; `sm`, `md`, `lg`, `xl` breakpoint болон `@container` ашиглан хэвтээ гүйлгэлтгүй (zero horizontal overflow) болгоно.
- **NFR босго**: Visual Similarity Fidelity $\ge 95\%$, FCP-д нэмэх багцын саатал $< 100\text{ ms}$, WCAG 2.2 AA 100% нийцэл.

### 2. Таван шатлалт задлан шинжлэх дамжуулалт (Multi-Pass Extraction Pipeline)

| Шат | Зорилго | Гол үйлдлүүд |
| :--- | :--- | :--- |
| **Pass 1: Structural Analysis** | Бүтэц ба шатлалыг тодорхойлох | Grid/Flex зохион байгуулалт, компонентын хил хязгаар, semantic HTML элементүүдийг ялгах |
| **Pass 2: Design Token Extraction** | Загварын токен гаргаж авах | Өнгийг **OKLCH** болгох, фонт (family, size, weight, line-height), spacing rhythm, border radius, shadow илрүүлэх |
| **Pass 3: Component Decomposition** | Дахин ашиглагдах хэсэгт хуваах | Atomic компонент болгон задлах, давтагдах кард/багана/badge таних, төслийн бэлэн сан руу зураглах |
| **Pass 4: Responsive Behavior Inference** | Дэлгэцийн хэмжээний хувирал | Desktop загвараас mobile/tablet хувилбарыг таамаглах, эвхэгддэг цэс, breakpoint шилжилт, touch target тохируулах |
| **Pass 5: Code Generation & Refinement** | Код бичих ба шалгах | Semantic HTML + CSS/Tailwind гаргах, төслийн token холбох, ARIA нэмэх, anti-slop шалгалт хийх |

### 3. Төслийн Design Token руу зураглах ба Spacing Quantizer
Гаргаж авсан өнгө болон хэмжээсийг шууд хатуу кодоор бичихийн оронд төслийн одоо байгаа `projectTokens` руу ойролцоо утгаар нь (жишээлбэл RGB Евклидийн зай `< 10` бол тохирох өнгөний токен руу, пиксел зайг Tailwind-ийн `4, 6, 8, 12, 16, 24, 32, 48, 64` px шкалаас хамгийн ойр `1, 1.5, 2, 3, 4, 6, 8, 12, 16` токен руу) хөрвүүлнэ:

```typescript
export function quantizePixelToTailwindSpacing(px: number): string {
  const scale: ReadonlyArray<{ px: number; token: string }> = [
    { px: 4, token: '1' },
    { px: 6, token: '1.5' },
    { px: 8, token: '2' },
    { px: 12, token: '3' },
    { px: 16, token: '4' },
    { px: 24, token: '6' },
    { px: 32, token: '8' },
    { px: 48, token: '12' },
    { px: 64, token: '16' }
  ];
  let closest = scale[0];
  for (const entry of scale) {
    if (Math.abs(entry.px - px) < Math.abs(closest.px - px)) {
      closest = entry;
    }
  }
  return closest.token;
}
```

### 4. Visual QA Comparison Loop ба нийтлэг алдаа
1. Үүсгэсэн кодыг рендер хийж screenshot авна.
2. Анхны зураг ба рендер зургийг хоёуланг нь vision загварт өгч layout, өнгө, зай, типографи, тэгшлэлтийн ялгааг жагсаалгана.
3. Материаллаг ялгаа тэг болтол давтаж засна.

| Түгээмэл алдаа (Anti-Pattern) | Үр дагавар | Шийдэл (Remedy) |
| :--- | :--- | :--- |
| Нэг удаагийн "шууд код болго" промпт | Хэврэг, семантик бус, хатуу пикселтэй код | 5 шатлалт Multi-Pass дамжуулалт ашиглах |
| Төслийн Design System-ийг алгасах | Аппын бусад хэсэгтэй нийцэхгүй дизайн гарах | Эхлээд extracted token-ийг `projectTokens`-той тулгах |
| Гар утасны хувилбарыг тооцохгүй байх | Зөвхөн desktop дээр ажиллаж, жижиг дэлгэц эвдрэх | Pass 4 дээр responsive шилжилтийг заавал тодорхойлох |
| Эхний гаралтыг Visual QA-гүйгээр авах | Жижиг пиксел зөрүүнүүд хуримтлагдаж UX муудах | Visual QA Comparison Loop заавал гүйцэтгэх |

### 5. Загварын шатлал ба баталгаажуулалт
- Vision шинжилгээнд `Gemini 4 Argon/Pro Vision` (хязгаарлалт эсвэл квот дууссан үед `Gemini 3.8 Flash Vision` руу автоматаар шилжинэ), бүтэц зохиомжийн сэтгэлгээнд `Claude Sonnet 5.5 High` эсвэл `Claude Opus 5.5` (`Claude Opus 4.6` руу fallback) ашиглана.
- Эцсийн гаралтыг `node scripts/check-anti-slop.js --strict` болон `vibes skill exec screenshot-to-code-expert <audit|eval|verify|generate|blueprint>` командаар шалгана.

## Практикт хэрэглэх нь
- Хэрэглэгч UI дэлгэцийн зураг, мокап эсвэл Figma frame өгч React, Vue, Svelte, эсвэл HTML/CSS код болгохыг хүссэн үед ашиглана.
- Гар зураг, самбар (whiteboard) дээрх ноорог эсвэл PDF дизайнаас хурдан прототип босгох үед Pass 1-ээс Pass 5 хүртэлх бүтцийг дагана.
- Өрсөлдөгчийн UI-ийг шууд хуулбарлах бус бүтцийн санаа авах, мөн бэлэн болсон компонентод Visual QA аудит хийх үед ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Senior Frontend]]
- [[Design System Architect]]
- [[Visual UI Auditor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\screenshot-to-code-expert\SKILL.md`
