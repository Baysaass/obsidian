---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/event-driven-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Event Driven Architect

## Гол санаа
Микросервис хоорондын синхрон HTTP дуудлагын гинжин хэлхээ нь нэг сервисийн саатлаас болж нийт системийг унагах (cascading failure) эрсдэлтэй байдаг бол асинхрон event-driven архитектур нь үйлчилгээнүүдийг сул холбоотой (decoupled) болгож өргөтгөх чадварыг нэмэгдүүлдэг. Гэвч тархсан системд өгөгдлийн сан руу бичих амжилттай болсон ч message broker руу илгээх амжилтгүй болох **dual-write** гажиг болон дахин илгээлтээс үүдэх давхар гүйлгээг шийдвэрлэх шаардлагатай. **Event Driven Architect** нь PostgreSQL дээрх Transactional Outbox, `FOR UPDATE SKIP LOCKED` relay worker, idempotent consumer болон буцаах (compensating) алхамтай Saga оркестрацийг нэгтгэн тархсан өгөгдлийн тууштай байдлыг (distributed consistency) баталгаажуулдаг.

## Дэлгэрэнгүй
### 1. Transactional Outbox ба Concurrent Relay Worker
Dual-write эрсдэлийг арилгахын тулд бизнес өгөгдөл болон домэйн event-ийг **нэг ижил SQL атом транзакц** дотор бичнэ:
```typescript
await db.transaction(async (tx) => {
  await tx.execute(sql`INSERT INTO orders ...`);
  await tx.execute(sql`
    INSERT INTO outbox_events (id, aggregate_type, aggregate_id, event_type, payload, status)
    VALUES (gen_random_uuid(), 'Order', ${orderId}, 'ORDER_CREATED', ${eventPayload}::jsonb, 'PENDING')
  `);
});
```
Дараа нь олон replica worker зэрэгцэн ажиллах үед давхар нийтлэх болон lock түгжрэлээс сэргийлж PostgreSQL-ийн `FOR UPDATE SKIP LOCKED` ашиглан `outbox_events` хүснэгтээс багцаар уншина:
- Амжилттай илгээгдвэл `status = 'PUBLISHED'`, `published_at = NOW()` болгоно.
- Алдаа гарвал `retry_count`-ийг нэмэгдүүлж `Math.min(300, Math.pow(2, nextRetry) * 5)` секундийн дараа `next_attempt_at`-ийг хойшлуулна.
- `nextRetry >= maxRetries` (ж.нь 5) болвол poison-pill мессеж дарааллыг гацаахаас сэргийлж `status = 'DEAD_LETTER'` (DLQ) төлөвт шилжүүлнэ.

### 2. Idempotent Consumer Pattern (BullMQ / Redis + PostgreSQL)
Message broker нь дор хаяж нэг удаа (at-least-once) хүргэх баталгаатай тул ижил мессеж давхар ирж болно. Consumer талд талбар бүрийн `idempotency_key`-г атом байдлаар бүртгэж шалгана:
```sql
INSERT INTO processed_jobs (idempotency_key, processed_at)
VALUES (${idempotencyKey}, NOW())
ON CONFLICT (idempotency_key) DO NOTHING
RETURNING idempotency_key;
```
Хэрэв мөр буцаагдаагүй (`!claimed`) бол тухайн job өмнө нь боловсруулагдсан тул давхар төлбөр болон side-effect хийлгүйгээр алгасна.

### 3. Distributed Saga Orchestrator (Compensating Rollback)
Олон bounded context дамнасан бизнес урсгалд (ж.нь *Reserve Inventory → Charge Card → Issue Shipment*) дунд нь алдаа гарвал аль хэдийн гүйцэтгэсэн алхмуудын `compensate(context)` буцаах үйлдлийг **урвуу дарааллаар** (`executedSteps.length - 1` -> `0`) ажиллуулж төлөвийг тэнцвэржүүлнэ. Хэрэв буцаах алхам өөрөө унавал анхны болон нөхөн төлбөрийн алдааг хоёуланг нь агуулсан `SAGA_COMPENSATION_FAILED` алдаа шиднэ.

### 4. Event-Driven Архитектурын 5 хатуу инвариант
1. **HTTP дээр синхрон төлөв өөрчлөхгүй байх**: Service A нь Service B-ийн `/mutate` endpoint-ийг синхроноор дуудахын оронд event нийтэлж, Service B асинхроноор боловсруулна.
2. **Бүх Consumer дээр Idempotency заавал шалгах**: Дахин оролдлогын давхардлаас хамгаалж side-effect бүрийн өмнө `idempotency_key` эсвэл message UUID шалгана.
3. **Dead Letter Queue (DLQ)**: Exponential backoff-оор 3–5 удаа оролдоод амжилтгүй болсон мессежийг DLQ рүү шилжүүлнэ.
4. **Outbox-гүй Dual-Write хориглох**: HTTP handler дотор DB commit-оос тусад нь `kafka.send()`, `queue.add()`, `eventBus.publish()` шууд дуудахыг хориглоно; заавал ижил SQL транзакцад `outbox_events` рүү бичиж `FOR UPDATE SKIP LOCKED`-оор дамжуулна.
5. **Aggregate ID-аар Partition эрэмбэлэх**: Нэг обьектын төлөвийн шилжилтийг дарааллаар нь боловсруулахын тулд broker partition-ий түлхүүрийг `aggregate_id`-аар онооно.

## Практикт хэрэглэх нь
- Микросервисүүдийн хоорондын синхрон HTTP хамаарлыг тасалж, асинхрон мессеж дамжуулалт (BullMQ v5, Kafka / Redpanda, RabbitMQ, AWS SQS) болгон салгах үед ашиглана.
- Захиалга үүсгэх ба төлбөр/мэдэгдэл илгээх хоёр үйлдлийн хооронд dual-write алдаа гарахаас сэргийлж Transactional Outbox нэвтрүүлэхэд хэрэгжинэ.
- Олон сервисийн оролцоотой транзакцийг буцаах (compensating transaction) логиктой Saga болгон зохион байгуулахад ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Error Resilience Expert]]
- [[Feature Flag Analytics Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\event-driven-architect\SKILL.md`
