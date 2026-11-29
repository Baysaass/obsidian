---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/browser-extension-mv3-pro)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Browser Extension MV3 Pro

## Гол санаа
**Browser Extension MV3 Pro** нь Chrome, Firefox WebExtensions, болон Safari Web Extensions-д зориулсан **Manifest V3 (MV3)** стандартын дагуу өндөр хурдтай, аюулгүй, хөндлөн платформ (cross-browser) өргөтгөл бүтээх инженерийн гарын авлага юм. MV3 нь уламжлалт байнгын ажиллагаатай background хуудсыг богино хугацаанд унтардаг **ephemeral service workers**-ээр сольж, сүлжээний урсгалыг `declarativeNetRequest`-ээр удирдаж, AI copilot-д зориулсан **SidePanel API** болон DOM/WASM ажиллуулах **Offscreen Documents** тусгаарлагдсан орчныг стандарт болгодог. Энэ архитектурыг зөв мөрдсөнөөр cold start < 50ms, санах ойн хэрэглээ < 30MB, CSP аюулгүй байдлын зөрчилгүй өргөтгөл бүтээх боломжтой.

## Дэлгэрэнгүй

### 1. Manifest V3 Архитектурын 4 үндсэн тулгуур (MV3 Invariants)
1. **Ephemeral Background Service Workers**:
   - Background service worker нь ~30 секунд идэвхгүй байсны дараа автоматаар зогсдог.
   - Урт хугацааны төлөвийг (state) JavaScript-ийн глобал хувьсагчид хадгалахыг хатуу хориглоно; түр зуурын санах ойд `chrome.storage.session`, байнгын хадгалалтад `chrome.storage.local` ашиглана.
   - Тогтмол давтагдах үйлдэлд `setInterval` / `setTimeout`-ийн оронд `chrome.alarms` ашиглана (MV3 дээрх хамгийн бага давтамж нь 1 минут).
2. **SidePanel API (`chrome.sidePanel`)**:
   - AI copilot, хуудас шинжлэгч, контекст хэрэгслүүдийн 2026 оны стандарт. Хэрэглэгчийн хуудас руу хөндлөнгөөс DOM overlay эсвэл тасалдуулдаг popup шахахын оронд хөтчийн native хажуугийн самбарыг нээнэ (`chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true })`).
3. **Offscreen Documents API (`chrome.offscreen`)**:
   - Service worker нь DOM, `window`, canvas, audio playback болон clipboard-д шууд хандах эрхгүй байдаг.
   - WebAssembly (WASM) ажиллуулах, аудио код тайлах, clipboard боловсруулахад зориулж тусгаарлагдсан sandboxed DOM орчин үүсгэнэ (`chrome.offscreen.createDocument`).
4. **Declarative Net Request (`chrome.declarativeNetRequest`)**:
   - Хуучин блоклодог `webRequest` API-ийг халж, нууцлал өндөртэй, хурдан сүлжээний дүрэм болон header өөрчлөлтийг декларатив байдлаар гүйцэтгэнэ.

### 2. Стандарт `manifest.json` ба Мессеж дамжуулалтын бүтэц
```json
{
  "manifest_version": 3,
  "background": { "service_worker": "background/service-worker.js", "type": "module" },
  "side_panel": { "default_path": "sidepanel/index.html" },
  "permissions": ["sidePanel", "storage", "alarms", "offscreen", "activeTab", "scripting"],
  "host_permissions": ["https://*/*"],
  "content_security_policy": {
    "extension_pages": "script-src 'self'; object-src 'self'; worker-src 'self';"
  }
}
```

**Асинхрон мессеж дамжуулах гэрээ (`chrome.runtime.onMessage`):**
```typescript
chrome.runtime.onMessage.addListener((message, sender, sendResponse) => {
  handleIncomingMessage(message, sender)
    .then(sendResponse)
    .catch((error: Error) => sendResponse({ success: false, error: error.message }));
  return true; // Асинхрон хариу хүлээх порт эрт хаагдахаас сэргийлж заавал true буцаана
});
```

### 3. Хатуу хязгаарлалтууд ба Аюулгүй байдлын шалгах хуудас (Hard Guardrails)
- **Zero Global In-Memory State**: Service worker-ийн глобал санах ойд session төлөв бүү хадгал.
- **Strict MV3 CSP (Zero Remote Scripting)**: `eval()`, `new Function()`, эсвэл гаднын CDN-ээс алсын скрипт татаж ажиллуулахыг хатуу хориглоно. Бүх скрипт болон WASM файлууд өргөтгөлийн архив дотор орон нутагт (`'self'`) савлагдсан байх ёстой.
- **Offscreen Sandbox for DOM/WASM**: DOM эсвэл WASM хамааралтай аливаа кодыг background worker-ээс биш зөвхөн `chrome.offscreen` баримт дотор ажиллуулна.
- **Isolated World & 5-State UI**: Content script нь тусгаарлагдсан орчинд (`Isolated World`) ажиллаж хост хуудастай зөвхөн шалгасан мессежээр харилцана; SidePanel UI нь 5 төлөвийн гэрээ (`default`, `hover`, `focus-visible`, `active`, `disabled`) ба `tabular-nums` хэмжүүрийг баримтална.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Chrome, Edge, Firefox, Safari хөтчүүдэд зориулсан AI туслах (SidePanel Copilot), хуудас шинжлэгч, сүлжээний хяналтын хэрэгсэл, эсвэл WASM ашигладаг хөтчийн өргөтгөл хөгжүүлэх үед.
- **Практик зөвлөмж**:
  - Offscreen document үүсгэхдээ давхардаж үүсэхээс сэргийлж `chrome.runtime.getContexts({ contextTypes: ['OFFSCREEN_DOCUMENT'] })` болон concurrency lock (`creatingOffscreen` promise) ашигла.
  - Идэвхтэй табын DOM мэдээллийг татахдаа өргөн эрхийн оронд `activeTab` + `chrome.scripting.executeScript` ашиглах нь хөтчийн дэлгүүрийн (Chrome Web Store) шалгалтад тэнцэх магадлалыг эрс нэмэгдүүлнэ.
  - UI/UX болон AI холболт хийхдээ `design-system-architect`, `senior-frontend`, `vercel-ai-sdk-expert`, болон `mcp-server-architect` skill-үүдтэй хамтруулан ашигла (`vibes skill exec browser-extension-mv3-pro <audit|eval|verify|generate|blueprint>`).

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Browser Automation Expert]]
- [[PWA Offline First Expert]]
- [[TypeScript Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\browser-extension-mv3-pro\SKILL.md`
