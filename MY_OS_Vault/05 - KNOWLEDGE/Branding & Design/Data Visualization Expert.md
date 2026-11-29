---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/data-visualization-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Data Visualization Expert

## Гол санаа
`data-visualization-expert` нь үйлдвэрлэлийн түвшний аналитик дашбоард, бодит цагийн график, мөн техникийн ойлголтыг биет механик загвараар тайлбарладаг интерактив изометрик диаграмм бүтээх цогц стандарт юм. Энэ нь өгөгдлийн хэмжээнээс хамаарч SVG/Canvas хөдөлгүүрийг зөв сонгох, тоон үзүүлэлтийн хөдөлгөөн сарнихаас сэргийлсэн `tabular-nums` болон шингэн (fluid) хэмжээсийг мөрдөхийг шаарддаг. Мөн хиймэл хоосон график (AI slop)-аас татгалзаж, WCAG 2.2 AA хүртээмж болон шинжлэх ухааны бодит математик загвартай уялдсан дүрслэлийг эрхэмлэдэг.

## Дэлгэрэнгүй

### 1. Графикийн сан сонгох хөтөч (Library Selection Guide)
| Сан (Library) | Фрэймворк | Render хөдөлгүүр | Өөрчлөх боломж | Сурах муруй | Хамгийн тохиромжтой хэрэглээ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **D3.js v7** | Agnostic | SVG/Canvas | ★★★★★ | Өндөр | Өвөрмөц, нарийн шинжлэх ухааны дүрслэл |
| **Recharts** | React | SVG | ★★★★ | Бага | Стандарт React SaaS графикууд |
| **Nivo** | React | SVG/Canvas | ★★★★★ | Дунд | Анимацтай, уран сайхны графикууд |
| **Tremor** | React | SVG (Recharts) | ★★★ | Маш бага | Хурдан MVP дашбоард, KPI картууд |
| **Chart.js 4** | Agnostic | Canvas | ★★★ | Бага | Хөнгөн, энгийн графикууд |
| **Apache ECharts** | Agnostic | Canvas/SVG | ★★★★★ | Дунд | Маш их өгөгдөлтэй, интерактив, санхүүгийн график |

- **Ерөнхий зөвлөмж**: Хурдан дашбоард прототипт **Tremor**, стандарт React графикт **Recharts**, харин онцгой захиалгат дүрслэлд л **D3.js** ашиглана.

### 2. Их өгөгдлийн оновчлол ба Бодит цагийн шинэчлэл
- **Real-Time Streaming**: `EventSource` (SSE) ашиглан `/api/metrics/stream`-ээс өгөгдөл хүлээн авч сүүлийн 60 цэгийг (`prev.slice(-60)`) хадгалан шинэчилнэ.
- **>5,000 цэгийн дүрэм**: 5,000-аас дээш өгөгдлийн цэгийг тус бүрд нь SVG DOM зангилаа болгон зурахгүй; сервер талд LTTB зэргээр 500–1,000 цэг рүү бууруулах (downsampling), цонхолсон дүрслэл (windowed rendering), debounce хийсэн zoom/pan, эсвэл **Canvas/WebGL** (ECharts, Chart.js, Three.js) ашиглана.
- **3D орон зайн дүрслэл**: Эзлэхүүн, анатоми, гео-орон зайн өгөгдөлд **Grounded Truth Protocol** (*Scientific Claim → Mathematical Model → Rendered Result*) баримталж, масштаб болон нэгжийг ил тод харуулна.

### 3. Физик Изометрик Анатомийн Протокол ("The Object Is The Explanation")
Техникийн механизм (жишээ нь Token-Bucket Rate Limiter, Memoization Lock, GPU Multiplexer)-ийг энгийн дөрвөлжин хайрцаг, сумаар зурахын оронд биет механик төхөөрөмжөөр дүрсэлнэ:
1. **Чимээгүй утсан хүрээ биш, хатуу биет (4-Tones)**: 30° изометрик проекц (`cos(π/6)`, `sin(π/6)`), painter's order дараалал, 4 өнгийн гэрэлтүүлэг (`lo`, `mid`, `hi`, болон цорын ганц хөдөлж буй цэгийг тодруулах `lit`).
2. **40+ эд ангийн дүрэм**: Base, Structure, Mechanism, Controls, Subject гэсэн 5 бүлэгт хуваагдсан бодит зориулалттай хэсгүүд.
3. **"Lines Resolve" инвариант**: Бүх зураас, хэмжигч шугам нь өөр зураас, хүрээ, эсвэл боолт/гагнуурын цэг дээр төгсөнө (агаарт хөвсөн шошго хориотой).
4. **Framed Card гэрээ**: Зүүн дээд талд `Fig n` (monospace), баруун дээд талд гарчиг, зүүн доод талд заавар, баруун доод талд `tabular-nums` амьд тоон үзүүлэлт.
5. **Зөөлөн хөдөлгөөн & Hybrid WebGL**: `requestAnimationFrame` дээр демпфертэй хөдөлгөөн хийж, `prefers-reduced-motion`-ийг хүндэтгэнэ.

### 4. Дашбоардын бүтэц ба Хатуу дүрмүүд (Hard Guardrails)
- **Layout**: `KPI Row → Charts → Tables` дараалал, глобал шүүлтүүрийн хажуу самбар (Filter Sidebar), drill-down навигац, CSV/PNG/PDF экспорт.
- **Tabular Numerals**: Бүх tooltip, тэнхлэгийн шошго, KPI тоолуур дээр `tabular-nums` заавал ашиглаж тоо солигдох үеийн савалгааг (layout shift) арилгана.
- **Fluid Responsive Scaling**: `ResponsiveContainer width="100%"` эсвэл SVG `viewBox` ашиглана; мобайл дэлгэц хэтрүүлэх тогтмол пиксель өргөн (`width={1200}`) хориотой.
- **WCAG 2.2 AA Хүртээмж**: График бүрд ойлгомжтой `aria-label` болон текстэн хураангуй эсвэл далд өгөгдлийн хүснэгт (data table fallback) дагалдана.
- **NFR ба Anti-Slop**: LCP < 1.8s, INP < 100ms, CLS < 0.05, 1px тод хүрээ (6px/8px/12px radius), 5-state интерактив гэрээ. Шалгалт: `vibes verify-gate`, `node scripts/check-anti-slop.js --strict`.

## Практикт хэрэглэх нь
- Админ панел, SaaS аналитик дашбоард, санхүүгийн үзүүлэлтийн самбар бүтээхдээ өгөгдлийн цэгийн тоо (>5,000 эсэх) болон фрэймворкоос хамааран Tremor, Recharts, ECharts эсвэл D3.js-ийг зөв сонгож хэрэглэнэ.
- Бодит цагийн SSE/WebSocket телеметр дэлгэц дээр тоонууд чичирч хөдлөхгүйн тулд `tabular-nums`, мөн дэлгэцийн хэмжээнд дасан зохицох `ResponsiveContainer` / `viewBox`-ийг анхнаас нь суулгана.
- Алгоритм эсвэл системийн ажиллагааг тайлбарлах техникийн танилцуулга, боловсролын UI хийх үед ердийн блок-схемийн оронд 30° изометрик механик загварыг ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Data Telemetry Expert]]
- [[Design System Architect]]
- [[Web 3D Graphics Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\data-visualization-expert\SKILL.md`
