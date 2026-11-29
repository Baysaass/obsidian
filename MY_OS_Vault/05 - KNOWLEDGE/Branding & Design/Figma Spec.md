---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-spec)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Spec

## Гол санаа
`figma-spec` нь бие даасан Figma Spec файл (`editorType: "figspec"`) болон Figma Design эсвэл FigJam файл дотор шигтгэсэн (`SPEC_BLOCK`) техникийн баримт бичиг, PRD, brief, RFC-ийг `use_figma` скриптээр үүсгэх, унших, засварлах, сэтгэгдэл бичих дүрмийг тодорхойлно. Figma spec нь дотроо GitHub-Flavored Markdown (GFM) хэлбэрээр хадгалагддаг тул multiplayer-т аюулгүй `editContent`, сэтгэгдлийн маркер хадгалалт болон текстэн баталгаажуулалтыг скриншот биш `getContent`-оор хийх зарчимтай.

## Дэлгэрэнгүй
### Урьдчилсан шалгалт ба Нээлт (Discovery)
- Эхний `use_figma` скрипт дотор `figma.spec` тодорхойлогдсон эсэхийг шалгана (Specs идэвхжээгүй plan дээр `undefined` байна).
- Шинэ бие даасан spec үүсгэхдээ `whoami`-аар `planKey` сонгоод `create_new_file({ editorType: "figspec", planKey })` дуудна.
- Одоо байгаа spec-ийг олохдоо URL-ийн `node-id`-г `figma.getNodeByIdAsync`-аар шалгаж `type === "SPEC_BLOCK"` ба `specBlockType === "DOCUMENT"` байхыг шаардана, эсвэл `findAllWithCriteria({ types: ['SPEC_BLOCK'] })` ашиглан хуудас бүрээр (`page.loadAsync()`) хайна. Энгийн canvas текст node-г хэзээ ч нөөц болгон засварлахгүй.
- Файл ганцхан spec-тэй байхаас бусад бүх тохиолдолд `specNodeId`-г заавал дамжуулна.

### Үндсэн API үйлдлүүд (`figma.spec.*`)
```js
// Canvas дээр шинэ spec үүсгэх
const { specNodeId } = await figma.spec.createOnCanvasAsync({
  title: 'Untitled spec',
  content: '# Title\n\nA paragraph.\n',
})

// Унших (буцах утга нь `content` биш `markdown` талбарт байна)
const before = await figma.spec.getContent({ specNodeId, offset: 100, maxLines: 50 })

// Бүтнээр солих (зөвхөн хоосон эхний ноорог эсвэл бүх баримтыг дахин бичихэд)
await figma.spec.setContent({ specNodeId, content: '# Title\n\n...' })

// Нарийвчилсан засвар (multiplayer-safe)
await figma.spec.editContent({
  specNodeId,
  edits: [
    { oldText: 'First paragraph.', newText: 'Edited first paragraph.' },
    { pattern: '/^### /gm', newText: '## ' }, // `g` flag бүхий regex
  ],
})
```

### Чухал дүрмүүд ба хэв маяг
1. **Яг нэг таарах дүрэм**: `oldText` болон `g` flag-гүй `pattern` нь заавал яг **1 удаа** таарах ёстой (0 эсвэл олон таарвал өөрчлөлтгүй унана). Бүх тохиолдлыг солихдоо `g` flag-тай нэг `pattern` ашиглана.
2. **Энгийн текст дамжуулах**: Markdown-г `Buffer`/base64 эсвэл `atob()`-аар кодлохгүй (base64 зөвхөн зурагт `data:image/png;base64,...` хэлбэрээр ашиглагдана).
3. **Сэтгэгдлийн маркер хадгалах**: `[comment:<uuid>]…[/comment:<uuid>]` хосыг засварын явцад эвдэж болохгүй, эс бөгөөс сэтгэгдлийн утас тасарна.
4. **Гарчиг ба формат**: Эхний блок нь үргэлж `H1` байх ёстой (текст нь хоосон байсан ч устгахгүй, өмнө нь блок нэмэхгүй; гарчиг солихдоо root `title` биш энэ `H1`-г засна). Доогуур зураас хийхдээ `<u>` биш `<ins>` ашиглана (`<ins>**bold**</ins>`).
5. **Хүснэгт ба баталгаажуулалт**: Хүснэгт засахдаа бүхэлд нь нэг edit-ээр сольж, толгойн текстийг хэвээр үлдээнэ. Засварын дараа `throw` шидэлгүйгээр `getContent`-оор тухайн хэсгийг шалгаад үр дүнг буцаана (`throw` нь edit-ийг цуцалдаг).
6. **Зөөврийн холбоос**: Хуваалцах spec дотор локал файлын зам эсвэл `localhost` URL биш GitHub permalink зэрэг нийтийн холбоос ашиглана.

### Зураг ба Сэтгэгдэл (`figma.spec.comments.*`)
- Зургийг GFM синтаксаар (`data:image/png;base64,...` эсвэл `https://...`) оруулна; `getContent` нь түүнийг `https://<host>/spec/<fileKey>/image/<sha>?w=...&h=...` хэлбэрээр буцаана.
- Эргэлзээтэй өөрчлөлтийн оронд зангуутай сэтгэгдэл үлдээнэ:
  - `create({ specNodeId, anchorText, contextText, message })` — `anchorText` баримт дотор яг 1 удаа таарах ёстой; давхардвал `contextText`-ээр тодруулна.
  - `getThread({ uuid })` ба `reply({ uuid, message })` — заавал `[comment:<uuid>]` доторх үндсэн сэтгэгдлийн UUID ашиглана (хариултын UUID өгөхгүй).

## Практикт хэрэглэх нь
- Figma Spec, эсвэл Design/FigJam файл доторх embedded spec дээр PRD, RFC, дизайн бриф бичих, хянах, хэсэгчлэн шинэчлэх, сэтгэгдлээр хэлэлцэх бүх тохиолдолд ашиглана.
- `use_figma` орчинд ажилладаг тул [[Figma MCP Design Manipulation (use_figma)]] ур чадварын үндсэн дүрмүүдтэй хамт мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma MCP Design Manipulation (use_figma)]]
- [[Figma SwiftUI]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-spec\SKILL.md`
