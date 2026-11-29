---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/brainstorming)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Brainstorming

## Гол санаа
**Brainstorming (Master Ideation & Skill Orchestration Protocol)** нь аливаа программ хангамжийн код бичиж эхлэхээс өмнө түүхий санааг бүтэцлэгдсэн харилцан яриагаар дамжуулан баталгаажсан дизайн, архитектурын тодорхойлолт (`DESIGN.md` / `BLUEPRINT.md`), болон гүйцэтгэлийн төлөвлөгөө болгон хувиргах үндсэн протокол юм. Энэхүү протокол нь яаран код бичих, нуугдмал таамаглал үлдээх, архитектурын элэгдэл (`architecture decay`), мөн product-market fit баталгаажихаас өмнө хэт нарийн төвөгтэй бүтэц үүсгэх (`over-engineering`) зэрэг эрсдэлүүдээс урьдчилан сэргийлдэг. Мөн энэ нь зөвхөн санаа цэгцлэх бус, төслийн бүх үе шатанд шаардлагатай мэргэшсэн skill-үүдийг хуваарилан удирдах **Master Architectural Orchestrator** үүрэг гүйцэтгэдэг.

## Дэлгэрэнгүй

### 1. Хатуу хязгаарлалтууд ба үндсэн инвариантууд (Hard Guardrails & Invariants)
- **Zero-Code Execution Barrier**: `brainstorming` горим идэвхтэй байх үед production эх код (`.ts`, `.tsx`, `.js`, `.py`, `.go`, `.rs`) бичих эсвэл өөрчлөхийг хатуу хориглоно. Гаралт нь зөвхөн архитектурын асуултууд, дизайны саналууд, шийдвэрийн бүртгэл (ADR/MADR), болон skill хуваарилалтын матриц байна.
- **Mandatory PRD-First Pipeline**: Шинэ аппликейшн эсвэл томоохон модуль эхлүүлэх үед код үүсгэгч ажиллуулахаас өмнө `prd-architect`-ийг автоматаар дуудаж `PRD.md`, `ERD.md`, `DOCUMENTATION.md` файлуудыг заавал үүсгэнэ.
- **Mandatory Legal & Privacy Trio**: Хэрэглэгчдэд зориулсан веб болон мобайл аппликейшны архитектур бүрд дараах 3 маршрутыг заавал тодорхойлно:
  1. `/privacy` — Нууцлалын бодлого (UU PDP No. 27/2022 & GDPR Art. 13)
  2. `/terms` — Үйлчилгээний нөхцөл
  3. `/delete-account` — Хэрэглэгчийн өгөгдөл устгах урсгал (GDPR Art. 17 & App Store Guideline 5.1.1(v))
- **Anti-YAGNI**: Бодит масштабын шаардлага нотлогдоогүй бол multi-tenant давхарга, microservice хуваалт, эсвэл илүүц factory шатлал урьдчилан нэмэхийг хориглоно.
- **Decision Completeness & Latency**: Архитектурын санал бүр **Data Store** (Postgres/SQLite), **Auth Mechanism**, болон **Deployment Target**-ийг тодорхой зарлах ба ярилцлагын хариу `TTFT < 800 ms` байх NFR гэрээтэй.

### 2. Дасан зохицох хурдны гурван зам (Tri-Track Adaptive Ideation Velocity)
| Зам (Track) | Хэрэглэх нөхцөл | Ажиллах арга барил |
| :--- | :--- | :--- |
| **Track 1: Fast-Track Mode** | Хэрэглэгч дэлгэрэнгүй prompt, хагас бүтэцлэгдсэн PRD, эсвэл боловсорсон санаа өгсөн үед | Удаан асуулга алгасаж 1–2 ээлжинд Step 4 (Understanding Lock) + Step 5 (Top 2 Approaches)-ийг гаргана. |
| **Track 2: Socratic Interview Mode** | Нээлттэй эсвэл түүхий санаа өгөгдсөн үед | Нэг ээлжинд нэг оновчтой асуулт асуух ба боломжтой бол сонголттой UI modal (`ask_question`) ашиглана. |
| **Track 3: Deep Enterprise Mode** | FinTech, multi-agent swarm, GDPR/HIPAA/PCI-DSS, эсвэл өндөр хариуцлагатай систем | Data lineage, idempotency, болон auditability чиглэлээр гүнзгий техникийн шалгалт хийнэ. |

### 3. Найман үе шаттай оркестрацийн дамжуулах хоолой (8-Step Orchestration Pipeline)
1. **Context Discovery & Project Audit**: Эхлээд орчныг шалгана — Parallel Discovery Swarm (AST/кодын аудит `app-analyzer-optimizer` + `living-codebase-ast-graph`, зах зээлийн судалгаа `deep-research-analyst`, нийцэл/аюулгүй байдал `compliance-gdpr-privacy-expert`), `session-memory-manager`-ээр өмнөх шийдвэрүүдийг сэргээх, шинэ апп бол `prd-architect`-аар `PRD.md` үүсгэх.
2. **Product Ideation**: Сонгосон Tri-Track горимоор үндсэн хэрэглэгчийн урсгал, зорилтот бүлэг, платформ болон non-goals-ийг тодруулна.
3. **Modern Web & Stack NFR Mapping**: Performance/Web Vitals, Frontend/Backend стек, DB ба RLS, AI/MCP, SaaS multi-tenancy, a11y (`WCAG 2.2`), i18n, Anti-Slop чиглэл (R-37 Design Read), SEO (`/llms.txt`, JSON-LD), болон Legal Trio-г зураглана. Хэрэглэгч тодорхойгүй бол санал болгосон анхдагч утгуудыг `[ASSUMPTIONS]` шошготой тэмдэглэнэ.
4. **Understanding Lock (Hard Gate)**: 5–7 мөр хураангуй, таамаглалууд (`Assumptions`), хуваарилсан skill-үүдийн төлөвлөгөө, нээлттэй асуултуудыг танилцуулж хэрэглэгчийн шууд зөвшөөрөл автал дараагийн шат руу шилжихгүй.
5. **Architectural Exploration, Pre-Mortem & FinOps**: Санал болгож буй хувилбар тэргүүтэй 2–3 боломжит шийдэл (DX vs UX, масштаб, зардал, bundle size), Mermaid диаграмм, `autonomous-red-teamer` ба `error-resilience-expert`-ийн **Pre-Mortem stress test** (*"6 сарын дараа систем хаанаас түрүүлж эвдрэх вэ?"*), болон `llm-finops-router`-ийн сарын зардлын тооцоог хийнэ.
6. **Incremental Design Presentation**: Системийн архитектур, өгөгдлийн урсгал, аюулгүй байдал, AI агент/багаж, тест/телеметрийн хэсгүүдийг 200–300 үгтэй жижиг хэсгүүдээр танилцуулж алхам бүрт баталгаажуулна.
7. **Decision Log (MADR), Blueprint & Contract Slice**: `DESIGN.md` эсвэл `BLUEPRINT.md` дотор MADR стандартын шийдвэрийн хүснэгт, Pre-Mortem эрсдэл, болон subagent-уудад контекст хэмнэж дамжуулах `CONTEXT_MAP.md` slice (<250 tokens/call) үүсгэнэ.
8. **Skill Execution Handoff Pipeline**: `zero-to-prod-orchestrator`-аар 8 шаттай хөгжүүлэлтийг эхлүүлж, `prd-architect`-аар `CHANGELOG.md`/`PROGRESS.md`-г шинэчилж, `session-memory-manager`-аар <300 токентой `CHECKPOINT.md` хадгална.

### 4. Гарах хатуу шалгуур (Exit Criteria) ба Swarm гүйцэтгэлийн гэрээ
- **Exit Criteria**: Understanding Lock батлагдсан, архитектурын хувилбар сонгогдсон, Pre-Mortem ба FinOps хийгдсэн, Skill Orchestration Matrix зураглагдсан, NFR-ууд бичигдсэн, MADR ба `DESIGN.md` үүссэн, `CONTEXT_MAP.md` slice бэлэн болсон, мөн шинэ апп-д `PRD.md` үүссэн үед л `brainstorming` горимоос гарна.
- **Swarm Topologies & Token Optimization**: Fan-Out / Fan-In, Pipeline Saga, Critic-Validator Loop бүтэц ашиглах ба `kv-cache-prefix-optimizer`-оор статик зааврыг эхэнд бэхэлж, `adaptive-model-cascade` ашиглана (`vibes skill exec brainstorming <audit|eval|verify|generate|blueprint>`).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шинэ аппликейшн, SaaS бүтээгдэхүүн, эсвэл олон домэйн (Frontend + Backend + DB + AI) хамарсан томоохон модуль эхлүүлэхийн өмнө; мөн шаардлага бүрхэг, архитектурын хувилбаруудыг харьцуулах шаардлагатай үед заавал эхний алхам болгон ашиглана.
- **Практик зөвлөмж**:
  - Тодорхой бус үед таамаглалаа чимээгүй орхилгүй `[ASSUMPTIONS]` байдлаар ил тод бичиж баталгаажуул.
  - Хэрэв хэрэглэгч аль хэдийн дэлгэрэнгүй PRD эсвэл тодорхой техникийн даалгавар өгсөн бол Fast-Track горим руу шилжиж илүүц асуултаар цаг алдахгүй байх нь зүйтэй.
  - Understanding Lock болон Pre-Mortem алхмыг хэзээ ч бүү алгас; ялангуяа LLM токены зардал, DB холболтын хязгаар, webhook уналт зэрэг 6 сарын дотор гарч болзошгүй эрсдэлүүдийг эрт илрүүлэх нь код бичсэний дараа засахаас хамаагүй хямд.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Zero To Prod Orchestrator]]
- [[PRD Architect]]
- [[Domain Driven Design Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\brainstorming\SKILL.md`
