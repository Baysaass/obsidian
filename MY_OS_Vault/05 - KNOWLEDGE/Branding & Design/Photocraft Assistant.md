---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/photocraft-assistant)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Photocraft Assistant

## Гол санаа
`Photocraft Assistant` нь Rust хэл дээр бичигдсэн, Photoshop хэв маягийн давхарга, маск, өнгө засалтын (layer/mask/adjustment) бүрэн хөдөлгүүртэй нээлттэй эхийн `PhotoCraft` зураг засварлагч програмыг Model Context Protocol (`MCP`) ашиглан удирдах зааварчилгаа юм. Энэ нь AI агентад десктоп програмтай бодит цаг хугацаанд холбогдох (Live Bridge) эсвэл дэлгэцгүй горимд (Headless) багц зураг боловсруулах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Холболтын хоёр горим (`photocraft` MCP сервер)
1. **Live Bridge Mode (Үндсэн ба идэвхтэй горим)**: Ажиллаж буй PhotoCraft десктоп програмтай `127.0.0.1:7878` хаягаар, тогтвортой 64-hex token ашиглан холбогдоно. Бүх өөрчлөлт дэлгэц дээр шууд харагдана.
2. **Headless Engine Mode**: GUI нээгээгүй үед болон олон файлын багц (batch) боловсруулалтад ажиллана.

### 2. Гол MCP хэрэгслүүд (`Key MCP Tools`)
| Хэрэгсэл | Зориулалт | Түгээмэл хэрэглээ |
| :--- | :--- | :--- |
| `session_list` | Нээлттэй баримт ба UI төлөв жагсаах | Идэвхтэй баримтын ID-г олох |
| `doc_inspect` | Бүрэн layer tree ба баримтын төлөв авах | Давхарга, маск, сонголт, хэмжээ шалгах |
| `doc_new` | Шинэ canvas баримт үүсгэх | `doc_new(width=1920, height=1080, name="Banner")` |
| `doc_open` | Дискнээс зураг эсвэл PSD нээх | `doc_open(path="C:\\Users\\uskhu\\photo.png")` |
| `doc_save` / `doc_export` | Баримт хадгалах ба экспортлох | `.pcraft` эсвэл `.png`, `.jpg`, `.webp`, `.psd` болгон гаргах |
| `command_run` | Хөдөлгүүрийн нэг команд ажиллуулах | Шүүлтүүр, давхарга, өнгө засалт хийх |
| `command_batch` | Олон командыг дарааллаар бөөнөөр нь ажиллуулах | Нэмэлт round-trip-гүйгээр олон алхамт засвар хийх |
| `command_list` | Боломжит командууд ба параметрүүдийг харах | Синтакс болон аргумент шалгах |
| `render_preview` | Хавтгайруулсан PNG preview үүсгэх | Одоогийн canvas-ийн дүрсийг шалгах |
| `ui_screenshot` | Десктоп цонхны дэлгэцийн зураг авах | UI-ийн бодит харагдах байдлыг баталгаажуулах |
| `ui_inspect` | Идэвхтэй хэрэгсэл, самбар, цонхыг шалгах | Одоогийн UI төлөвийг таних |

### 3. Хөдөлгүүрийн түгээмэл командууд (`command_run`)
- **Давхарга ба бүлэг (`Layers & Groups`)**:
  - `layer.new.layer` (`{"name": "Layer 1"}`), `layer.duplicate`, `layer.delete`
  - `layer.setProps`: тунгалагжилт болон холих горим тохируулах (`{"opacity": 0.8, "blendMode": "Multiply"}`)
  - `layer.arrange.bringToFront` / `sendToBack` / `bringForward` / `sendBackward`
  - `layer.mergeDown` / `layer.flattenImage`
- **Өнгө ба гэрэлтүүлгийн тохиргоо (`Adjustments & Colors`)**:
  - `layer.newAdjustmentLayer.brightnessContrast`, `levels`, `curves`, `hueSaturation`, `colorBalance`
  - `image.adjustments.desaturate` (идэвхтэй давхаргыг хар цагаан болгох)
- **Canvas ба хувиргалт (`Canvas & Transformations`)**:
  - `image.imageRotation.flipCanvasHorizontal`, `flipCanvasVertical`, `90cw` / `90ccw` / `180`
  - `image.canvasSize`, `image.imageSize`
- **Текст ба вектор (`Text & Vectors`)**:
  - `layer.new.textLayer`, `layer.text.setText`

### 4. Хэрэглэгчтэй хамтран ажиллах 4 алхамт урсгал
1. **Inspect**: `session_list` эсвэл `doc_inspect`-ээр одоогийн нээлттэй файлыг шалгах.
2. **Execute**: `command_run` эсвэл `command_batch`-аар өөрчлөлтийг гүйцэтгэх.
3. **Verify**: `render_preview` эсвэл `ui_screenshot`-оор харагдах үр дүнг баталгаажуулах.
4. **Report**: Хийгдсэн өөрчлөлтийг хэрэглэгчийн хэлээр (жишээ нь Монголоор) товч мэдээлэх.

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Баннер бэлтгэх, зургийн хэмжээ болон өнгийг засах, олон давхаргат PSD/PNG загвар дээр текст болон эффект нэмэх, эсвэл хэрэглэгчийн дэлгэц дээр нээлттэй PhotoCraft файл дээр хамтран засвар хийх үед ашиглана.
- **Зөвлөмж**: Олон алхамт засварт `command_run`-ийг нэг бүрчлэн дуудахын оронд `command_batch` ашиглах ба параметр тодорхойгүй бол эхлээд `command_list`-ээр синтаксийг нь шалгаарай.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Model Context Protocol (MCP)]]
- [[Non-Destructive Image Editing]]
- [[UI Design Assets Pipeline]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\photocraft-assistant\SKILL.md`
