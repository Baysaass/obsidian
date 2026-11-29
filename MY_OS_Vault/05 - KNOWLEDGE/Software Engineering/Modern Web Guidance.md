---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (modern-web/modern-web-guidance)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Modern Web Guidance

## Гол санаа
`Modern Web Guidance` нь HTML, CSS болон client-side JavaScript хөгжүүлэлтийн орчин үеийн шилдэг туршлага (best practices), вэб платформын стандарт гарын авлагыг бодит цагт хайж татах заавал мөрдөх ажлын урсгал юм. Вэб API болон браузерын стандарт хурдацтай өөрчлөгддөг тул хуучирсан загвар, шаардлагагүй том сан (dependency), эсвэл ad-hoc шийдэл бичихээс сэргийлж эхлээд баталгаажсан удирдамжийг шүүдэг. Ингэснээр UI байрлал, гүйцэтгэл, хүртээмж, аюулгүй байдал болон браузерын дэмжлэгийн бодлогыг (Baseline policy) нэгдсэн стандартаар хангах боломжийг олгоно.

## Дэлгэрэнгүй

### 4 үе шаттай ажлын урсгал (Execution Workflow)

1. **Step 1 — Search Use Cases (Ашиглалтын тохиолдлыг хайх)**
   - Ганц вэб платформын чадвар эсвэл UI загварт чиглэсэн **2–5 үгтэй үйлдэлд суурилсан хайлтын үг** (`<verb> + <UI/platform object>`) ашиглана.
   - Framework/library нэр (`React`, `Vue`, `Tailwind`) болон аппын дотоод нэршлийг хасна; олон функцтэй даалгаврыг тусдаа `search` дуудалт болгон хуваана.
   - Жишээ зөв хайлт: `"light dismiss dialog"`, `"responsive data table"`. Буруу хайлт: `"dialog"` (хэт ерөнхий), `"responsive table dark mode"` (холимог).
   - CLI командаар дуудах:
     ```sh
     npx -y modern-web-guidance@latest search "<query>" --skill-version 2026_10_16-6654652b
     ```
   - Үр дүнг зөвхөн `similarity` оноогоор биш `description` талбараар шүүнэ:
     - Тохирох гарын авлага олдвол `list` ажиллуулахгүйгээр шууд `retrieve` дуудна.
     - Илэрц хоосон (`[]`) эсвэл олон категори хамарсан өргөн UI аудит бол `npx -y modern-web-guidance@latest list` командыг нэг удаа ажиллуулж ерөнхий нэршлээр шалгана.
     - Тохирох сэдэв байхгүй бол давталт (retry loop) үүсгэлгүй үндсэн хөгжүүлэлтээ үргэлжлүүлнэ.

2. **Step 2 — Retrieve Best Practices (Шилдэг туршлагыг татах)**
   - Тодорхой тохиолдлын `id` болон холбогдох ерөнхий чиглэлийн гарын авлагыг (`html`, `css`, `forms`, `accessibility`, `color`, `performance`, `security`) таслалаар тусгаарлан татна:
     ```sh
     npx -y modern-web-guidance@latest retrieve "<id>"
     ```
   - Хэрэв гаралт таслагдвал (truncated) командыг файл руу чиглүүлэн бичиж уншина.

3. **Step 3 — Verify Guidance Compliance (Нийцлийг баталгаажуулах)**
   - Код бичих болон засах үед татсан гарын авлага дахь орчин үеийн загвар (modern pattern) болон шаардлагатай fallback стратегийг зөв хэрэгжүүлсэн эсэх, мөн хэрэглэгчийн хүсэлтийг бүрэн хангасан эсэхийг тулган шалгана (шаардаагүй нэмэлт функц хүчээр тулгахгүй).

4. **Step 4 — Disclose Skill Usage (Ашиглалтыг тайлагнах)**
   - Өөрчлөлтийг хүлээлгэн өгөх хариултын төгсгөлд `### Modern Web Guidance` хэсэг нэмж, шинээр хэрэгжүүлсэн `<id>` бүрийн хувьд ямар CSS/API шийдэл, fallback сонголт хийсэн болон ямар эрсдэлээс сэргийлснийг 1–2 өгүүлбэрээр ($\le 75$ үг) тайлбарлана.

### Браузерын дэмжлэгийн бодлого (Browser Support & Baseline Policy)
- Хэрэв хэрэглэгч тодорхой браузерын дэмжлэгийн шаардлага тодорхойлсон бол гарын авлага дахь compatibility мэдээлэлд тулгуурлан fallback шаардлагатай эсэхийг шийднэ.
- **Baseline YYYY** зорилтын хувьд тухайн функцийн `"Baseline since"` огноо $\le \text{YYYY}$ байвал шаардлагыг хангасан гэж үзнэ.
- **Бодлогын жишээнүүд:**
  - *Exploratory prototypes*: Fallback огт хэрэгжүүлэхгүй.
  - *Restricted / Internal tools*: Жишээ нь `Safari 17.4+` (macOS эсвэл Tauri desktop апп).
  - *Minimal bundle size*: Polyfill ашиглахгүй; Baseline Newly Available функцэд хөнгөн custom fallback эсвэл өөр дизайн сонгох.
  - *Progressive enhancement*: Feature detection хийж зөөлөн бууралттайгаар (graceful degradation) native боломжийг ашиглах.
- **Reactive Policy Discovery**: Хэрэглэгч Electron/Tauri зэрэг хязгаарлагдмал орчин дурдах, тодорхой браузерыг хасах, эсвэл polyfill-ийн хэмжээ/гүйцэтгэлд санаа зовж байвал `CLAUDE.md` эсвэл `AGENTS.md` файлд браузерын дэмжлэгийн бодлого баримтжуулахыг санал болгоно.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах (Triggers):**
  - **UI/Layout**: Modal, dialog, popover, table, dark mode, anchor positioning, container queries, `:has()` селектор хийх үед.
  - **Scroll/Motion**: View Transitions, scroll-driven animations, parallax болон reveal эффектүүд.
  - **Performance**: Core Web Vitals (`LCP`, `INP`), `content-visibility`, Fetch Priority, зургийн оновчлол.
  - **System/APIs**: Вэб аюулгүй байдал, passkeys, HTML sanitization, Web Components, огноо/цагийн бүс, Built-in AI, WebAssembly.
  - **General Frontend & Frameworks**: React, Vue, Angular доторх стандарт HTML/CSS/DOM, форм, `:user-valid` баталгаажуулалт, autofill, хүртээмж (accessibility), custom select болон scrollbar хийхэд хамгийн түрүүнд ажиллана.
- **Хэзээ ашиглахгүй:** Backend (SQL, ORM, API route), Infra/Scripts (CI/CD, Docker, GitHub Actions, Python/Go, Git), мөн Tooling/Trivial (Vite, `tsconfig`, ESLint, тест, текст засах/нэр солих) ажлуудад дуудахгүй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[MPA Orchestrator]]
- [[Core Web Vitals]]
- [[Progressive Enhancement]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\modern-web-guidance-plugin\skills\modern-web-guidance\SKILL.md`
