---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/troubleshooting)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Troubleshooting

## Гол санаа
Chrome DevTools MCP серверийн холболт, эхлүүлэлт болон target (хуудас)-тай холбоотой алдааг системтэйгээр оношилж засах 6 алхамт оношилгооны аргачлал (Troubleshooting Wizard) юм. Энэ нь таамгаар тохиргоо өөрчлөхийн оронд эхлээд MCP тохиргооны файлыг уншиж, түгээмэл алдааны хэв маягийг ялгаад, баталгаажсан алхам бүрийг дарааллаар шалгах замаар серверийн ажиллагааг хурдан сэргээхэд тусалдаг.

## Дэлгэрэнгүй

### 6 Алхамт Оношилгооны Дараалал (Step-by-Step Diagnostic Process)

| Алхам | Үйлдэл | Шалгах зүйлс ба Тайлбар |
| :--- | :--- | :--- |
| **Step 1: Find & Read Configuration** | MCP тохиргооны файлыг хайж унших | Workspace дотор `.mcp.json`, `.vscode/mcp.json`, `gemini-extension.json`, `.gemini/settings.json` (эсвэл `~/.claude.json`) файлуудыг хайж, буруу flag/argument, дутуу environment variable, эсвэл тохирохгүй орчинд `--autoConnect` ашигласан эсэхийг шалгана. Файл олдохгүй тохиолдолд л хэрэглэгчээс тохиргооны агуулгыг асууна. |
| **Step 2: Triage Common Connection Errors** | Түгээмэл холболтын алдааг ангилах | Баримт бичиг рүү орохоос өмнө алдааны мессеж нь доорх мэдэгдэж буй хэв маягтай таарч буй эсэхийг шалгана. |
| **Step 3: Read Known Issues** | Мэдэгдэж буй асуудлуудыг шалгах | `ChromeDevTools/chrome-devtools-mcp` репо дахь `docs/troubleshooting.md`-ийг уншиж Sandboxing хязгаарлалт (macOS Seatbelt, Linux containers), WSL шаардлага, `--autoConnect` handshake/timeout болон **ажиллаж буй Chrome 144+** шаардлагыг тулгана. |
| **Step 4: Formulate a Configuration** | Орчинд тохирсон MCP тохиргоо бэлдэх | OS ба MCP client-аас хамаарч зөв JSON snippet болон CLI flag-ийг санал болгоно. |
| **Step 5: Run Diagnostic Commands** | Шууд CLI оношилгооны команд ажиллуулах | Node.js орчин, суулгалт болон verbose log-ийг терминалаас шалгана. |
| **Step 6: Check GitHub Issues** | GitHub дээр ижил алдаа хайх | `gh` CLI байвал ижил issue хайж, эсвэл GitHub Issues/Discussions руу чиглүүлнэ. |

### Түгээмэл Алдаа ба Шинж Тэмдгийн Ялгалт (Error & Symptom Triage)

1. **Алдаа: `Could not find DevToolsActivePort`**
   - Энэ нь `--autoConnect` функц ажиллаж буй, debug хийх боломжтой Chrome-ийн файлыг олж чадахгүй байгаа онцлог алдаа бөгөөд шууд `--browserUrl` руу шилжүүлэхээс өмнө дараах дарааллыг яг мөрдөнө:
     1. Тухайн Chrome хувилбар (жишээ нь алдаанд дурдсан бол Chrome Canary) одоо ажиллаж байгаа эсэхийг хэрэглэгчээс баталгаажуулах.
     2. Ажиллаж байвал Chrome-д шинэ tab нээгээд `chrome://inspect/#remote-debugging` хаяг руу орж **'Enable remote debugging'** чагтыг идэвхжүүлэхийг чиглүүлэх.
     3. Хоёр алхам баталгаажсаны дараа эхлээд зөвхөн `list_pages` tool-ийг дуудаж холболтыг шалгах (анхны хүнд командыг шууд давтахгүй).
     4. `list_pages` амжилттай болвол асуудал шийдэгдэнэ; дахин ижил алдаа гарвал `--browserUrl` эсвэл sandboxing асуудлыг шалгана.
2. **Шинж тэмдэг: Сервер эхэлсэн ч шинэ хоосон профайл үүсгэх**
   - `list_pages` хоосон жагсаалт буцаах эсвэл одоо байгаа Chrome-той холбогдохын оронд шинэ профайл нээвэл flag-ийн үсгийн алдааг шалгана (жишээ нь: `--autoConnect`-ийн оронд `--autoBronnect` бичсэн байх).
3. **Шинж тэмдэг: Цөөн хэдэн tool л харагдах (Missing Tools)**
   - Зөвхөн `list_pages`, `list_console_messages`, `get_console_message`, `list_network_requests` зэрэг tool харагдаж байвал MCP client нь **read-only mode** горимд байна.
   - `chrome-devtools-mcp`-ийн бүх tool нь `readOnlyHint: true` (аюулгүй унших) эсвэл `readOnlyHint: false` (`emulate`, `click`, `navigate_page` зэрэг төлөв өөрчлөх) шошготой байдаг тул бүрэн tool авахын тулд MCP client-ийн read-only горимыг (жишээ нь Gemini CLI-ийн "Plan Mode") унтраах шаардлагатай.
4. **Шинж тэмдэг: Extension tool-үүд алга болох эсвэл ажиллахгүй байх**
   - `install_extension` зэрэг tool дутуу бол MCP серверийн тохиргоонд `--categoryExtensions` flag дамжуулсан эсэхийг шалгана.
5. **Бусад түгээмэл алдаанууд:**
   - `Target closed`
   - `"Tool not found"` (`--slim` flag ашиглавал зөвхөн navigation, script evaluation, screenshot tool-үүд л идэвхжинэ)
   - Missing `pageId` (хуудас дээрх tool-үүд `pageId` шаарддаг тул `list_pages` дуудаж идэвхтэй ID авна)
   - `ProtocolError: Network.enable timed out` эсвэл `The socket connection was closed unexpectedly`
   - `Error [ERR_MODULE_NOT_FOUND]: Cannot find module`
   - Sandboxing болон host validation алдаанууд.

### Тохиргооны Засвар ба Оношилгооны CLI Командууд

- **Sandbox (жишээ нь Claude Desktop) эсвэл орчны тохируулга:**
  - `--autoConnect`-ийн оронд `--browser-url=http://127.0.0.1:9222` ашиглах.
  - Debug log бичихэд `--logFile <absolute_path_to_log_file>` нэмэх.
  - Windows дээр Codex ашиглаж байвал `startup_timeout_ms`-ийг нэмэгдүүлэх (жишээ нь `20000`).
- **Терминалын оношилгоо:**
```bash
npx chrome-devtools-mcp@latest --help
NODE_DEBUG=* npx chrome-devtools-mcp@latest --logFile=/tmp/cdm-test.log
gh issue list --repo ChromeDevTools/chrome-devtools-mcp --search "<error snippet>" --state all
```

## Практикт хэрэглэх нь
- `list_pages`, `new_page`, эсвэл `navigate_page` tool дуудах үед алдаа гарсан тохиолдолд.
- Chrome DevTools MCP сервер эхлэхгүй гацах, timeout өгөх, эсвэл зарим tool (`click`, `install_extension` гэх мэт) жагсаалтад харагдахгүй үед.
- `--autoConnect` ажиллахгүй `Could not find DevToolsActivePort` алдаа өгч, шинэ хоосон Chrome профайл нээгээд байгаа үед эхлээд тохиргооны файлыг шалгаад дээрх 6 алхмыг дарааллаар хэрэгжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Chrome DevTools MCP]]
- [[Model Context Protocol]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\troubleshooting\SKILL.md`
