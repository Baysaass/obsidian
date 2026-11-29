---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/modern-css-native-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Modern CSS Native Expert

## Гол санаа
**Modern CSS Native Expert** нь хүнд JavaScript сангуудыг (Popper.js, Floating UI гэх мэт) хөтөчийн өөрийнх нь цэвэр native боломжуудаар орлуулах 2026 оны орчин үеийн **Native CSS** стандарт ба хэрэгжүүлэлтийн гарын авлага юм. Үүнд tooltip, popover байрлуулах **CSS Anchor Positioning API**, top-layer элементүүдийг (`<dialog>`, `popover`) жигд анимэйшнээр нээж хаах **`@starting-style`**, **View Transitions API Level 2**, бүрэлдэхүүний түвшний **Container Queries (`@container`)**, болон хамаарлын **`:has()`** селектор зэрэг орно.

## Дэлгэрэнгүй

### 1. Үндсэн 5 чадвар (Key Capabilities)
1. **CSS Anchor Positioning**: `anchor-name` болон `position-anchor` ашиглан JS сан шаардахгүйгээр tooltip, цэс, popover-ийг уяж, дэлгэцийн ирмэгт тулахад `position-try-fallbacks`-аар автоматаар эргүүлнэ.
2. **Smooth Top-Layer Transitions**: `<dialog>` болон `[popover]` элементүүдийг `display: none`-оос харагдах төлөв рүү шилжихэд `@starting-style` болон `transition-behavior: allow-discrete` ашиглан жигд анимэйшн хийнэ.
3. **Container Queries (`@container`)**: Дэлгэцийн өргөнөөс бус эцэг контейнерийн хэмжээнээс хамаарч хариу үйлдэл үзүүлэх (responsive) бүрэлдэхүүн бүтээнэ.
4. **Relational `:has()` Selector**: JS/React-ийн нэмэлт төлөвгүйгээр доторх хүү элементийн төлөвөөс хамааран эцэг эсвэл зэргэлдээ элементийг загварчилна.
5. **Native CSS Nesting & `@layer`**: Нэмэлт build шаардахгүйгээр цэвэр, дарааллын тэргүүлэх түвшинтэй (cascade priority) загвар бичнэ.

### 2. Бүтээгдэхүүний жишээ жорууд (Implementation Recipes)

#### Recipe 1: JS-гүй Native Anchor Positioning
```css
.anchor-trigger {
  anchor-name: --my-dropdown-anchor;
}

.dropdown-menu {
  position: fixed;
  position-anchor: --my-dropdown-anchor;
  top: anchor(bottom);
  left: anchor(left);
  margin-top: 8px;
  position-try-fallbacks: flip-block;
}
```

#### Recipe 2: `@starting-style` ашигласан `<dialog>` ба `::backdrop` анимэйшн
```css
dialog {
  opacity: 0;
  transform: scale(0.95) translateY(10px);
  transition: opacity 0.25s ease-out, transform 0.25s ease-out, display 0.25s allow-discrete;
}
dialog[open] {
  opacity: 1;
  transform: scale(1) translateY(0);
}
@starting-style {
  dialog[open] {
    opacity: 0;
    transform: scale(0.95) translateY(10px);
  }
}
dialog::backdrop {
  background-color: rgb(0 0 0 / 0%);
  transition: background-color 0.25s ease-out, display 0.25s allow-discrete;
}
dialog[open]::backdrop {
  background-color: rgb(0 0 0 / 50%);
}
```

#### Recipe 5: Material Design 3 (M3) Top-Layer Overlay
M3 загварын modal dialog дээр M3 Emphasized Decelerate Easing (`cubic-bezier(0.05, 0.7, 0.1, 1.0)`) болон M3 токенуудыг (`--md-sys-shape-corner-extra-large`, `--md-sys-color-surface-container-high`, `--md-sys-elevation-level3`) ашиглан `0.4s` хугацаатай `display 0.4s allow-discrete` шилжилт, мөн `rgb(0 0 0 / 32%)` M3 Scrim дэвсгэр тохируулна.

### 3. Хэрэгжүүлэлтийн шалгах хуудас ба NFR
- Popper, Floating UI зэрэг JS байршуулах сангуудыг `anchor-name` / `position-anchor`-оор солих.
- Top-layer шилжилтэд `@starting-style` болон `transition-behavior: allow-discrete` ашиглах.
- `modern-web-guidance` (`npx -y modern-web-guidance@latest search "<query>"`) ашиглан стандартыг шалгах.
- **NFR ба Anti-Slop шалгуур**: `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`, 1px хурц хүрээ, 3 түвшний radius (`6px`/`8px`/`12px`), `tabular-nums`, 5 төлөвт интерактив гэрээ. Баталгаажуулалтыг `vibes visual-audit`, `vibes verify-gate`, `node scripts/check-anti-slop.js --strict` командаар гүйцэтгэнэ.

## Практикт хэрэглэх нь
- Веб интерфэйсийн tooltip, dropdown цэс, modal dialog, bottom sheet зэргийг илүүц JavaScript болон polyfill-гүйгээр хурдан, тогтвортой бүтээх үед ашиглана.
- Tailwind v4 `@theme` эсвэл React 19 / Next.js 16 бүтэцтэй хослуулан zero-slop, хөнгөн, хөтөчийн уугуул (native) UI шилжилт хийхэд хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Design System Architect]]
- [[Tailwind Expert]]
- [[Visual UI Auditor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\modern-css-native-expert\SKILL.md`
