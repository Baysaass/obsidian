---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-use-figjam)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma FigJam Diagramming via MCP

## Гол санаа
`figma-use-figjam` нь Figma-ийн `use_figma` MCP хэрэгслийг FigJam (`figma.com/board/...`) орчинд ашиглахад зориулсан тусгай контекст ба дүрмийн систем юм. FigJam нь Design файлаас ялгаатай бүтэцтэй (sticky, section, connector, shape with text, code block, table, label зэрэг node-уудтай) тул буруу шалгах хэрэгсэл эсвэл буруу фонт/зураг оруулах арга ашиглавал шууд алдаа гардаг. Иймд `get_figjam`-аар бүтцийг урьдчилан шалгах, `skillNames`-д `figma-use-figjam` (эсвэл MCP resource бол `resource:figma-use-figjam`)-ийг дамжуулах, мөн зураг болон текст өөрчлөх стандарт жор (canonical recipe)-ийг баримтлах нь найдвартай автоматжуулалтын үндэс болдог.

## Дэлгэрэнгүй

### 1. FigJam файл шалгах (`get_figjam` ба хязгаарлалтууд)
- **`get_figjam` нь үндсэн шалгах хэрэгсэл**: FigJam файлын бүх node tree-г XML хэлбэрээр буцааж, page, section, sticky, connector зэрэг node-уудын ID-г гаргаж өгнө.
- **`get_metadata` ажиллахгүй**: Энэ нь зөвхөн Design mode-д зориулагдсан тул FigJam файл дээр `"unsupported for FigJam files"` алдаа шиддэг.
- **`console.log` буцаагддаггүй**: `use_figma` дотор `console.log` ашигласан ч агент руу буцдаггүй тул ID олох зорилгоор скрипт бичих биш урьдчилан `get_figjam` дуудна; зөвхөн `return` утга л буцна.
- **`get_screenshot` шаардлага**: Хоосон `nodeId` өгвөл `"invalid nodeId"` алдаа өгөх тул эхлээд `get_figjam`-аас хүчинтэй ID авна.
- **`skillNames` лог параметр**: `use_figma` дуудах бүрт `skillNames` дотор `figma-use-figjam`-ийг (MCP resource-оос уншсан бол `resource:figma-use-figjam`) таслалаар тусгаарлан заавал оруулна.

### 2. Хуудас үүсгэх ба хувилах (Creating & Duplicating Pages)
FigJam файл олон хуудсыг (page) дэмждэг бөгөөд дотроо контент зохион байгуулахдаа `section` ашиглана.

```js
// Шинэ хоосон хуудас үүсгэх
const page = figma.createPage()
page.name = 'Next week'
return { createdNodeIds: [page.id] }
```

```js
// Байгаа хуудсыг агуулгатай нь хувилах (дуудахын өмнө заавал setCurrentPageAsync хийнэ)
const sourcePage = await figma.getNodeByIdAsync('SOURCE_PAGE_ID')
if (!sourcePage || sourcePage.type !== 'PAGE') throw new Error('Expected a source page')
await figma.setCurrentPageAsync(sourcePage)
const copy = sourcePage.clone()
copy.name = 'Next week'
return { createdNodeIds: [copy.id], sourcePageId: sourcePage.id }
```

> Анхаарах зүйл: Хуудас шинээр үүсгэх эсвэл `clone()` хийх нь тухайн хуудас руу автоматаар шилжүүлдэггүй. Дараагийн `use_figma` дуудалтад буцаагдсан ID-гаар `await figma.setCurrentPageAsync(page)` дуудаж байж дотор нь засвар хийнэ. Нэг дуудалтад хамгийн ихдээ нэг удаа хуудас солино.

### 3. Текст ба зураг оруулах дүрэм
- **Canonical Text-Edit Recipe**: `load font → await → mutate → return affected IDs`. Фонт ачаалахгүйгээр бичвэл `Cannot write to node with unloaded font "<family> <style>"` алдаа гарна.
- **FigJam-ийн фонтын онцлог**: Дэд давхаргын (sublayer) үндсэн фонт харилцан адилгүй байдаг (`sticky` → `Inter Medium`, `shape` → `Inter Medium`, `connector` → тохируулах хүртэл хүчингүй). Тиймээс `{ family: 'Inter', style: 'Regular' }` гэж хатуу бичихийн оронд үргэлж `node.text.fontName`-аас уншиж ачаална.
- **Зураг нэмэх цорын ганц арга (`upload_assets`)**: FigJam самбар руу зураг оруулахдаа `upload_assets`-ийг `fileKey`-тэй хамт дуудаж нэг удаагийн upload URL авна. Тэр URL руу түүхий (raw) зургийн байт POST хийснээр зураг автоматаар хадгалагдаж байрлана (`nodeIds` өгвөл байгаа node дээр fill болж орно; өгөхгүй бол шинэ давхарга болж бууна).

### 4. Баримт ба Tool Schema оновчтой ачаалах
- Deferred MCP хэрэгслүүдийг (`use_figma`, `get_figjam`, `get_screenshot`, `get_metadata`, `create_new_file`, `whoami`) нэг дор багцлан ачаална:
  `ToolSearch query="select:use_figma,get_figjam,get_screenshot,get_metadata,create_new_file"`
- Лавлах баримтуудыг (`plan-board-content` болон шаардлагатай 3–4 node-ийн гарын авлага: `create-section`, `create-sticky`, `create-connector`, `create-shape-with-text`, `create-table`, `create-code-block`, `create-label`, `figjam-colors` гэх мэт) дарааллаар биш нэг параллель багцаар уншина.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Retrospective, brainstorm, ice breaker, уулзалтын самбар, flowchart, mind map, систем архитектурын диаграмм болон `figma.com/board/...` хаягтай FigJam файл дээр бүтэц үүсгэх, хуучин долоо хоногийн самбарыг хувилж шинэчлэх үед.
- **Алхамчилсан дараалал**:
  1. `ToolSearch`-аар Figma MCP tool-уудыг нэг дор ачаална.
  2. `get_figjam` дуудаж хуудас, section, node ID-нуудыг авна.
  3. Хэрэгцээтэй reference баримтуудыг параллель уншиж, `use_figma` дуудахдаа `skillNames`-д `figma-use-figjam`-ийг оруулна.
  4. Текст засахдаа `node.text.fontName`-аас фонт ачаалж, зураг оруулахдаа зөвхөн `upload_assets` ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Slides Creation via MCP]]
- [[Figma Weave Workflows]]
- [[Figma Motion Workflows]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-use-figjam\SKILL.md`
