---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (modern-web/chrome-extensions)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Chrome Extensions

## Гол санаа
Орчин үеийн Chrome Extension хөгжүүлэлт нь **Manifest V3 (MV3)** стандартад бүрэн шилжсэн бөгөөд аюулгүй байдал (CSP), богино настай background орчин (ephemeral service worker), мөн нарийвчилсан зөвшөөрлийн загварыг хатуу мөрдөхийг шаарддаг. Амжилттай бүтээж Chrome Web Store (CWS)-д нийтлэхийн тулд API-ийн нарийн хязгаарлалтуудыг (жишээ нь `chrome.offscreen`, `activeTab`, `chrome.windows`, `userScripts`) алдаагүй хэрэгжүүлж, хэрэглэгчийн ашиг тус болон зөвшөөрлийн үндэслэлийг `CHROMEWEBSTORE.md` баримтаар нягт бэлтгэх шаардлагатай.

## Дэлгэрэнгүй

### 1. Manifest V3-ийн Заавал Мөрдөх Дүрмүүд (Mandatory Rules)
Manifest V2 API (`background.scripts`, `chrome.browserAction`, `chrome.tabs.executeScript`) болон HTML доторх inline script / inline event handler-ийг хэзээ ч ашиглахгүй.

| Сэдэв | Алдаатай хэв маяг | Зөв шийдэл (MV3) |
|---|---|---|
| **Icons** | Байхгүй файл заах эсвэл нэг файлыг бүх хэмжээнд давтах | Хэмжээ бүрээр (16, 48, 128px) бодит PNG файл үүсгэх эсвэл `"icons"`/`"default_icon"` талбарыг бүрэн хасах |
| **Side Panel** | Зөвхөн `manifest.json`-д `"side_panel"` зарлах | `chrome.action.onClicked`-аас `chrome.sidePanel.open()` дуудах, эсвэл `setPanelBehavior({ openPanelOnActionClick: true })` ашиглах (`openPanelOnActionIconClick` биш, мөн `default_popup`-тай хамт хэрэглэхгүй) |
| **Code Execution (CSP)** | Extension хуудас дээр `eval()`, `new Function()` ашиглах | `manifest.json` `"sandbox"` + `postMessage`, Blob URL (`URL.createObjectURL`), эсвэл `iframe.srcdoc` ашиглах |
| **Service Worker State** | Глобал хувьсагчид төлөв хадгалах (~30 сек дараа устана) | `chrome.storage.local` / `chrome.storage.session`-д хадгалах; `setTimeout`/`setInterval`-ийн оронд `chrome.alarms` ашиглах |
| **Async/Await & Messaging** | `.then()` гинж ашиглах; `onMessage` дотор `return true` мартах | Бүх газарт `async/await` ашиглах; async хариу буцаах `runtime.onMessage` дотор `return true` буцаах |
| **Content Script DOM** | Олон DOM элементийг нэг дор өөрчилж main thread гацаах | `requestAnimationFrame`-аар багцалж (жишээ нь 20-оор), `scheduler.yield()`-ээр завсарлага өгөх |
| **`chrome.action` & `tabs`** | Manifest-д `"action"` түлхүүргүй `chrome.action.*` дуудах | Наад зах нь `{"action": {}}` зарлах; `tab.url` авах бол `"tabs"` permission нэмэх |
| **`activeTab` vs `tabs`** | Side panel / popup доторх товчоос `activeTab` найдах | `activeTab` зөвхөн шууд user gesture дээр ажилладаг тул side panel/popup-д `tabs` + `host_permissions` ашиглах |
| **Offscreen Documents** | Offscreen дотор `chrome.downloads`, `chrome.action`, `chrome.tabs` дуудах | Offscreen нь зөвхөн `chrome.runtime.sendMessage`/`onMessage`, `getURL` ба Web APIs (MediaRecorder, Canvas, Audio) ашиглаж, service worker-тэй мессежээр холбогдоно |
| **Tab/Desktop Capture** | Давхар даралт хамгаалалтгүй `tabCapture` эсвэл `targetTab`-гүй `desktopCapture` | `chrome.storage.session`-д `'idle' → 'starting' → 'recording' → 'stopping'` state lock хийх; `desktopCapture`-т `"tabs"` зөвшөөрөлтэй `targetTab` дамжуулах |
| **Бусад нарийн дүрмүүд** | `chrome.windows.query()` дуудах; `permissions.request()` өмнө `await` хийх | `chrome.windows.getAll`/`getLastFocused`/`getCurrent` ашиглах; `onMessage` дотор gesture алдахгүйн тулд эхний мөрөнд `await`-гүйгээр `permissions.request()` дуудах |

- **Нэмэлт анхаарах зүйлс**:
  - `chrome.identity`: Dev болон Store ID өөр байдаг тул хөгжүүлэлтийн үед `manifest.json`-д `"key"` талбар нэмж тогтворжуулж, нийтэлсний дараа OAuth client ID-г шинэчилнэ.
  - `chrome.devtools.panels.create()`: HTML зам нь extension-ий үндсэн хавтаснаас (root) эхэлнэ.
  - `chrome.notifications`: `iconUrl` бодит файл эсвэл `OffscreenCanvas`-аар үүсгэсэн data URL байх ёстой.
  - `chrome.userScripts`: Эхлээд `isUserScriptsAvailable()` шалгах, `runtime.onInstalled` (`"update"`) дээр `chrome.storage`-аас дахин бүртгэх, мессеж дамжуулахад `configureWorld({ messaging: true })` болон `onUserScriptMessage` ашиглах, `id` нь `_`-ээр эхлэхгүй байх.
  - Prompt API (`LanguageModel`): Service worker, popup, side panel бүгдэд нэмэлт зөвшөөрөлгүй ажиллана (`LanguageModel.params()` дэмжинэ).

### 2. Chrome Web Store-д Нийтлэх (Publishing & `CHROMEWEBSTORE.md`)
Төслийн үндсэн хавтсанд `CHROMEWEBSTORE.md` файлыг үүсгэж, manifest, UI, зөвшөөрөл, өгөгдөл цуглуулалт өөрчлөгдөх бүрд шинэчилнэ.
- **Тайлбарын стандарт**: Техникийн дотоод бүтцийг (`MutationObserver`, `Shadow DOM`, `service worker`, `declarativeNetRequest`) биш, хэрэглэгчид өгөх бодит үнэ цэнийг тодорхой бичнэ.
- **Зөвшөөрлийн үндэслэл (Permissions Justification)**: `permissions` болон `host_permissions` бүр дээр энгийн англи хэлээр тодорхой шалтгаан бичнэ ("Needed to work" гэж бичвэл татгалзана).
- **Нийтлэхийн өмнөх шалгалт (Pre-Publish Checklist)**:
  - Зөвшөөрөл бүр тодорхой тайлбартай байх, `host_permissions`-ийг шаардлагагүй бол `<all_urls>` биш тодорхой домэйнээр хязгаарлах.
  - Privacy Policy URL нь амьд (live) бөгөөд Data Use disclosure-тай таарч байх.
  - 1280×800 эсвэл 640×400 хэмжээтэй 1-ээс доошгүй screenshot байх.
  - Байршуулах ZIP файл дотор `.git/`, `node_modules/`, `.env`, `CHROMEWEBSTORE.md` ороогүй байх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Chrome хөтөчтэй интеграц хийгддэг popup, side panel, content script, service worker, `declarativeNetRequest`, `userScripts` бүхий шинэ MV3 extension бүтээх, алдаа засах, эсвэл Chrome Web Store-д нийтлэхэд бэлтгэх бүрд ашиглана.
- **Хэрэгжүүлэх дараалал**: Код бичиж дууссаны дараа `manifest_version: 3` шалгалтын жагсаалтын (Output Checklist) бүх 28 зүйлийг нэг бүрчлэн тулгаж баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Chrome DevTools MCP Debugging]]
- [[Chrome DevTools CLI Automation]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\modern-web-guidance-plugin\skills\chrome-extensions\SKILL.md`
