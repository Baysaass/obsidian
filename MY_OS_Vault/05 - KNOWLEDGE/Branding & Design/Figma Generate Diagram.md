---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-generate-diagram)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Generate Diagram

## Гол санаа
`figma-generate-diagram` нь Mermaid.js синтаксаас FigJam дээр засварлах боломжтой диаграмм (`generate_diagram`) үүсгэхийн өмнө заавал ачаалах урьдчилсан ур чадвар юм. Энэ нь дэмжигддэг болон дэмжигддэггүй диаграммын төрлийг ялгаж, Mermaid хөрвүүлэлтийн үед гарах нийтлэг синтакс алдаанаас сэргийлэн, төрөл тус бүрийн чиглүүлэлт болон FigJam-ийн өргөтгөлийн дүрмийг өгдөг.

## Дэлгэрэнгүй

### 1. Хэрэгслийн зохимж ба төрлийн чиглүүлэлт
- **Дэмждэг төрлүүд**: `flowchart`, `sequenceDiagram`, `stateDiagram` / `stateDiagram-v2`, `gantt`, `erDiagram`.
- **Дэмждэггүй төрлүүд** (дуудалгүйгээр хэрэглэгчид шууд мэдэгдэнэ): Pie chart, mindmap, venn diagram, class diagram, journey, timeline, quadrant, C4, git graph, requirement diagram.
- **Хязгаарлалт**: Үүссэн диаграммын фонтыг өөрчлөх, тусдаа дүрсийг зөөх, node бүрээр засварлах боломжгүй тул тийм шаардлага гарвал Figma дотор гараар засахыг зөвлөнө; харин агуулгыг өөрчлөх бол дахин үүсгэх нь илүү хурдан.

| Хэрэглэгчийн хүсэлт | Диаграммын төрөл | Лавлах гарын авлага |
|---|---|---|
| Сервис, өгөгдлийн сан, queue, интеграци | **Architecture flowchart** | `references/architecture.md` |
| Шийдвэрийн мод, процесс, pipeline, хамаарлын граф | **Flowchart** | `references/flowchart.md` |
| Цаг хугацааны дараалсан харилцаа (API, auth, мессеж) | **Sequence diagram** | `references/sequence.md` |
| Өгөгдлийн загвар, хүснэгт, түлхүүр, хамаарал | **ER diagram** | `references/erd.md` |
| Нэрлэгдсэн төлөв ба шилжилтүүд | **State diagram** | `references/state.md` |
| Огноо, үе шат бүхий төслийн хуваарь | **Gantt chart** | `references/gantt.md` |

### 2. Бүх диаграммд хамаарах 9 хатуу дүрэм (Universal Constraints)
1. Mermaid эх код дотор **emoji** огт ашиглахгүй (хэрэгсэл татгалзана).
2. Шошго (label) дотор `\n` тэмдэгт бичихгүй; зайлшгүй бол бодит мөр шилжилт ашиглана.
3. Шошго дотор HTML tag оруулахгүй.
4. `end`, `subgraph`, `graph` зэрэг нөөцлөгдсөн үгсийг node ID болгохгүй.
5. Node ID нь зайгүй, camelCase (`userService`) байна (доогуур зураас `_` нь зарим процессор дээр холболтын чиглүүлэлт эвддэг).
6. Тусгай тэмдэгт орсон шошгыг хашилтад хийнэ: `A["Process (main)"]`, `-->|"O(1) lookup"|`.
7. **Sequence diagram**: `Note over X`, `Note left of X`, `Note right of X` нь чимээгүй хасагддаг тул тайлбар нэмэх бол `use_figma`-ийн эрлийз урсгалаар (`references/workflow.md`) sticky/текст нэмнэ.
8. **Gantt chart**: `classDef`, `class` болон өнгөний стилүүд хасагддаг тул өнгөтэй үе шат, тайлбар нэмэхдээ эрлийз урсгал ашиглах эсвэл `use_figma`-аар шууд байгуулна.
9. **FigJam-only API**: `generate_diagram` нь FigJam файл (`figma.com/board/...`) үүсгэдэг тул өргөтгөл хийхдээ `figma.createPage()` (Design-д зориулсан тул `TypeError` өгнө) дуудахгүй, FigJam section ашиглана (`figma-use-figjam`).

### 3. Контекст ба давтан засварлалт (Iteration)
- Код эсвэл орчноос бодит мэдээлэл цуглуулж байж Mermaid бичнэ ("garbage in, garbage out").
- Ижил диаграмм дээр 2 удаа оролдоод хэрэглэгч сэтгэл ханамжгүй байвал дахин дахин үүсгэлгүй асуудлыг тодруулах эсвэл Figma дээр засахыг санал болгоно.
- Давтан засах буюу холбоотой диаграмм нэмэхдээ шинэ draft файл олшруулахгүйн тулд `figma.com/board/{fileKey}/...` URL-аас `fileKey`-ийг авч дамжуулна. Хуучин диаграммыг орлуулах (эсвэл хажууд нь үлдээх) эсэхийг хэрэглэгчээс эхний удаад асууж баталгаажуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Хэрэглэгч архитектур, урсгал, дараалал, ERD, state machine, Gantt эсвэл Mermaid диаграммыг FigJam дээр зуруулах хүсэлт өгөх бүрд `generate_diagram` дуудахаас өмнө заавал ачаална.
- **Хэрэглээний зөвлөмж**: Дэд бүтэц (сервис, queue, DB) дүрслэх бол энгийн flowchart бус `architecture.md`-г дагана; давталт бүрд `fileKey` дахин ашиглаж draft хог үүсэхээс сэргийлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Generate Design]]
- [[Figma Generate Library]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-generate-diagram\SKILL.md`
