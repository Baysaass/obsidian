---
type: knowledge
created: 2026-11-28
source: "macOS .pkg / App Bundle / Mach-O статик ба REA reverse-engineering шинжилгээний арга зүй"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Binary Reverse Engineering & Package Inspection Methodology

## Гол санаа
macOS програмын суулгацын багц (`.pkg`), `.app` bundle, **Mach-O** гүйцэтгэх файл, өгөгдлийн сан (`.sqlite`/Keychain), болон нөөцийн файлуудыг задлан шинжлэхдээ **REA (Reverse Engineer Anything)** болон статик шинжилгээний үе шатлагдсан арга зүйг баримталдаг. Энэхүү методологи нь эхлээд багцын архивын бүтцийг задлан нөөцийг ангилж, дараа нь Mach-O архитектурын slice, символын хүснэгт (symbol table), холбогдсон системийн сангууд (linked frameworks), болон эрх/нууцлалын хязгаарлагчдыг шалгаснаар програмын дотоод архитектур ба аюулгүй байдлыг бүрэн зураглах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Үе шат 1: Багц ба Bundle-ийн Бүтцийг Задлах (Package & Bundle Anatomy)
macOS-ийн `.pkg` суулгацын багц нь стандарт **Apple XAR Archive** форматыг ашигладаг. Задлах дараалал нь installer метадатагаас эхлэн бодит `.app` bundle хүртэл шатлан бууна:

```mermaid
graph TD
    PKG["Installer Package (.pkg — XAR Archive)"] --> TOC["[TOC].xml (Table of Contents)"]
    PKG --> Dist["Distribution (XML Installer Script)"]
    PKG --> Comp["Component Package (.pkg)"]
    Comp --> Bom["Bom (Bill of Materials)"]
    Comp --> PkgInfo["PackageInfo"]
    Comp --> Payload["Payload (GZIP + CPIO Archive)"]
    Payload --> App["Application.app"]
    App --> Contents["Contents/"]
    Contents --> InfoPlist["Info.plist (Bundle ID, LSUIElement, Permissions)"]
    Contents --> MacOS["MacOS/<Binary> (Universal Mach-O)"]
    Contents --> Resources["Resources/ (Data Bundles, Audio/Media, JSON, SQLite)"]
```

* **`Info.plist` шалгалт:** Bundle ID, хамгийн бага дэмжих macOS хувилбар, мөн `LSUIElement = true` зэрэг тугийг шалгаснаар апп нь Dock-д харагддаг энгийн GUI эсвэл зөвхөн Menu Bar / Status Item дээр ажилладаг арын сервис болохыг тодорхойлно.
* **Файлын тархалтын тооллого:** `Resources/` доторх медиа (жишээ нь `.caf` Core Audio Format файлууд), тохиргооны `.json` манифест, болон локал өгөгдлийн сангийн (`.sqlite`) бүтэц, хэмжээг ангилна.

### 2. Үе шат 2: Mach-O Binary ба Холбогдсон Сангуудын Шинжилгээ
`Contents/MacOS/<Binary>` файлыг статик анализаар шалгахдаа дараах гурван хэмжигдэхүүнийг авч үзнэ:

1. **Архитектурын Slice (Universal Fat Binary):**
   * **Slice 0 (`x86_64`):** Intel Mac-д зориулсан машин код.
   * **Slice 1 (`arm64`):** Apple Silicon (M-series) процессортод зориулсан машин код.
2. **Символын хүснэгт (Symbol Table & Module Recovery):**
   * Binary нь **unstripped** (символ цэвэрлэгдээгүй) байвал функц, класс, бүтцийн бүрэн нэршлээс эх кодын модульчлалыг сэргээнэ (жишээ нь: `Core`, `Audio`, `Input`, `Packs`, `UI`, `License`, `Updates` дэд системүүд).
3. **Холбогдсон Системийн Сангууд (Linked Frameworks):**
   Аппликейшний бодит системийн чадамжийг import хийсэн framework-ээр баталгаажуулна:

| Ангилал | Системийн Framework / API | Шалгах аюулгүй байдал ба функциональ ач холбогдол |
| :--- | :--- | :--- |
| **Аудио боловсруулалт** | `AVFoundation`, `AVFAudio`, `AudioToolbox`, `CoreAudio` | Бодит хугацааны аудио хөдөлгүүр (`AVAudioEngine`, `AUAudioUnit`), микшер, микрофоны төлөв хяналт |
| **Оролт ба Эвент** | `ApplicationServices`, `Carbon`, `CoreGraphics` (`CGEventTap`) | Глобал товчлуур/хулганы эвент (`kCGEventKeyDown`, `kCGEventKeyUp`) барих боломж |
| **Хэрэглэгчийн интерфэйс** | `SwiftUI`, `AppKit`, `Combine` | Реактив UI бүтэц ба macOS цонх/меню удирдлага |
| **Криптограф ба Нууцлал** | `CryptoKit` (`Curve25519` / `Ed25519`), `Security` | Тоон гарын үсэг баталгаажуулалт ба macOS Keychain хандалт |
| **Системийн удирдлага** | `ServiceManagement` (`SMAppService`) | Систем асах үед автоматаар эхлэх Login Item эрх |

### 3. Үе шат 3: Дэд Систем, Нууцлал ба Аюулгүй Байдлын Аудит
Статик код ба символоос илэрсэн чухал дэд системүүдийг дараах шалгуураар нягтална:

* **Оролтын эвент ба Accessibility зөвшөөрөл:** `CGEventTapCreate` ашигладаг програм нь `AXIsProcessTrusted` / `AXIsProcessTrustedWithOptions` функцээр `Privacy_Accessibility` зөвшөөрөл шаарддаг. Иймд **keystroke logging** хийж тэмдэгт хадгалж, сүлжээгээр илгээдэг эсэхийг заавал шалгана.
* **Нууцлалын хамгаалалт (Privacy Guardrails):**
  * macOS-ийн **Secure Input** (нууц үгийн талбар)-ыг автоматаар илрүүлж оролтын боловсруулалтыг зогсоодог эсэх;
  * Микрофон идэвхтэй үед (`CoreAudio` mic source шалгалт) болон хориглосон аппуудын жагсаалт (`quietApps`) дээр ажиллагааг зогсоодог эсэх.
* **Хэт бага хоцролттой гүйцэтгэл (Low-Latency Real-Time Execution):**
  * Аудио/оролтын render loop-д `os_unfair_lock` дээр суурилсан ring buffer, `deviceLatency`, `streamLatency`, `kAudioDevicePropertySafetyOffset` бүхий latency budget тооцоолол, мөн Bluetooth холболтын 150–250ms хоцролтыг тооцоолдог эсэх.
* **Лиценз ба Шинэчлэлтийн Бүрэн Бүтэн Байдал:**
  * Entitlement state machine (`.noLicense`, `.trial`, `.trialEnded`, `.licensed`) болон Keychain хадгалалт, оффлайн шалгалтын завсарлага;
  * Автомат шинэчлэлт (жишээ нь Sparkle Appcast) нь `Ed25519` (`CryptoKit.Curve25519.Signing.PublicKey`) тоон гарын үсгээр багцыг криптограф түвшинд баталгаажуулж буй эсэх.

### 4. Үе шат 4: Локал Өгөгдлийн Сан (SQLite) ба Нөөцийн Баталгаажуулалт
Програмын багц болон локал Application Support хавтсан дахь `.sqlite` өгөгдлийн сан, `.json` тохиргоо, медиа asset-уудыг (`Resources/`) шалгаж:
1. Хэрэглэгчийн хувийн мэдээлэл (PII) эсвэл keystroke түүх локал SQLite/файлд хуримтлагдаж буй эсэхийг магадлах;
2. Ашигласан аудио/график нөөцийн формат (`.caf`, `.png`) ба лицензийн гарал үүслийг (жишээ нь MIT/нээлттэй эхийн сан) баталгаажуулах.

## Практикт хэрэглэх нь
* **Гуравдагч талын macOS аппликейшны аюулгүй байдлын аудит:** Accessibility (`CGEventTap`) эсвэл Login Item эрх нэхдэг програм суулгахын өмнө keylogger, нууц мэдээлэл дамжуулагч хортой код байгаа эсэхийг `.pkg` шатнаас нь шалгах.
* **Архитектурын судалгаа (Competitive/Technical Analysis):** Өндөр гүйцэтгэлтэй Swift/CoreAudio програмын модульчлал, latency budget загвар, Ed25519 update баталгаажуулалт болон Keychain entitlement загварыг судлан өөрийн десктоп бүтээгдэхүүнд нэвтрүүлэх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Wind Noise & Speech Detection DSP (RNNoise & FFT)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\1b9c5f9a-1c23-4439-8d54-5339c08d2c9b\woodpecker_reverse_engineering_report.md`
