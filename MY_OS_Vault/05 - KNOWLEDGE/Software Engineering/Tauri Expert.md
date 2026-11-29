---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/tauri-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Tauri Expert

## Гол санаа
Tauri 2.x (тухайлбал v2.12+) нь Rust 1.90+ болон орчин үеийн вэб технологи дээр суурилан Windows 10/11, macOS, Linux зэрэг десктоп болон iOS 16+, Android 10+ мобайл платформуудад зориулсан хөнгөн, аюулгүй аппликейшн бүтээх архитектур юм. Энэ нь `tauri::ipc::Channel<T>`-ээр дараалал алдахгүй хоёр чиглэлт урсгалын (streaming) IPC суваг, `on_permission_request` аюулгүй байдлын шүүлтүүр, мөн нарийн эрхийн систем (Capabilities & Permissions)-ийг хослуулдгаараа уламжлалт хүнд runtime-аас давуу талтай. Ингэснээр санах ойн аюулгүй байдал, бага хэмжээний бинар файл, зөөврийн (portable) түгээлтийн уян хатан байдлыг зэрэг хангана.

## Дэлгэрэнгүй

### 1. Архитектур ба Streaming IPC (`tauri::ipc::Channel`)
- Энгийн request-response команд бүрийг `#[tauri::command]` атрибутаар тодорхойлно.
- Удаан үргэлжлэх ажиллагаануудын (AI token generation, файл татах явц, өгөгдлийн сангийн индексжүүлэлт) урсгалыг дамжуулахдаа командын аргумент хэлбэрээр `tauri::ipc::Channel<T>` ашиглана:
  - Мессежүүдийг яг дарааллаар нь дуудагч (caller) тал руу шууд хүргэнэ.
  - Ерөнхий event bus (`emit` / `listen`)-ийг бохирдуулахгүй бөгөөд санах ойн алдагдлаас (memory leaks) сэргийлнэ.
- JSON цуваажуулалтын (serialization) ачаалалгүйгээр түүхий бинар өгөгдөл дамжуулах бол `tauri::ipc::InvokeResponseBody::Raw(Vec<u8>)` ашиглана.

### 2. Native Webview Аюулгүй байдлын хамгаалалт (Tauri 2.12+)
| Механизм | Хэрэгжүүлэлт | Зорилго |
| :--- | :--- | :--- |
| **`on_permission_request`** | `WebviewWindowBuilder::on_permission_request` эсвэл `WebviewBuilder::on_permission_request` | Camera, Microphone, Geolocation, Notifications зөвшөөрлийн хүсэлтийг Rust талд барьж, апп-ийн төлөвөөр шалгаад зөвшөөрөх эсвэл татгалзах |
| **App-Bound Domains** | Rust-д `limit_navigations_to_app_bound_domains` эсвэл `tauri.conf.json`-д `limitNavigationsToAppBoundDomains` | Webview навигацийг зөвхөн итгэмжлэгдсэн гадаад домэйнуудаар хатуу хязгаарлах |
| **Capabilities & Permissions** | `src-tauri/capabilities/*.json` | Системийн API-д хамгийн бага эрхийн зарчмаар (least-privilege) хандах эрхүүдийг тодорхойлох |

### 3. Төлөв удирдлага ба Concurrency (Tokio Invariants)
- Аппликейшны ерөнхий төлөвийг Rust backend-д `tauri::State<T>` хэлбэрээр хадгалж, `tauri::Builder::default().manage(AppState::new())`-ээр бүртгэнэ.
- Өөрчлөгдөх боломжтой төлөвт `tokio::sync::Mutex` эсвэл `std::sync::RwLock` ашиглана.
- **Хатуу хориг**: Async Tauri команд дотор `.await` цэгийн давуулж синхрон цоож (`std::sync::MutexGuard`) хэзээ ч бүү барь — энэ нь thread starvation болон UI гацалт (deadlock) үүсгэнэ.

### 4. Portable Application (`appDirectoriesOverride`) ба Плагинууд
- Tauri 2.12+ хувилбарт `tauri.conf.json`-ий `app > appDirectoriesOverride` тохиргоогоор (эсвэл runtime дээр `Context::config_mut`-ээр) өгөгдөл, тохиргоо, кэш хавтасуудыг гүйцэтгэгч файлын байршил (`$EXE_DIR`)-тай харьцуулан зааж суулгацгүй (zero-installer) portable хувилбар бэлтгэнэ.
- Хатуу бичсэн зам биш `app_handle.path()` resolver API ашиглана.
- Албан ёсны плагинууд: `@tauri-apps/plugin-fs`, `@tauri-apps/plugin-store`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-notification`.
- Аппаас гарах үйлдлийг гуравдагч процесс плагин шаардахгүйгээр `@tauri-apps/api/app`-ийн `exit` болон `core:app:allow-exit` эрхээр гүйцэтгэнэ.

### 5. Хөгжүүлэлт ба Чанарын Стандарт
- Фронтэнд талд React 19 / Vite-тэй хослуулан offline-first OPFS/SQLite sync, WebAuthn Passkeys, 60/120fps Zero-GC стандартыг мөрдөнө.
- Шалгалт ба аудит: `vibes skill exec tauri-expert <audit|eval|verify|generate|blueprint>`, `vibes verify-gate`, `node scripts/check-anti-slop.js --strict`.

## Практикт хэрэглэх нь
- Tauri v2 дээр десктоп болон мобайл аппликейшн шинээр эхлүүлэх, дебаг хийх эсвэл Electron аппыг Tauri v2 руу шилжүүлэх үед.
- `tauri::ipc::Channel` ашиглан AI урсгал эсвэл том файлын явцын дамжуулалт хийх үед.
- `src-tauri/capabilities/` дотор эрх хязгаарлах, `on_permission_request` болон App-Bound Domains аюулгүй байдлын тохиргоо хийх үед.
- Portable zero-installer бүтэц (`appDirectoriesOverride`) болон cross-platform build тохируулах үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Rust Programming Expert]]
- [[Desktop Electron Expert]]
- [[Senior Frontend]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\tauri-expert\SKILL.md`
