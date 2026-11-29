---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/error-resilience-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Error Resilience Expert

## Гол санаа
Продакшн систем болон веб аппликейшн нь сүлжээний саатал, гуравдагч талын API уналт, өгөгдлийн сангийн түгжрэл зэрэг гаднын болон дотоодын алдааг хүлээж аваад бүрэн унах бус, зохистойгоор саармагжуулж (graceful degradation) автоматаар сэргэх чадвартай байх ёстой. **Error Resilience Expert** нь frontend-ийн React/Next.js Error Boundary-оос эхлээд backend-ийн RFC 9457 Problem Details стандарт, exponential backoff retry, Circuit Breaker, Bulkhead тусгаарлалт болон Dead Letter Queue (DLQ) хүртэлх бүх давхаргын найдвартай ажиллагааны архитектурыг нэгтгэдэг. Ингэснээр хэрэглэгчид хоосон дэлгэц эсвэл raw stack trace харагдахгүй, харин алдаа бүрийг системтэйгээр бүртгэж, тусгаарлаж, дахин сэргээх боломж бүрдэнэ.

## Дэлгэрэнгүй
### 1. Алдаа боловсруулах 5 үндсэн зарчим (Error Handling Philosophy)

| Зарчим | Тайлбар |
| :--- | :--- |
| **Fail Fast** | Алдааг эрт илрүүлж мэдээлэх; буруу төлөвийг цааш дамжуулахгүй байх |
| **Fail Gracefully** | Хоосон дэлгэц эсвэл raw stack trace харуулахын оронд ойлгомжтой fallback UI үзүүлэх |
| **Retry Intelligently** | Exponential backoff + jitter ашиглах; idempotent биш үйлдлийг сохроор дахин оролдохгүй байх |
| **Isolate Failures** | Нэг хэсгийн алдаа бүх хуудас эсвэл event-loop-ийг унагахгүй байх |
| **Track Everything** | Боловсруулаагүй бүх алдаа Sentry/BugSnag зэрэг хяналтын системд заавал очих |

### 2. Frontend ба Next.js App Router давхарга
- **React 19 `ErrorBoundary`**: `getDerivedStateFromError` ба `componentDidCatch` ашиглан алдааг барьж, `fallback` UI (reset товчтой) харуулах ба `window.Sentry.captureException` руу илгээнэ. `ErrorBoundary`-г `<Suspense fallback={<DataSkeleton />}>`-тай хослуулснаар өгөгдлийн хэсэг унасан ч үндсэн UI ажилласаар байна.
- **Next.js App Router алдааны файлууд**:
  - `app/error.tsx`: Маршрутын түвшний client error handler (`error.digest` болон `reset()` дэмжинэ).
  - `app/not-found.tsx`: 404 хуудас.
  - `app/global-error.tsx`: Root layout-ийн алдааг барих эцсийн давхарга (`<html><body>` агуулна).

### 3. API Error Response Standard (RFC 9457 Problem Details)
API алдаа бүрийг стандарт JSON бүтцээр буцаана:
```typescript
{
  type: `https://api.example.com/errors/${this.code}`,
  title: 'Validation Error',
  status: 422,
  detail: 'Invalid request body',
  extensions: { errors: fieldErrors }
}
```
Тодорхойгүй 500 алдаанд дотоод мэдээлэл задруулахгүйгээр `{ type: 'about:blank', title: 'Internal Server Error', status: 500 }` буцааж серверийн логт бичнэ.

### 4. Сүлжээ ба микросервисийн тэсвэрлэлтийн хэв маягууд
- **Exponential Backoff + Jitter (`withRetry`)**: Зөвхөн `429`, `502`, `503`, `504` болон сүлжээний `fetch` алдаан дээр `Math.min(baseDelayMs * 2 ** attempt + Math.random() * baseDelayMs, maxDelayMs)` сааталтайгаар дахин оролдоно.
- **Circuit Breaker (`CLOSED` / `OPEN` / `HALF_OPEN`)**: Дараалсан алдаа `failureThreshold` (ж.нь 3–5) хүрэхэд хэлхээг `OPEN` төлөвт оруулж гаднын API руу ачаалал өгөхөө зогсооно; `resetTimeoutMs` өнгөрсний дараа `HALF_OPEN` горимоор шалгаж сэргээнэ.
- **Bounded Concurrency Bulkhead Isolator**: Удаан ажиллаж буй хамааралтай сервис бүх connection pool болон event-loop-ийг шавхахаас сэргийлж `maxConcurrent`, `maxQueueSize` болон `AbortSignal.timeout(timeoutMs)` ашиглан зэрэгцээ гүйцэтгэлийг хязгаарлана.
- **Dead Letter Queue (DLQ)**: BullMQ зэрэг дараалалд `attemptsMade >= maxAttempts` (ж.нь 3) болж бүтэлгүйтсэн async job-ийг `email-send-dlq` зэрэг DLQ рүү анхны `job.id`, `data`, `error`, `failedAt`-ийн хамт шилжүүлнэ.

### 5. Chaos Engineering ба баталгаажуулалтын протокол
1. **Chaos Injection**: Toxiproxy эсвэл mock network middleware-аар 500ms–5000ms зохиомол хоцрогдол, пакет уналт, DB тасалдал үүсгэнэ.
2. **Failure Observation**: UI гацах, хоосон дэлгэц гарах, эсвэл connection leak үүсэх эсэхийг шалгана.
3. **Hardening & Verification**: Circuit breaker, jitter-тэй retry, fallback UI нэмж, бүх алдаа баригдаж Sentry-д бүртгэгдэн автоматаар сэргэх хүртэл давтан шалгана.

## Практикт хэрэглэх нь
- React/Next.js аппликейшнд маршрутын болон компонентын түвшний Error Boundary, Suspense fallback болон `error.tsx` / `global-error.tsx` тохируулах үед ашиглана.
- Гаднын API (төлбөрийн систем, AI provider, гуравдагч талын webhook) дуудлагад timeout, bulkhead тусгаарлалт, circuit breaker болон jitter-тэй retry хэрэгжүүлэхэд ашиглана.
- Асинхрон дараалал (BullMQ) дахь poison-pill job-уудыг Dead Letter Queue рүү тусгаарлаж, API алдааг RFC 9457 стандартаар жигдлэх үед хэрэгжинэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Event Driven Architect]]
- [[Feature Flag Analytics Expert]]
- [[Ephemeral WASM Sandbox Executor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\error-resilience-expert\SKILL.md`
