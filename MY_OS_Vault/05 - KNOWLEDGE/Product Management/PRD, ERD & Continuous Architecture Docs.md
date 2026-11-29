---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/prd-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# PRD, ERD & Continuous Architecture Docs

## Гол санаа
Шинэ аппликейшн эсвэл систем хөгжүүлэхэд код бичихээс өмнө тодорхой бүтэцтэй **Product Requirements Document (PRD)**, **Entity Relationship Diagram (ERD)** болон архитектурын баримт бичгийг бүрдүүлээгүй тохиолдолд хүрээ халих (**scope creep**), буруу таамаглалаар дахин хийх (**rework**), мөн баримт бичиг код хоёр зөрөх асуудал үүсдэг. **PRD Architect** нь **PRD-as-Code** буюу хувилбарын удирдлагатай, машинаар уншигдах баримт бичгийн амьдралын мөчлөгийг хоёр үе шаттай хатуу хянадаг: код бичихийн өмнөх заавал биелүүлэх хамгаалалт (**Phase 1: Pre-Code**) болон амжилттай build/өөрчлөлт бүрийн дараах тасралтгүй шинэчлэл (**Phase 2: Post-Code Maintenance**). Ингэснээр bounded context бүр ERD хүснэгт ба API гэрээтэй 100% уялдаж, хууль эрх зүй, чанарын хэмжигдэхүүнүүд баталгааждаг.

## Дэлгэрэнгүй

### 1. Амьдралын мөчлөгийн хоёр үе шат ба идэвхжих нөхцөл

| Үе шат | Зорилго | Идэвхжих нөхцөл (Trigger Conditions) | Үндсэн гаралт / Шинэчлэл |
| :--- | :--- | :--- | :--- |
| **Phase 1: Pre-Code** | Код бичихээс өмнө шаардлага, өгөгдлийн загвар, архитектурыг бүрэн баталгаажуулах | Шинэ апп/SaaS/фичер тэгээс эхлүүлэх; PRD/blueprint байхгүй; хүрээ тодорхойгүй | `PRD.md`, `ERD.md`, `DOCUMENTATION.md`, `ROADMAP.md` (`PROGRESS.md`) |
| **Phase 2: Post-Code / Maintenance** | Хэрэгжүүлэлт бүрийн дараа баримт бичгийг кодтой зэрэг шинэчилж хадгалах | Фичер, bug fix, refactor амжилттай дуусах; “update docs” / “save progress” хүсэлт; архитектурын томоохон шийдвэр; milestone дуусах | `CHANGELOG.md`, `BLUEPRINT.md`, `PROGRESS.md`, Architecture Decision Records (**ADRs**) |

### 2. Хатуу хамгаалалтын дүрэм ба NFR гэрээ (Hard Guardrails & NFR Contract)
- **Mandatory Pre-Code PRD Gate**: `PRD.md`, `ERD.md`, `DOCUMENTATION.md` файлуудыг боловсруулж хянахаас өмнө програм хангамжийн код бичихийг ХЭЗЭЭ Ч эхлүүлэхгүй.
- **Mandatory Legal & Privacy Trio Inclusion**: Веб болон мобайл аппликейшны PRD бүр UU PDP No. 27/2022 болон GDPR Art. 17 стандартад нийцсэн 3 заавал байх шаардлагыг тодорхойлно:
  1. **Privacy Policy** (`/privacy` эсвэл `/privacy-policy`)
  2. **Terms & Conditions** (`/terms` эсвэл `/terms-and-conditions`)
  3. **User Data Deletion** (`/delete-account` эсвэл `/data-deletion` — хэрэглэгч бүртгэл болон хувийн өгөгдлөө устгах хүсэлт илгээх нийтийн URL, апп доторх тохиргоо ба backend crypto-shredding endpoint)
- **Zero-Buzzword Technical Concrete Schema**: Маркетингийн хоосон үгс (`revolutionary`, `game-changing`, `cutting-edge`, `unleash`) ашиглахыг бүрэн хориглоно; үүний оронд primary key, index, foreign key болон RLS бодлоготой тодорхой **PostgreSQL DDL** схем бичнэ.
- **Verifiable Quantitative NFR Floors**: Шаардлага бүр хэмжигдэхүйц тоон шалгууртай байна (жишээ нь: p95 API latency $< 150\text{ ms}$, LCP $< 1.2\text{ s}$, 99.9% uptime SLA, P99 API Gateway Latency $< 85\text{ ms}$, OpenAPI 3.1 / TypeSpec parity, RFC 9457 Problem Details, Idempotency-Key).
- **NFR Coverage & Cadence**: PRD дахь **bounded contexts**-ийн 100% нь ERD хүснэгт болон API гэрээний route-уудтай шууд харгалзах бөгөөд дууссан фичер болон breaking schema migration бүрд атомик байдлаар шинэчлэгдэнэ.

### 3. Phase 1 хэрэгжүүлэх протокол (Enforcement Protocol)
1. **Detect**: Хэрэглэгч шинэ төсөл бүтээх хүсэлт гаргасныг илрүүлэх.
2. **Pause**: Ямар ч код бичихгүй түр зогсох.
3. **Generate Assets (Zero-Slop Standard)**: `PRD.md`, `ERD.md`, `DOCUMENTATION.md`, `ROADMAP.md` (эсвэл `PROGRESS.md`)-г PostgreSQL DDL, REST/RPC гэрээ, NFR төсөв болон Legal & Privacy Trio-ийн хамт үүсгэх.
4. **Review**: Хэрэглэгчид танилцуулж хянуулах, засвар оруулах.
5. **Confirm**: Зөвхөн баталгаажуулалт авсны ДАРАА код бичих үе шат руу шилжих.
6. **Reference**: Дараагийн бүх шийдвэрт эдгээр баримт бичгийг иш татах.

### 4. PRD-as-Code бүтэц ба интеграци
- **Толгой мэдээлэл**: `Project`, `Version`, `Status` (`Draft | In Review | Approved`), `Created`, `Last Updated`.
- **Үндсэн хэсгүүд**: Executive Summary, Problem Statement, Goals & Success Metrics (`Goal | Metric | Target` хүснэгт), User Personas (`Role`, `Goals`, `Frustrations`, `Key Behaviors`), Feature Requirements (`MVP Features` + `Legal & Privacy`).
- **Уялдах ур чадварууд**: `brainstorming`, `zero-to-prod-orchestrator` (Phase 1 ба Phase 8), `spec-driven-development-expert` (OpenAPI/TypeSpec), `domain-driven-design-expert`, `session-memory-manager`, `anti-slop`, `production-ready-hardener`, `documentation-site-expert` (Mintlify, VitePress, Fumadocs).
- **CLI/MCP баталгаажуулалт**: `vibes skill exec prd-architect <audit|eval|verify|generate|blueprint>` болон `node scripts/check-anti-slop.js --strict`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Шинэ веб/мобайл апп эсвэл SaaS бүтээгдэхүүн тэгээс эхлүүлж байх үед (код бичихээс өмнө заавал).
  - Томоохон шинэ модуль, өгөгдлийн сангийн миграци, эсвэл архитектурын өөрчлөлт хийсний дараа баримт бичгийг синхрончлох үед.
- **Зөвлөмж**: PRD баримт бичигт хэзээ ч ерөнхий тайлбар эсвэл маркетингийн үг бүү үлдээ — хүснэгтийн бүтэц, latency босго, API алдааны формат (RFC 9457) болон Legal & Privacy Trio-г эхнээс нь тодорхой зааж өгвөл код үүсгэлт болон аудит шууд алдаагүй явагдана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Spec-Driven Development]]
- [[Domain-Driven Design]]
- [[Anti-Slop Engineering]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\prd-architect\SKILL.md`
