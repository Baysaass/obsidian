---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/async-queue-temporal-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Async Queue Temporal Expert

## Гол санаа
Арын гүйцэтгэлийн урсгал (background execution pipelines), асинхрон ажлын дараалал (async job queues) болон тархсан төлөвийн машин (distributed state machines) нь өндөр ачаалалтай системийн найдвартай ажиллагааг хангадаг суурь архитектур юм. Энэхүү мэдлэг нь Redis-д суурилсан энгийн дарааллаас эхлээд серверийн дахин ачаалалт, сүлжээний саатлыг тэсвэрлэн урвуу нөхөн сэргээлт (compensating rollbacks) хийдэг олон үйлчилгээний Saga хүртэлх 3 түвшний (BullMQ v5, Trigger.dev v3 / Inngest, Temporal.io) шийдлийг нэгтгэдэг. Давхар төлбөр болон давхардсан үйлдлээс сэргийлэх детерминистик idempotency, алдааны шинжилгээ хийх Dead Letter Queue (DLQ) болон ачааллын огцом өсөлтөөс хамгаалах backoff стратегиудыг зөв хэрэгжүүлснээр систем өгөгдлийн бүрэн бүтэн байдлаа хадгалдаг.

## Дэлгэрэнгүй

### 1. 3 түвшний гүйцэтгэлийн загвар (3-Tier Execution Model)
| Түвшин | Хөдөлгүүр (Engine) | Тохиромжтой хэрэглээ |
| :--- | :--- | :--- |
| **Tier 1: Redis Task Queues** | BullMQ v5 | Өндөр дамжуулах чадвартай worker ажлууд, давуу эрхийн дараалал (priority queues), rate limiting, DLQ |
| **Tier 2: Serverless Durable Tasks** | Trigger.dev v3 / Inngest | Алхам бүрийг хадгалах (step-checkpointed) даалгавар, гацалтаас автоматаар сэргэх, дэд бүтэц удирдах шаардлагагүй |
| **Tier 3: Distributed Sagas** | Temporal.io | Олон үйлчилгээний оркестраци, нөхөн төлбөртэй буцаалт (compensating rollbacks), удаан хугацааны workflow |

### 2. Гол чадамжууд (Core Capabilities)
1. **Idempotency & Deduplication**: Бизнесийн логикоос гаргасан детерминистик `jobId` (ж.нь: `notif_${idempotencyKey}`) нь давхар нэхэмжлэх эсвэл давхардсан имэйл илгээхээс сэргийлнэ.
2. **Dead Letter Queues (DLQ)**: Дахин оролдлогын хязгаар хэтэрсэн ажлуудыг аудит болон сэрэмжлүүлэгт зориулан тусдаа DLQ дараалал руу автоматаар шилжүүлнэ.
3. **Exponential Backoff with Jitter**: Дараагийн оролдлогын хугацааг экспоненциал байдлаар сунгаж, санамсаргүй зөрүү (jitter) нэмснээр гаднын API дээр *thundering herd* үүсэхээс хамгаална.
4. **Tenant Priority Queues**: VIP болон enterprise хэрэглэгчдийн даалгаварт бага тоон утгатай `priority` (ж.нь: `priority: 1`) өгснөөр өндөр хурдтай гүйцэтгэнэ.
5. **Durable State Machines**: Deployment, restart болон сүлжээний тасалдлыг даван туулж, зогссон цэгээсээ үргэлжлэх чадвартай.
6. **Saga Compensations**: Олон алхамт гүйлгээ амжилтгүй болсон үед өмнөх амжилттай алхмуудыг урвуу дарааллаар (`compensations.unshift(...)`) буцаана.

### 3. Каноник кодын загварууд

#### BullMQ v5 — Queue, Priority, Limiter ба DLQ
```typescript
import { Queue, Worker, Job } from 'bullmq';
import Redis from 'ioredis';

const redisConnection = new Redis(process.env.REDIS_URL!, {
  maxRetriesPerRequest: null, // BullMQ-ийн заавал шаардах тохиргоо
});

export const notificationQueue = new Queue('notifications', {
  connection: redisConnection,
  defaultJobOptions: {
    attempts: 5,
    backoff: { type: 'exponential', delay: 1500 },
    removeOnComplete: { age: 86400, count: 5000 },
    removeOnFail: false,
  },
});

export const notificationDLQ = new Queue('notifications-dlq', { connection: redisConnection });

export async function enqueueNotification(idempotencyKey: string, data: unknown, isVip = false) {
  return await notificationQueue.add('send_notification', data, {
    jobId: `notif_${idempotencyKey}`,
    priority: isVip ? 1 : 10,
  });
}
```
- **Fan-Out / Fan-In DAG (`FlowProducer`)**: Олон child ажлыг зэрэг ажиллуулж (`failParentOnFailure: true`), бүгд амжилттай дууссаны дараа эцэг нэгтгэх ажлыг ажиллуулна.

#### Trigger.dev v3 — Step-Checkpointed Durable Task
```typescript
import { task } from '@trigger.dev/sdk/v3';

export const generateReport = task({
  id: 'generate-enterprise-report',
  retry: { maxAttempts: 4, minTimeoutInMs: 2000, factor: 2, randomize: true },
  run: async (payload: { tenantId: string; month: string }, { ctx }) => {
    const data = await ctx.run('fetch-telemetry', () => fetchTelemetry(payload.tenantId, payload.month));
    const pdfUrl = await ctx.run('render-pdf', () => generateReportPdf(data));
    await ctx.run('dispatch-webhook', () => sendWebhook(payload.tenantId, pdfUrl));
    return { success: true, pdfUrl };
  },
});
```

#### Temporal.io — Saga Compensation ба Activity Heartbeat
- **Saga Rollback**: `chargeCustomer` -> `compensations.unshift(() => refundCustomer(charge.chargeId))` -> алдаа гарвал бүх нөхөн сэргээх функцийг урвуу дарааллаар дуудаж, `ApplicationFailure.create({ ..., nonRetryable: true })` шиднэ.
- **Activity Heartbeat**: Удаан үргэлжлэх ажил (`exportTenantDatasetActivity`) нь `Context.current()` ашиглан `ctx.heartbeat({ lastProcessedCursor, rowsExported })` дамжуулж, `ctx.cancellationSignal.aborted`-ийг шалгаснаар гацсан worker-оос cursor-аар сэргэнэ.

### 4. Хатуу хязгаарлалтууд (Hard Guardrails) & Шалгах жагсаалт
- **BullMQ Redis тохиргоо**: `ioredis` дээр `maxRetriesPerRequest: null` заавал тохируулах (эс бөгөөс `BRPOPLPUSH` / `BZPOPMIN` командууд унана).
- **Temporal Workflow Determinism**: `@temporalio/workflow` файл дотор `Date.now()`, `Math.random()`, `process.env`, `fetch()`, эсвэл шууд DB/файлын I/O дуудахыг хориглоно; бүх гаднын үйлдлийг Activity дотор тусгаарлана.
- **Pointer-Only Payloads**: Том хэмжээний PDF эсвэл binary өгөгдлийг дараалалд шууд хийхгүйгээр S3/R2-д байршуулж, зөвхөн object key / ID дамжуулна.
- **Хэрэгжүүлэлтийн шалгах жагсаалт**:
  - [ ] BullMQ v5-д `maxRetriesPerRequest: null` тохируулсан.
  - [ ] Бизнесийн детерминистик `jobId` (`order_${orderId}`) ашиглан давхардлаас сэргийлсэн.
  - [ ] `worker.on('failed')` дээр retry дуусахад DLQ руу шилжүүлдэг.
  - [ ] Гуравдагч талын API-г хамгаалахын тулд worker `limiter` ашигласан.
  - [ ] Temporal workflow-д детерминистик код мөрдөж, side-effect-ийг Activity руу шилжүүлсэн.
  - [ ] Олон шатлалт төлбөр дээр Saga rollback handler хэрэгжүүлсэн.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Имэйл/webhook илгээлт, PDF/тайлан боловсруулалт, олон алхамт төлбөр ба лиценз олголт, багц өгөгдлийн экспорт, эсвэл гуравдагч талын удаан API дуудалтыг HTTP хүсэлтийн урсгалаас салгаж найдвартай гүйцэтгэх үед хэрэглэнэ.
- **Сонголтын заавар**: Өндөр хурдтай Redis дараалалд **BullMQ v5**, дэд бүтэцгүй checkpoint-той task-д **Trigger.dev v3**, харин олон микросервис дамнасан rollback-той урт урсгалд **Temporal.io**-г сонгоно.
- **Хэрэгжүүлэх дараалал**: Эхлээд payload-ийн хэмжээг pointer-only болгон загварчилж, idempotency түлхүүр ба retry/DLQ бодлогыг тодорхойлоод, дараа нь worker concurrency ба rate limiter-ийг тохируулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Error Resilience Expert]]
- [[Event Driven Architect]]
- [[Cron Scheduler Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\async-queue-temporal-expert\SKILL.md`
