---
type: knowledge
created: 2026-11-28
source: "Bambai Back-office Design System Guide (Figma F/G Variants) & SalonHub/BeautyTech Design System Architecture (HIG 2026)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Glassmorphism & Design Token Architecture (Light & Dark)

## Гол санаа
Энэхүү мэдлэгийн суурь нь **Apple Human Interface Guidelines (HIG)**, **Glassmorphism** болон **WCAG 2.2 AA** контрастын стандартыг хослуулсан **Light (Enterprise B2B)** болон **Dark (Luxury Aesthetics)** хоёр горимын дизайн токены архитектурыг тодорхойлно. Олон давхаргат тунгалаг гадаргуу (`backdrop-blur`), `1px` нарийн хүрээ, **60-30-10** өнгөний харьцаа болон **8pt** орон зайн тор нь интерфейсийн шатлалыг тодорхой болгож, дахин ашиглагдах UI примитивүүдийг стандартчилдаг. Мөн **Elevated Sidebar Active Pill**, семантик төлөвийн өнгөнүүд болон **Floating Global Command Bar (`⌘ K`)** зэрэг загварууд нь өгөгдлийн нягтрал өндөртэй системд хэрэглэгчийн хурд, анхаарлын төвлөрлийг эрс сайжруулдаг.

## Дэлгэрэнгүй

### 1. Архитектурын үндсэн зарчим (Design Philosophy)
1. **Hierarchy & Depth (Шатлал ба гүн):** Тунгалаг хавтан (`backdrop-blur-md` / `backdrop-blur-xl`), бичил сүүдэр (`shadow-xs`), болон `1px` нарийн хүрээ (`border-crisp`) ашиглан олон давхаргат орон зайн ялгарал үүсгэнэ.
2. **Palette Harmony (Өнгөний зохицол):** Light горимд өндөр контраст бүхий акцент (жишээ нь: Vibrant Orange `#FD5201`) ба гүн Navy (`#0F172A` / `#0B132B`)-г хослуулах бол Dark Luxury горимд **60-30-10** харьцаатай Obsidian гадаргуу ба Champagne Gold (`#DFB76C`) акцентийг ашиглана.
3. **Elevated Navigation (Өргөгдсөн идэвхтэй навигаци):** Зүүн цэсийн (Sidebar) идэвхтэй элементийг зөвхөн өнгөөр бус, өргөгдсөн цагаан пилл/карт хэлбэрээр (`shadow` + `ring-1`) ялгаруулж одоогийн ажлын орчныг шууд таниулна.
4. **Floating Command Center (`⌘ K`):** Дэлгэцийн доод төв хэсэгт хөвөх глобал хайлтын мөр нь толгой хэсгийг (Header) давчуу болголгүйгээр шуурхай хайлт, үйлдэл дуудах боломжийг олгоно.

---

### 2. Glass Light Горим — B2B Enterprise Токен Систем

#### 2.1 Үндсэн Брэндийн Өнгөнүүд (Core Brand Tokens)
| Token | Hex Value | Зориулалт (Usage) |
| :--- | :--- | :--- |
| `brand-orange` | `#FD5201` | Үндсэн үйлдлийн товч (CTA), идэвхтэй цэг, онцлох чип |
| `brand-orange-hover` | `#E04800` | Үндсэн товчны hover төлөв |
| `brand-orange-light` | `#FFF7ED` / `rgba(253,82,1,0.08)` | Зөөлөн өнгөт бейдж дэвсгэр, идэвхтэй icon дэвсгэр |
| `brand-navy` | `#0F172A` | Үндсэн типографи, гарчиг, dark mode картын гадаргуу |
| `brand-navy-dark` | `#0B132B` | Гүн дэвсгэр гадаргуу, бараан sidebar дэвсгэр |
| `brand-navy-card` | `#1E293B` | Dark mode контейнерийн гадаргуу |

#### 2.2 Саармаг ба Гадаргуугийн Токенууд (Neutral & Surface Tokens)
| Token | Утга (Value) | CSS / Tailwind Эквалиент | Зориулалт |
| :--- | :--- | :--- | :--- |
| `canvas-ambient` | Radial gradient | `from-[#FFF7ED]/30 via-[#F8FAFC] to-[#F1F5F9]` | Үндсэн дэвсгэр канвас |
| `panel-glass` | `rgba(255, 255, 255, 0.85)` | `backdrop-blur-xl border border-slate-200/80` | Карт, хүснэгт, модал цонх |
| `sidebar-glass` | `rgba(255, 255, 255, 0.95)` | `backdrop-blur-xl border-r border-slate-200/80` | Зүүн талын навигаци |
| `border-crisp` | `#E2E8F0` | `1px solid rgba(226, 232, 240, 0.8)` | Карт тусгаарлагч, хүснэгтийн хүрээ |
| `border-subtle` | `#F1F5F9` | `1px solid rgba(241, 245, 249, 1)` | Дотоод мөр хоорондын зураас |

#### 2.3 Семантик Төлөвийн Өнгөнүүд (Semantic Status Colors)
Бүх төлөвийн бейдж болон мэдэгдэл нь уншигдах чадварыг хангахын тулд **Text/Icon**, **Background Tint**, **Border Tint** гэсэн гурвалсан бүтэцтэй байна:

| Төлөв (State) | Text & Icon | Background Tint | Border Tint |
| :--- | :--- | :--- | :--- |
| **Success / Delivered** | `#059669` (Emerald 600) | `#ECFDF5` | `#D1FAE5` |
| **Warning / Pending** | `#D97706` (Amber 600) | `#FEF3C7` | `#FDE68A` |
| **Danger / Cancelled** | `#E11D48` (Rose 600) | `#FFF1F2` | `#FFE4E6` |
| **Info / Active Process** | `#2563EB` (Sky 600) | `#EFF6FF` | `#DBEAFE` |
| **Neutral / Inactive** | `#64748B` (Slate 500) | `#F8FAFC` | `#E2E8F0` |

#### 2.4 Бүтцийн Архитектур ба Гол Компонентууд (Light Shell)

```mermaid
flowchart TD
    Shell["Application Shell (1440px Canvas)"] --> Sidebar["Glass Sidebar (w-64 / Collapsed w-20)"]
    Shell --> Main["Main Viewport (Ambient Radial Gradient)"]
    
    Main --> Topbar["Glass Header (Title, Subtitle, User Pill, Bell)"]
    Main --> TabsBar["Floating Segmented Pill Bar (TabsList + Badges)"]
    Main --> ContentGrid["Glass Panels (Cards, KPI Stats, Forms)"]
    Main --> IndexTable["Modern Glass Table (Status Badges, Column Selector)"]
    
    Shell --> CommandBar["Floating Bottom Bar (⌘ K Global Action Hub)"]
```

- **Left Navigation Sidebar:**
  - *Brand Header:* `28×28px` `rounded-lg` `#FD5201` лого хайрцаг, `14px` bold `#0F172A` гарчиг, `10px` `#94A3B8` дэд гарчиг, болон маргад ногоон (`#059669`) live pulse индикатор.
  - *Section Headers:* `10px` uppercase bold, `tracking-wider`, `#94A3B8` өнгөтэй бүлэглэл.
  - *Elevated Sidebar Active Pill (Гол ялгарал):*
    - Идэвхгүй: `12px` `font-medium` `#475569`, hover: `bg-slate-100 text-[#0F172A] rounded-xl`.
    - Идэвхтэй: `bg-white text-[#0F172A] font-bold shadow-[0_2px_8px_rgba(0,0,0,0.06)] border border-slate-200/90 rounded-xl ring-1 ring-black/5`.
    - Бейдж: `text-[10px] font-bold px-2 py-0.5 rounded-full bg-slate-100 text-slate-700 border border-slate-200`.
- **Topbar Header & User Capsule:**
  - `18–20px` bold `#0F172A` гарчиг + `12px` тайлбар дэд мөр.
  - Баруун хэсэгт уншаагүй цэгтэй (`#FD5201`) хонх болон User Capsule (`h-9 pl-1 pr-3 rounded-full bg-white border border-slate-200 shadow-2xs`, дотор нь `28×28px` `#0F172A` аватар).
- **Segmented Tabs Bar:**
  - Гадна пилл: `bg-slate-100/90 backdrop-blur-md p-1.5 rounded-2xl border border-slate-200/60 inline-flex gap-1.5 shadow-2xs`.
  - Идэвхтэй таб: `bg-white shadow-xs text-slate-900 font-bold px-4 py-2 rounded-xl border border-slate-200/80`.
- **Glass Cards & Tables:**
  - Карт: `bg-white/85 backdrop-blur-xl border border-slate-200/80 rounded-2xl shadow-[0_4px_20px_rgba(0,0,0,0.03)] p-6`.
  - Хүснэгтийн толгой: `bg-slate-50/80 border-b border-slate-200/80 text-slate-500 uppercase text-[11px] font-bold tracking-wider py-3.5 px-4`.
- **Floating Global Command Bar (`⌘ K`):**
  - Дэлгэцийн доод төвд бэхлэгдсэн (`fixed bottom-6 left-1/2 -translate-x-1/2 z-40`): `bg-white/90 backdrop-blur-xl border border-slate-200/90 shadow-[0_12px_32px_rgba(15,23,42,0.12)] rounded-full px-5 py-2.5 flex items-center gap-3 min-w-[380px] max-w-[90vw]`.
  - Дотор нь томруулагч шил, хайлтын текст болон `⌘ K` товчлуурын чип (`rounded-md bg-slate-100 border border-slate-200 px-2 py-0.5 text-[10px] font-bold text-slate-600`) агуулна.

---

### 3. Dark Luxury Горим — Surface Tiers & Design Primitives (HIG 2026)

#### 3.1 Токен ба Примитив Холболтын Архитектур

```mermaid
graph TD
    Tokens["Design Tokens<br/>- 60-30-10 Surface Tiers (L0-L3)<br/>- Accent & Obsidian Palette<br/>- 8pt Spacing & Radius Scale"] --> Primitives
    
    subgraph Primitives["Reusable UI Primitives (Core/DesignSystem/)"]
        Btn["Button Primitive<br/>(Primary, Secondary, Outline, Ghost, Destructive)"]
        Badge["Badge Primitive<br/>(Success, Warning, Danger, Info, Accent)"]
        Card["Card Modifier<br/>(.l1 / .l2 Surface Tiers)"]
        Header["SectionHeader<br/>(Eyebrow + Title + Actions)"]
        Empty["EmptyState<br/>(Accessible Empty States)"]
    end
    
    Primitives --> Features["Feature Views & Domain Cards"]

    classDef primary fill:#1A1D2B,stroke:#DFB76C,stroke-width:2px,color:#fff;
    classDef comp fill:#12141F,stroke:#00E5FF,stroke-width:1.5px,color:#fff;
    class Tokens,Primitives primary;
    class Features comp;
```

#### 3.2 Гадаргуугийн Шатлал (Surface Tiers & Z-Index)
| Түвшин (Tier) | Hex / Material | Зориулалт ба Хүрээ |
| :--- | :--- | :--- |
| **L0 Canvas** | `#0B0D14` | Аппын үндсэн дэвсгэр суурь (Obsidian Midnight, нүд ядраахгүй) |
| **L1 Card Surface** | `#161926` | Үндсэн мэдээллийн карт, жагсаалт; `1px` хүрээ (`rgba(255,255,255,0.08)`), `shadow-xs` |
| **L2 Raised** | `#1F2336` | Сонгогдсон шүүлтүүрийн чип, товчлуур, поповер цонх |
| **L3 Overlay** | `#252A40` + Ultra-thin material blur | Доороос нээгдэх sheet модал (`cornerRadius: 22pt`) |

#### 3.3 60-30-10 Тансаг Өнгөний Харьцаа
- **60% Төвийг сахисан суурь (Base):** `#0B0D14` ба `#10111A`.
- **30% Бүтэц (Structure):** Саармаг хүрээ, картын гадаргуу, туслах текст (`#9EA3B0`, `#646A7E`).
- **10% Акцент (Single Focal Conversion):**
  - *Primary Accent (Champagne Gold):* `#DFB76C`, `#F3D698` — зөвхөн гол CTA товчинд.
  - *Success Green:* `#00C853` — амжилттай баталгаажсан төлөв.
  - *Warning Amber:* `#FF9100` — анхааруулга, санал солилцох баннер.
  - *Danger Red:* `#FF5252` — буцалтгүй болон устгах хатуу сэрэмжлүүлэг.

#### 3.4 Орон зайн хэмжээс (8pt Grid) ба Булангийн Радиус
- **Spacing Scale:** `spaceXXS: 4pt`, `spaceXS: 8pt`, `spaceSM: 12pt`, `spaceMD: 16pt`, `spaceLG: 20pt`, `spaceXL: 24pt`, `spaceXXL: 32pt`.
- **Radius Scale:** `radiusXS: 6pt`, `radiusSM: 8pt`, `radiusMD: 12pt`, `radiusLG: 16pt`, `radiusXL: 22pt`, `radiusPill: 999pt`.

#### 3.5 Компонентын Хатуу Дүрэм (Component Contracts)
- **Single Primary CTA Law:** Нэг дэлгэц дээр зөвхөн ганц л `.primary` (акцент градиенттай) товч байна; бусад үйлдлүүд `.secondary` (L2 дэвсгэр + `1px` хүрээ), `.outline`, `.ghost`, эсвэл `.destructive` байна.
- **Touch Targets (Apple HIG):** `.sm` (`36pt`), `.md` (`46pt` — стандарт хүрэлтийн талбай), `.lg` (`54pt`).
- **Mandatory Interactive States:** Товч бүр Default, Pressed (`0.97` scale spring animation), Loading (`ProgressView`), Disabled (`0.45` opacity) төлөвийг дэмжинэ.
- **Numeric Precision:** Үнэ, цаг, статистикийн тоог заавал `tabular-nums` / monospaced фонтоор харуулна.

## Практикт хэрэглэх нь
- **Веб B2B ERP болон Back-office системд:** Light Glassmorphism токенуудыг (`#F8FAFC` дэвсгэр, `bg-white/85 backdrop-blur-xl`, `#E2E8F0` хүрээ) Tailwind CSS v4 `@theme` эсвэл CSS variables-д тодорхойлж, зүүн цэсийн Elevated Active Pill болон `⌘ K` Command Bar-ийг стандарт shell болгон ашиглана.
- **Мобайл болон Dark-first бүтээгдэхүүнд:** `L0–L3` гадаргуугийн шатлал болон `8pt` grid токенуудыг нэг файлд (жишээ нь `DesignTokens.swift` эсвэл `tokens.css`) төвлөрүүлж, дэлгэц бүр дээр **Single Primary CTA** болон **WCAG 2.2 AA** семантик өнгийг мөрдүүлнэ.
- **Cross-Platform жигд байдал:** Хатуу кодлогдсон hex өнгө (`hardcoded colors`) бичихийг хориглож, зөвхөн семантик токен (`panel-glass`, `status-success-bg`, `surface-l1`) ашигласнаар Light/Dark горимын шилжилтийг алдаагүй хийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[05 - KNOWLEDGE/Branding & Design/Apple Keynote HIG Slide & Presentation Design Principles]]
- [[05 - KNOWLEDGE/Branding & Design/Social Poster Visual Art Direction & Photo Grading]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\6827b32c-0f0b-45df-ab34-f4761d60a3b6\BAMBAI_DESIGN_SYSTEM_GUIDE.md`
- `C:\Users\uskhu\.gemini\antigravity\brain\3dfb179b-298b-42ae-85fe-b5d0a8da552d\beautytech_design_system_architecture.md`
