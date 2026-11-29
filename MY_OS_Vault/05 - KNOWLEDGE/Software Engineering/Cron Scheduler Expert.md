---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/cron-scheduler-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Cron Scheduler Expert

## Гол санаа
Cron Scheduler Expert нь орчин үеийн вэб болон edge аппликейшнуудад хуваарьт даалгавар (cron jobs) болон давтагдах суурь ажлуудыг (background workflows) найдвартай, давхардалгүй, ажиглагдахуйц байдлаар хэрэгжүүлэх үйлдвэрлэлийн түвшний (production-grade) архитектур юм. Олон сервер эсвэл serverless орчинд нэг даалгавар зэрэг ажиллаж давхар төлбөр татах, давхар имэйл илгээх эрсдэл өндөр байдаг тул **distributed locking** (Redis `SET NX`), тодорхой **timezone** ба **timeout (`maxDuration`)**, детерминистик **idempotency key**, болон **Dead Letter Queue (DLQ)** ашиглах нь системийн өгөгдлийн бүрэн бүтэн байдлыг хамгаалдаг.

## Дэлгэрэнгүй

### 1. Платформ сонголтын матриц
| Платформ | Хамгийн тохиромжтой орчин | Дээд давтамж | Дуудах загвар (Invocation Model) |
| :--- | :--- | :--- | :--- |
| **Vercel Cron** | Vercel дээрх Next.js апп | 1/мин (Pro), 1/өдөр (Hobby) | HTTP endpoint trigger |
| **Cloudflare Workers Cron** | Edge-first аппликейшн | 1/мин | Worker script trigger |
| **Inngest** | Олон шаттай workflow, fan-out | Хязгааргүй (event-driven) | Serverless durable function |
| **BullMQ Repeatable** | Self-hosted, Redis суурьтай | Хязгааргүй | Тусдаа Worker процесс |
| **node-cron** | Энгийн Node.js сервер | Хязгааргүй | In-process |
| **Trigger.dev v3** | Тэсвэртэй хуваарьт даалгавар | Хязгааргүй | Serverless function |

### 2. Гол хэрэгжүүлэлтийн загварууд
- **Vercel Cron Jobs (`vercel.json` + `CRON_SECRET`)**: Хуваарийг `vercel.json`-д зарлаж, endpoint дотор `Authorization: Bearer ${process.env.CRON_SECRET}` шалгалтаар гадны хандалтаас хамгаална. Мөн `export const runtime = 'nodejs'` болон `export const maxDuration = 60` тохируулна.
- **Inngest Scheduled Functions**: `{ cron: 'TZ=Asia/Jakarta 0 9 * * 1' }` хэлбэрээр цагийн бүстэй зарлаж, ажлыг `step.run('gather-metrics', ...)` гэх мэт дахин эхлүүлэх боломжтой (durable) алхмуудад хуваана.
- **BullMQ Repeatable Jobs**: `scheduledQueue.add('daily-cleanup', {}, { repeat: { pattern: '0 3 * * *', tz: 'Asia/Jakarta' }, jobId: 'daily-cleanup' })` ашиглан restart хийхэд давхар ажил үүсэхээс сэргийлнэ.
- **Redis Distributed Cron Lock (`SET NX EX`)**: Кластер эсвэл autoscale орчинд олон инстанс зэрэг ажиллахаас сэргийлж түгжээ авна:

```typescript
export async function acquireCronLock(jobName: string, ttlSeconds: number = 300): Promise<boolean> {
  const lockKey = `cron-lock:${jobName}`;
  const result = await redis.set(lockKey, Date.now().toString(), 'EX', ttlSeconds, 'NX');
  return result === 'OK';
}
```

### 3. Түгээмэл Cron илэрхийллүүд
- `* * * * *`: Минут бүр (health checks, queue monitoring)
- `*/5 * * * *`: 5 минут бүр (cache warming, metric aggregation)
- `0 * * * *`: Цаг бүр (data sync, report generation)
- `0 3 * * *`: Өдөр бүр 03:00 (cleanup, backups)
- `0 9 * * 1`: Долоо хоног бүрийн Даваа 09:00 (weekly reports)
- `0 0 1 * *`: Сар бүрийн 1-ний шөнө дунд (billing cycles, subscription renewals)
- `0 8 * * 1-5`: Ажлын өдрүүдэд 08:00 (business notifications)

### 4. Заавал баримтлах хатуу хамгаалалтууд (Hard Guardrails)
1. **Mandatory Distributed Lock**: Олон инстанстай орчинд төлөв өөрчилдөг аливаа cron ажил нь Redis (`SET NX EX`) эсвэл `pg_try_advisory_lock` түгжээ заавал авна; түгжээгүй cron хориотой.
2. **Explicit Timeout & Timezone**: Бүх handler тодорхой хугацааны хязгаар (`maxDuration` эсвэл job timeout) болон цагийн бүс (`tz: 'Asia/Jakarta'` эсвэл `'UTC'`) заана; серверийн анхдагч local time дээр орхихгүй (DST шилжилтийн алдаанаас сэргийлнэ).
3. **Deterministic Idempotency Keys**: Төлбөр татах, имэйл илгээх, өгөгдөл синк хийх зэрэг гаж нөлөөтэй үйлдэл бүр retry үед давхардахгүйн тулд `${jobName}:${runBucket}` форматын детерминистик idempotency key ашиглана.
4. **Dead Letter Queue (DLQ) & Alerting**: Дахин давтагдах даалгаварт exponential backoff бүхий DLQ тохируулж, байнгын алдааг өндөр ач холбогдолтой мэдэгдлээр анхааруулна; алдааг чимээгүй залгих (`silent error swallowing`) хатуу хориотой.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Хугацаа нь дууссан session болон өнчин файл цэвэрлэх (cleanup), өдөр/долоо хоногийн тайлан бэлтгэх, health check, захиалга сунгалт (subscription renewal) ба төлбөрийн мөчлөг, хуваарьт ETL өгөгдөл нэгтгэл, эсвэл имэйл багц илгээлт тохируулах үед ашиглана.
- **Архитектурын зөвлөмж**: Next.js + Vercel дээр энгийн хуваарь бол **Vercel Cron**, олон шаттай удаан үргэлжлэх ажил бол **Inngest** (эсвэл **Trigger.dev v3**), self-hosted орчинд **BullMQ repeatable jobs** + Redis түгжээ сонгоно. Том ажлыг timeout-аас сэргийлж жижиг алхмуудад хуваах хэрэгтэй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Event-Driven Architecture]]
- [[Cloudflare Workers]]
- [[SaaS Billing]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\cron-scheduler-expert\SKILL.md`
