---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/olap-columnar-analytics-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Real-Time OLAP & Columnar Analytics (ClickHouse, DuckDB, Iceberg)

## Гол санаа
Олон зуун сая мөр бүхий high-cardinality телеметр, төлбөрийн хэрэглээний тооцоолол (usage metering) болон хугацааны цувааны (time-series) агрегацийг OLTP PostgreSQL дээр ажиллуулах нь B-Tree индексийг гацааж системийн уналтад хүргэдэг. Тиймээс аналитик ачааллыг багана дээр суурилсан (columnar) хадгалалт болон вектор гүйцэтгэлтэй (vectorized execution) **ClickHouse**, **DuckDB**, **Apache Iceberg** зэрэг OLAP хөдөлгүүрүүд рүү тусгаарласнаар sub-second буюу хэдхэн миллисекундын хурдтай бодит цагийн аналитик гарган авах боломжтой.

## Дэлгэрэнгүй

### 1. OLTP ба OLAP хөдөлгүүр сонголтын матриц

| Ачааллын төрөл (Workload Pattern) | Хөдөлгүүр (Engine) | Хадгалалтын формат | Зорилтот хоцролт | Яагаад OLTP Postgres тохирохгүй вэ? |
|---|---|---|---|---|
| **Бодит цагийн SaaS хяналтын самбар (100M+ мөр)** | **ClickHouse** (`MergeTree` / `SummingMergeTree`) | Columnar compressed (ZSTD + `LowCardinality`) | `< 50ms` | Олон сая мөр дээрх `GROUP BY` нь Postgres B-Tree scan-ийг гацаадаг |
| **In-Process / Edge / Browser Parquet аналитик** | **DuckDB** (Node.js / WASM) | Parquet / Arrow zero-copy | `< 20ms` | Гадаад серверийн зардалгүйгээр S3/R2 Parquet дээр шууд вектор SQL ажиллуулдаг |
| **Олон хөдөлгүүрт Data Lakehouse & Time Travel** | **Apache Iceberg** (S3/R2 дээр) | Parquet + Metadata JSON/Avro | `< 500ms` | Тооцоолол (compute)-ийг петабайт түвшний object storage-оос салгаж өгдөг |

### 2. Хатуу хамгаалалтын дүрэм (Hard Guardrails)
- **Zero SQL String Interpolation**: ClickHouse болон DuckDB-ийн SQL мөр дотор хувьсагчийг хэзээ ч шууд залгахгүй; ClickHouse дээр `{tenantId: UUID}`, `@duckdb/node-api` дээр `$1` гэх мэт параметр холболт (parameter binding) ашиглана.
- **Low-to-High Cardinality Sparse Keys**: `MergeTree`-ийн `ORDER BY` түлхүүрийг хамгийн бага кардинал чанартайгаас их рүү дараалуулж (`(tenant_id, toStartOfHour(recorded_at), event_type, event_id)`) granule pruning-ийг дээд зэрэгт хүргэнэ.
- **No Unbounded SELECT Star**: Өргөн баганат хүснэгт дээр `SELECT *` ажиллуулахгүй; зөвхөн хэрэгцээт багануудыг сонгож, хугацааны хүрээ болон `LIMIT` хязгаар тавина.
- **Pre-Aggregated Rollups**: Хэрэглэгчид харагдах хяналтын самбарыг түүхий олон тэрбум мөрөөс бус, `AggregatingMergeTree` эсвэл `SummingMergeTree` бүхий incremental materialized views-ээс уншина.
- **No Hot-Path Mutations**: Хүсэлтийн замд `ALTER TABLE ... UPDATE/DELETE` хийхгүй; шинэчлэлт болон зөөлөн устгалыг `ReplacingMergeTree(version, is_deleted)` эсвэл `CollapsingMergeTree` ашиглан загварчилна.
- **Partition-Scoped FINAL Queries**: Partition key болон `tenant_id`-аар `WHERE` шүүлтүүр тавиагүй бол хүснэгтийг бүхэлд нь хамарсан `FINAL` ашиглахгүй, эсвэл `argMax(col, version) GROUP BY id`-аар давхардлыг арилгана.

### 3. ClickHouse схем ба Incremental Materialized Views загвар
ClickHouse дээр `ORDER BY` нь давхцалгүй байдлыг бус, диск дээрх физик эрэмбэ (sparse index)-ийг тодорхойлдог. Enum болон төлөвийн утгуудад `LowCardinality(String)` ашигласнаар 10x шахалт болон хурдан шүүлтүүр авна.

```sql
-- 1. Түүхий өргөн-үйл явдлын хүснэгт (Raw Wide-Event Ingestion)
CREATE TABLE telemetry_events (
    tenant_id UUID,
    event_id UUID,
    event_type LowCardinality(String),
    model_tier LowCardinality(String),
    prompt_tokens UInt32,
    completion_tokens UInt32,
    cost_micros UInt64,
    latency_ms UInt32,
    recorded_at DateTime64(3, 'UTC')
)
ENGINE = MergeTree()
PARTITION BY toYYYYMM(recorded_at)
ORDER BY (tenant_id, toStartOfHour(recorded_at), event_type, event_id)
TTL toDateTime(recorded_at) + INTERVAL 180 DAY DELETE;

-- 2. Sub-10ms тооцоололд зориулсан Rollup хүснэгт
CREATE TABLE tenant_hourly_usage_rollup (
    tenant_id UUID,
    hour_bucket DateTime('UTC'),
    event_type LowCardinality(String),
    model_tier LowCardinality(String),
    total_events SimpleAggregateFunction(sum, UInt64),
    total_tokens SimpleAggregateFunction(sum, UInt64),
    total_cost_micros SimpleAggregateFunction(sum, UInt64),
    p95_latency_ms AggregateFunction(quantile(0.95), UInt32)
)
ENGINE = AggregatingMergeTree()
PARTITION BY toYYYYMM(hour_bucket)
ORDER BY (tenant_id, hour_bucket, event_type, model_tier);

-- 3. Өгөгдөл орох үед автоматаар тооцох Materialized View
CREATE MATERIALIZED VIEW mv_tenant_hourly_usage
TO tenant_hourly_usage_rollup
AS SELECT
    tenant_id,
    toStartOfHour(recorded_at) AS hour_bucket,
    event_type,
    model_tier,
    count() AS total_events,
    sum(prompt_tokens + completion_tokens) AS total_tokens,
    sum(cost_micros) AS total_cost_micros,
    quantileState(0.95)(latency_ms) AS p95_latency_ms
FROM telemetry_events
GROUP BY tenant_id, hour_bucket, event_type, model_tier;
```

### 4. Системийн NFR болон шалгалтын шаардлага
- **Гүйцэтгэлийн зорилт**: P99 Query Latency `< 15ms`, multi-tenant хүснэгтүүд дээр 100% Row Level Security (RLS) хамгаалалт.
- **Шалгалт**: `vibes skill exec olap-columnar-analytics-expert <audit|eval|verify|generate|blueprint>` болон `node scripts/check-anti-slop.js --strict` ашиглан placeholder-гүй, бүрэн гүйцэд байдлыг баталгаажуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: SaaS хэрэглэгчийн хяналтын самбар 100M+ мөр давж удаашрах үед, AI токен болон хэрэглээнд суурилсан төлбөр тооцоолол (usage-based metering) хийх үед, мөн S3/R2 дээрх Parquet файлыг сервергүйгээр (DuckDB WASM/Node.js) шинжлэх шаардлагатай үед ашиглана.
- **Хэрэгжүүлэх дараалал**:
  1. OLTP (PostgreSQL) болон OLAP (ClickHouse/DuckDB) ачааллыг ялгаж, CDC (`data-pipeline-etl-expert`) эсвэл OpenTelemetry (`data-telemetry-expert`) урсгалаар өгөгдөл дамжуулна.
  2. ClickHouse дээр `tenant_id`-г эхэнд нь тавьсан `ORDER BY` түлхүүр ба `AggregatingMergeTree` rollup хүснэгт үүсгэнэ.
  3. TypeScript сервис (`@clickhouse/client`) дээр зөвхөн төрөлжүүлсэн параметр (`{paramName: Type}`) дамжуулан rollup хүснэгтээс уншина.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Database ORM & Polyglot Persistence]]
- [[Data Pipeline & ETL]]
- [[Data Telemetry & OpenTelemetry]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\olap-columnar-analytics-expert\SKILL.md`
