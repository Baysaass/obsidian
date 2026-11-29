---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/chrome-devtools-cli)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Chrome DevTools CLI Automation

## Гол санаа
`chrome-devtools-cli` нь `chrome-devtools-mcp` боломжуудыг терминал болон shell скриптээс шууд ажиллуулах командын мөрийн (CLI) интерфэйс юм. Энэ нь background серверийг далд автоматаар эхлүүлж, команд хооронд хөтчийн төлөвийг (state) хадгалдаг тул давтагддаг E2E шалгалт, гүйцэтгэлийн хэмжилт (trace, Lighthouse), санах ойн heap шинжилгээ болон сүлжээний хяналтыг скриптээр автоматжуулахад тохиромжтой.

## Дэлгэрэнгүй

### 1. Ажлын урсгал ба Командын бүтэц
- **Серверийн удирдлага**: Tool-үүдийг шууд дуудна; background сервер автоматаар эхэлдэг тул ашиглах бүрийн өмнө `start`/`status`/`stop` ажиллуулах шаардлагагүй (зөвхөн тусгай туг идэвхжүүлэх эсвэл visible browser `--headless=false` үед service management ашиглана).
- **3 алхамт цикл**:
  1. `chrome-devtools list_pages` — идэвхтэй хуудасны `pageId`-г олох.
  2. `chrome-devtools take_snapshot <pageId>` — элементүүдийн `<uid>`-г авах (жишээ нь `uid=1_1 heading "Example Domain" level="1"`).
  3. `chrome-devtools click <pageId> <uid>` эсвэл `fill <pageId> <uid> <value>` — үйлдэл гүйцэтгэх.
- **Синтакс ба Гаралт**:
  - Ерөнхий хэлбэр: `chrome-devtools <tool> [arguments] [flags]`
  - Заавал шаардлагатай аргументыг байрлалаар (positional), нэмэлт тохиргоог flag хэлбэрээр дамжуулна (`--help` ашиглаж болно).
  - Анхдагч гаралт нь Markdown маягийн текст; бүтэцлэгдсэн өгөгдөл хэрэгтэй бол `--output-format=json` өгнө.
- **Файлын хандалтын эрх**: Анхдагчаар `--allowUnrestrictedPaths=true` байдаг тул `--filePath`, `--outputDirPath`, `upload_file` нь системийн аль ч файлд хандана. Хязгаарлах бол `--allowUnrestrictedPaths=false` (зөвхөн OS temp хавтас) дамжуулна.

### 2. Гол CLI командуудын ангилал
| Ангилал | Жишээ командууд | Тайлбар |
|---|---|---|
| **Input Automation** | `click 1 "id"`, `fill 1 "id" "text"`, `drag 1 "src" "dst"`, `hover`, `press_key 1 "Control+A"`, `type_text 1 "hello" --submitKey "Enter"`, `upload_file 1 "id" "file.txt"`, `handle_dialog 1 accept` | `--includeSnapshot true` тугаар үйлдлийн дараах snapshot-ийг шууд авч болно |
| **Navigation** | `list_pages`, `new_page "<url>"`, `navigate_page 1 --url "<url>"`, `select_page 1 --bringToFront true`, `close_page 1` | `--isolatedContext "ctx"`, `--ignoreCache true`, `--initScript` дэмжинэ |
| **Emulation** | `emulate 1 --networkConditions "Offline"`, `--cpuThrottlingRate 4 --geolocation "0,0"`, `--colorScheme "dark" --viewport "1920x1080"`, `resize_page 1 1920 1080` | `emulate` дуудалт бүр өмнөх тохиргоог дардаг (`--extraHttpHeaders`-аас бусад), тиймээс бүх тохиргоог нэг дор өгнө |
| **Performance & Lighthouse** | `performance_start_trace 1 --reload true --autoStop true --filePath "t.json.gz"`, `performance_stop_trace 1`, `performance_analyze_insight 1 "NAVIGATION_0" "LCPBreakdown"`, `lighthouse_audit 1 --mode "navigation" --outputDirPath ./out` | Гүйцэтгэлийн trace, LCP задлан шинжилгээ, Lighthouse аудит |
| **Network & Console** | `list_network_requests 1 --resourceTypes fetch`, `get_network_request 1 --reqid 1 --responseFilePath "res.md"`, `list_console_messages 1 --types error` | Пагинаци (`--pageSize`, `--pageIdx`) ба хадгалсан хүсэлт/лог шүүх |
| **Debugging & Capture** | `evaluate_script "() => document.title" --pageId 1`, `get_css_styles 1 "1_4"`, `take_screenshot 1 --fullPage true`, `screencast_start 1 --filePath "screen.mp4"`, `screencast_stop 1` | JS гүйцэтгэл, CSS шинжилгээ, зураг болон MP4 бичлэг |

### 3. Нарийвчилсан болон Туршилтын командууд
- **Memory Debugging (`--memoryDebugging=true`)**: `take_heapsnapshot 1 "./snap.heapsnapshot"` авсны дараа `get_heapsnapshot_summary`, `compare_heapsnapshots`, `get_heapsnapshot_details`, `get_heapsnapshot_class_nodes`, `get_heapsnapshot_dominators`, `get_heapsnapshot_duplicate_strings`, `get_heapsnapshot_retaining_paths`, `close_heapsnapshot` командуудаар санах ойн алдагдлыг (memory leak) шинжилнэ.
- **Extensions & PWA**: `list_extensions`, `install_extension`, `reload_extension`, `trigger_extension_action`, `uninstall_extension`; мөн `--categoryPwa=true` үед `install_pwa`, `launch_pwa`, `get_os_app_state`, `uninstall_pwa`.
- **Experimental Features**: `click_at` (`--experimentalVision=true`), `list_webmcp_tools` / `execute_webmcp_tool` (`--categoryExperimentalWebmcp=true`), `list_3p_developer_tools` / `execute_3p_developer_tool` (`--categoryExperimentalThirdParty=true`).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Хөтчийн үйлдлийг bash/shell скрипт болгон хадгалах, CI/CD буюу локал орчинд Lighthouse аудит, сүлжээний бичлэг, heap snapshot харьцуулалт болон давтагддаг UI урсгалыг терминалаас удирдах үед ашиглана.
- **Анхаарах зүйлс**: `emulate` командыг ашиглахдаа сүлжээ, viewport, CPU throttling зэрэг бүх тохиргоог нэг команд дотор цуг дамжуулна (эс бөгөөс өмнөх нь устана). Серверийг гараар удирдах шаардлагатай үед `start`, `status`, `stop` командуудыг хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Chrome DevTools MCP Debugging]]
- [[Chrome Extensions]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\chrome-devtools-cli\SKILL.md`
