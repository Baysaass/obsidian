---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/data-telemetry-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Data Telemetry Expert

## Гол санаа
`data-telemetry-expert` нь үйлдвэрлэлийн системийн ажиглагдах чадвар (**Observability**), бүтээгдэхүүний аналитик, болон AI агентын зардлын хяналтыг **OpenTelemetry 1.x**, **ClickHouse**, **PostHog** зэрэг стандарт технологиор нэгтгэх цогц арга зүй юм. OpenTelemetry-ийн гурван тулгуур (**Traces, Metrics, Logs**)-ыг вендорт баригдахгүй (vendor-neutral) байдлаар цуглуулж, W3C `traceparent` контекстийг таслалгүй дамжуулснаар микросервис болон Next.js апп-ын гацалт, алдааг бүтнээр нь мөрдөх боломж олгоно. Түүнчлэн хэмжигдэхүүний (Metric) шошго дээр өндөр кардиналь утга (`userId`, `email`) тавихаас сэргийлж, санах ойн тэсрэлтээс хамгаалдаг.

## Дэлгэрэнгүй

### 1. OpenTelemetry 1.x — Гурван тулгуур (Three Pillars of OTel)
| Дохио (Signal) | Юуг бүртгэдэг вэ | Жишээ |
| :--- | :--- | :--- |
| **Traces** | Сервис хоорондын хүсэлтийн урсгал | `GET /api/users` → DB query → cache |
| **Metrics** | Цаг хугацааны явц дахь тоон хэмжилт | `http_requests_total`, `db_query_duration` |
| **Logs** | Бүтэцлэгдсэн үйл явдлын бичлэг | `{"level":"error","msg":"DB timeout"}` |

- **Next.js 16 + OTel**: `instrumentation.ts` дотор `NEXT_RUNTIME === 'nodejs'` нөхцөлөөр `NodeSDK`, `OTLPTraceExporter`, `PeriodicExportingMetricReader` (30 сек тутамд)-ийг `register()` функцээр асаана.
- **Custom Spans**: `tracer.startActiveSpan` ашиглахдаа бизнес логикийн алдааг `span.recordException(error)` + `SpanStatusCode.ERROR` гэж тэмдэглэж, `finally` блок дотор **заавал** `span.end()` дуудна.

### 2. ClickHouse — Өндөр хурдны OLAP аналитик
Миллиард эвентийг миллисекундэд боловсруулахын тулд `MergeTree()` хөдөлгүүртэй хүснэгт ашиглана:
- `event_name` талбарыг `LowCardinality(String)` болгож, `PARTITION BY toYYYYMM(date)`, `ORDER BY (workspace_id, event_name, timestamp)`, мөн `TTL date + INTERVAL 1 YEAR` тохируулна.
- Funnel аналитикийг `countIf(event_name = 'signup')`, `countIf(event_name = 'plan_upgraded')` хэлбэрээр тооцно.
- Node.js клиентээр (`@clickhouse/client`) халуун зам дээр ганц ганцаар биш `JSONEachRow` форматаар багцалж (`insert`) бичнэ.

### 3. PostHog ба AI Agent Observability
- **PostHog**: Next.js App Router-т `capture_pageview: false` тохируулж гараар эвент илгээх ба `posthog.capture(...)`, `posthog.isFeatureEnabled(...)` ашиглан funnel болон feature flag туршилт хийнэ.
- **LLM / AI Агентын хяналт**: Trace span дээр `llm.model`, `llm.input_tokens`, `llm.output_tokens`, `llm.cost_usd`, `llm.latency_ms`, `llm.cached` шинж чанаруудыг бичиж **LangSmith**, **OpenAI Tracing**, эсвэл **Langfuse** рүү дамжуулна.

### 4. W3C `traceparent` ба Metric Cardinality Guard
Prometheus/OTel хэмжигдэхүүн (Metric) дээр `user_id`, `tenant_id`, `email`, `order_id`, эсвэл динамик URL (`/users/123`) зэрэг хязгааргүй олон утгатай (**high-cardinality**) атрибутыг хэзээ ч тавьж болохгүй (time-series санах ой дүүрдэг).
- **Шийдэл**:
  1. Өндөр кардиналь ID-г зөвхөн **Trace Spans** болон **Logs** дээр хадгална.
  2. Метрик дээр зөвшөөрөгдсөн түлхүүрийн жагсаалт (`ALLOWED_METRIC_DIMENSION_KEYS`: `http.method`, `http.route`, `http.status_code`, `service.tier`, `region`, `llm.model`, `payment.provider`) болон 64 тэмдэгтийн хязгаар тавина (`sanitizeMetricAttributes`).
  3. Гадагш илгээх `fetch()` болон async дарааллын толгойд `propagation.inject(context.active(), carrier)` ашиглан W3C TraceContext (`traceparent`) дамжуулна.

### 5. Хатуу дүрэм ба шаардлага (Hard Guardrails & NFR)
- Бүх гарын аргаар эхлүүлсэн span-ыг `finally` дотор хаах.
- Үйлдвэрлэлд синхрон HTTP дуудлагын оронд `BatchSpanProcessor` болон багцалсан `JSONEachRow` ашиглах.
- **NFR & Anti-Slop**: P99 API Gateway Latency < 85ms, OpenAPI 3.1 / TypeSpec схем нийцэл, RFC 9457 Problem Details алдааны бүтэц, `Idempotency-Key` хэрэгжилт.
- **CLI / MCP**: `vibes skill exec data-telemetry-expert <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Next.js эсвэл микросервисийн архитектурт distributed tracing, бүтэцлэгдсэн лог, метрик цуглуулалт нэмэх үед `instrumentation.ts` болон W3C context propagation-ийг нэвтрүүлнэ.
- Хэрэглэгчийн үйлдлийн funnel, feature flag, session replay шаардлагатай үед PostHog; харин тэрбум гаруй цаг хугацааны эвентийг хурдан шүүх шаардлагатай үед ClickHouse `MergeTree` ашиглана.
- LLM дуудлагын токен зардал, кэш ашиглалт (`llm.cached`), хоцролтыг хянах шаардлагатай AI системд custom span атрибут болон allowlist cardinality guard-ийг заавал хэрэгжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Data Pipeline ETL Expert]]
- [[Data Visualization Expert]]
- [[LLM Observability Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\data-telemetry-expert\SKILL.md`
