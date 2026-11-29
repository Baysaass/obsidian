---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/logging-error-tracking-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Logging Error Tracking Expert

## Гол санаа
**Logging & Error Tracking Expert** нь production орчны үйлчилгээнүүдэд бүтэцлэгдсэн лог бүртгэл (`structured logging`), алдаа мөрдөх (`error tracking`), болон телеметрийн хяналтыг стандартчилах аргачлал юм. Энэ нь **Pino** ашиглан өндөр хурдтай JSON лог үүсгэх, **Sentry** SDK-ээр клиент болон сервер талын алдааг барих, `requestId` болон **OpenTelemetry** `trace_id`/`span_id`-аар микросервис хоорондын гүйлгээг холбох, мөн GDPR шаардлагын дагуу эмзэг өгөгдлийг (`PII redaction`) автоматаар нууцлах үндсэн дээр системийн оношилгоо ба найдвартай байдлыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Лог бичих сангийн сонголт (Logging Library Selection)
Production үйлчилгээнд `console.log` ашиглахыг хориглож, бүх Node.js/Bun backend үйлчилгээнд Winston-оос 10 дахин хурдан, native JSON гаралттай **Pino**-г ашиглахыг зөвлөдөг:

| Сан (Library) | Тохиромжтой орчин | Гүйцэтгэл | Гаралтын формат |
|---|---|---|---|
| **Pino** | Өндөр ачаалалтай Node.js үйлчилгээ | Хамгийн хурдан (⭐⭐⭐⭐⭐) | JSON (structured) |
| **Winston** | Олон transport шаардлагатай enterprise | Дундаж (⭐⭐⭐) | Тохируулж болно |
| **Bunyan** | Хуучин (legacy) төслүүд | Сайн (⭐⭐⭐⭐) | JSON |
| **console.log** | Production-д хэзээ ч бүү ашигла | Муу (❌) | Бүтэцгүй (unstructured) |

### 2. Pino бүтэцлэгдсэн лог, түвшин ба PII нууцлал
Лог бүр стандарт формат (`service`, `environment`, `version`, `pid`, `hostname`, ISO цаг) болон заавал **redact** тохиргоотой байна:
- **Log Levels**: `fatal` (процесс зогсох), `error` (анхаарал шаардах алдаа — заавал `{ err }` объект дамжуулна), `warn` (хязгаарт ойртож буй эсвэл доройтсон төлөв), `info` (бизнесийн үйл явдал, аудит), `debug` (хөгжүүлэлтийн оношилгоо), `trace` (нарийвчилсан хүсэлт).
- **Child Loggers**: Домэйн бүрт (`database`, `auth`, `payment`) `logger.child({ module })` үүсгэн шүүлт хийх боломжийг олгоно.
- **GDPR/PII Redaction & Retention**: `req.headers.authorization`, `req.headers.cookie`, `*.password`, `*.token`, `*.secret`, `*.apiKey`, `*.ssn`, `*.creditCard` талбаруудыг `[REDACTED]` болгоно. Хадгалах хугацааны бодлого: `debug` (7 хоног), `info` (30 хоног), `warn` (90 хоног), `error` (365 хоног), `audit` (7 жил).

### 3. Request ID болон OpenTelemetry Trace Correlation
Олон микросервис дамнасан хүсэлтийг мөрдөхийн тулд Node.js `AsyncLocalStorage` болон OpenTelemetry `mixin()` ашиглан лог бүрт `requestId`, `trace_id`, `span_id` автоматаар шингээдэг:

```typescript
import pino from 'pino';
import { trace } from '@opentelemetry/api';

export const correlatedLogger = pino({
  level: process.env.LOG_LEVEL ?? 'info',
  redact: {
    paths: ['req.headers.authorization', 'req.headers.cookie', '*.password', '*.token', '*.secret', '*.apiKey', '*.creditCard'],
    censor: '[REDACTED]',
  },
  mixin() {
    const span = trace.getActiveSpan();
    if (!span) return {};
    const { traceId, spanId } = span.spanContext();
    return { trace_id: traceId, span_id: spanId };
  },
  serializers: {
    err: pino.stdSerializers.errWithCause,
  },
  timestamp: pino.stdTimeFunctions.isoTime,
});
```

### 4. Sentry интеграци, Source Maps ба Log Aggregation
- **Client/Server Config (Next.js)**: `tracesSampleRate` (production-д `0.1`, dev-д `1.0`), `replaysSessionSampleRate` (`0.01`), `replaysOnErrorSampleRate` (`1.0`). Шуугиан шүүх `ignoreErrors` (`ResizeObserver loop`, `Non-Error promise rejection`, `/Loading chunk \d+ failed/`) болон PII цэвэрлэх `beforeSend(event)` hook (`user.ip_address`, `user.email` устгах) ашиглана. Сервер талд `Sentry.prismaIntegration()` холбож өгөгдлийн сангийн query мөрдөнө.
- **CI/CD Source Map Upload**: Build үе шатанд `npx @sentry/cli sourcemaps upload --release=${{ github.sha }} .next/static` ажиллуулж production stack trace-ийг эх кодтой тулгана.
- **Log Aggregation (Axiom)**: Development орчинд `pino-pretty`, production-д `@axiomhq/pino` transport ашиглан төвлөрүүлж хайна.

### 5. Хатуу хамгаалалт ба анхааруулгын дүрмүүд (Guardrails & Alert Rules)
- **Үндсэн сэрэмжлүүлэг**: `criticalErrors` (5 минутад алдаа > 50 → PagerDuty + Slack), `highErrorRate` (алдааны хувь > 5% → Slack), `slowResponses` (p99 > 3000ms, 10 мин → Slack), `diskSpace` (> 85% → Email).
- **Зайлсхийх алдаа (Anti-patterns)**: `logger.error(err.message)` бичиж stack trace болон `cause` гинжийг хаяхгүй байх; үүний оронд `logger.error({ err, orderId }, '...')` ба `pino.stdSerializers.errWithCause` ашиглана.
- **NFR ба Anti-Slop стандарт**: P99 API Gateway хоцрогдол < 85ms, RFC 9457 Problem Details алдааны гэрээ, Idempotency-Key шалгалт, мөн `node scripts/check-anti-slop.js --strict` болон `vibes verify-gate` шалгалтаар баталгаажуулна.

## Практикт хэрэглэх нь
- Node.js / Bun backend үйлчилгээнд бүтэцлэгдсэн лог тохируулах үед.
- React / Next.js апп-д Sentry error tracking, session replay, CI/CD source map upload холбох үед.
- Микросервис хоорондын `x-request-id` болон OpenTelemetry `trace_id`/`span_id` холбоос үүсгэх үед.
- Axiom, Datadog, эсвэл Grafana Loki руу лог дамжуулж анхааруулгын дүрэм (`alert rules`) тавих үед.
- GDPR-т нийцсэн PII нууцлал (`redact`) болон лог хадгалах хугацааны бодлого хэрэгжүүлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Data Telemetry Expert]]
- [[Error Resilience Expert]]
- [[Production Ready Hardener]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\logging-error-tracking-expert\SKILL.md`
