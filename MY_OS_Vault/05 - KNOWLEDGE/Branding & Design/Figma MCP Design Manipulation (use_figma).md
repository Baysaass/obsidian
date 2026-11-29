---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-use)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma MCP Design Manipulation (use_figma)

## Гол санаа
`figma-use` нь `use_figma` MCP хэрэгслээр дамжуулан Figma файлын контекст дотор Plugin API-ийн JavaScript код ажиллуулж node үүсгэх, засах, устгах, variable/token тохируулах, компонент угсрах болон бүтцийг программчлан шалгах заавал мөрдөх суурь гэрээ юм. Энэ ур чадварыг ачаалалгүйгээр `use_figma`-г дуудах нь фонт ачаалагдаагүй алдаа, хуудас солих гацаа, sizing enum-ийн зөрчил болон хэт том JSON хариу зэрэг засахад төвөгтэй алдаануудад хүргэдэг.

## Дэлгэрэнгүй
### Хамтрагч ур чадварууд ба Сеанс
- **Ажиллах дараалал**: Боломжтой үед эхлээд `create_session(fileKey, description)` дуудаж, буцаасан `sessionId`-г бүх дуудалтдаа дамжуулна. `use_figma`-ийн `skillNames` параметрт `figma-use` (MCP resource бол `resource:figma-use`) заавал бичнэ.
- **Харагдахуйц дизайн өөрчлөлт**: Өнгө/хэмжээ засах эсвэл дэлгэц угсрах аливаа mutating дуудалтын өмнө `figma-generate-design`-г хамт ачаална.
- **Дахин ашиглах сан (Library)**: Гол бүтээгдэхүүн нь component, variant set, variable collection бол `figma-generate-library`-г ачаална (3D хувиргалт хийх бол `figma-3d-transforms`).

### Чухал дүрмүүд (Critical Rules)
| Сэдэв | Хатуу дүрэм |
|---|---|
| **Гаралт ба Асинхрон** | Top-level `await` ба `return` ашиглана (async IIFE, `figma.closePlugin()`, `figma.notify()` хориотой; `console.log()` буцахгүй). Бүх үүсгэсэн/зассан node ID-г `return` хийнэ (дуудалт хооронд санах ой хадгалагдахгүй тул ID-г string literal-аар дамжуулна). Бүх Promise-г заавал `await` хийнэ. |
| **Өнгө ба Fills** | Өнгө `0–1` хязгаарт (`{r, g, b}` — `a` талбаргүй, тунгалаг байдал нь paint дээр `opacity`). `fills`/`strokes` нь read-only тул хуулж, өөрчлөөд дахин онооно. `setBoundVariableForPaint` нь шинэ paint буцаана. |
| **Текст (Canonical Recipe)** | Засахын өмнө заавал фонт ачаална (`loadFontAsync` → `await` → өөрчлөх → ID буцаах). Одоо байгаа текстэд `getStyledTextSegments(['fontName'])` ашиглаж, баталгаажаагүй бол `listAvailableFontsAsync()`-аар шалгана. `lineHeight`/`letterSpacing` нь `{unit, value}` авна. |
| **Хуудас (Page Rules)** | Хуудас солихдоо `await figma.setCurrentPageAsync(page)` ашиглана (`figma.currentPage = page` унана). Дуудалт бүрийн эхэнд эхний хуудас руу reset хийгддэг. **Нэг скрипт дотор хамгийн ихдээ 1 удаа** хуудас солино; олон хуудас бол эхлээд ID-уудыг аваад дараагийн ээлжид нэг мессежээр N зэрэгцээ `use_figma` дуудалт илгээнэ. |
| **Layout ба Sizing** | Холбоотой хүүхдүүдэд `figma.createAutoLayout()` ашиглана; page-level node-г `(0,0)`-ээс зайдуу байрлуулна. `layoutSizingHorizontal`/`Vertical` (`'FIXED' \| 'HUG' \| 'FILL'`) болон фреймийн `*AxisSizingMode` (`'FIXED' \| 'AUTO'`) хоёрыг холихгүй. Эхлээд auto-layout эцэгт `appendChild` хийсний дараа `HUG`/`FILL` өгнө; `resize()`-г sizing mode тохируулахаас өмнө дуудна. Wrapping text-д `textAutoResize = 'HEIGHT'` + тодорхой `FIXED` өргөн өгнө. |
| **Хамгаалалт ба Хэмжээ** | `node.type` эсвэл `"characters" in node`-оор шалгана. `node.description`-г зөвхөн `COMPONENT`/`COMPONENT_SET` дээр бичнэ. Хувилбарт (`COMPONENT` parent нь `COMPONENT_SET` бол) `componentPropertyDefinitions` уншихгүй. Өргөн хайлт нь зөвхөн `id, name, type, count` буцаана; бүх JSON хүсэлт 100 KiB (UTF-8)-аас хэтрэхгүй, Base64 зураг оруулахгүй. |
| **Variable Scopes** | Хувьсагч үүсгэхдээ `ALL_SCOPES` орхилгүйгээр `["FRAME_FILL", "SHAPE_FILL"]`, `["TEXT_FILL"]`, `["GAP"]` зэрэг тодорхой scope онооно. |

### Хурдан ба хэмнэлттэй API-ууд
- `node.query(selector)`: CSS-төстэй хайлт (`FRAME[name^="Card"] TEXT`, `[fills.0.type=SOLID]`, `findAllWithCriteria`-аас илүү цэвэр). `.values(['name', 'x', 'y'])`, `.set(props)`, `.first()` аргуудтай.
- `node.set(props)`: Олон шинж чанарыг багцаар шинэчилнэ (`layoutMode`-г автоматаар эхэнд боловсруулж, `width`/`height`-г `resize()` рүү чиглүүлнэ).
- `figma.createAutoLayout(direction?, props?)`: Auto-layout болон `HUG` тохиргоог нэг дуудалттай үүсгэнэ.
- `node.placeholder = true/false`: Угсралтын явцад shimmer харуулж, дуусмагц заавал `false` болгоно.
- `await node.screenshot(opts?)`: Тухайн node-ийн PNG-г шууд хариуд хавсаргана (0.5x буюу хамгийн ихдээ 1024px).

### Алдаа сэргээлт ба Үе шаттай ажлын урсгал
1. **Inspect first** (одоо байгаа хуудас, компонент, variable-г тандах) → **Build skeleton** (`placeholder = true`) → **Fill in retry-safe batches** (`placeholder = false`) → **Validate** (`get_metadata` + нэг `get_screenshot`).
2. Алдаа гарвал `safeToRetryWithoutCanvasRead` тугийг мөрдөнө: `true` бол шууд засаад дахин оролдоно, `false` бол эхлээд canvas-г уншиж юу өөрчлөгдсөнийг тодорхойлно.

## Практикт хэрэглэх нь
- `use_figma` хэрэгслийг дуудахаас өмнө **үргэлж** заавал ашиглана (унших болон бичих бүх скрипт).
- Редактор горимыг URL-аар ялгаж шалгана: Design (`figma.com/design/...`), FigJam (`figma.com/board/...`), Slides (`figma.com/slides/...`) тус бүр дэмждэг node-ийн төрөл нь ялгаатай (жишээ нь Design горимд `Sticky`, `Slide` зэрэг нь хориглогдоно).
- Ажил эхлэхийн өмнө 8-р бүлгийн Pre-Flight Checklist (Output, Color/Fills, Type narrowing, Pages, Layout/Sizing, Text, Async/State)-ийг заавал тулгаж шалгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Spec]]
- [[Figma SwiftUI]]
- [[Figma Shaders]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-use\SKILL.md`
