---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/zero-to-prod-orchestrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Zero To Prod Orchestrator

## Гол санаа
**Zero to Production Orchestrator** нь анхны санаанаас (`Discovery/PRD`) эхлэн өгөгдлийн сан, backend, frontend, автомат тест, аюулгүй байдал болон production deployment хүртэлх бүтэн програм хангамж хөгжүүлэлтийн мөчлөгийг нэгдсэн **engineering swarm** байдлаар удирддаг мастер оркестратор систем юм. Энэ нь аль ч домэйны ур чадварыг (`domain skill`) салангид гүйцэтгүүлэлгүй, **Swarm Director** загвараар зэрэгцээ болон дараалсан урсгалаар уялдуулдаг тул төслийн үе шат алгасагдах, баримт бичиг хоцрох, чанарын доголдол гарах эрсдэлийг хатуу хязгаарладаг. Мөн фаз бүрийн хоорондох шилжилтийг шалгах хаалт (`Phase Gate`), баримт бичгийн атом синхрончлол болон токены хэмнэлттэй контекст дамжуулалтаар үйлдвэрлэлийн бэлэн байдлыг (`production readiness`) баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Хатуу хязгаарлалт ба үндсэн зарчмууд (Hard Guardrails & Core Principles)
- **Phase Gate Non-Skipping Invariant:** 8 үе шаттай дамжлага (`8-phase pipeline`) нь хатуу дарааллаар явагдана. Автомат тест (`Phase 6`) болон pre-flight hardening (`Phase 7`) бүрэн дуусаагүй тохиолдолд deployment (`Phase 8`) руу шилжихийг хориглоно.
- **Atomic Progress & Blueprint Synchronization:** Фаз бүр дуусмагц `PROGRESS.md`, `BLUEPRINT.md`, `CHANGELOG.md` файлуудыг баталгаажсан үр дүн (`deliverables`) болон шалгуурын хамт атом байдлаар шинэчилнэ.
- **Selective Fan-Out Context Pruning:** Зэрэгцээ subagent дуудах үед бүхэл сессийн түүхийг дамжуулахыг хориглож, зөвхөн тухайн даалгаварт хамаарах `CONTEXT_MAP.md`-ийн хэсгийг (`< 350 tokens`, NFR зорилт `< 250 tokens/call`) өгнө.
- **Sovereign Anti-Slop Zero-Placeholder Gate:** Үйлдвэрлэлийн код бүтээх алхам бүр `// TODO`, `// ...`, хуурамч mock өгөгдөлгүй 100% бүрэн логиктой байх ба `node scripts/check-anti-slop.js --strict` шалгалтыг давсан байх ёстой.
- **State Preservation & Auto-Documentation:** Сесс түр зогсоох эсвэл шинээр эхлүүлэхэд `session-memory-manager`-ээр төлөв хадгалж, `prd-architect`-аар `CHANGELOG.md` болон `BLUEPRINT.md`-г тогтмол шинэчилнэ.

### 2. Swarm гүйцэтгэлийн топологи ба контекст дамжуулах протокол
| Топологи (`Topology`) | Хэрэглэгдэх үе шат | Гүйцэтгэлийн загвар |
| :--- | :--- | :--- |
| **Fan-Out / Fan-In** | Phase 4 (APIs + MCP + DB), Phase 5 (Frontend UI + Mobile + Animations) | Director нь Frontend (`senior-frontend`), Backend (`js-backend-expert`), DB Migration (`database-orm-expert`) subagent-уудыг зэрэг ажиллуулж үр дүнг нэгтгэн шалгана. |
| **Pipeline Saga** | Phase 1 $\rightarrow$ Phase 8 | Фаз бүр дараалан гүйцэтгэгдэж, `CONTEXT_MAP.md`, `BLUEPRINT.md` зэрэг checkpoint артефакт үүсгэнэ. |
| **Critic-Validator Gate** | Phase 6 (Testing & QA) | Implementer код илгээнэ $\rightarrow$ Auditor (`coderabbit`, `autonomous-red-teamer`) хянана $\rightarrow$ Fixer (`autonomous-tdd-debugger`) алдааг засварлана. |

**Subagent-д заавал дамжуулах 4 зүйл (`Context Passing Protocol`):**
1. Нарийн хамрах хүрээ ба хийхгүй зүйлс (`scope` ба `non-goals`).
2. Холбогдох схем (`schema.prisma` / `schema.ts`) болон API route-уудын файлын зам.
3. `PRD.md` болон `BLUEPRINT.md` баримт бичгийн зам.
4. Ажил дууссаныг батлах шалгах команд (`npm test`, `tsc --noEmit` гэх мэт).

**Токен хэмнэлтийн 5 дүрэм (`Sovereign Token Frugality`):**
1. **Selective Context Slicing:** Зөвхөн интерфэйсийн төрөл, локал схем, `CONTEXT_MAP.md`-ийн хэсгийг дамжуулна.
2. **Deterministic KV-Cache Prefix Locking:** Статик заавар, tool тодорхойлолтыг prompt-ийн эхэнд байт-ижил (`byte-identical`) бэхэлж (`kv-cache-prefix-optimizer`), prompt cache-ийн үр ашгийг 75–90% хүргэнэ.
3. **Adaptive Model Cascading:** `flash_lite` / `flash` загварыг AST хайлт, lint, жижиг тестэд; `pro` / `inherit` загварыг архитектурын синтез, олон домэйны схем, red-teaming-д ашиглана (`Gemini 4` unavailable үед `Gemini 3.8 Flash`, `Claude Opus 5.5` unavailable үед `Claude Opus 4.6` руу шилжинэ).
4. **Ultra-Compact Phase Checkpointing:** Фаз бүрийн төгсгөлд `< 300 tokens` багтаамжтай хураангуйг `PROGRESS.md` ба `CHECKPOINT.md`-д хадгална.
5. **Non-Degradation Invariant:** Токен хэмнэх нэрийдлээр кодыг дутуу орхих буюу stub бичихгүй.

### 3. 8 үе шаттай мастер fullstack дамжлага (The 8-Phase Master Pipeline)

| Фаз | Нэршил ба үндсэн зорилго | Гол артефакт ба шаардлага |
| :--- | :--- | :--- |
| **Phase 1** | **Discovery & AI PRD Architectural Planning** | `PRD.md`, `ERD.md`, `DOCUMENTATION.md`, `ROADMAP.md`, `BLUEPRINT.md`, `PROGRESS.md`; Legal & Privacy Trio (Privacy Policy, Terms, User Data Deletion); `thinking-budget-orchestrator` профайл (`1,024t` / `4,096t` / `32,768t` / `65,536t`). |
| **Phase 2** | **Project Foundation & Monorepo Setup** | Monorepo (`Turborepo` + `pnpm` workspaces), runtime (`Node.js 24 LTS`, `Bun 1.2+`, `Python 3.14+`, `Go 1.25+`, `Rust 2024`), `Biome v2` / `Ruff` / `ESLint` / TypeScript strict, `structured-output-contracts`, эхний CI/CD (`GitHub Actions`, `Docker`). |
| **Phase 3** | **Database & Multi-Tenant Core Architecture** | Нормалчлагдсан реляцион схем, PostGIS, ORM (`Drizzle ORM` / `Prisma 6` / `SQLx` / `sqlc`), full-text хайлт (`Typesense` / `Meilisearch`), Row-Level Security (`RLS`) ба tenant isolation, connection pooler (`PgBouncer` / `Supavisor` / `Neon`). |
| **Phase 4** | **Backend APIs, Microservices & AI Agents** | `Fastify 5` / `NestJS` / `Hono` / `Gin` / `Axum` API; Auth (`Clerk`, `Auth.js`, `Supabase Auth`) + RBAC; User Data Deletion API (`POST /api/user/delete-account` эсвэл `DELETE /api/user/account` / `POST /api/privacy/data-deletion`, UU PDP No. 27/2022 ба GDPR Art. 17); MCP Server, LangGraph, `BullMQ` + `Redis`, `prompt-injection-firewall`, LLM observability. |
| **Phase 5** | **Frontend, Design Systems & Mobile Apps** | Эхлээд `modern-web-guidance` ажиллуулна; `anti-slop` ба `visual-ui-auditor`; OKLCH design tokens + Tailwind CSS v4 `@theme`; Radix/Base UI + CVA; стандарт хуудсууд (`/about`, `/profile`, `/contact`, `/terms`, `/privacy`, `/delete-account`); React Hook Form + Zod; TanStack Query v5. |
| **Phase 6** | **Automated Testing, Error Resilience & Security Audit** | Unit/Integration тест (`Vitest`, `pytest`), `ai-code-review-autonomous`, `mcp-sampling-critic`, property/mutation testing (`fast-check`, `Stryker`), fuzz testing (`Atheris`, `cargo-fuzz`, Go fuzzing), Pino + Sentry, CORS/CSP/rate-limit аудит, `check-anti-slop.js --strict`, `zero-tech-debt-auditor` (Knip). |
| **Phase 7** | **DevOps, Deployment & Proactive Monitoring** | Core Web Vitals (`LCP`, `INP`, `CLS`) ба bundle аудит; production monitoring/alerting; LLM observability (`Langfuse`/`Helicone`); GEO/AEO оновчлол, `/llms.txt`, Schema.org JSON-LD. |
| **Phase 8** | **Launch, Deployment & Handover** | `Vercel`/`Cloudflare`/`AWS`/`Railway` deploy; SaaS Super Admin тусдаа дэд домэйн (`admin.yourdomain.com`, `isSuperAdmin`); `Stripe`/`Polar.sh`/`LemonSqueezy`/`DOKU SNAP BI` billing; сурталчилгааны медиа багц; `CHANGELOG.md`, `BLUEPRINT.md`, `PROGRESS.md` эцэслэх. |

### 4. Фаз шилжих шалгалтын код ба CLI/MCP гүйцэтгэл
```typescript
export type LifecyclePhase =
  | 'PHASE_1_DISCOVERY'
  | 'PHASE_2_FOUNDATION'
  | 'PHASE_3_DATABASE_RLS'
  | 'PHASE_4_BACKEND_API'
  | 'PHASE_5_FRONTEND_UI'
  | 'PHASE_6_TDD_QUALITY'
  | 'PHASE_7_DEVOPS_CICD'
  | 'PHASE_8_PRODUCTION';

export interface PhaseGateArtifact {
  phase: LifecyclePhase;
  requiredFiles: string[];
  antiSlopZeroViolations: boolean;
  testsPassing: boolean;
}

export function canAdvanceLifecyclePhase(artifact: PhaseGateArtifact, existingFiles: ReadonlySet<string>): {
  allowed: boolean;
  missingArtifacts: string[];
} {
  const missingArtifacts = artifact.requiredFiles.filter((file) => !existingFiles.has(file));
  const allowed = missingArtifacts.length === 0 && artifact.antiSlopZeroViolations && artifact.testsPassing;
  return { allowed, missingArtifacts };
}
```

**Автомат Phase Gate шалгалтын скрипт (`scripts/verify-phase-gate.sh`):**
```bash
#!/usr/bin/env bash
set -euo pipefail

test -f PRD.md && test -f ERD.md && test -f DOCUMENTATION.md
node scripts/audit-graph.mjs
node scripts/validate-skills.mjs
node scripts/check-anti-slop.js --strict
```

**CLI ба MCP удирдлага / NFR гэрээ:**
- **CLI:** `vibes skill exec zero-to-prod-orchestrator <audit|eval|verify|generate|blueprint>`
- **MCP Tools:** `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`
- **NFR Invariants:** P99 API Gateway Latency `< 85ms`, OpenAPI 3.1 / TypeSpec хатуу нийцэл, RFC 9457 Problem Details алдааны формат, `Idempotency-Key` хяналт, Milestone Traceability `100%`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:**
  1. Шинэ вэб, SaaS, AI эсвэл мобайл аппликейшнийг тэгээс эхлүүлэн бүтээх үед.
  2. Бүтэн end-to-end fullstack хөгжүүлэлтийн замын зураглал (`roadmap`), архитектурын төлөвлөгөө боловсруулах үед.
  3. UI, Backend, AI/LLM, Database, Security болон Cloud чиглэлийн олон ур чадварыг зэрэгцээ удирдах шаардлагатай үед.
- **Хэрэгжүүлэх дараалал:**
  - Эхний ээлжид `PRD.md`, `ERD.md`, `DOCUMENTATION.md`, `BLUEPRINT.md`, `PROGRESS.md` файлуудыг бүрдүүлж, Legal & Privacy Trio шаардлагыг орхигдуулахгүйгээр Phase 1-ийг баталгаажуулна.
  - Phase 4 ба Phase 5 дээр Fan-Out / Fan-In топологи ашиглахдаа subagent бүрт зөвхөн `CONTEXT_MAP.md`-ийн холбогдох хэсэг болон баталгаажуулах тест командыг дамжуулна.
  - Фаз бүрийн төгсгөлд `scripts/verify-phase-gate.sh` болон `node scripts/check-anti-slop.js --strict` ажиллуулж дараагийн фаз руу шилжинэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[05 - KNOWLEDGE/Software Engineering/Zero Trust Secret Vault]]
- [[05 - KNOWLEDGE/AI & Agents/Multi Agent Orchestration]]
- [[05 - KNOWLEDGE/Software Engineering/Anti Slop]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\zero-to-prod-orchestrator\SKILL.md`
