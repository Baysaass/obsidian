---
type: knowledge
created: 2026-11-28
source: "Studio & Client Portal System Architecture Refactoring Plan"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Studio System Architecture Refactoring & Modularity

## Гол санаа
1,000–1,500+ мөр бүхий монолит хуудасны компонентууд (Monolithic Page Components) болон олон файлд давхардсан бизнес логик нь програмд жижиг өөрчлөлт оруулахад ч хэт их шинжилгээ, эрсдэл дагуулж хөгжүүлэлтийн хурдыг унагадаг. Энэхүү асуудлыг шийдэхийн тулд бизнес тооцоолол ба өгөгдлийн төрлүүдийг нэгдсэн эх сурвалж (`Single Source of Truth`) руу төвлөрүүлж, домэйн бүрээр тусгаарлагдсан UI компонентууд болон зөвхөн зохицуулагчийн үүрэгтэй хуудас (Page Orchestrator) бүхий Decoupled Modular Architecture руу рефактор хийнэ.

## Дэлгэрэнгүй

### 1. Монолит удаашралын үндсэн шалтгаан (Root Cause Analysis)
Хөгжүүлэлт болон засвар үйлчилгээ удаашрах, өөрчлөлтийн өмнө хэт олон алхам шинжилгээ хийх шаардлага гарах нь дараах 3 үндсэн архитектурын эсрэг хэв маягаас (anti-patterns) үүдэлтэй:

| Эсрэг хэв маяг (Anti-Pattern) | Илрэх шинж ба Жишээ | Үр дагавар |
|---|---|---|
| **Monolithic Page Components** | `app/client/[token]/page.tsx` (~1,530 мөр) нь Printable Contract, Canvas Signature, Proposal Amendments, Overview Checklist, Message Threads, VAT Receipt гэсэн 5 өөр домэйныг нэг дор агуулсан. Мөн `app/admin/projects/[id]/page.tsx` (~1,180 мөр) ба `app/admin/page.tsx` (~900 мөр) бүгд олон үүргийг давхар гүйцэтгэсэн. | Нэг жижиг UI өөрчлөлтийн төлөө хэдэн зуун мөр хамааралгүй JSX, state-ийг уншиж шүүх шаардлага үүсдэг. |
| **Duplicated Business Logic** | `calculateProjectProgress` функц 3 өөр файлд (`lib/db.ts`, `app/admin/projects/[id]/page.tsx`, `app/client/[token]/page.tsx`) хуулагдсан; preset tasks, deliverables болон урилгын мессежийн формат олон газар давхардсан. | Нэг дүрмийг шинэчлэхэд бусад файл хоцорч, өгөгдлийн зөрүү (inconsistency) үүснэ. |
| **Tight Coupling (Data Flow & UI)** | Төлөвийн удирдлага, тооцоолол болон UI дүрслэл нэг файлд хатуу уягдсан. | Модулиудыг тусад нь тестлэх, дахин ашиглах боломжгүй болдог. |

### 2. Зорилтот цэвэр архитектур (Target Decoupled & Modular Architecture)
Системийг гурван тодорхой давхаргад салгаж зохион байгуулна:

```text
lib/
├── studio-utils.ts                  <-- Single source of truth: тооцоолол, preset, форматлалт
└── types/studio.ts                  <-- Хуваалцсан домэйн интерфэйсүүд (Shared interfaces)

components/studio/
├── admin/
│   ├── NewProjectWizardModal.tsx    <-- Төсөл үүсгэх 2 алхамт wizard (~180 мөр)
│   ├── ProjectTasksManager.tsx      <-- Интерактив даалгаврын жагсаалт (~140 мөр)
│   └── ProjectDeliverablesManager.tsx <-- Нийлүүлэлтийн (deliverables) удирдлага (~140 мөр)
│
├── client/
│   ├── ClientContractTab.tsx        <-- Албан ёсны гэрээ, гарын үсгийн самбар, хэвлэх (~220 мөр)
│   ├── ClientOverviewTab.tsx        <-- Метрик, даалгавар, нийлүүлэлтийн хураангуй, чат (~200 мөр)
│   └── ClientReceiptTab.tsx         <-- НӨАТ-ын тохиргоо, татварын баримт, хэвлэх (~160 мөр)
│
└── visual-pinpoint-canvas.tsx       <-- Real-time цэгэн сэтгэгдлийн canvas

app/
├── admin/page.tsx                   <-- Цэвэр Dashboard ба төслийн хүснэгт (~150 мөр)
├── admin/projects/[id]/page.tsx     <-- Дэд компонентуудыг холбох Inspector (~160 мөр)
└── client/[token]/page.tsx          <-- Tab-уудыг зохицуулах Client Portal (~120 мөр)
```

```mermaid
flowchart TD
    subgraph Pages["Page Orchestrators (app/* ~120-160 lines)"]
        AdminPage["app/admin/page.tsx"]
        ProjectPage["app/admin/projects/[id]/page.tsx"]
        ClientPage["app/client/[token]/page.tsx"]
    end

    subgraph Components["Domain UI Components (components/studio/* ~140-220 lines)"]
        Wizard["NewProjectWizardModal"]
        Tasks["ProjectTasksManager"]
        Deliv["ProjectDeliverablesManager"]
        Contract["ClientContractTab"]
        Overview["ClientOverviewTab"]
        Receipt["ClientReceiptTab"]
    end

    subgraph Core["Single Source of Truth (lib/*)"]
        Utils["lib/studio-utils.ts"]
        Types["lib/types/studio.ts"]
        DB["lib/db.ts"]
    end

    AdminPage --> Wizard
    ProjectPage --> Tasks & Deliv
    ClientPage --> Contract & Overview & Receipt
    Pages --> Core
    Components --> Utils & Types
    DB --> Utils
```

### 3. Рефакторингийн үе шат ба Баталгаажуулалт (Implementation & Verification)
1. **Төвлөрсөн логик үүсгэх (`lib/studio-utils.ts` ба `lib/types/studio.ts`)**:
   - `calculateProjectProgress(contract)` тооцооллын цор ганц функц гаргах.
   - `DEFAULT_PRESET_TASKS`, `DEFAULT_PRESET_DELIVERABLES` тогтмолуудыг нэгтгэх.
   - `formatCurrency(val)` болон `generateClientShareMessage(project, origin)` туслах функцүүдийг төвлөрүүлэх.
2. **Домэйн компонентуудыг задлах (`components/studio/`)**:
   - Admin болон Client талын дэд модулиудыг тус бүр ~140–220 мөр орчимд багтаан бие даасан хариуцлагатай (Single Responsibility) болгож салгах.
3. **Page Orchestrator-уудыг цэвэрлэх (`app/`)**:
   - Хуудасны файлуудыг (~120–160 мөр) зөвхөн өгөгдөл татах, таб/модал хоорондын уялдааг зохицуулах нимгэн давхарга болгож, `lib/db.ts`-ийг давхардсан томьёоны оронд `calculateProjectProgress`-ийг дууддаг болгох.
4. **Баталгаажуулалт (Verification Gate)**:
   - TypeScript хөрвүүлэлтээр алдаагүйг шалгах: `npx tsc --noEmit` (0 type errors).
   - Бүх үндсэн маршрутуудын SSR (Server-Side Rendering) ажиллагааг шалгах (`/admin`, `/admin/projects/[id]`, `/client/[token]`, `/client/c/[token]`).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: React / Next.js төсөлд хуудасны файл 400–500 мөрөөс давж, олон бие даасан бизнес хэсгийг (гэрээ, төлбөр, даалгавар, чат гэх мэт) нэг дор агуулж эхлэх үед, эсвэл ижил томьёо/тогтмол 2-оос олон файлд давхардсан үед шууд хэрэглэнэ.
- **Хэрхэн хэрэглэх вэ**: Эхлээд хуваалцсан төрөл (`types/`) болон цэвэр функцүүдийг (`utils/`) салгаж **Single Source of Truth** үүсгээд, дараа нь UI-ийг домэйн таб/менежер компонентуудад хувааж, эцэст нь `tsc --noEmit` болон SSR маршрутын тестээр баталгаажуулна. Энэ нь хүний унших хурд төдийгүй AI coding agent-уудын контекст ба засварын нарийвчлалыг эрс сайжруулдаг.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[05 - KNOWLEDGE/Software Engineering/Zachman Enterprise Architecture Framework (6x6 Matrix)]]
- [[05 - KNOWLEDGE/Software Engineering/ERPNext & Modern Modular ERP Patterns]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\092b01dc-bd3c-4dc3-b58e-23df54ab35f3\architecture-refactoring-plan.md`
