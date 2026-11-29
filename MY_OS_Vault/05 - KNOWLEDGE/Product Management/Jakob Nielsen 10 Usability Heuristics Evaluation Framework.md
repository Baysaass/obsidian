---
type: knowledge
created: 2026-11-28
source: "UI/UX audit reports applying Jakob Nielsen's 10 Usability Heuristics and modern frontend design/accessibility guidelines"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Jakob Nielsen 10 Usability Heuristics Evaluation Framework

## Гол санаа
Jakob Nielsen-ийн 10 Usability Heuristics нь веб болон мобайл интерфэйсийн ашиглахад хялбар байдал (usability), хүртээмж (accessibility), болон хэрэглэгчийн туршлагыг (UX) системтэйгээр аудит хийх стандарт үнэлгээний хүрээ юм. Зарчим бүрийг 0–10 онооны рубрикээр үнэлж, орчин үеийн UI/UX техникийн шалгах хуудастай (audit checklist) хослуулснаар дизайны дутагдлыг эрт илрүүлж, бодитой сайжруулалтын төлөвлөгөө (action items) гаргах боломжтой.

## Дэлгэрэнгүй

### 1. Онооны рубрик ба Нийт үнэлгээний томьёо
Аудит хийхдээ зарчим тус бүрийг 0–10 оноогоор үнэлж, нийт интерфэйсийн чанарыг дундаж оноогоор тооцно:

$$
\text{Overall Score} = \frac{1}{10} \sum_{i=1}^{10} H_i, \quad H_i \in [0, 10]
$$

| Онооны муж | Түвшин | Тайлбар |
| :--- | :--- | :--- |
| **9.0 – 10.0** | Жишиг (Exemplary) | Стандартыг бүрэн хангасан, бичил-интеракц (micro-interactions) болон алдаа сэргээлт өндөр түвшинд |
| **7.0 – 8.9** | Сайн (Good) | Үндсэн шаардлага хангагдсан боловч edge case эсвэл визуал нарийвчлал дээр сайжруулах зүйлтэй |
| **5.0 – 6.9** | Дунд (Needs Work) | Хэрэглэгчийн урсгал тасалдах, тодорхойгүй төлөв эсвэл хүртээмжийн алдаа ажиглагдсан |
| **< 5.0** | Ноцтой (Critical) | Production-д гаргахаас өмнө заавал засах шаардлагатай usability болон функциональ саадтай |

---

### 2. Jakob Nielsen-ийн 10 Зарчмын Аудитын Шалгуур

| # | Зарчим (Heuristic) | Аудитаар шалгах үндсэн шалгуурууд | Сайжруулалтын жишиг шийдэл |
|---|---|---|---|
| **1** | **Visibility of system status**<br>(Системийн төлөвийн харагдах байдал) | Ачааллын төлөв (`isLoading`), нэвтрэх/илгээх явцын заагч, амжилт болон алдааны `Toast` мэдэгдэл, анимэйшн progress bar | Хоосон текст ("Уншиж байна...") харуулахын оронд **Skeleton loader** ашиглах; micro-interactions нэмэх |
| **2** | **Match between system and the real world**<br>(Систем ба бодит ертөнцийн нийцэл) | Домэйн ба бизнесийн оновчтой үг хэллэг, эх хэл дээрх ойлгомжтой шошго, тоо ба мөнгөн дүнгийн локал формат (`toLocaleString('mn-MN')`) | Техникийн дотоод кодын нэршлийг нууж, хэрэглэгчийн өдөр тутмын хэллэгт нийцүүлэх |
| **3** | **User control and freedom**<br>(Хэрэглэгчийн хяналт ба эрх чөлөө) | Хүснэгтийн хуудаслалт (Pagination), нууц үг харах/нуух (`Eye`/`EyeOff`), үйлдэл буцаах (Undo), устгах баталгаажуулалт | Бүх эгзэгтэй устгах/өөрчлөх үйлдэл дээр **Alert Dialog** баталгаажуулалт заавал шаардах |
| **4** | **Consistency and standards**<br>(Тогтвортой байдал ба стандартууд) | Нэгдсэн дизайн систем (`shadcn/ui` / Radix UI), жигд примитивүүд (Button, Input, Badge, Table, Dropdown), тогтвортой spacing (`p-4 md:p-6`) | CSS классын зөрчлийг арилгах (жишээ нь `text-white` ба `text-foreground`-ийг нэг элемент дээр давхардуулахгүй байх) |
| **5** | **Error prevention**<br>(Алдаанаас урьдчилан сэргийлэх) | Хүсэлт явж байх үед товчийг `Disabled` болгож давхар даралтаас хамгаалах, оролтын төрлийг хязгаарлах | Форм дээр сервер рүү илгээхээс өмнө **Inline validation** (`react-hook-form` + `zod`) ажиллуулах |
| **6** | **Recognition rather than recall**<br>(Санах биш таних) | Ойлгомжтой placeholder-ууд, хүснэгтийн тодорхой баганын гарчиг, байнга ил харагдах хайлтын талбар | Нарийн ойлголт болон тооцооллын утгууд дээр hover хийхэд тайлбар харуулах **Tooltips** нэмэх |
| **7** | **Flexibility and efficiency of use**<br>(Уян хатан, үр ашигтай байдал) | Responsive баганын нууцлал (column visibility), хайлтын `300ms` debounce, keyboard navigation (`Enter`, `Space`) | Глобал `window.addEventListener`-ээр дэлгэц даяар сум/товч дарахад дээд хэсэг үсрэхээс сэргийлж, keyboard navigation-ийг зөвхөн идэвхтэй/харагдах хэсэгт хязгаарлах |
| **8** | **Aesthetic and minimalist design**<br>(Гоо зүйн ба минималист дизайн) | Тэнцвэртэй typography (жишээ нь гарчигт Serif, биеийн текстэд Sans-serif), гөлгөр spring/cubic-bezier easing, тогтвортой Light/Dark mode | Хоосон үед энгийн текстийн оронд **Empty state illustration** оруулах; Dark mode-д хэт тас хар биш гүн, зөөлөн суурь өнгө сонгох |
| **9** | **Help users recognize, diagnose, and recover from errors**<br>(Алдааг таних, оношлох, сэргээх) | Хэрэглэгчид ойлгомжтой алдааны шалтгаан ба дараагийн алхам (retry, засах хэсэг рүү үсрэх) | Stack trace эсвэл код бус, шийдлийг заасан тодорхой мессеж ба сэргээх товч өгөх |
| **10** | **Help and documentation**<br>(Тусламж ба баримтжуулалт) | Контекст доторх тусламж, onboarding зөвлөмж, хоосон төлөвийн чиглүүлэгч | Хэрэглэгчийг гацаахгүйгээр тухайн дэлгэц дээр нь хайлттай/товч заавар (Tooltips, FAQ) өгөх |

---

### 3. UI/UX Техникийн Аудитын Шалгах Хуудас (Audit Checklist)

```mermaid
flowchart LR
    A[1. Accessibility & Legibility] --> B[2. Interaction Hygiene]
    B --> C[3. Visual & Motion Craft]
    C --> D[4. Production Readiness]
```

1. **Accessibility & Legibility (Хүртээмж ба Уншигдах байдал)**:
   - CSS `textShadow` гэх мэт шинж чанарын нэгж ба утгын хязгаарыг шалгах (жишээ нь `10 10 40px rgba(..., 10)` гэх мэт `px` нэгж дутсан эсвэл opacity нь `[0, 1]` хязгаараас хэтэрсэн алдааг засах).
   - Theme токены зөрчилгүй байх (`text-white` болон `text-foreground` зэрэг хоёр өөр өнгөний классыг зэрэг бичихгүй).
   - Light/Dark mode-ийг зөвхөн нэвтрэх хуудас төдийгүй бүх dashboard болон дэд хуудсуудад жигд мөрдөх.
2. **Interaction Hygiene (Харилцан үйлчлэлийн цэвэр байдал)**:
   - **Intent Delay**: Mega Menu эсвэл hover цэсийг `onMouseEnter` дээр шууд нээхийн оронд `150–200ms` хүлээлт (intent delay) тавьж санамсаргүй хулгана давуулахад нээгдэх (accidental trigger) төвөгшлийг арилгах.
   - **Scoped Keyboard Listeners**: Carousel болон тусгай компонентийн keyboard event-ийг бүх цонхонд бус, тухайн хэсэг харагдаж эсвэл фокус хийгдсэн үед л ажиллуулах.
   - **Search Debounce**: Хайлтын хүсэлтийг `300ms` debounce-тай болгож серверийн ачаалал болон UI анивчилтыг багасгах.
3. **Visual & Motion Craft (Дизайн ба Хөдөлгөөн)**:
   - Header дээр гүйлгэхэд `backdrop-blur` эффект болон доош гүйлгэхийг чиглүүлэх micro-interactions ашиглах.
   - Хөдөлгөөнд `framer-motion` эсвэл `tw-animate-css` ашиглан жигд easing тохируулах.
4. **Production Readiness (Бодит орчинд бэлэн байдал)**:
   - Коммент болгож хаасан дутуу хэсгүүдийг (`PopupModal`, тооцоолуур, testimonials г.м) production руу гаргахаас өмнө бүрэн цэгцлэх эсвэл хасах.
   - Хуудасны доод хэсэгт буюу Footer-ийн өмнө хэрэглэгчийн дараагийн алхмыг тодорхой болгосон **Call to Action (CTA)** заавал байрлуулах.

## Практикт хэрэглэх нь
- **Release-ийн өмнөх UX чанарын хаалт (Quality Gate)**: Шинэ веб эсвэл dashboard аппликейшнийг production-д гаргахын өмнө 10 зарчим бүрээр оноо өгч, 8-аас доош үнэлгээтэй хэсгүүдийг backlog-ийн нэн тэргүүний даалгавар болгон засна.
- **Дизайн болон Frontend кодын хосолсон аудит**: Зөвхөн Figma макет бус, бодит эх код доторх CSS токены зөрчил, `window` event listener-ийн хамрах хүрээ, form validation, болон skeleton/empty state-ийн хэрэгжилтийг хамтад нь шалгахад ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[UX Sitemap, Information Architecture & User Journey Mapping]]
- [[Minimalist Mobile Claim & FNOL UX Pattern (LKF Benchmark)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\19ebdbf5-e0d0-40bb-b0fa-2aba9ba6e6f3\ui_audit_report.md`
- `C:\Users\uskhu\.gemini\antigravity-ide\brain\fe987930-99c0-4ab7-a502-54479086740a\ui_ux_report.md`
