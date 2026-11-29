---
type: knowledge
created: 2026-11-28
source: "Generalized methodology for 5-tab mobile navigation IA, multi-role portal sitemaps, user journey mapping, and Figma-to-code design integration"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# UX Sitemap, Information Architecture & User Journey Mapping

## Гол санаа
Нарийн төвөгтэй бүтээгдэхүүний UI шинэчлэл эсвэл шинэ систем зохиомжлохын өмнө **Information Architecture (IA)**, **Role-Based Sitemap**, болон **User Journey Maps**-ийг нэгдсэн зураглалаар тодорхойлох нь хэрэглэгчийн танин мэдэхүйн ачааллыг бууруулж, дэлгэц хоорондын шилжилтийг ойлгомжтой болгодог. 5 таб бүхий үндсэн навигаци, дүрд суурилсан (Client / Specialist / Manager) тусдаа портал бүтэц, болон Figma-аас код руу шууд хөрвүүлэх дизайн системийн дүрэм нь энэ аргачлалын тулгуур багана юм.

## Дэлгэрэнгүй

### 1. 5-Tab Navigation Architecture (5 Табт Мобайл Архитектур)
Хэрэглэгч эсвэл агентын өдөр тутмын бүх үйлдлийг дээд талын **Global Actions** болон доод талын **5 үндсэн навигацийн таб**-д хуваарилснаар Нүүр (Home) дэлгэцийн хэт ачааллаас сэргийлнэ. Жишиг архитектур нь дараах шаталсан мод (Sitemap) хэлбэртэй байна:

```mermaid
graph TD
    App[📱 Mobile / Web Application]

    %% Global Access
    App --> Global[Global Actions / Top Header]
    Global --> Profile[👤 Профайл & Тохиргоо]
    Global --> Notif[🔔 Мэдэгдлийн төв]
    Global --> Verify[🛡️ e-KYC & Баталгаажуулалт]
    Global --> QuickAction[⚡ Шуурхай үйлдлүүд Modal]

    %% 5 Bottom Navigation Tabs
    App --> Tab1[1. 🏠 Нүүр / Dashboard]
    App --> Tab2[2. 🗂️ Каталог / Үйлдэл]
    App --> Tab3[3. 📑 Бүртгэл / Гэрээнүүд]
    App --> Tab4[4. 👥 Баг / Сүлжээ]
    App --> Tab5[5. 💰 Орлого / Санхүү]

    %% Tab 1: Dashboard
    Tab1 --> H1[Статус & Зорилгын явц / Tier Progress]
    Tab1 --> H2[Сарын гүйцэтгэлийн тренд график]
    Tab1 --> H3[Шуурхай товчнууд: +Бүртгэл, +Урилга]
    Tab1 --> H4[Сүүлийн гүйлгээний тойм]
    Tab1 --> H5[Шуурхай тооцоолуур виджет]

    %% Tab 2: Catalog & Creation Flow
    Tab2 --> I_Cat[Бүтээгдэхүүн / Үйлчилгээний ангилал]
    Tab2 --> I_Reg[🔎 Автомат лавлагаа / Auto-Lookup]
    Tab2 --> I_Flow[📝 4 шатлалт үүсгэх урсгал]
    I_Flow --> I_Pay[💳 Төлбөрийн дэлгэц]

    %% Tab 3: Records & Lifecycle
    Tab3 --> C_Filter[Шүүлтүүр: Идэвхтэй / Дуусах / Төлөгдөөгүй]
    Tab3 --> C_List[Бүрэн жагсаалт & Хайлт]
    Tab3 --> C_Detail[Дэлгэрэнгүй & Төлөв]
    Tab3 --> C_Renew[🔄 Сунгах / Renewal сануулга]
    Tab3 --> C_Share[📤 Цахим баримт хуваалцах]

    %% Tab 4: Team & Hierarchy
    Tab4 --> T_Stat[Багийн нийт гүйцэтгэл & KPI]
    Tab4 --> T_Tree[🌳 Шаталсан бүтэц / Hierarchy Tree]
    Tab4 --> T_Waitlist[⏳ Хүлээлгийн жагсаалт / Waitlist]
    Tab4 --> T_Invite[➕ Шинэ гишүүн урих: QR & Smart Link]
    Tab4 --> T_Detail[👤 Нэг гишүүний гүйцэтгэл]

    %% Tab 5: Earnings & Payouts
    Tab5 --> E_Summary[Нийт урамшуулал & Орлогын тойм]
    Tab5 --> E_Direct[Шууд болон багийн орлогын задаргаа]
    Tab5 --> E_Calc[🎚️ Орлогын симулятор / Слайдер]
    Tab5 --> E_History[📜 Сарын хаалтын тайлан]
    Tab5 --> E_Payout[🏦 Шилжүүлгийн төлөв / Payout]
```

#### Route Structure загвар хүснэгт
Дэлгэц бүрийн үүрэг ба state удирдлагыг маршрутын (route) хүснэгтээр баримтжуулна:

| Дэлгэцийн нэр | Route Path | Үндсэн хариуцах үүрэг | Архитектурын давхарга |
|---|---|---|---|
| **Main Container** | `/main` | 5 navigation tabs бүхий үндсэн container | `MainScreen`, `NavigationController` |
| **1. Нүүр (Home)** | `/home` (Tab 0) | Сарын тойм KPI, зорилгын прогресс, сүүлийн бичлэг, хурдан үйлдэл | `HomeTabScreen`, `DashboardController` |
| **2. Каталог (Catalog)** | `/catalog` (Tab 1) | Бүтээгдэхүүн сонголт, тооцоолуур, 4 шатлалт бүртгэлийн урсгал | `CatalogScreen`, `WizardController` |
| **3. Бүртгэлүүд (Records)** | `/records` (Tab 2) | Бүх бүртгэлийн түүх, шүүлтүүр, сунгалтын сануулга, харилцагчийн мэдээлэл | `RecordsScreen`, `RecordsController` |
| **4. Баг (Team)** | `/team` (Tab 3) | Багийн гүйцэтгэл, сүлжээний бүтэц, урилга ба хүлээлгийн жагсаалт | `TeamScreen`, `TeamController` |
| **5. Орлого (Earnings)** | `/earnings` (Tab 4) | Орлогын задаргаа, симулятор, сарын тайлан ба шилжүүлгийн төлөв | `EarningsScreen`, `PayoutController` |

---

### 2. Role-Based Multi-Portal Sitemap (Дүрд суурилсан олон порталын бүтэц)
Олон талт платформ (жишээ нь үйлчилгээ захиалах marketplace болон менежментийн систем) нь хэрэглэгчийн дүр бүрээр тусгаарлагдсан дэлгэцийн модтой байх ёстой:

1. **Auth & Onboarding Layer**: Нэвтрэлт, бүртгэл, болон хэрэглэгчийн удирдлагатай биометрик (Face ID / Touch ID) баталгаажуулалт.
2. **Үйлчлүүлэгчийн Портал (Client Portal — 3 Таб)**:
   - Хайлт & Каталог, Цаг захиалах ба урьдчилгаа төлөх (Booking & Deposit Flow), Хуваарь ба түүх хянах.
3. **Мэргэжилтний Портал (Specialist Portal — 3 Таб)**:
   - Байгууллагатай 2 талт зөвшөөрлөөр нэгдэх ба гарах урсгал (Mutual Join/Leave Lifecycle), үйлчилгээ гүйцэтгэх, гүйцэтгэлийн/оношилгооны карт хөтлөх.
4. **Менежерийн Портал (Manager Portal — 5 Модуль)**:
   - Захиалга ба хуваарь удирдлага (цаг шилжүүлэх санал илгээж үйлчлүүлэгчээр баталгаажуулах, цуцлалтын хатуу журам: Non-Refundable vs 100% Refund), ажилтнууд, үйлчилгээний каталог, санхүү/тайлан, байгууллагын тохиргоо.

---

### 3. User Journey Mapping & UX Оновчлолын 3 Зарчим
Хэрэглэгчийн бодит урсгал бүрийг зураглахдаа алхам тус бүрийг дараах 6 баганаар шинжилнэ:

| Алхам | Системийн үйлдэл / Дэлгэц | Хүлээгдэж буй сэтгэл хөдлөл | Боломжит саад (Friction) | UX шийдэл |
|---|---|---|---|---|
| **1. Эхлэл** | Хурдан хайлт / Автомат бөглөлт | Сонирхолтой, төвөггүй | Олон талбар гараар шивэх | Регистр/дугаараар өгөгдөл автоматаар татах |
| **2. Гүйцэтгэл** | 4 шатлалт wizard урсгал | Хяналттай, тодорхой | Дунд нь гацах эсвэл алдах | Алхам заагч + draft хадгалалт |
| **3. Баталгаажуулалт** | Төлбөр / Зөвшөөрөл / Статус | Найдвартай | Төлбөр амжилттай эсэх эргэлзээ | Бодит хугацааны статус + цахим баримт |
| **4. Үр дүн** | Данс/Хуваарьт орж статус шинэчлэгдэх | 🏆 Сэтгэл хангалуун | Хүлээлтийн тодорхойгүй байдал | Гүйлгээний дугаар, огноотой тасалбар татах |

**IA ба UX сайжруулалтын үндсэн 3 дүрэм:**
1. **Information Architecture-ийн цэвэрлэгээ**: Нүүр хуудас дээрх урт жагсаалтуудыг тусгай таб руу (жишээ нь Гэрээнүүд ба Баг) шилжүүлснээр Нүүр хуудасны ачааллыг **~65%-иар бууруулж**, цэвэр dashboard болгоно.
2. **Мотиваци ба Gamification**: Нүүр болон Орлого хэсэгт зорилго ахих явц (Tier progress) болон боломжит орлогын симулятор (Slider calculator) байрлуулах нь хэрэглэгчийн оролцоог бодитоор нэмэгдүүлнэ.
3. **Speed to Value**: Гол гүйлгээ/үйлдлийг **$\le 4$ алхамтай** болгож, суурь өгөгдлийг автоматаар татсанаар гүйцэтгэх хугацааг **2 минутаас бага** болгоно.

---

### 4. Figma-аас Код руу Хөрвүүлэх Дизайн Интеграци
UI шинэчлэлийн өмнө Sitemap болон User Flows бэлэн болсны дараа Figma дизайныг 3 сувгаар код руу хөрвүүлнэ:

```mermaid
graph LR
    Figma["Figma File / Design"] --> Approach1["1. Figma REST API & Token<br/>(JSON бүтэц, хэмжээс, SVG татах)"]
    Figma --> Approach2["2. Figma MCP Server<br/>(Model Context Protocol)"]
    Figma --> Approach3["3. Screenshot / Frame Export<br/>(Multimodal Vision Шинжилгээ)"]

    Approach1 --> Code["Pixel-Perfect Native / Web UI Code"]
    Approach2 --> Code
    Approach3 --> Code
```

**Стандарт UI компонентын дизайн токены гэрээ (жишиг):**

| Элемент | Дизайн системийн бүтэц | Тайлбар ба Хүртээмж |
|---|---|---|
| **Elevated / Popover** | Raised surface tier (`l2Raised`) | Сонгогдсон огноо, чипүүд, хөвөгч карт |
| **Primary Button** | `variant: .primary` | Тод градиент/өнгө, өндөр контраст текст, Medium haptic |
| **Secondary Button** | `variant: .secondary` | L2 гадаргуу, `1px` хүрээ |
| **Danger / Destructive** | `variant: .destructive` | Улаан сэрэмжлүүлэг төлөв, Warning haptic |
| **Status Pill / Tag** | `variant: .success / .warning` | **WCAG 2.2 AA** тодролтой, icon + текст бүхий капсул |
| **Section Header** | `eyebrow` + `title` + `subtitle` | Wide tracking eyebrow + bold, tight tracking title |
| **Empty State** | `icon` + `title` + `message` | Агуулга байхгүй үеийн цэвэрхэн, чиглүүлэгч загвар |

## Практикт хэрэглэх нь
- **Шинэ апп эсвэл томоохон редизайн эхлүүлэх үед**: Код бичиж эхлэхээс өмнө Sitemap (Mermaid мод), Route хүснэгт, болон дүрд суурилсан User Flows-ийг баталгаажуулснаар дэлгэц орхигдох болон навигаци давхардах эрсдэл арилна.
- **Figma MCP болон REST API интеграци**: Дизайн систем дээрх өнгө, spacing, typography токеныг кодын компонентуудтай (`Button`, `Badge`, `EmptyState`, `SectionHeader`) 1:1 зураглаж ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Jakob Nielsen 10 Usability Heuristics Evaluation Framework]]
- [[Apple iOS 27 Liquid Glass & Native Vector Path Design]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\f9bd1914-3e28-4b26-b43b-fe6869673b3c\ux_sitemap_and_user_journey_map.md`
- `C:\Users\uskhu\.gemini\antigravity\brain\3dfb179b-298b-42ae-85fe-b5d0a8da552d\beautytech_full_sitemap_and_userflows.md`
