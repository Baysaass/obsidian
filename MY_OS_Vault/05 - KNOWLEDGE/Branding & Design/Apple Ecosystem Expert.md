---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/apple-ecosystem-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Apple Ecosystem Expert

## Гол санаа
Apple Ecosystem Expert нь iOS 18+, iPadOS 18+, macOS 15 Sequoia, visionOS 2+ болон Safari WebKit орчинд зориулсан веб болон эрлийз аппликейшнуудыг Apple Human Interface Guidelines (HIG) стандартад бүрэн нийцүүлэн хөгжүүлэх инженерийн удирдамж юм. Safari WebKit нь `100vh` хэмжээсээр доод талын товчийг халхлах, 16px-ээс жижиг оролтын талбарт хуудсыг автоматаар томруулах (*auto-zoom*), мөн Dynamic Island болон Home Indicator хэсэгтэй давхцах зэрэг өвөрмөц зан төлөвтэй тул үүнийг кодын түвшинд хатуу дүрмээр (*invariants*) хамгаалах шаардлагатай. Ингэснээр 60/120fps ProMotion хөдөлгөөн, layout shift-гүй дүрслэл (CLS $\le 0.01$), мөн App Store Guideline 5.1.1(v)-ийн хууль эрх зүйн шаардлагыг нэгэн зэрэг хангана.

## Дэлгэрэнгүй

### 1. Safari WebKit ба iOS нийцтэй байдлын стандартууд (*Compatibility Invariants*)

| Боломж / Зан төлөв | Safari WebKit-ийн онцлог гажуудал | 2026 үйлдвэрлэлийн стандарт |
|---|---|---|
| **Viewport Height** | `100vh` нь эвхэгддэг URL мөрийн арын хэсгийг оруулж тооцдог тул доод CTA тайрагдана | Интерактив shell-д `100dvh`, modal overlay-д `100svh` ашиглана |
| **Input Auto-Zoom** | `<input>` font-size `< 16px` үед Safari хуудсыг хүчээр томруулдаг | Гар утасны breakpoint дээр `font-size: max(16px, 1rem)` заавал тавина |
| **Dynamic Island & Notch** | Ирмэгээс ирмэгт (*edge-to-edge*) загвар мэдрэгч болон Home Indicator-тэй давхцана | `viewport-fit=cover` + `env(safe-area-inset-top)` / `env(safe-area-inset-bottom)` |
| **Overscroll & Rubber-Band** | Бүхэл хуудасны суналт тогтмол sheet эсвэл доод мөрийг эвддэг | Root дээр `overscroll-behavior-y: none`, дотоод scrollview дээр натив bounce ашиглана |
| **Touch Target Size** | Жижиг холбоос нь Retina дэлгэц дээр буруу дарагдалт үүсгэдэг | Хамгийн багадаа `44×44pt` (`min-height: 44px; min-width: 44px`) байлгана |
| **Web Push (APNs)** | Home Screen суулгалт (`display: standalone`) ба хэрэглэгчийн үйлдэл шаарддаг | `Notification.requestPermission()`-ийг зөвхөн хэрэглэгчийн шууд даралт (*user gesture*) дотор дуудна |
| **Universal Links & Passkeys** | Redirect-гүй баталгаажсан домэйн холболт шаарддаг | `/.well-known/apple-app-site-association`-ийг `application/json` MIME ба HTTP 200-оор өгнө |

### 2. Apple HIG дизайн токенууд ба Liquid Glass архитектур
- **Типографи ба Тоонууд:** `-apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display"` фонт стек болон бүх тоо, үнэ, цагийн хэмжигч дээр `font-variant-numeric: tabular-nums` хэрэглэнэ.
- **Семантик өнгө ба Dark Mode:** Light горимд `--apple-bg-primary: #FFFFFF`, `--apple-bg-secondary: #F2F2F7`, `--apple-blue: #007AFF`, `--apple-red: #FF3B30`; Dark горимд `#000000` canvas, `#1C1C1E` elevated card, `#2C2C2E` elevated sheet, `#0A84FF` / `#FF453A` vibrant tints ашиглана.
- **Continuous Squircle Radii:** `8px` (`sm`), `12px` (`md`), `16px` (`lg`), `22px` (`xl`), `9999px` (`full`).
- **Apple Liquid Glass материал:**
  ```css
  .apple-liquid-glass {
    background: rgba(255, 255, 255, 0.75);
    backdrop-filter: blur(20px) saturate(180%);
    -webkit-backdrop-filter: blur(20px) saturate(180%);
    border: 1px solid rgba(255, 255, 255, 0.25);
  }
  ```
- **iPadOS & macOS Pointer Hover:** `@media (hover: hover) and (pointer: fine)` ашиглан зөвхөн хулгана/trackpad-тай орчинд hover эффект идэвхжүүлж, iOS touch төхөөрөмжид sticky hover үүсэхээс сэргийлнэ.

### 3. Dynamic Island ба Standalone PWA илрүүлэлт
- **Dynamic Island төлөвүүд:** Compact (pill, `height: 37px`, `border-radius: 19px`, `role="status"`, `aria-live="polite"`) болон Expanded (`border-radius: 38px`, progress bar + `44×44pt` товчлуур) хэлбэрүүдийг `--safe-top`-той уялдуулан байрлуулна.
- **Apple орчин илрүүлэлт (TypeScript):** iPadOS-ийг `navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1`-ээр, Standalone PWA-г `(display-mode: standalone)` эсвэл `navigator.standalone`-аар шалгаад iOS дээр зөвхөн standalone горимд APNs Web Push идэвхжүүлнэ.

### 4. Хатуу хязгаарлалт ба NFR шаардлагууд
- **44×44pt Touch Target Floor:** Бүх товчлуур, навигаци, оролтын талбарын hitbox доод тал нь $44\times 44\text{pt}$.
- **App Store Guideline 5.1.1(v) хууль эрх зүйн шаардлага:** Апп доторх бүртгэл болон өгөгдөл устгах ажиллагаатай урсгал (`/delete-account` эсвэл `/data-deletion`), мөн `/privacy` болон `/terms` хуудаснууд заавал ажилладаг байна.
- **Гүйцэтгэл ба Хүртээмж:** ProMotion 60fps/120fps гацаагүй шилжилт, Safari URL мөр нуугдах/гарч ирэхэд CLS $\le 0.01$, WCAG 2.2 AA контраст мөрдөнө.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** iOS/iPadOS Safari дээр UI буруу харагдах (`100vh` тайрагдах, input zoom хийгдэх), Apple HIG дизайн систем ба Liquid Glass/Dynamic Island загвар нэвтрүүлэх, iOS Standalone PWA болон Web Push (APNs) холбох, эсвэл App Store-ийн шалгалтад бэлтгэх үед ашиглана.
- **Шалгах хуудас:** Бүтээгдэхүүн гаргахын өмнө `100dvh`, `max(16px, 1rem)`, `env(safe-area-inset-*)`, `44×44pt`, `tabular-nums`, `apple-app-site-association` MIME төрөл болон `/delete-account`, `/privacy`, `/terms` холбоосуудыг заавал баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Human Interface Guidelines (HIG)]]
- [[Design System Architect]]
- [[Modern CSS Native Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\apple-ecosystem-expert\SKILL.md`
