---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/mcp-app-development)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# MCP App Development (Interactive Tool UI)

## Гол санаа
**MCP App** гэдэг нь өөрийн интерактив UI-г дагалдуулан хүргэдэг MCP tool бөгөөд серверийн `_meta` нь ижил сервер дээрх `ui://` нөөцийг (HTML баримт бичиг) зааж өгдөг. Antigravity уг нөөцийг тусгаарлагдсан iframe (isolated origin) дотор харуулж, `postMessage` дээрх JSON-RPC протоколоор харилцдаг тул апп нь харилцан ярианы цонх (inline), хажуугийн самбар (`aux_pane`), эсвэл зүүн талын цэснээс бүтэн хуудсаар (`global`) ажиллах боломжтой болдог. Энэ архитектур нь `ext-apps` (SEP-1865) стандарт болон Antigravity-ийн өргөтгөлүүдийг нэгтгэн, моделийн текст хариултаас хальсан баялаг UI туршлагыг аюулгүй орчинд бүтээх боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Сервер талын бүтэц (Server Side)
- **UI нөөц зарлах:** Аппыг `ui://` URI болон `text/html;profile=mcp-app` MIME төрөлтэйгөөр серверлэнэ. HTML нь цонх нээгдэх бүрт татагддаг, trajectory-д хадгалагддаггүй бөгөөд дээд хэмжээ нь **10 MiB** байна.
- **Нөөцийн `_meta.ui` талбарууд:**
  - `csp`: зөвхөн origin бичих `connectDomains`, `resourceDomains`, `frameDomains`, `baseUriDomains` (жишээ нь `https://cdnjs.cloudflare.com`).
  - `prefersBorder` (bool): хүрээ зурах эсэх.
- **Tool-ийг UI-тай холбох ба хостын дүрэм:**
```python
APP_URI = "ui://tasks/app.html"

INLINE = {"ui": {"resourceUri": APP_URI}}
PANE = {
    "ui": {"resourceUri": APP_URI},
    "com.google.antigravity/ui": {
        "entrypoints": [
            {"type": "aux_pane", "title": "Tasks"},
            {"type": "global", "title": "Tasks"},
        ]
    },
}
APP_ONLY = {"ui": {"visibility": ["app"]}}

mcp.tool(title="Create a task board", meta=INLINE)(create_board)
mcp.tool(name="open_tasks", title="Tasks", meta=PANE)(open_tasks)
mcp.tool(meta=APP_ONLY)(app_save_board)
mcp.resource(APP_URI, name="Tasks app",
             mime_type="text/html;profile=mcp-app",
             meta={"ui": {"prefersBorder": False}})(app_html)
```
- **Заавал мөрдөх дүрмүүд:**
  - `resourceUri` заавал `ui://`-аар эхэлнэ (хуучин `_meta["ui/resourceUri"]` мөн дэмжигдэнэ).
  - `visibility`: `"model"` ба/эсвэл `"app"`. `["app"]` нь модельд харагдахгүй бөгөөд зөвхөн апп дуудах боломжтой.
  - Entrypoint (`aux_pane`, `global`) нээгдэхдээ tool-ийг **`{}`** хоосон аргументтай дууддаг тул бүх аргументыг optional болгож, анхдагч харагдац буцаана.
  - Trajectory алхамд хадгалагдах `CallToolResult` нь **1 MiB** хязгаартай; түүнээс их өгөгдлийг `["app"]` горимтой тусдаа tool-ээр татна.
  - **Үр дүн буцаах:** Модель унших `content` (текст) болон апп дүрслэх `structuredContent`-ийг хоёуланг нь буцаана. Нууц эсвэл модельд харуулахгүй мэдээллийг `content`-д бүү хий.

### 2. Апп талын SDK ба амьдралын мөчлөг (App Side & Lifecycle)
Аппыг `@modelcontextprotocol/ext-apps` (`App` класс, эсвэл React дээр `useApp`, `useHostStyles`) ашиглан **нэг self-contained HTML файл** (Vite + `vite-plugin-singlefile` эсвэл `esbuild --bundle`) болгож багцална. `postMessage` гүүрийг гараар бичихгүй.

```ts
import { App, applyDocumentTheme, applyHostStyleVariables } from '@modelcontextprotocol/ext-apps';

const app = new App({name: 'Tasks', version: '1.0.0'}, {});

// Мэдэгдэл алдахгүйн тулд connect()-оос ӨМНӨ бүртгэнэ
app.ontoolinput = ({arguments: args}) => renderLoading(args);
app.ontoolresult = (result) => render(result.structuredContent);
app.onhostcontextchanged = (ctx) => {
  if (ctx.theme) applyDocumentTheme(ctx.theme);
  if (ctx.styles?.variables) applyHostStyleVariables(ctx.styles.variables);
};

await app.connect();
const ctx = app.getHostContext();
if (ctx?.theme) applyDocumentTheme(ctx.theme);
if (ctx?.styles?.variables) applyHostStyleVariables(ctx.styles.variables);
```

- **Амьдралын мөчлөгийн гол онцлог:** `app.connect()` нь `ui/initialize` болон `ui/notifications/initialized` илгээнэ. Antigravity нь `ui/resource-teardown` илгээдэггүй ба цонх хаагдах эсвэл дахин ачаалагдахад in-flight хүсэлтүүдийг шууд тасалдаг тул өөрчлөлт гарах бүрт `app.callServerTool` ашиглан сервер дээр шууд хадгална.

### 3. Аппаас хост болон сервер рүү хийх дуудалтууд
Эхлээд `app.getHostCapabilities()` шалгана (жишээ нь `global` харагдацад харилцан яриа байхгүй тул `message`, `updateModelContext` идэвхгүй байна):

| SDK дуудалт | Capability | Antigravity дахь ажиллагаа |
|---|---|---|
| `app.callServerTool()` | `serverTools` | Зөвхөн өөрийн серверийн `"app"` visibility-тэй tool-ийг дуудна (хамгийн ихдээ 4 зэрэг хүсэлт). |
| `app.sendMessage()` | `message` | Зөвхөн текст мессеж илгээнэ; `_meta: {"com.google.antigravity/message": {"target": "new"}}` бол шинэ background conversation үүсгэнэ. |
| `app.updateModelContext()` | `updateModelContext` | Хэрэглэгчийн дараагийн мессежид `text` болон `resource_link` контекст pill болгон хавсаргана (зөвхөн хэрэглэгчийн үйлдлийн хариуд). |
| `app.openLink()` | `openLinks` | Зөвхөн `http`/`https` холбоос гадна нээнэ. |
| `com.google.antigravity/toggle-aux-pane` | (зарлагдаагүй) | `app.request()`-ээр `{"tabType": "fileView", "uri": "file:///..."}` илгээж workspace файлыг side pane-д нээнэ (бусад хост `-32601` буцаана). |
| Auto-resize | анхдагч асаалттай | Зөвхөн inline үед 150px-ээс 800px хүртэл өснө; `aux_pane`/`global` үед контейнерыг дүүргэнэ. |

### 4. Тусгаарлалт, CSP болон Темийн тохиргоо (Isolation, CSP & Theming)
- **Хадгалалт:** Iframe бүр өвөрмөц/тусгаарлагдсан origin дээр ажилладаг тул `localStorage`, `IndexedDB`, cookies найдваргүй эсвэл устдаг. Бүх төлөвийг сервер дээр app-only tool-ээр хадгална.
- **CSP:** Анхдагч бодлого нь `default-src 'none'` (inline script/style болон `data:`/`blob:` зураг/фонт зөвшөөрөгдөнө; `fetch`/WebSocket хаалттай). Шаардлагатай үед `_meta.ui.csp` ашиглах ч итгэмжлэлийн аюулгүй байдал, аудит хийхийн тулд `connectDomains`-оос илүү `tools/call`-ийг илүүд үзнэ.
- **Темийн хувьсагчууд:** `--color-background-*`, `--color-text-*`, `--color-border-*`, `--color-ring-*`, `--font-sans` зэрэг стандарт CSS хувьсагчуудад заавал fallback утга бичнэ.

### 5. Багцлах, хурдан хөгжүүлэлт ба алдаа засах (Packaging & Debugging)
Plugin-ийг `~/.gemini/config/plugins/<name>/` дотор (`plugin.json`, `mcp_config.json`, `bin/`, `assets/logo.svg`) байрлуулна. Сервер нь `<plugin>_<server>` гэж нэршигддэг ба `${PLUGIN_ROOT}`, `${PLUGIN_DATA}` хувьсагч ашиглана. UI-г хурдан хөгжүүлэхдээ HTML замыг env var-аар (`TASKS_APP_HTML`) уншуулбал дахин build хийхгүйгээр view-г дахин нээхэд шинэчлэгдэнэ.

| Шинж тэмдэг | Шалгах зүйл |
|---|---|
| Аппын оронд алдаа гарна | MIME `text/html;profile=mcp-app`, 10 MiB-аас бага хоосон бус текст, сервер `resources` capability зарласан эсэх. |
| Хоосон хүрээ (Blank frame) | `app.connect()` ажиллаагүй эсвэл CSP блоклосон; бүх кодыг нэг HTML-д bundle хийх эсвэл `resourceDomains` нэмэх. |
| Input харагдавч өгөгдөлгүй | Үр дүн 1 MiB давсан эсвэл `ontoolresult`-ийг `connect()`-ийн дараа бүртгэсэн. |
| `tools/call` бүтэлгүйтнэ | Tool идэвхгүй, `visibility`-д `"app"` байхгүй, өөр серверийнх, эсвэл 4 хүсэлт зэрэг явж байна. |
| Өнгө буруу шинэчлэгдэнэ | `onhostcontextchanged` дотор `styles.variables` дахин хэрэглэх эсвэл `useHostStyles` ашиглах. |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** MCP tool-ийн үр дүнг зөвхөн текстээр бус интерактив самбар, хүснэгт, диаграм, маягт хэлбэрээр харилцан яриа дотор болон хажуугийн самбарт харуулах, эсвэл хэрэглэгчийн үйлдлээр буцаан сервер/модельтой харилцах шаардлагатай үед.
- **Шалгах гол зүйлс:** Сервер `resources` зарласан эсэх, entrypoint аргументууд бүгд optional эсэх, апп 1 MiB-аас том өгөгдлийг тусдаа app-only tool-ээр татаж байгаа эсэх, мөн хадгалалтыг клиентэд бус серверт хийж байгаа эсэхийг нягтлах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[MCP v1.x Server Architecture]]
- [[MCP Client Sampling & Multi-Model Critic]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\mcp-app-development\SKILL.md`
