---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/hig)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Human Interface Guidelines (Apple HIG 2026 & Material 3)

## Гол санаа
**Apple Human Interface Guidelines (HIG)** нь iOS 18+, iPadOS 18+, macOS 15 Sequoia, visionOS 2+, watchOS 11+, tvOS 18+ платформуудад зориулсан **Hierarchy** (шатлал), **Harmony** (зохицол), **Consistency** (тууштай байдал) гэсэн гурвал дээр суурилсан дизайн ба инженерийн суурь стандарт юм. Энэхүү стандарт нь **Clarity** (тодорхой байдал), **Deference** (контентыг дээдлэх), **Depth** (орон зайн гүн) гэсэн гурван үндсэн сэдвийн хүрээнд интерфейсийг хэрэглэгчийн анхаарлыг сарниулахгүй, төрөлх (native) мэт мэдрэмжтэй бүтээхийг зорьдог. Мөн Google-ийн **Material Design 3 (M3)**-тэй харьцуулсан синтез нь олон платформ дээрх бүтээгдэхүүнүүдэд платформ бүрийн уугуул дүрмийг алдагдуулахгүйгээр нэгдсэн чанар, хүртээмж (WCAG 2.2 AA), эргономик нарийвчлалыг хадгалахад онцгой ач холбогдолтой.

## Дэлгэрэнгүй

### 1. Apple HIG-ийн 3 үндсэн сэдэв ба 6 суурь зарчим
**3 үндсэн сэдэв (Core Design Themes):**
- **Clarity (Тодорхой байдал):** Бүх хэмжээнд гаргацтай текст, нарийн тэнцвэртэй дүрс (icon), зөвхөн функцэд үйлчлэх чимэглэл, агуулгыг тодруулах сөрөг орон зай (negative space).
- **Deference (Контентыг дээдлэх):** Интерфейс нь хэрэглэгчийн контенттой хэзээ ч өрсөлдөхгүй. Илүүц хүрээ (bezel), хүнд сүүдэр (drop shadow), хурц градиентийг арилгаж, дэлгэцийн ирмэг хүртэл тунгалаг/шингэн орон зай үүсгэнэ.
- **Depth (Гүн ба орон зай):** Давхарласан гадаргуу, физик хөдөлгөөн, **Translucency** ба **Liquid Glass** материалууд нь хэрэглэгчийг навигацийн шатлалын хаана байгааг зөн совингоор ойлгуулна.

**6 суурь зарчим (Foundational Design Principles):**
1. **Aesthetic Integrity:** Харагдах байдал ба үйлдэл функцтэйгээ уялдсан байх (бүтээмжийн апп даруухан, медиа апп гүнзгий).
2. **Consistency:** Системийн стандарт компонент, танил дүрс, урьдчилан таамаглахуйц зан төлөвийг мөрдөх.
3. **Direct Manipulation:** Хяналтын тусдаа товчоор бус дэлгэц дээрх обьекттой шууд харьцах (pinch, drag, visionOS eye gaze + pinch).
4. **Feedback:** Бичил хөдөлгөөн, дуу, **Haptics** (impact, notification, selection)-аар шууд хариу мэдээлэл өгөх.
5. **Metaphors:** Бодит ертөнцийн ойлголтууд (sheets, cards, windows, spatial audio)-ыг ашиглах.
6. **User Control:** Эцсийн шийдвэрийг систем бус хэрэглэгч гаргана; үйлдэл буцаагдах боломжтой (reversible), цуцлах зам тодорхой байна.

### 2. Semantic System Colors, Dark Mode Elevation & Liquid Glass
Apple HIG нь Light болон Dark горимд автоматаар дасан зохицдог семантик токенуудыг ашигладаг. Dark Mode дээр Z-тэнхлэгээр дээшлэх тусам гадаргуу гэрэлтдэг (**Elevation-Based Backgrounds**): `#000000` (Primary canvas) -> `#1C1C1E` (Secondary elevated cards) -> `#2C2C2E` (Tertiary modals/popovers).

```css
/* Dark Mode Surface Elevation & Liquid Glass Emulation */
@media (prefers-color-scheme: dark) {
  :root {
    --apple-bg-primary: #000000;
    --apple-bg-secondary: #1C1C1E;
    --apple-bg-tertiary: #2C2C2E;
    --apple-system-blue: #0A84FF;
    --apple-system-red: #FF453A;
  }
}

.apple-material-regular {
  background-color: rgba(255, 255, 255, 0.72);
  backdrop-filter: blur(20px) saturate(180%);
  -webkit-backdrop-filter: blur(20px) saturate(180%);
  border: 1px solid rgba(255, 255, 255, 0.2);
}
```

Материалын 5 түвшин: **Ultra Thin**, **Thin**, **Regular**, **Thick**, **Ultra Thick Material**.

### 3. San Francisco Typography & Dynamic Type Scale
`< 20pt` хэмжээнд **SF Pro Text**, `≥ 20pt` хэмжээнд **SF Pro Display** ашиглаж оптик tracking тохируулна. Тоон үзүүлэлт, цаг, үнэ, хүснэгтийн баганад заавал `font-variant-numeric: tabular-nums` (SwiftUI `.monospacedDigit()`) мөрдөнө.

| Style | Size (pt) | Leading (pt) | Tracking (em) | Хэрэглээ |
| :--- | :--- | :--- | :--- | :--- |
| **Large Title** | 34pt | 41pt | -0.025em | Толгой эвхэгддэг үндсэн гарчиг |
| **Title 1 / 2 / 3** | 28 / 22 / 20pt | 34 / 28 / 25pt | -0.022 / -0.018 / -0.015em | Хэсэг, карт, дэд бүлгийн гарчиг |
| **Headline / Body** | 17pt | 22pt | -0.012 / -0.010em | Тодотгосон мөр / үндсэн текст |
| **Callout / Subheadline** | 16 / 15pt | 21 / 20pt | -0.008 / -0.005em | Нэмэлт тайлбар, мета мэдээлэл |
| **Footnote / Caption 1 / 2** | 13 / 12 / 11pt | 18 / 16 / 13pt | 0.000 / +0.005 / +0.010em | Цаг хугацаа, туслах текст, tab шошго |

### 4. Навигаци, Модаль, Товчны шатлал ба SF Symbols 6
- **Навигаци:** `NavigationStack` (шаталсан, зүүн ирмэгээс шударч буцах), `TabView` (3–5 үндсэн таб, iPadOS/macOS дээр sidebar болон хувирна), `NavigationSplitView` (2–3 баганатай).
- **Модаль:** `.sheet` (`.medium` ба `.large` detents + grabber handle), `.fullScreenCover` (зөвхөн заавал дуусгах эсвэл цуцлах урсгал), Confirmation Dialogs (устгах үйлдэл систем улаан өнгөтэй, давхар баталгаажуулалттай).
- **Dynamic Island (iOS 18+):** Compact (`Leading` 24×24pt, `Trailing` статус), Minimal (олон Live Activity зэрэг ажиллах үед), Expanded (удаан даралтаар 4 бүс: `leading`, `trailing`, `center`, `bottom`), Lock Screen & StandBy.
- **Button Hierarchy (Single Primary CTA Law):** Дэлгэц бүрд зөвхөн НЭГ **Filled** (`.borderedProminent`) үндсэн CTA байна; бусад нь **Tinted**, **Gray**, **Plain** эсвэл **Destructive** байна.
- **SF Symbols 6:** 6,000+ вектор тэмдэгт; `Monochrome`, `Hierarchical`, `Palette`, `Multicolor` горимууд болон `Bounce`, `Scale`, `Pulse`, `Variable Color`, `Replace`, `Breathe`, `Disappear` хөдөлгөөнүүдтэй.

### 5. Apple HIG ба Google Material Design 3 (M3) харьцуулалт
| Хэмжүүр | Apple HIG (2026) | Google Material Design 3 (M3) |
| :--- | :--- | :--- |
| **Үндсэн философи** | Content-First, Deference, Clarity, Depth | Expressive, Adaptive, Personalization (Material You) |
| **Гүн ба өргөлт** | Liquid Glass, Translucency, Dark Mode Z-гэрэлтэлт | Surface Container Tonal Tiers (Lowest -> Highest) |
| **Өнгөний систем** | Semantic System Colors + System Tints | Perceptual **HCT** (Hue, Chroma, Tone) динамик палитр |
| **Типографи** | SF Pro (Display/Text) + New York | Roboto & Roboto Flex (Variable axes) |
| **Touch Target доод хэмжээ** | 44×44pt (iOS), 60×60pt (visionOS), 28×28pt (macOS) | 48×48dp санал болгодог (24×24dp физик доод хязгаар) |
| **Булангийн муруйлт** | Continuous Squircle / Superellipse ($n \approx 4$, `corner-shape: squircle`) | Геометрийн радиус шатлал (0, 4, 8, 12, 16, 28, 9999px) |

### 6. Хатуу инвариант ба NFR шаардлага
- **WCAG 2.2 AA Contrast:** Энгийн текст ≥ 4.5:1, том гарчиг ба график контрол ≥ 3.0:1; зөвхөн өнгөөр төлөв ялгахгүй.
- **Анимаци ба хөдөлгөөн:** 60fps/120fps ProMotion; тасалдуулж болох пүршин муруй (`response: 0.35s`, `dampingRatio: 0.82`) болон `prefers-reduced-motion` дэмжлэг.
- **Safe Area & Zero-Slop:** `env(safe-area-inset-top)` / `env(safe-area-inset-bottom)` хамгаалалт, ерөнхий хиймэл цэнхэр-ягаан градиент болон утгагүй `rounded-full` товчгүй.

## Практикт хэрэглэх нь
- **UI/UX аудит хийх үед:** Шинэ эсвэл одоо байгаа интерфейсийг Apple HIG болон Material 3-ийн зөрчил (давхардсан primary CTA, жижиг touch target, буруу dark mode өнгө, `tabular-nums` дутуу байдал)-аар шалгахад ашиглана.
- **Олон платформ дизайн гаргах үед:** iOS, iPadOS, macOS, visionOS, Android болон Web хувилбаруудад платформ тус бүрийн уугуул навигаци, эргономик (жишээ нь iOS доод 40% эрхий хурууны бүс, visionOS ±30° харааны конус)-ийг хадгалан дизайн систем тодорхойлоход хэрэглэнэ.
- **iOS 18+ тусгай компонент хийхэд:** Dynamic Island, Live Activities, хөвөгч шилэн toolbar, `.medium`/`.large` bottom sheet зэрэг төрөлх мэдрэмжтэй элементүүдийг кодлох болон загварчлах үед мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Design System Architecture]]
- [[Visual UI Auditing & Anti-Slop]]
- [[Tailwind CSS v4 Styling]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\hig\SKILL.md`
