---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/chrome-devtools)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Chrome DevTools MCP Debugging

## Гол санаа
`chrome-devtools` (MCP server) нь AI агент болон хөгжүүлэгчдэд Chrome хөтчийг Model Context Protocol-оор дамжуулан шууд удирдах, вэб хуудасны бүтэц, сүлжээний хүсэлт, CSS стиль болон гүйцэтгэлийг (performance) шинжлэх боломжийг олгодог. Анхны tool дуудалтаар байнгын Chrome profile бүхий хөтөч автоматаар асдаг тул гар ажиллагаагүйгээр UI тест болон алдаа илрүүлэлтийг гүйцэтгэж болно. Хуудасны элементүүдийг текстэд суурилсан snapshot-аар (`uid`) таних нь хурдтай бөгөөд автоматжуулалтад өндөр нарийвчлалтай үр дүн өгдөг.

## Дэлгэрэнгүй

### 1. Үндсэн ойлголт ба Тохиргоо (Core Concepts)
- **Browser lifecycle**: Анхны tool дуудалтаар persistent Chrome profile ашиглан хөтөч автоматаар эхэлнэ. Тохиргоог MCP серверийн CLI аргументаар (`npx chrome-devtools-mcp@latest --help`) удирдана.
- **Нэмэлт горимууд**:
  - `--categoryExtensions`: Chrome extension шалгах, суулгах, удирдах tool-уудыг идэвхжүүлнэ.
  - `--memoryDebugging`: Санах ойн (memory/heap) шинжилгээний tool-уудыг идэвхжүүлнэ.
  - `--slim`: Энэ ур чадвар (`chrome-devtools`) нь `--slim` горимд хамаарахгүй.
- **Page targeting**: Хуудас дээр ажилладаг tool бүрд `pageId` шаардлагатай (`list_pages`-ээр олох эсвэл `new_page`-ийн буцаасан ID-г ашиглах). `--categoryExtensions` идэвхтэй үед `evaluate_script`-д `pageId`-ийн оронд `serviceWorkerId` дамжуулж extension-ий background service worker дотор код ажиллуулж болно.
- **Element interaction**: `take_snapshot` нь хуудасны бүтцийг элемент бүрийн давтагдашгүй `uid`-тай хамт буцаана. Хэрэв элемент олдохгүй бол DOM өөрчлөгдсөн байж болзошгүй тул шинэ snapshot авна.

### 2. Ажлын урсгалын загвар (Workflow Patterns)
| Алхам | Зорилго | Хэрэглэх tool |
|---|---|---|
| 1. Navigate | Хуудас нээх эсвэл шилжих | `navigate_page` эсвэл `new_page` |
| 2. Wait | Хүлээгдэж буй контент ачааллахыг хүлээх | `wait_for` |
| 3. Snapshot | Хуудасны бүтэц ба элемент `uid`-г авах | `take_snapshot` (`pageId`-тай) |
| 4. Interact | Сонгосон `uid` дээр үйлдэл хийх | `click`, `fill` (`pageId`-тай) |

- **Parallel execution**: Олон tool дуудалтыг зэрэг илгээж болох ч дарааллыг хадгална: `navigate → wait → snapshot → interact`.

### 3. Tool сонголт ба Өгөгдлийн үр ашигтай байдал
- **Өгөгдөл багасгах (Efficient data retrieval)**:
  - Том хэмжээний гаралт (screenshot, snapshot, trace)-д `filePath` параметр ашиглах.
  - Хуудаслалт (`pageIdx`, `pageSize`) болон шүүлтүүр (`types`) ашиглан илүүдэл өгөгдлийг хязгаарлах.
  - Шинэчлэгдсэн хуудасны бүтэц заавал хэрэггүй үед input үйлдэл дээр `includeSnapshot: false` тохируулах.
- **Зөв tool сонгох**:
  - Автоматжуулалт/харилцан үйлдэл: `take_snapshot` (текстэд суурилсан, хурдан).
  - Дүрслэлийн шалгалт (Visual inspection): `take_screenshot`.
  - CSS & Styling шалгалт: `get_css_styles` (matched rules, cascade, CSS variables-ийг бүрэн, албан ёсны эх сурвалж гэж үзнэ).
  - Бусад runtime DOM/JS мэдээлэл: `evaluate_script`.

### 4. Chrome Extension тестлэх дараалал
Урьдчилсан нөхцөл: MCP серверийг `--categoryExtensions` тугтай асаасан байх шаардлагатай (`npx chrome-devtools-mcp@latest --categoryExtensions`). Тохиргоог шинэчилсний дараа MCP сервер эсвэл AI клиентийг дахин эхлүүлнэ.
```json
{
  "mcpServers": {
    "chrome-devtools": {
      "command": "npx",
      "args": ["chrome-devtools-mcp@latest", "--categoryExtensions"]
    }
  }
}
```
1. **Install**: `install_extension`-ээр задлагдсан (unpacked) extension-ий хавтсыг суулгах.
2. **Identify**: Хариу эсвэл `list_extensions`-ээс extension ID-г авах.
3. **Trigger Action**: `trigger_extension_action`-аар popup эсвэл side panel-ийг нээх.
4. **Verify Service Worker**: `evaluate_script`-д `serviceWorkerId` дамжуулж (`pageId` болон `args`-ийг орхиж) background төлөвийг шалгах. Хуудас дотор ажиллуулах бол `pageId` дамжуулж `serviceWorkerId`-г орхино.
5. **Verify Page Behavior**: Зорилтот хуудас руу орж `take_snapshot`-аар content script-ийн оруулсан элементийг шалгах.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Вэб хуудасны UI алдаа засах, хөтчийн үйлдлийг автоматжуулах, CSS cascade болон сүлжээний хүсэлтийг шинжлэх, эсвэл Manifest V3 extension-ий service worker ба content script-ийг шалгах үед ашиглана.
- **Алдаа засах (Troubleshooting)**: Хэрэв `chrome-devtools-mcp` хангалтгүй эсвэл хөтөч эхлэхэд алдаа гарвал Chrome DevTools UI (`developer.chrome.com/docs/devtools`, `/ai-assistance`) болон `chrome-devtools-mcp` баримт бичгийн troubleshooting хэсгийг ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Chrome DevTools CLI Automation]]
- [[Chrome Extensions]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\chrome-devtools\SKILL.md`
