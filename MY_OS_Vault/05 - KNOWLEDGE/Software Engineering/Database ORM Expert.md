---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/database-orm-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Database ORM Expert

## Гол санаа
`database-orm-expert` нь үйлдвэрлэлийн түвшний харилцааны өгөгдлийн сангийн (Relational DB) схем зохиомж, ORM сонголт, зогсолтгүй (**Zero-Downtime**) схем шилжилт, болон өрсөлдөөнт гүйлгээний түгжээний стандарт юм. Энэ нь **Drizzle ORM v0.39+**, **Prisma 6**, болон **Neon / Cloudflare D1 / Turso / Upstash Redis** зэрэг edge өгөгдлийн сангуудыг хамарч, санхүүгийн болон олон түрээслэгчтэй (multi-tenant) системд өгөгдлийн бүрэн бүтэн байдлыг хатуу баталгаажуулдаг. Мөн `OFFSET` хуудаслалт, цагийн бүсгүй `TIMESTAMP`, индексгүй гадаад түлхүүр зэрэг гүйцэтгэлийг унагадаг алдаануудыг бүрэн хориглодог.

## Дэлгэрэнгүй

### 1. ORM сонголтын матриц (2026)
| Шалгуур | Drizzle ORM (v0.39+) | Prisma 6 | Kysely |
| :--- | :--- | :--- | :--- |
| **Type Safety** | SQL-first, codegen-гүй TypeScript inference | Schema-first (`schema.prisma`) + TypedSQL | Цэвэр type-safe SQL query builder |
| **Cold Start & Bundle** | Маш хөнгөн (<35KB, хоёртын файлгүй) | Wasm/Rust query compiler (~1.5MB) | Хамгийн бага (<20KB) |
| **Relational Queries** | `db.query.table.findMany({ with })` (Нэг SQL join) | `relationLoadStrategy: "join"` | Ил `.innerJoin()` |
| **Edge Runtime** | Унаган (Cloudflare Workers, Vercel Edge, Bun) | `@prisma/adapter-neon` / D1-ээр | Унаган |
| **Migrations** | `drizzle-kit generate` & `drizzle-kit migrate` | `prisma migrate dev` / `deploy` | Тусгай migration runner |

- **Зөвлөмж**: Edge апп, Hono/Bun backend, өндөр гүйцэтгэлтэй системд **Drizzle ORM**; декларатив `.prisma` загвар болон TypedSQL илүүд үздэг багт **Prisma 6** тохиромжтой.

### 2. Санхүүгийн атомик гүйлгээ ба Idempotency (Drizzle ORM)
Мөнгөн дүнг `FLOAT`/`REAL` бус **minor unit** хэлбэрээр `BIGINT` (`mode: 'bigint'`) эсвэл `NUMERIC(19,4)`-өөр хадгална. `debitWalletAtomic` загвар нь `db.transaction` дотор дараах дарааллаар ажиллана:
1. Эхлээд `paymentIdempotency` хүснэгтээс `idempotencyKey`-г шалгаж давхар гүйлгээг зогсооно (`ALREADY_PROCESSED`).
2. `SELECT ... FOR UPDATE` (`.for('update')`) ашиглан тухайн хэтэвчний мөр дээр **pessimistic row lock** авч үлдэгдлийг шалгана.
3. Үлдэгдлийг хасаж, өөдрөг хувилбар (`version + 1`)-ыг шинэчилнэ.
4. Ижил гүйлгээ дотор `paymentIdempotency` бичлэгийг `COMPLETED` төлөвтэй оруулна.

### 3. Keyset (Cursor) Pagination ба Edge Cache-Aside
- **OFFSET хориглох**: 10,000+ (ялангуяа >50,000) мөртэй хүснэгт дээр `OFFSET` нь өмнөх мөрүүдийг бүгдийг нь уншиж хаядаг тул гүйцэтгэлийг унагаана. Оронд нь `(updatedAt, id)` буюу `(created_at, id)` хосолсон **Keyset Cursor** (`limit + 1` татаж `hasNextPage` шалгах) ашиглана.
- **Edge & Serverless**: `@neondatabase/serverless` + `drizzle-orm/neon-http` болон `@upstash/redis` ашиглан `tenant:v1:<slug>` түлхүүрээр Cache-Aside (жишээ нь 900 сек TTL) хэрэгжүүлнэ.

### 4. Зогсолтгүй шилжилт: Expand and Contract Protocol
Хуучин контейнерүүд ажиллаж байх үед `DROP COLUMN`, `RENAME COLUMN`, эсвэл default-гүй `NOT NULL` нэмэх зэрэг эвдэх DDL өөрчлөлтийг нэг дор хийхийг хориглоно:
1. **Expand**: Null байж болох багана эсвэл шинэ хүснэгт нэмж, бичилтийг түгжихгүйн тулд `CREATE INDEX CONCURRENTLY` ашиглана.
2. **Dual-Write**: Аппликейшн хуучин ба шинэ баганад зэрэг бичиж, хуучнаас (fallback-тай) уншина.
3. **Chunked Backfill**: Хуучин мөрүүдийг жижиг багцаар (`LIMIT 2000`) `FOR UPDATE SKIP LOCKED` ашиглан нөхөж бөглөнө.
4. **Cutover & Contract**: Уншилтыг шинэ багана руу шилжүүлж, dual-write-ийг авч хаяад, хязгаарлалтыг `NOT VALID` гэж нэмээд дараа нь `ALTER TABLE ... VALIDATE CONSTRAINT` (`ShareUpdateExclusiveLock` — уншилт/бичилтийг хаахгүй)-ээр баталгаажуулна.

### 5. Хатуу хамгаалалтын дүрэм ба шаардлага (Hard Guardrails & NFR)
- **Гадаад түлхүүр бүр B-Tree индекстэй байх**: `idx_<table>_<fk>` индекс заавал үүсгэнэ (үгүй бол `CASCADE` үед хүснэгт түгжигдэнэ).
- **Зөвхөн `TIMESTAMPTZ`**: `created_at`, `updated_at`, `deleted_at` бүгд UTC-д суурилсан `TIMESTAMPTZ` байна.
- **Push команд хориглох**: Үйлдвэрлэлд `prisma db push` болон `drizzle-kit push` ажиллуулахгүй; хувилбарлагдсан SQL миграцийг `vibes db:eval`-аар шалгана.
- **Multi-Tenant RLS**: Олон түрээслэгчтэй хүснэгтүүдэд Row-Level Security (`ENABLE ROW LEVEL SECURITY`) заавал идэвхжүүлнэ.
- **NFR & CLI/MCP**: P99 Query Latency < 15ms; `vibes skill exec database-orm-expert <audit|eval|verify|generate|blueprint>`, `vibes_eval_sql`, `vibes_verify_invariants`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Шинэ backend эсвэл SaaS өгөгдлийн сангийн схем зохиох үед `TIMESTAMPTZ`, гадаад түлхүүрийн индекс, RLS, болон edge орчинд тохирох Drizzle/Prisma сонголтыг хийхэд ашиглана.
- Төлбөр тооцоо, хэтэвч, эсвэл барааны үлдэгдэл хасах гүйлгээнд race condition-оос сэргийлэх `SELECT ... FOR UPDATE` + `paymentIdempotency` загварыг нэвтрүүлнэ.
- Ашиглагдаж буй үйлдвэрлэлийн баазын багана өөрчлөх, foreign key нэмэх бүрт 4 шатлалт **Expand-and-Contract** болон `CONCURRENTLY` / `NOT VALID` техникийг мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Data Pipeline ETL Expert]]
- [[SaaS Multi-Tenant]]
- [[Double-Entry Ledger FinTech Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\database-orm-expert\SKILL.md`
