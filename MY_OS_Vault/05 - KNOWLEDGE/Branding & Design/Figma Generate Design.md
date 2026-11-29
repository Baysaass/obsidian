---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-generate-design)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Generate Design

## Гол санаа
`figma-generate-design` нь кодын сан эсвэл тайлбарт тулгуурлан аппликейшны бүтэн хуудас, дэлгэц болон олон хэсэгтэй (multi-section) UI бүтцийг Figma дээр байгуулах ур чадвар юм. Энэ нь энгийн хайрцаг зурж hex өнгө хатуу бичихийн оронд нийтлэгдсэн дизайн системийн (design system) бэлэн компонент, хувьсагч (variables), текст болон эффектийн стилүүдийг дахин ашиглаж, бүрэн засварлагдахуйц Figma давхарга (editable layers) үүсгэдэг.

## Дэлгэрэнгүй

### 1. Хатуу шаардлага ба хамрах хүрээ (Hard Gate & Boundaries)
- **Editable Layers Gate**: Кодоос дизайн руу буулгахдаа бүтцийг заавал засварлах боломжтой текст, компонент, икон болон шатлалаар бүтээнэ. Бүтэн UI-ийн screenshot эсвэл хавтгай зургийг (flattened rendering) wrapper fill эсвэл child node хэлбэрээр файл руу оруулахыг хатуу хориглоно—screenshot бол зөвхөн харааны жишиг.
- **Ур чадварын зааг**:
  - Олон хэсэгтэй угсарсан UI (page, modal, dialog, drawer, sidebar, panel, form, dashboard, table, card, header) -> `figma-generate-design`.
  - Дахин ашиглагдах суурь примитив эсвэл сангийн компонент -> `figma-generate-library` + `figma-use`.
  - Code Connect холболт бичих -> `figma-code-connect`.
- **Заавал хавсаргах ур чадвар ба сешн**: `use_figma` дуудах бүрийн өмнө `figma-use` ур чадварыг заавал ачаална. `create_session` ашиглан `sessionId` авч бүх дараагийн дуудалтад дамжуулна; `skillNames` параметрт `figma-generate-design` (эсвэл `resource:figma-generate-design`) оруулна.

### 2. Вэб апп-д зориулсан зэрэгцээ урсгал (Parallel Workflow)
Хэрэв вэб аппликейшн хөтөч дээр ажиллаж байгаа бол хоёр аргыг ижил `fileKey` дээр зэрэг ажиллуулна (файлгүй бол эхлээд `/figma-create-new-file` буюу `create_new_file` дуудаж `fileKey` авна):
1. **Зэрэгцүүлэх**: `use_figma` + дизайн системийн компонентоор дэлгэц угсрахын зэрэгцээ `generate_figma_design`-аар ажиллаж буй вэб апп-аас pixel-perfect хуулбар татна.
2. **Тугах ба тааруулах**: Хоёулаа дуусмагц `generate_figma_design`-ийн заасан яг таарсан зай (spacing), хэмжээ (sizing), харааны бүтцэд нийцүүлэн `use_figma` дээрх бүтцийг шинэчилнэ.

### 3. Угсралт ба шалгалтын зарчим
- **Токен ба компонент**: Өнгө, зай, булангийн радиусыг variable binding-ээр; фонтыг text style-аар; сүүдрийг effect style-аар холбоно. Давтагдах элементийг шууд компонент болгож instance байрлуулна.
- **Ассет**: Эх код эсвэл сангийн ассетыг эхлээд ашиглана; байхгүй бол растер зурагт `generate_image`, засварлагдах икон/лого/зураглалд `generate_vector_illustration` ашиглана.
- **Retry-safe үе шат ба баталгаажуулалт**: Холбоотой хэсгүүдийг нэг `use_figma` дуудалтад багцалж, дуудах бүрд үүссэн node ID, тоо, нэр, хэмжээ (bounds) буцаана. Угсарсны дараа нэг бүтэн screenshot авч хараагаар шалгана. Мөн фонт ачаалагдсан төдийгүй бодит текст яг зөв фонтын бүлд (font family) байгааг шалгана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: "write to Figma", "create in Figma from code", "push page to Figma", "update the Figma screen to match code", "convert this modal/dashboard to Figma" гэх мэт код эсвэл тодорхойлолтоос Figma дэлгэц, хэсэг үүсгэх үед ашиглана.
- **Анхаарах зүйлс**:
  - Target Figma файл (`fileKey` эсвэл URL) болон нийтлэгдсэн дизайн систем (team library) бэлэн эсэхийг эхлээд нягтална.
  - Файлд өмнө нь байгаа дэлгэцүүдийн нэршил, хэмжээ болон layout хэв маягийг дагана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Design To Code]]
- [[Figma Generate Library]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-generate-design\SKILL.md`
