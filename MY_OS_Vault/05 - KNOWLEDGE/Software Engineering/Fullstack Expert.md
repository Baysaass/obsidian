---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/fullstack-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Fullstack Expert

## Гол санаа
**Fullstack Expert (2026 Polyglot & Systems Edition)** нь TypeScript, Python, Go, Rust зэрэг олон хэлийг хослуулсан (polyglot) систем, OpenAPI 3.1 ба gRPC API контракт, тархсан системийн загварууд (Event-Driven Saga, CQRS), болон monorepo дундын нэгдсэн төрлийн аюулгүй байдлыг (end-to-end type safety) хангах архитектурын стандарт юм. Нэг хэл эсвэл монолит хандлагаар бүх ачааллыг шийдэхийн оронд Edge API, AI/ML боловсруулалт, өндөр ачаалалтай сүлжээний сервис, санах ойн аюулгүй тооцоололд тус тусын хамгийн тохиромжтой хэл ба өгөгдлийн санг сонгон уялдуулдаг. Мөн бүх сервер талын баталгаажуулалт, параметржүүлсэн өгөгдлийн сангийн хандалт, API drift засах зэрэг продакшны хатуу шаардлагуудыг нэг дор мөрдүүлдэг.

## Дэлгэрэнгүй

### 1. 2026 Polyglot Архитектурын Матриц
| Хэл | Үндсэн Framework-ууд | Тохиромжтой ачаалал (Ideal Workloads) |
|---|---|---|
| **TypeScript** | Hono, Fastify 5, NestJS | Serverless, Edge APIs, type-safe RPC |
| **Python** | FastAPI 0.115+, Django 5 | Data science, LLM orchestration, async queues |
| **Go** | `net/http` (Go 1.25+), Gin, Echo | Хэт өндөр дамжуулалттай (ultra-high throughput) микросервис, networking, CLI |
| **Rust** | Axum 0.8, Actix-web 4 | Өндөр хурдны тооцоолол, memory safety, WASM |

#### Олон үйлчилгээний өгөгдөл хадгалалт (Multi-Service Storage)
- **Primary OLTP**: PostgreSQL (PgBouncer эсвэл Supavisor connection pooling-той).
- **Analytics OLAP**: ClickHouse эсвэл DuckDB (хурдтай агрегацийн тооцоололд).
- **Cache & Ephemeral State**: Redis эсвэл Upstash (хатуу TTL-тэй).
- **Vector Search**: `pgvector` (HNSW) эсвэл Qdrant (семантик хайлтад).

### 2. API Контракт ба Микросервисийн Загварууд
- **REST (OpenAPI 3.1)**: Замыг (`paths`), оролтын параметрүүдийг (`uuid`), болон алдааны стандартыг (`ProblemDetail` буюу RFC 9457) схемээр хатуу тодорхойлно.
- **gRPC (`proto3`)**: Сервис хоорондын дотоод харилцаанд `service` болон `message` тодорхойлолт (жишээ нь `stream User`) ашиглана.
- **Event-Driven Saga Pattern**: Нөхөн төлбөрийн алхамтай (compensations) тархсан гүйлгээ — жишээ нь `Order Service` `"order.created"` эвент нийтлэхэд `Payment Service` амжилттай бол `"payment.succeeded"` $\rightarrow$ `Inventory Service` (нөөц түгжинэ), амжилтгүй бол `"payment.failed"` $\rightarrow$ `Order Service` (захиалга цуцална).
- **CQRS (Command Query Responsibility Segregation)**: Write тал нь үндсэн реляцион DB рүү баталгаажуулан бичиж, Read тал нь эвентүүдээр ClickHouse эсвэл denormalized хүснэгт рүү хуулж өндөр давтамжтай уншилтыг хурдасгана.
- **Monorepo Shared Types**: `packages/types/src/index.ts` зэрэг дундын багцад домэйн моделиудыг ганц эх сурвалж (single source of truth) болгон зарлана.

### 3. Продакшны хатуу хязгаарлалтууд (Hard Guardrails) ба Аюулгүй байдал
1. **End-to-End Type Safety & Single Source of Truth**: Дундын DTO болон домэйн загварыг `packages/types` эсвэл TypeSpec-т зарлана; клиент/сервер дээр тусад нь төрөлгүй (untyped) объект давхар тодорхойлохыг хориглоно.
2. **Strict Server-Side Validation Boundary**: Клиент талын шалгалт зөвхөн UX-д зориулагдана; TypeScript, Python, Go, Rust аль ч backend endpoint орж ирж буй өгөгдлийг Zod, Pydantic эсвэл validator tag-аар заавал дахин шалгана.
3. **Parameterized Persistence Invariant**: Бүх DB үйлдэл нь parameterized query, typed ORM (Drizzle, Prisma, SQLx), эсвэл prepared statement ашиглах ёстой; SQL/NoSQL дээр string interpolation хориглоно.
4. **Isolated Super-Admin & Sensitive Route Guard**: Super-admin самбарыг тусдаа subdomain дээр MFA болон RBAC шалгалттай тусгаарлана.
5. **AI-Native Backend & Fallback**: Vercel AI SDK (`generateObject`) болон `zod` схем ашиглах үед `claude-opus-5.5` $\rightarrow$ `claude-opus-4.6` availability fallback загварыг суулгана.

### 4. Баталгаажуулалтын шалгуур (NFR & Pre-Disk Gate)
- Frontend/backend хооронд 100% typed contract хамрах хүрээ, 0 unparameterized SQL query, CI build < 5 минут.
- Анти-коммодити шаардлага: OpenAPI/TypeSpec drift засах (`autonomous-api-drift-healer`), idempotency key, RFC 9457 Problem Details, болон `node scripts/check-anti-slop.js --strict` шалгалт.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Олон сервисээс бүрдэх системд хэл, framework (TypeScript/Python/Go/Rust) болон өгөгдлийн сангийн (OLTP/OLAP/Vector) оновчтой хослолыг сонгох үед.
  - Сервис хоорондын REST (OpenAPI 3.1), gRPC, эсвэл Hono RPC контракт болон monorepo-ийн дундын төрлүүдийг зохиомжлох үед.
  - Saga нөхөн төлбөрийн урсгал болон CQRS унших/бичих салааллыг хэрэгжүүлэх үед.
- **Хэрэгжүүлэх дараалал**:
  1. Домэйн моделийг `packages/types` эсвэл OpenAPI/Proto контракт хэлбэрээр эхэлж тодорхойлно.
  2. Endpoint бүр дээр Zod/Pydantic сервер талын шалгалт, rate limiting, болон parameterized ORM/SQLx хандалт тавина.
  3. Хөгжүүлэлтийн дараа `vibes verify-gate` болон anti-slop шалгалтаар хоосон placeholder, төрлийн зөрүүгүйг баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design Expert]]
- [[Database ORM Expert]]
- [[Monorepo Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\fullstack-expert\SKILL.md`
