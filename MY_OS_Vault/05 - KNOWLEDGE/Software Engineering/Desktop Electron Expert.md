---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/desktop-electron-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Desktop Electron Expert

## Гол санаа
`Electron 33+` ашиглан macOS, Windows, Linux системд зориулсан өндөр гүйцэтгэлтэй, аюулгүй cross-platform десктоп програм бүтээхдээ процессын хатуу тусгаарлалт (`Process Isolation`) болон zero-trust renderer аюулгүй байдлын бодлогыг мөрдөх шаардлагатай. Renderer процесс нь Node.js-т шууд хандах эрхгүй (`nodeIntegration: false`) байх бөгөөд OS-ийн түвшний үйлдэлтэй зөвхөн `contextBridge`-ээр дамжуулан хяналттай харилцсанаар XSS болон IPC-ээр дамжих Remote Code Execution (RCE) эрсдэлийг бүрэн хаадаг. Мөн `electron-updater` ашиглан автоматаар delta update хийх, Apple Notarization болон Windows EV Authenticode code-signing pipeline тохируулах нь production түвшний десктоп програм хангамжийн үндсэн шаардлага юм.

## Дэлгэрэнгүй

### 1. Гурван давхаргат процессын тусгаарлалт (`Core Security & Process Isolation Architecture`)
1. **Main Process (Node.js Environment)**: Үйлдлийн системтэй шууд харилцах, цонхны lifecycle удирдах, файлын системд хандах, `ipcMain.handle()` бүртгэх.
2. **Preload Script (Secure Bridge)**: `contextBridge.exposeInMainWorld('desktopAPI', ...)` ашиглан зөвхөн зөвшөөрөгдсөн, төрөлжүүлсэн (type-safe) API-г ил гаргах.
3. **Renderer Process (Chromium Sandbox)**: React 19 / Vite зэрэг цэвэр UI давхарга; Node.js-т шууд хандах эрхгүй (`sandbox: true`).

### 2. Production аюулгүй байдлын тохиргоо (`BrowserWindow` ба CSP)
`main.ts` дотор цонх үүсгэхдээ дараах заавал байх (`MANDATORY`) тохиргоо болон Content Security Policy (CSP) header-ийг мөрдөнө:

| Тохиргоо (`webPreferences` / Header) | Утга | Зорилго |
|---|---|---|
| `contextIsolation` | `true` | Preload скриптийг вэб хуудасны JS контекстээс тусгаарлана |
| `nodeIntegration` | `false` | Renderer дотор Node.js API ашиглахыг хориглоно |
| `sandbox` | `true` | Chromium OS-level sandbox горимыг идэвхжүүлнэ |
| `webSecurity` | `true` | Same-Origin Policy хамгаалалтыг мөрдүүлнэ |
| `allowRunningInsecureContent` | `false` | HTTP зэрэг аюулгүй бус контент ачаалахыг хориглоно |
| `Content-Security-Policy` | `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'` | Гаднын сэжигтэй скрипт ажиллахаас сэргийлнэ |

### 3. Type-Safe Preload болон IPC загвар
Main процесст `ipcMain.handle()` ашиглан гаднаас ирэх утгыг заавал шалгаж (validate) OS-ийн диалог эсвэл notification дуудна:

```typescript
// src/preload/index.ts
import { contextBridge, ipcRenderer } from 'electron';

export interface DesktopBridge {
  getAppVersion: () => Promise<string>;
  sendNotification: (title: string, body: string) => Promise<{ status: string }>;
}

const desktopAPI: DesktopBridge = {
  getAppVersion: () => ipcRenderer.invoke('app:get-version'),
  sendNotification: (title, body) => ipcRenderer.invoke('system:notify', title, body),
};

contextBridge.exposeInMainWorld('desktopAPI', desktopAPI);
```

### 4. Экосистем ба NFR хязгаарлалт
- **Түгээлт ба шинэчлэлт**: `electron-updater`-аар автомат delta update хийх, Electron Forge эсвэл `electron-builder`-аар macOS/Windows/Linux пакет бэлтгэх, CI/CD-ээр Apple Notarization болон Windows EV Authenticode гарын үсэг зурах.
- **Native интеграци**: System tray, desktop notifications, global shortcuts, олон цонхны менежмент (multi-window managers), native OS цэс.
- **Гүйцэтгэл ба чанарын шаардлага (NFR)**:
  - Cold launch хугацаа: `< 1.2s`
  - Renderer санах ойн суурь хэрэглээ: `< 120MB`
  - IPC оролтын баталгаажуулалт (validation coverage): `100%`, RCE эмзэг байдал: `0`
  - Offline-first OPFS/SQLite sync, WebAuthn Passkeys, 60/120fps Zero-GC төсөвтэй нийцүүлэх.

## Практикт хэрэглэх нь
- React, Vue, эсвэл Next.js static export ашиглан macOS, Windows, Linux десктоп програм хөгжүүлэх үед.
- Electron програмын аюулгүй байдлыг чангатгаж, XSS эсвэл IPC-ээр дамжих RCE халдлагаас хамгаалах үед.
- Автомат background update (`electron-updater`), multi-window удирдлага, native OS цэс болон code-signing CI/CD pipeline тохируулах үед.
- Tauri-тай харьцуулан Electron-ийн өргөн экосистем хэрэгтэй үед (эсрэгээр хөнгөн санах ой шаардлагатай бол `Tauri Expert`-тэй жишиж сонголт хийнэ).

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Tauri Expert]]
- [[Senior Frontend]]
- [[CI-CD DevOps Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\desktop-electron-expert\SKILL.md`
