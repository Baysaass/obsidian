---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-implement-motion)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Implement Motion

## Гол санаа
Энэхүү ур чадвар нь Figma дээрх хөдөлгөөн ба шилжилтийг (motion & animations) бодит аппликейшны код руу (`motion.dev`, CSS `@keyframes`, эсвэл SwiftUI гэх мэт стект тохирсон сан) нарийвчлалтай хөрвүүлэх стандарт аргачлалыг тодорхойлдог. Үүний цөм нь статик бүтцийг (`get_design_context`) ба хөдөлгөөний өгөгдлийн эх сурвалжийг (`get_motion_context`) node ID-аар холбож, нэгтгэн хэрэгжүүлэх явдал юм. Ингэснээр дизайны хугацаа, easing, `transformOrigin` болон координатын уялдаа алдагдахгүйгээр продакшнд бэлэн анимаци бүтээгддэг.

## Дэлгэрэнгүй
### Хоёр хэрэгслийн ялгаа ба уялдаа
| Хэрэгсэл | Үүрэг | Гол гаралт |
|---|---|---|
| `get_design_context` | Статик бүтэц ба байршлын эх сурвалж | Layout, sizing, assets, styling, Code Connect, screenshot, хөдөлгөөний байрлалын маркер (`data-node-id`, `data-motion-keys`, `data-motion-wrapper-for`, `data-motion-transform-template`) |
| `get_motion_context` | Хөдөлгөөний өгөгдлийн үнэний эх сурвалж (`recursive: true` үед 500 хүртэл node) | `codeSnippets` (CSS `@keyframes` + motion.dev), `textAnimations`, `keyframeBindings`, `motionSummary`, `fallbackNodeId`, `timelineCohorts` |

### Ажлын дараалал (Workflow)
1. **Статик бүтэц баталгаажуулах**: `get_design_context(fileKey, nodeId)` дуудаж DOM бүтэц, класс, ассет болон `data-node-id` зангууг авна.
2. **Хөдөлгөөний өгөгдөл татах**: `get_motion_context(fileKey, nodeId, recursive=true)` дуудна.
   - `codeSnippets`: Шууд ашиглах бэлэн CSS эсвэл motion.dev код (fallback track-аас дахин үүсгэхийг хориглоно).
   - `textAnimations`: Текстийн бүлэглэсэн анимаци (`derivedTimingInfo` ашиглан `startMs + orderPosition * staggerStepMs` эхлэх хугацаа, `groupDurationMs` үргэлжлэх хугацааг тооцно; `startMs` дотор `delayMs` аль хэдийн орсон тул давхар нэмэхгүй).
   - `keyframeBindings` ба `motionSummary`: Зөвхөн хоёр snippet формат хоёулаа байхгүй үед ашиглагдах нөөц өгөгдөл.
   - `timelineCohorts`: Дундын lifecycle хуваалцах node-уудын жагсаалт (`{ rootNodeId, durationMs, loopMode: 'once' | 'loop' | 'boomerang', memberNodeIds[] }`).
3. **Нэгтгэл ба ID тааруулалт**:
   - Эхлээд яг таарах `nodeId` / `data-node-id`-аар холбоно. Зөвхөн яг таарах ID олдохгүй үед `fallbackNodeId`-г ашиглана (жишээ нь component-ын доторх хүүхэд node-уудад backing component ID байдаг, харин root instance дээр instance тус бүр ялгаатай хөдөлгөөнтэй байж болох тул exact ID ялна).
   - Хэрэв элемент энгийн (`div`, `p`, `span`) байвал `motion.{tag}` болгон хувиргах эсвэл wrapper нэмнэ.
   - `display: contents` бүхий статик бүлгийг хэвээр хадгална; харин бүлэг өөрөө хөдөлж байгаа бол бодит positioned wrapper-ээр солино.
   - SVG path анимаци (`PATH_TRIM`, `motion.path`, `stroke-dasharray`) бол `<img>` биш жинхэнэ `<svg>` ба `<path>`-г inline оруулж `pathLength="1"` ашиглана.
4. **Interleaved transforms зохицуулалт**:
   - Статик болон хөдөлгөөнт transform давхцах үед `wrapper (data-motion-wrapper-for) > static-transform div > inner (data-node-id)` бүтцийг задлахгүйгээр хадгална.
   - `get_motion_context` нь абсолют утга өгдөг тул статик эргүүлэлт (`rotate-45` гэх мэт) дээр давхардуулахгүйн тулд offset (`absolute - staticBase`) тооцно.
   - Tailwind-ийн `-translate-x-1/2` зэрэг байршлын transform-г Motion.dev-ийн `transform`-тай нэг элемент дээр холихгүй.

### Чухал дүрмүүд (Critical Rules)
- **Утгыг хүндэтгэх**: `codeSnippets` дахь timing, easing, keyframe утга болон элемент бүрийн `transformOrigin`-г яг хэвээр хадгална.
- **Одоо байгаа стект нийцүүлэх**: Framer Motion, React Spring, GSAP, anime.js ашиглаж байгаа бол түүнд тохируулна; үгүй бол React дээр `motion/react`, энгийн веб дээр CSS `@keyframes`, SwiftUI дээр CSS snippet-ээс `.animation(...)` руу хөрвүүлнэ.
- **Хүртээмж**: `@media (prefers-reduced-motion: reduce)` нөхцөлийг заавал дэмжинэ.
- **Нэгээс олон элемент дээр давтахгүй байх (DRY)**: Ижил хөдөлгөөнтэй олон элементийг copy-paste хийхгүйгээр `variants` эсвэл дахин ашиглах компонент болгон ерөнхийлнө.
- **Хөдөлгөөн зохиохгүй байх**: Өгөгдөлд байхгүй бол элементийг статик хэвээр үлдээнэ.
- **Ассет татах**: Түр зуурын `/api/mcp/asset/...` URL-г шууд коддоо үлдээхгүй, `curl -L`-ээр татаж дотоод файл эсвэл inline SVG хэлбэрээр ашиглана.

## Практикт хэрэглэх нь
- Хэрэглэгч Figma дизайнаас анимаци, шилжилт хэрэгжүүлэхийг хүсэх үед ("implement this motion", "animate this component").
- `get_design_context`-ийн гаралт дээр хөдөлгөөний маркер (`data-motion-*`) эсвэл `get_motion_context` дуудах заавар ирсэн үед.
- Анхаарах хязгаар: Figma дотор шууд анимаци үүсгэх/засах бол энэ ур чадварыг биш [[Figma MCP Design Manipulation (use_figma)]] ур чадварыг ашиглана. Олон node-д багцаар хэрэгжүүлэхийн өмнө заавал нэг анимацийг эхнээс нь дуустал шалгаж баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma MCP Design Manipulation (use_figma)]]
- [[Figma SwiftUI]]
- [[Figma Shaders]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-implement-motion\SKILL.md`
