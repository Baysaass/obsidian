---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-weave-workflows)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Weave Workflows

## Гол санаа
`figma-weave-workflows` нь Figma Weave дээрх бүтээлч AI дамжуулах хоолой (creative AI pipeline) буюу чиглэлтэй циклгүй граф (DAG — Directed Acyclic Graph)-ийг `weave_*` MCP хэрэгслээр бүтээх, засах, холбох дүрмийг тодорхойлдог. Каталогийн төгсгөлгүй өөрчлөгддөг бүтэц, оролт/гаралтын handle-ийн төрөл болон түлхүүр нэр, мөн модель сонголт ба workflow-ийн хэв маягийг (picker vs. iterator, integrate vs. stack) алдаагүй удирдахгүй бол граф ажиллахгүй эсвэл хэрэглэгчийн зорилгыг эвддэг. Энэхүү ур чадвар нь цөөн, зөв утаслагдсан, бүрэн ажилладаг DAG бүтээх стандарт юм.

## Дэлгэрэнгүй

### 1. Каталог унших ба Handle-ийн төрөл (DAG Rules)
- **Каталогийг runtime-д унш**: "Available Nodes" жагсаалт статик биш тул санах ойгоос бус API-аас нэг удаа (~6k token) авч, сонгосон бүх node-ийн дэлгэрэнгүйг дараагийн ганц дуудалтаар hydrate хийнэ. Node-ийн нэр давхцаж болох тул `id`-гаар нь ялгана.
- **Handle Key vs. Type**: Холболтын `sourceHandle` / `targetHandle` нь catalog entry-ийн `outputs` / `inputs`-ийн **key** (түлхүүр нэр) байх ёстой — label эсвэл type биш.
- **Төрлийн нийцэл (Type Compatibility)**: Handle-ийн төрлүүд нь `image`, `video`, `audio`, `3D`, `text`, `seed`, `mask`, `lora`, `number`, `boolean`, `array`, `any`.
  - `"any"` бүх төрөлтэй холбогдоно; `"mask"` нь `image` болон `video` оролтод орно.
  - Бусад үед гаралт, оролтын төрөл яг таарна (`image → text` хориотой).
  - Нэг оролтод зөвхөн **нэг** ирж буй холболт (incoming edge) орно (`layer_1`, `layer_2` гэх мэт өргөждөг слотууд тусдаа).

### 2. Node үүсгэх, засах ба Өгөгдөл дүүргэх (Seeding)
- **Нэг багцад нэгтгэх**: Нэг дуудалтад устгал (removals) нь нэмэлтээсээ өмнө хэрэгждэг тул модель солихдоо хуучныг устгаад шинийг нэмж дахин холбохыг нэг дор хийнэ. `refId` (`"node_1"`) нь зөвхөн тухайн дуудалт дотор хүчинтэй; дараагийн засварт хадгалагдсан жинхэнэ ID-г ашиглана.
- **Текстийн node (`promptV3`)**: Бүх текст оролтод (богино утга байсан ч) `string` биш `promptV3` ашиглана (`string` нь хувьсагч холболт авдаггүй). Хоосон үлдээхийг хориглоно; хувьсагч холбохдоо зөвхөн `{{variable1}}`, `{{variable2}}` гэх мэт 1-ээс эхэлсэн нэршил ашиглаж ижил дуудалтаар `targetHandle`-ийг холбоно.
- **IMPORT node**: Файл оруулахдаа `files`-д `{ blobstore: { id } }` эсвэл `weave_upload_asset`-ийн буцаасан бүтэн объектыг өгнө. `updateNodes` нь `files`-ийг үл тоомсорлодог тул файлыг солихдоо node-ийг устгаад дахин нэмнэ.
- **RESIZE node**: Зөвхөн харьцаа хадгалсан багасгалтад (symmetrical downscale, `lockAspectRatio` асаалттай) ашиглана; харьцаа өөрчлөх (9:16, square гэх мэт) бол зургийн моделийн `aspect-ratio` параметрийг ашиглана.
- **PROMPT ENHANCER**: "Model instructions" нь node data биш `param` бөгөөд зорилго нь тодорхой үед л 2-р биеэр 1–3 өгүүлбэр бичнэ.
- **Байрлал ба Нэршил**: Модель node-ийн `displayName`-ийг өөрчлөхгүй (бодит моделийн нэр харагдах ёстой). Node ~460x700 хэмжээтэй тул багануудыг 650px, зэрэгцээ салбаруудыг 800px зайтай байрлуулж, том workflow-ийг `groupNodes`-оор үе шатаар (inputs, generation, post-processing) бүлэглэнэ. `workflow_output` node-ийг зөвхөн дахин ашиглах хэрэгсэл ("app", "publishable workflow") хүссэн үед л төгсгөлд нь нэмнэ.

### 3. Анхдагч Зургийн Модель ба Prompt-ийн Хэв Маяг
Хэрэглэгч тодорхой модель нэрлээгүй бол дараах дарааллаар эхний тохирлыг сонгоно:
| Хэрэглэгчийн дохио (Cues) | Анхдагч модель | Prompt бичих хэв маяг |
|---|---|---|
| Cinematic, color grading, moody, filmic, anamorphic, film grain, teal-and-orange | **ChatGPT Images 2.0** (засвар бол **2.0 Edit**) | Бүтэцчилсэн: зорилго (ad/mockup/portrait) → үзэгдэл → объект → хязгаарлалт, `"photorealistic"` болон засвар дээр түгжих үйл үгс |
| Cheap, save credits, fast, budget | **Nano Banana 2** | Үйл үгээр эхэлсэн урсгал өгүүлбэр ("Photograph", "Render") + камер, линз, гэрэлтүүлгийн нэр томьёо |
| Бусад бүх тохиолдол (edit, inpaint, outpaint, reframe, recolor гэх мэт) | **Nano Banana Pro** | Мөн Nano Banana / Gemini урсгал өгүүлбэр; зураг дээр гарах бичвэрийг хашилтан дотор фонттой нь заана |

### 4. Түгээмэл Архитектурын Хэв Маяг (Common Patterns)
- **Integrate vs. Stack (`edit model` vs. `compv3`)**: Эх зураг дээр лого, усан тэмдэг, сурталчилгааны текст шингээх, фон эсвэл царай засах бол заавал `image_1`/`image` оролтод эх зургийг холбосон **edit model** ашиглана (гэрэл, сүүдэр, перспектив шингэнэ). Харин storyboard, moodboard, grid хийх эсвэл зурган дээр цэвэр фонтоор текст давхарлах бол **`compv3`** ашиглаж давхарлана.
- **Picker vs. Iterator**:
  - *"dropdown" / "pick one"* → `list_selector` (хэрэглэгчийн сонгосон 1 утгаар ганц удаа ажиллана).
  - *"for each" / "try all" / "N variations"* → `text_iterator` (элемент бүрээр давтаж N удаа ажиллана).
  - Харин N хувилбарыг **нэг хуудсан дээр зэрэг** (`compv3` grid/moodboard) харуулах бол iterator биш N ширхэг `list_selector` → N модель → 1 `compv3` бүтэц ашиглана.
- **Shared Base Prompt + Multi-Stage Batch**: Суурь prompt ижил, зөвхөн өөрчлөгдөх хэсэг нь ялгаатай бол iterator-д зөвхөн хувиргагч (modifier)-уудыг өгч, `promptV3` дотор `"... {{variable1}}"` байдлаар холбоно. Олон үе шаттай дамжлага дээр зэрэгцээ 3 хуулбар биш ганц `iterator → image model → video model` гинж ашиглана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: `weave_*` MCP хэрэгслээр Figma Weave дээр зураг, видео, текст боловсруулах AI граф шинээр угсрах, шинэчлэх эсвэл олон хувилбарт batch/storyboard урсгал зохиох үед (аль хэдийн бэлэн workflow ажиллуулах биш).
- **Алхамчилсан дараалал**: Каталогийг нэг удаа татаж hydrate хийх → оролт/гаралтын handle төрөл ба key-г шалгах → picker/iterator болон integrate/stack шийдлийг сонгох → `promptV3` ба node-уудыг бүрэн өгөгдлөөр цэнэглэн байршуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma FigJam Diagramming via MCP]]
- [[Figma Motion Workflows]]
- [[Figma Slides Creation via MCP]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-weave-workflows\SKILL.md`
