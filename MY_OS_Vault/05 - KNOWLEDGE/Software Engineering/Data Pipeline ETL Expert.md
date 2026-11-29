---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/data-pipeline-etl-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Data Pipeline ETL Expert

## Гол санаа
`data-pipeline-etl-expert` нь **Medallion Lakehouse** (`Bronze` $\rightarrow$ `Silver` $\rightarrow$ `Gold`) архитектур дээр суурилсан **idempotent** (давтан ажиллуулахад үр дүн давхардахгүй) ELT/ETL өгөгдлийн суваг бүтээх үйлдвэрлэлийн стандарт юм. Энэ нь анхдагч OLTP өгөгдлийн санд ачаалал өгөх шөнийн `SELECT *` таталтаас татгалзаж, **Log-Based CDC**, **Dagster** (Software-Defined Assets), **dbt Core**, болон **DuckDB / ZSTD Parquet / Apache Iceberg** хослолыг ашиглахыг шаарддаг. Ингэснээр өгөгдлийн гарал үүсэл (lineage), хоцорч ирсэн өгөгдлийн нөхөн сэргээлт, мөн схем зөрчсөн бичлэгийг тусгаарлах найдвартай байдал хангагдана.

## Дэлгэрэнгүй

### 1. Өгөгдлийн сувгийн архитектурын матриц (2026 Standard)
| Давхарга | Хуучин арга барил | 2026 Үйлдвэрлэлийн стандарт | Архитектурын давуу тал |
| :--- | :--- | :--- | :--- |
| **Ingestion (OLTP $\rightarrow$ OLAP)** | Шөнийн `SELECT *` batch cron | **Log-Based CDC** (Postgres Logical Replication / PeerDB / Debezium) | OLTP CPU ачаалал тэг; 5 сек хүрэхгүй шинэчлэл |
| **Orchestration** | Императив cron скриптүүд | **Dagster** (Software-Defined Assets + Partitioned Backfills) | Өгөгдлийн lineage граф, freshness SLA, нэгж тест хийх боломж |
| **Transformation** | OLTP доторх Stored Procedure | **dbt Core** (Incremental models + schema contract tests) | Git-ээр хянагдах SQL, автомат `not_null` / `unique` / referential тест |
| **Storage Format** | Шахалтгүй түүхий CSV | **ZSTD Parquet / Apache Iceberg** (S3/R2 дээр) | 10 дахин бага хадгалалт, predicate pushdown, schema evolution |

### 2. Гол техник загварууд (Canonical Patterns)
- **DuckDB Lakehouse боловсруулалт**: Хүнд JVM Spark кластер асаахгүйгээр `read_parquet(..., hive_partitioning = true)` ашиглан санах ойд (`:memory:`) ZSTD-шахалттай Parquet партишнуудыг хурдан нэгтгэдэг.
- **Idempotent dbt Incremental Model (Lookback Window)**: Хоцорч ирэх webhook болон offline мобайл эвентүүдийг алдахгүйн тулд `unique_key` бүхий `merge` стратеги дээр 3 хоногийн (`24h–72h`) lookback цонх ашиглана:
  ```sql
  {{
    config(
      materialized = 'incremental',
      unique_key = ['tenant_id', 'metric_date'],
      incremental_strategy = 'merge',
      on_schema_change = 'sync_all_columns'
    )
  }}
  -- {% if is_incremental() %} хэсэгт max(metric_date)-аас -3 хоногоор ухрааж шүүнэ
  ```
- **Dagster Software-Defined Asset**: `DailyPartitionsDefinition` болон `FreshnessPolicy(maximum_lag_minutes=30)` ашиглан өдөр тутмын партишнуудыг `QUALIFY row_number() OVER (...) = 1`-ээр давхардлаас цэвэрлэж, `FORMAT PARQUET, CODEC 'ZSTD', ROW_GROUP_SIZE 122880` хэлбэрээр Silver давхарга руу бичнэ.
- **CDC Watermark & Dead-Letter Quarantine Gate**: Zod схем (`RawCdcEventSchema`) шалгалтад тэнцээгүй түүхий өгөгдлийг чимээгүй хаях эсвэл багцыг унагахын оронд `QuarantineRecord` (raw JSON, validationErrors, sourceStream, quarantinedAtIso) руу тусгаарлаж, хүчинтэй бичлэгийн хамгийн өндөр `lsn` (high-watermark) курсорыг атомик байдлаар ахиулна.
- **Parquet Compaction & Lineage Gate**: `verifyEtlLineageGate` нь хүснэгт, эх файлууд, хамгийн бага мөрийн тоо (`minRows`), болон SHA-256 checksum-ийн эхний 12 тэмдэгтээр баталгаажсан зорилтот URI (`compacted-<hash>.parquet`) үүсгэнэ.

### 3. Хатуу хамгаалалтын дүрэм ба шалгах жагсаалт (Hard Guardrails & Checklist)
- **OLTP `SELECT *` хориглох**: Анхдагч OLTP сан дээр индексгүй бүтэн хүснэгтийн скан хийхгүй; заавал Log-Based CDC эсвэл курсор хуудаслалттай read replica ашиглана.
- **Partition Idempotency**: Тухайн огнооны партишныг (`2026-10-23`) дахин ажиллуулахад `unique_key` merge эсвэл partition overwrite-аар мөр давхардахгүй байна.
- **Late-Arriving Lookback**: Incremental загварууд `24h–72h` lookback цонхтой, `QUALIFY` эсвэл `MERGE`-ээр давхардал арилгадаг байна.
- **Quarantine over Silent Drop**: Алдаатай өгөгдлийг аудит хийгдэхүйц quarantine хүснэгтэд бичнэ.
- **ZSTD & Row-Group**: Lakehouse гаралт нь `ZSTD` шахалттай Parquet болон `100K–128K` мөрийн row-group хэмжээтэй байна.
- **dbt Schema Contracts**: `Silver` хүснэгтийг `Gold` mart руу ахиулахын өмнө `not_null`, `unique`, `accepted_values` тестүүдийг заавал давуулна.

### 4. Гүйцэтгэл ба баталгаажуулалтын гэрээ
- **CLI / MCP**: `vibes skill exec data-pipeline-etl-expert <audit|eval|verify|generate|blueprint>` болон MCP `vibes_skill_dispatch`, `vibes_eval_sql`, `vibes_verify_invariants`, `vibes_verify_gate`.
- **NFR шаардлага**: P99 Query Latency < 15ms, олон түрээслэгчтэй (multi-tenant) хүснэгтэд 100% RLS, бүх гадаад түлхүүр дээр B-Tree индекс.

## Практикт хэрэглэх нь
- OLTP өгөгдлийн сангаас (PostgreSQL гэх мэт) аналитик агуулах (ClickHouse, DuckDB, Iceberg, BigQuery) руу өгөгдөл татах, Medallion (`Bronze -> Silver -> Gold`) архитектур угсрах үед ашиглана.
- Webhook эсвэл мобайл төхөөрөмжөөс хоцорч ирдэг эвентүүдээс болж өдөр тутмын тайлан зөрөх асуудал гарсан үед dbt-ийн 3 хоногийн lookback + merge загварыг нэвтрүүлнэ.
- Spark кластерын зардал гаргалгүйгээр S3/R2 дээрх Parquet файлуудыг хурдан нэгтгэх, нягтруулах (compaction), мөн алдаатай JSON бичлэгүүдийг тусгаарлах шаардлагатай үед Dagster + DuckDB + Zod quarantine гурвалыг хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Database ORM Expert]]
- [[Data Telemetry Expert]]
- [[OLAP Columnar Analytics Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\data-pipeline-etl-expert\SKILL.md`
