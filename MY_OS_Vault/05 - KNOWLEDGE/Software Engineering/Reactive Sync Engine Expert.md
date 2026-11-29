---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/reactive-sync-engine-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Reactive Sync Engine Expert

## Гол санаа
Реактив синхрончлолын хөдөлгүүр (Reactive Sync Engine) нь уламжлалт удаашралтай хүсэлт-хариулт (REST waterfall) загварыг халж, PostgreSQL-ийн WAL (Write-Ahead Log)-аас өөрчлөлтийн дельтаг шууд хөтчийн IndexedDB эсвэл OPFS SQLite сан руу хуулах замаар хэрэглэгчид 0ms орчим уншилт, бичилтийн мэдрэмжийг өгдөг. Энэхүү архитектур нь Linear шиг хурдтай аппликэйшн бүтээхийн зэрэгцээ зөрчлийг серверийн эрх мэдлээр (server-authoritative conflict resolution) найдвартай шийдвэрлэдэг.

## Дэлгэрэнгүй

### Үндсэн хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Server-Authorized Sync Shapes Only**: Хөтчийн клиентүүд ElectricSQL эсвэл Zero руу дурын SQL `where` нөхцөл шууд дамжуулахыг хэзээ ч зөвшөөрөхгүй; хүсэлтийг session JWT шалгаад сервер талдаа `tenant_id` шүүлтүүр нэмдэг proxy-оор дамжуулна.
2. **Idempotent Client Mutations**: Оновчтой (optimistic) өөрчлөлтийн ачаалал бүр серверийн PostgreSQL транзакци дотор шалгагддаг клиентээс үүсгэсэн UUID `Idempotency-Key` агуулна.
3. **Transaction-ID (`txid`) Reconciliation**: Локал optimistic өөрчлөлтийг дурын `setTimeout` хүлээлтээр бус, зөвхөн харгалзах PostgreSQL `pg_current_xact_id()` хуулбарлалтын урсгалаар ирэхэд л нийцүүлж хасна.
4. **Logical WAL Slot Monitoring**: PostgreSQL дээр `wal_level = logical` тохируулж, идэвхгүй эсвэл хоцорсон replication slot-ууд дискийг дүүргэхээс сэргийлэн хяналт (alert) тавина.
5. **WebWorker-Isolated OPFS SQLite**: UI-ийн үндсэн урсгал (main thread) 60fps-ээс доош унахгүйн тулд суулгагдсан WASM SQLite / PGlite-ийг тусдаа WebWorker дотор OPFS synchronous file handle ашиглан ажиллуулна.
6. **Schema Version Reset Gate**: Локал IndexedDB/OPFS сангуудад өсөн нэмэгдэх (monotonic) схемийн хувилбар тэмдэглэж, эвдэрсэн/томоохон миграци хийгдэх үед локал хуулбарыг цэвэр устгаад дахин синхрончилно.

### 2026 оны Sync Engine архитектурын матриц

| Хөдөлгүүр | Хуулбарлалтын протокол | Клиентийн хадгалалт | Зөрчил шийдвэрлэлт | Тохирох хэрэглээ |
| :--- | :--- | :--- | :--- | :--- |
| **Zero (Rocicorp)** | Postgres WAL $\rightarrow$ IVM (Incremental View Maintenance) | IndexedDB / Memory | Server-Authoritative Custom Mutators | Linear шиг хурдтай хамтын SaaS, нарийн хамааралтай асуултууд |
| **ElectricSQL (v2 HTTP Shape)** | Postgres Logical Replication $\rightarrow$ HTTP Shape Stream | PGlite (WASM Postgres) / TanStack DB | Through-DB Write + Shape Sync | Уншилт ихтэй реактив хяналтын самбар, суулгагдсан PGlite апп |
| **PowerSync** | Postgres WAL $\rightarrow$ Bucket Sync Rules | OPFS SQLite (Web & Mobile) | Upload Queue + Server Reconciler | Олон өдрийн офлайн горимтой талбарын гар утас/веб апп |

### Хоёр үе шаттай Optimistic Mutator ба NFR
Өөрчлөлт бүр хоёр удаа ажиллана:
1. **Клиент талын Optimistic гүйцэтгэл (`T + 0ms`)**: Локал хуулбар дээр транзакц дотор шууд ажиллаж, реактив UI-г `< 1ms` дотор шинэчилнэ.
2. **Сервер талын эрх мэдэлт гүйцэтгэл (`T + RTT`)**: Өөрчлөлтийн нэр ба аргументууд сервер рүү илгээгдэж, PostgreSQL-ийн `SERIALIZABLE` эсвэл `READ COMMITTED` транзакц дотор бичигдээд WAL урсгалаар буцаж тархана. Хэрэв сервер татгалзвал локал төлөв автоматаар буцаагдана (rollback).
- **Гүйцэтгэл ба аюулгүй байдлын зорилт**: P99 Query Latency $< 15\text{ms}$, олон түрээслэгчтэй (multi-tenant) хүснэгт бүр дээр $100\%$ Row Level Security (RLS), бүх Foreign Key дээр тодорхой B-Tree индекс.

### Zero Schema & Mutator загвар (TypeScript)

```typescript
import { createSchema, table, string, number, boolean, defineMutators } from '@rocicorp/zero';
import { z } from 'zod';

const issueTable = table('issues')
  .columns({
    id: string(),
    tenantId: string(),
    title: string(),
    status: string(),
    priority: number(),
    updatedAt: number(),
    archived: boolean(),
  })
  .primaryKey('id');

export const schema = createSchema({ tables: [issueTable] });

export const UpdateIssueStatusArgs = z.object({
  id: z.string().uuid(),
  tenantId: z.string().uuid(),
  status: z.enum(['backlog', 'in_progress', 'in_review', 'done']),
  priority: z.number().int().min(0).max(4),
});

export const mutators = defineMutators(schema, {
  updateIssueStatus: async (tx, rawArgs: z.infer<typeof UpdateIssueStatusArgs>) => {
    const args = UpdateIssueStatusArgs.parse(rawArgs);
    const existing = await tx.query.issues
      .where('id', '=', args.id)
      .where('tenantId', '=', args.tenantId)
      .one();

    if (!existing) throw new Error(`ISSUE_NOT_FOUND: ${args.id}`);

    await tx.mutate.issues.update({
      id: args.id,
      status: args.status,
      priority: args.priority,
      updatedAt: Date.now(),
    });
  },
});
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Олон удаагийн REST дуудалт хийдэг удаан аппликэйшнийг 0ms хоцрогдолтой, офлайн ажиллах чадвартай, бодит цагийн хамтын систем болгон шинэчлэх үед.
- **Хэрэгжүүлэх дараалал**:
  - ElectricSQL-ийн түүхий replication портыг нийтийн интернетэд хэзээ ч нээлттэй орхихгүй; заавал `proxyTenantShapeRequest` гэх мэт сервер талын proxy-оор хамгаална.
  - Дельта урсгал дамжуулалтад `sse-websocket-streaming-expert`, PostgreSQL логик хуулбарлалт ба бичилтийн замд `database-orm-expert`, UI-тай холбоход `state-management-expert`, хүнд аналитик тооцооллыг клиентээс шилжүүлэхэд `olap-columnar-analytics-expert` арга барилуудтай хослуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Database ORM & Edge Schema Management]]
- [[SSE & WebSocket Real-Time Streaming]]
- [[OLAP & Columnar Analytics]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\reactive-sync-engine-expert\SKILL.md`
