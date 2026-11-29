---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-use-slides)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Slides Creation via MCP

## Гол санаа
`figma-use-slides` нь Figma Slides (`figma.com/slides/...`) файлыг `use_figma` MCP хэрэгслээр бүтээх, засах, зохион байгуулахад зориулсан тусгай протокол юм. Slides орчин нь Design файлаас эрс ялгаатай (`figma.createPage()` болон `get_metadata` ажиллахгүй, мөн шинэ node бүр далд `(240, 240)` координаттай slide grid-д автоматаар харьяалагддаг) тул эцэг node-д `appendChild` хийсний дараа л `x`/`y` утгыг оноох хатуу дүрэм үйлчилдэг. Мөн сайн илтгэлийн (deck) дизайн гаргахын тулд хоёр шатлалт ажлын урсгал (Design & Plan → Batch Build), хэсэгчилсэн зохион байгуулалт (Sections) болон чанартай Speaker Notes-ийн зарчмуудыг мөрддөг.

## Дэлгэрэнгүй

### 1. Slides-ийн 6 хатуу дүрэм (Critical Rules)
1. **Анхдагч цайвар загварыг дарж бичих**: `create_new_file`-аар үүссэн шинэ Slides файл анхдагч light theme-тэй үүсдэг; үүнд баригдалгүй өөрийн өнгөний хувьсагч болон текстийн хэв маягийг шууд тохируулна.
2. **Эхлээд `appendChild`, дараа нь `x`/`y` (МАШ ЧУХАЛ)**: Шинээр үүссэн node бүр slide grid-ийн `GRID_PADDING` болох `(240, 240)` цэгт далд холбогддог. `appendChild`-аас өмнө `x`/`y` бичвэл бодит эцэгт орсны дараа `(зорьсон − 240, зорьсон − 240)` байрлалд шилжинэ. Энэ алдаа санамсаргүй илэрдэг тул `+240` нэмж нөхөх биш дарааллыг заавал `appendChild → x/y` болгож засна.
3. **`SLIDE_GRID` ба `SLIDE_ROW` нь opaque node**: Эдгээр дээр `.fills`, `.effects`, layout property дуудах боломжгүй; зөвхөн `SLIDE` төрлийн node л `BaseFrameMixin`-ийг өргөтгөнө. **Онцгой тохиолдол**: `SLIDE_ROW.name` тохируулах боломжтой (жишээ нь: `slideGrid.children[0].name = "Intro"`).
4. **`get_metadata` ажиллахгүй**: Шалгалт хийхдээ `use_figma`-ийн read-only скрипт ашиглаж, үүссэн node-уудын координат давхцалгүйг `return` утгаар баталгаажуулна.
5. **`figma.createPage()` дуудахгүй**: Slides орчинд `TypeError` шиднэ; оронд нь `SLIDE_GRID` / `SLIDE_ROW` / `SLIDE` бүтэц ашиглана.
6. **Хуучин слайдыг устгаж шинээр барихгүй**: "Improve", "redesign", "restyle" хүсэлт дээр байгаа слайдуудыг байранд нь (in place) шинэчилнэ; зөвхөн "start over" гэсэн үед л устгана.

### 2. Design Thinking ба 3 горим
- **Content/property edits**: Текст, өнгө, хэмжээ, тоо засах — одоо байгаа хэв маягийг дагана, илүү дизайн төлөвлөлт шаардахгүй.
- **Structural additions (*inherit* mode)**: Шинэ слайд нэмэх, хэсэг шинэчлэх — эхлээд read-only скрипт ба screenshot-оор одоогийн палитр, фонт, орон зайн дадал, мотивыг уншиж өвлөн авна.
- **New deck creation**: Цоо шинэ слайд багц үүсгэхэд 4 алхмыг гүйцэтгэнэ: (1) Brief унших, (2) Хэрэглэгчийн өгсөн брэнд/жишиг файлыг судлах (`Design` файл бол `get_design_context` + `get_screenshot`, `Slides` файл бол `get_screenshot` + read-only `use_figma`), (3) Дутуу шийдвэр дээр тодорхой байр суурь авах, (4) Давтагдашгүй нэг таних тэмдэг (signature element) тодорхойлох.

### 3. 5+ слайд бүтээх хоёр шатлалт урсгал (Deck-Building Workflow)
- **Phase 1 — Design & Plan**: Код бичихээс өмнө слайд бүрийн зорилго, орон зайн байрлал (пикселийн координат биш), дэвсгэр өнгөний төлөвлөгөөг гаргана. Дараалан ижил layout давтагдахаас сэргийлж (layout variety check) шалгаад, дахин ашиглах preamble (`const C = {...}`, `Promise.all([...])` фонт ачаалалт, `addFrame`/`addText`/`addRect` туслах функцүүд)-ийг бэлдэнэ.
- **Phase 2 — Build**:
  - Нэг `use_figma` дуудалтаар **3–5 слайдыг** багцлан үүсгэнэ (хоорондын хамааралгүй тул том багц аюулгүй).
  - Багц бүрийн дараа давхцал, текст тайрагдалт, хүрээнээс гарах алдааг шалгах детерминист validation скрипт (~3 секунд) ажиллуулна.
  - Screenshot-ийг зөвхөн эхний багц болон сүүлийн багцын дараа checkpoint болгож inline `await slide.screenshot()`-оор авна.

### 4. Sections ба Speaker Notes
- **Sections (`SLIDE_ROW`)**: `getSlideGrid()` нь `SlideNode[][]` буюу энгийн JS массив буцаадаг тул түүн дээр `.name` бичихэд нөлөөлөхгүй; харин `figma.currentPage.children.find(c => c.type === "SLIDE_GRID").children[0].name = "Intro"` байдлаар онооно. Секцийн нэр 1–3 үгтэй, тодорхой байх ба бүтцийн шинж тэмдэг илэрхий бол шууд санал болгоно.
- **Speaker Notes**: Хэрэглэгч асуугаагүй бол нэмэхгүй. Бичихдээ слайд дээрх текстийг давтахгүйгээр *яагаад* чухал болох, шилжилтийн үг, эх сурвалж, цаг баримжаалал зэргийг богино bullet хэлбэрээр бичнэ (`slide.speakerNotes` нь bullet, bold, italic, strikethrough дэмжих ба heading, code block, link дэмжихгүй).

### 5. Файл шалгах скриптүүд
```js
// Бүх слайдын жагсаалтыг авах
const grid = figma.getSlideGrid();
return grid.map((row, rowIdx) =>
  row.map((slide, colIdx) => ({
    id: slide.id, name: slide.name, row: rowIdx, col: colIdx,
    isSkipped: slide.isSkippedSlide, speakerNotes: slide.speakerNotes,
  }))
);
```
Текстийг уншихдаа `slide.findAllWithCriteria({ types: ["TEXT"] })` ашиглах нь `findAll`-аас хамаагүй хурдан бөгөөд `fontName` (`figma.mixed` эсэхийг шалгаж `getStyledTextSegments(["fontName"])`-аар)-ийг ачаалж авна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Илтгэл, pitch deck, team retrospective, бүтээгдэхүүний танилцуулга зэргийг Figma Slides дээр шинээр бүтээх, слайд нэмэх, секцээр бүлэглэх эсвэл speaker notes бичих үед.
- **Анхаарах зүйлс**: `use_figma` дуудахдаа `skillNames`-д `figma-use-slides`-ийг оруулах; багцаар слайд бүтээхдээ Phase 1 төлөвлөгөө болон `appendChild → x/y` дарааллыг хатуу баримтлах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma FigJam Diagramming via MCP]]
- [[Figma Motion Workflows]]
- [[Figma Weave Workflows]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-use-slides\SKILL.md`
