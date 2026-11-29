---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-shaders)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Shaders

## Гол санаа
`figma-shaders` нь Figma MCP серверээр дамжуулан хэрэглэгчийн сан (account library)-д захиалгат WebGPU/WGSL шейдер бүтээх, засварлах үед заавал мөрдөх протокол юм. Шейдер нь оролтын дүрсийг хувиргах `effect` болон тэгээс пиксел үүсгэх `fill` гэсэн хоёр төрөлтэй бөгөөд `create_shader` ба `update_shader` дуудах бүрийн өмнө энэ ур чадварыг ачаалсан байх шаардлагатай. Зөв бүтэц, `features.json` мета өгөгдлийн синхрончлол болон туршилтын холбоос (try-tool URL) үүсгэх дүрмийг алдаагүй гүйцэтгэхэд чиглэнэ.

## Дэлгэрэнгүй
### Шейдерийн төрөл ба хязгаарлалт
| Төрөл (`kind`) | Зориулалт | Try-tool төрөл |
|---|---|---|
| `effect` | Доорх давхаргын rendered raster-аас уншиж боловсруулах (blur, distortion, glow, color grading, pixelation, halftone) | `gen_effect` |
| `fill` | Оролтын raster шаардахгүйгээр пиксел үүсгэх (gradients, patterns, noise, textures, procedural backgrounds) | `gen_fill` |

*Шинэчлэх (`update_shader`) үед existing shader-ийн `kind`-г дур мэдэн сольж болохгүй.*

### Үүсгэх дараалал (Create Workflow)
1. Хүсэлт нь `effect` эсвэл `fill` эсэхийг тодорхойлох (тодорхойгүй бол хэрэглэгчээс асуух).
2. `planKey`-г баталгаажуулах (хэрэглэгч өгөөгүй бол `whoami` дуудна).
3. `create_shader`-г нэр, тайлбар, `kind`, `planKey`-тэйгээр дуудна. Энэ нь зөвхөн анхны бүтэц (starter scaffold) үүсгэнэ — энд зогсож болохгүй.
4. Буцаагдсан `id`-аар `get_shader` дуудаж эх файлуудын URI-г (эсвэл `includeSource: true`) уншиж, runtime import ба fixed metadata гэрээг шалгана.
5. Бүрэн хэмжээний орлуулах `main.ts` кодыг бичнэ (бичихийн өмнө `references/authoring.md` дэх WebGPU lifecycle, alpha дүрэм, WGSL шалгах хуудсыг баримтална).
6. `update_shader`-г `id`, ижил `kind`, `files: [{ path: "main.ts", content: "..." }]` болон тодорхой `commitMessage`-тайгаар дуудна.

### Шинэчлэх дараалал (Update Workflow)
1. `list_shaders`-аар олж `get_shader` дуудаад `type`-ийг (`effect` / `fill`) баталгаажуулна.
2. Бүх source URI-г уншиж одоогийн эх кодыг үнэний эх сурвалж болгоно.
3. Хэрэглэгч өөрчлөхийг хүсээгүй бол одоо байгаа контрол болон зан төлөвийг хадгална.
4. `files` массивт diff биш бүрэн `main.ts` өгнө (зөвхөн мета өгөгдөл шинэчлэх бол `files: []` ашиглана).

### Код бичих ба хувилбарын дүрмүүд
- **Мета өгөгдөл (`metadata`)**: `main.ts` дотор `frame.time`, `frame.deltaTime`, эсвэл `frame.frame` уншдаг бол `metadata.isAnimated: true`, харин `frame.mousePosition` уншдаг бол `metadata.usesMouse: true` гэж заана (ашиглахаа больсон бол `false` болгоно). Энэ нь шууд солих боломжгүй `features.json` файлыг шинэчилдэг.
- **Цагийн тооцоолол**: Фрейм алгасахаас хамаарахгүй байхын тулд `frame.time` (миллисекунд) ашиглаж, шаардлагатай үед `Number(frame.time) * 0.001` гэж секунд руу шилжүүлнэ.
- **Version notes**: Tool-ийн schema дээр байвал `versionDescription` (нэг мөр, хэрэглэгчид харагдах үр дүн) ба `versionDetail` (1-2 өгүүлбэр техникийн тайлбар) талбаруудыг `commitMessage`-ийн хамт заавал бөглөнө.
- **Алдаа боловсруулалт**: Build алдаа гарвал compiler-ийн мэдээллээр хамгийн бага засвар хийж **нэг удаа** дахин оролдоно; дахин унавал алдааг шууд мэдэгдэнэ. Animation эсвэл mouse input боломжгүй гэсэн capability gate гарвал тойрох оролдлого хийхгүйгээр Motion горимд keyframe хийж болох статик шейдер санал болгоно.

### Дуусгах шат (Completion URL)
Шейдерийн нэр, төрөл, `id`, хувилбар болон нэмсэн контролуудыг тайлагнаад дараах туршилтын холбоосыг үүсгэнэ:
```text
https://www.figma.com/file/new?try-tool-resource-content-id=<id>&try-tool-resource-type=<gen_effect|gen_fill>&type=design&mode=design
```
Мөн одоо байгаа файлд нээх эсэхийг асууж, тийм бол өгсөн файл URL дээр ижил query параметрүүдийг нэмж өгнө (файл URL-г таамаглахгүй).

## Практикт хэрэглэх нь
- Figma дотор custom effect, shader fill, процедур градиент, шуугиан (noise), оптик гажуудал, halftone зэрэг shader үүсгэх болон засварлах үед заавал ашиглана.
- Одоо байгаа шейдерийг зөвхөн унших эсвэл давхаргад түрхэх үед энэ ур чадварыг ачаалах шаардлагагүй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma MCP Design Manipulation (use_figma)]]
- [[Figma Implement Motion]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-shaders\SKILL.md`
