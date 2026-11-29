---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/memory-leak-debugging)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Memory Leak Debugging

## Гол санаа
**Memory Leak Debugging** нь JavaScript болон Node.js програмуудад үүсдэг санах ойн алдагдал, өндөр санах ойн хэрэглээ болон OOM (Out of Memory) алдааг **Chrome DevTools MCP** санах ойн хэрэгслүүдийн тусламжтайгаар системтэй илрүүлж засах арга зүй юм. Маш том хэмжээтэй `.heapsnapshot` файлуудыг шууд уншихын оронд MCP tool-үүдээр baseline болон давтагдсан үйлдлийн дараах snapshot-уудыг харьцуулж, объект яагаад garbage collection-д орохгүй баригдаад байгааг **retaining paths** болон **dominator chains** шинжилгээгээр тогтоодог.

## Дэлгэрэнгүй

### 1. Урьдчилсан нөхцөл ба суурь зарчим
- **Server Flag:** `compare_heapsnapshots`, `get_heapsnapshot_details` зэрэг ахисан түвшний хэрэгслүүд зөвхөн Chrome DevTools MCP серверийг `--memoryDebugging` тугтай асаасан үед ажиллана (байхгүй бол MCP тохиргооны файлаас шалгана).
- **Raw файл шууд уншихгүй байх:** `.heapsnapshot` файлууд асар том тул токенийг дэмий үрэхгүйн тулд заавал MCP tool-ээр хураангуйлж, харьцуулж шалгана.
- **Тусгаарлах:** Алдагдал нь хөтөч талд (client-side) уу, Node.js сервер талд (server-side) үү гэдгийг эхлээд ялгана.
- **Санах ой чөлөөлөх:** Шалгалт дууссаны дараа MCP серверийн барьж буй санах ойг чөлөөлөхийн тулд ачаалсан snapshot бүр дээр `close_heapsnapshot` дуудна.

### 2. Оношилгооны 4 шаттай ажлын урсгал (Workflow)
1. **Snapshot авах (Capturing Snapshots):**
   - `click`, `navigate_page`, `fill` зэрэг хуудасны хэрэгслээр (`pageId` зааж) хэрэглэгчийн үйлдлийг хийж, дараа нь анхны төлөвт буцаан санах ой сулрах эсэхийг шалгана.
   - Алдагдлыг тодруулахын тулд ижил үйлдлийг **10 удаа давтана**.
   - `take_heapsnapshot` ашиглан **baseline**, **target** (үйлдлийн дараа), **final** (буцаасны дараа) гэсэн 3 цэгт `.heapsnapshot` хадгална.
2. **Snapshot харьцуулах (Comparing Snapshots):**
   - Snapshot бүрийн ерөнхий дүнг `get_heapsnapshot_summary`-аар шалгана.
   - `compare_heapsnapshots`-ийг эхлээд `classIndex`-гүйгээр ажиллуулж нийт зөрүүг (summary diff) харсны дараа сэжигтэй өсөлттэй ангийн `classIndex`-ийг дамжуулж нарийвчлан шалгана.
3. **Retainers болон Dominator гинж шалгах:**
   - Сэжигтэй ангийн объектуудыг `get_heapsnapshot_class_nodes`-оор жагсаана.
   - Яагаад санах ойд баригдсаныг олохын тулд `get_heapsnapshot_retainers`, `get_heapsnapshot_retaining_paths`, `get_heapsnapshot_dominators`, `get_heapsnapshot_edges` ашиглана.
   - Тодорхой `nodeId`-ийн хэмжээ, төрөл, зай (distance), DOM салангид байдлыг `get_heapsnapshot_object_details`-оор; стринг өсөлт давамгайлбал `get_heapsnapshot_duplicate_strings`-ээр шалгана.
4. **Ангилсан шүүлтүүрээр нарийвчлах (Categorized Filters):**
   `get_heapsnapshot_details` эсвэл `get_heapsnapshot_class_nodes`-ийг `filterName` параметртай ашиглана:
   - `objectsRetainedByDetachedDomNodes` — Санах ойд үлдсэн салангид DOM элементүүд.
   - `objectsRetainedByEventHandlers` — Устгагдаагүй event listener-үүдийн барьж буй объектууд.
   - `objectsRetainedByContexts` — Closure эсвэл гүйцэтгэлийн контекстэд гацсан объектууд.
   - `objectsRetainedByConsole` — `console` лог хийснээс болж хадгалагдсан объектууд.

### 3. Түгээмэл санах ойн алдагдлын 5 хэлбэр ба засвар (`common-leaks.md`)
| Алдагдлын төрөл | Шалтгаан | Засварлах арга |
|---|---|---|
| **1. Uncleared Event Listeners** | `window`, `document` зэрэг урт настай объект дээрх listener-ийг цэвэрлэхгүй үлдээх | Компонент unmount хийх эсвэл шаардлагагүй үед заавал `removeEventListener` дуудах |
| **2. Detached DOM Nodes** | DOM модноос устсан ч JS хувьсагчид лавлагаатай үлдэх (заримдаа зориудын кэш байж болдог) | **Хэрэглэгчээс заавал эхэлж асуух** (зориудын кэш байж магадгүй); батлагдвал лавлагааг `null` болгох эсвэл scope хязгаарлах |
| **3. Unintentional Global Variables** | `var`/`let`/`const`-гүй зарлах (non-strict mode) эсвэл `window`-д шууд хадгалах | Strict mode ашиглах, хувьсагчийг зөв зарлах, глобал төлөвөөс зайлсхийх |
| **4. Closures** | Гаднах scope-ийн том объектын лавлагааг closure санамсаргүйгээр барьж үлдэх | Хэрэггүй болсон том объектыг `null` болгох эсвэл илүүц хувьсагч барихгүйгээр дахин бичих |
| **5. Unbounded Caches / Arrays** | Хязгааргүй өсдөг кэш (Object, Array, Map) | Хэмжээний хязгаар тавих, **LRU cache** ашиглах, эсвэл объектын амьдралын мөчлөгтэй холбоотой өгөгдөлд `WeakMap` / `WeakSet` хэрэглэх |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Вэб апп эсвэл Node.js үйлчилгээний санах ой тасралтгүй өсөх, Out-Of-Memory (OOM) алдаа гарах, эсвэл Chrome DevTools MCP ашиглан heap snapshot авч харьцуулах шаардлагатай үед.
- **Чухал анхааруулга:** Detached DOM node илэрвэл зарим вэбсайт навигацийн модыг хурдасгахын тулд зориуд кэш хийдэг тул кодоос лавлагааг `null` болгохоос өмнө заавал хэрэглэгчид мэдэгдэж баталгаажуулна. Мөн шалгалтын төгсгөлд `close_heapsnapshot`-ийг мартуузай.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Chrome DevTools MCP & Performance Profiling]]
- [[JavaScript Garbage Collection & Memory Management]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\memory-leak-debugging\SKILL.md`
