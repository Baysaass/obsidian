---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/multimodal-spatial-video-cloner)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Multimodal Spatial Video Cloner

## Гол санаа
Статик Figma загвар эсвэл дэлгэцийн зураг нь интерфэйсийн зөвхөн тайван төлөвийг ($t = 0$) л харуулдаг бөгөөд хурдатгалын муруй, пүршний физик (spatial springs), дохио зангааны эсэргүүцэл, динамик байрлалын шилжилтийг орхигдуулдаг. `Multimodal Spatial Video Cloner` нь **60fps MP4/WebM** дэлгэцийн бичлэгээс кадр таслах, optical flow тооцоолох, унтрах гармоник хэлбэлзлийн тэгшитгэлээр пүршний параметрүүдийг тааруулах замаар **React 19 + Tailwind CSS v4 + Framer Motion 12+** кодыг 1:1 нарийвчлалтайгаар буцаан бүтээдэг.

## Дэлгэрэнгүй

### Video-to-Code нийлэгжилтийн 5 шатлалт бүтэц
1. **Raw Screen Recording / Walkthrough**: 60fps MP4 / WebM форматын видео бичлэг оруулах.
2. **Keyframe Slicing & Optical Flow** (FFmpeg / OpenCV / Canvas):
   - Байрлалын гол кадрууд (`Rest State -> In-Flight -> Final State`).
   - Хурдны векторын хяналт: хугацаанаас хамаарсан шилжилт $x(t)$.
3. **Harmonic Spring Parameter Fitting**: Бичлэг дээрх хөдөлгөөнийг унтрах гармоник хэлбэлзэгчийн (damped harmonic oscillator) загварт тааруулах:
   $$m \frac{d^2 x}{dt^2} + c \frac{dx}{dt} + k x = 0$$
   $$\ddot{x} + 2\zeta\omega_0\dot{x} + \omega_0^2 x = 0$$
   - **Stiffness ($k$)**: Зорилтот цэг рүү татах хүч (хурдан шаламгай UI-д $200 - 500$).
   - **Damping Ratio ($\zeta$)**: Хэт савлагааг (overshoot) дарах коэффициент ($\zeta = 1.0$ бол critically damped, $\zeta < 1.0$ бол байгалийн зөөлөн ойлттой).
   - **Mass ($m$)**: Контейнерийн харагдах хүндийн жин.
   - Хэрэв гол кадрууд 3-аас цөөн (`keyframes.length < 3`) байвал анхдагч Apple-түвшний пүршний утга (`stiffness: 380`, `damping: 30`, `mass: 0.9`, `dampingRatio: 0.85`, `estimatedDurationMs: 400`) ашиглана.
4. **Design Token Extraction**: OKLCH өнгө, зай хэмжээний тор (spacing grid), булангийн радиус (`border-radius`) ялгах.
5. **Synthesis**: React 19 + Tailwind v4 + Framer Motion 12+ код болгон нийлэгжүүлэх.

### Видеоноос хөдөлгөөн буулгах 4 үндсэн дүрэм
1. **60fps Frame Ingestion**: Хөдөлгөөний өчүүхэн саатал болон хурдатгалын нугалаасыг (inflection points) барихын тулд өндөр кадрын хурдаар шинжилнэ.
2. **Tabular Numerals Preservation**: Бичлэг дээрх гүйдэг тоолуур болон ханшийн тоонуудыг заавал `tabular-nums`-аар зураглана.
3. **Pillar 7 Sanitation**: Эх видеонд AI-ийн хэвшмэл хэв маяг (жишээ нь тэгш өнцөгт карт дээр pill button ашигласан) байвал автоматаар цэвэр `rounded-xl` гадаргуу ба `1px` хүрээ болгон засварлана.
4. **Accessible Reduced-Motion Support**: Үүсгэсэн бүх хөдөлгөөнт компонент Framer Motion-ий `useReducedMotion()` hook-ийг ашиглаж, шаардлагатай үед шуурхай opacity crossfade руу шилждэг байна.

### Чанар ба гүйцэтгэлийн шаардлага (NFR)
- **Spring Parameter Extraction Accuracy**: Stiffness болон damping тааруулалтын нарийвчлал $\ge 95\%$.
- **Runtime Frame Rate Fluidity**: Тогтмол 60fps / 120fps hardware-accelerated анимаци.
- **Reduced Motion Compliance**: WCAG 2.2 AA хөдөлгөөний мэдрэмжийн удирдамжид 100% нийцэх.
- **Уялдах чадварууд**: `svg-animation-motion-expert`, `tailwind-expert`, `senior-frontend`, `design-system-architect`, `modern-css-native-expert`, `visual-ui-auditor`, `anti-slop`, `screenshot-to-code-expert`, `website-design-cloner`.

## Практикт хэрэглэх нь
- Жишиг аппликейшний дэлгэцийн бичлэг эсвэл интерактив прототипээс микро-интеракц, шилжилтийн физикийг яг ижилхэн мэдрэмжтэйгээр код руу буулгах үед.
- Ерөнхий `ease-in-out` таймерын оронд бодит пүршний физикт (`stiffness`, `damping`, `mass`) суурилсан Framer Motion анимаци угсрах үед.
- Motion дизайнаас код руу шилжихдээ WCAG 2.2 `useReducedMotion()`, `tabular-nums`, болон цэвэр UI токен стандартыг автоматаар хадгалах шаардлагатай үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[SVG Animation Motion Expert]]
- [[Visual UI Auditor]]
- [[Design System Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\multimodal-spatial-video-cloner\SKILL.md`
