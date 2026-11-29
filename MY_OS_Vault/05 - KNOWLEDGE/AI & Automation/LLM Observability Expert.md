---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/llm-observability-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# LLM Observability Expert

## Гол санаа
Продакшн орчинд LLM-д суурилсан функцүүдийг нэвтрүүлэх үеийн хамгийн том сохор толбо нь токен зардал, хий үзэгдлийн хувь (hallucination rate), хоцролтын тархалт болон кэшийн оновчлолыг хянах боломжгүй байх явдал юм. **LLM Observability Expert** нь LLM дуудалт бүрийг OpenTelemetry (`gen_ai.*` semantic conventions) болон Langfuse/Helicone зэрэг хэрэгслээр мөрдөж (tracing), PII мэдээллийг шүүх, өртгийн гажуудлыг илрүүлэх, мөн tenant тус бүрийн төсвийн circuit-breaker ажиллуулах цогц хяналтын тогтолцоог тодорхойлдог.

## Дэлгэрэнгүй

### 1. LLM Observability Stack (2026)

| Давхарга | Хэрэгслүүд | Үндсэн үүрэг |
| :--- | :--- | :--- |
| **Tracing** | Langfuse / Helicone / Lunary | Prompt, completion, tokens, latency, metadata бүхий төгсгөлөөс төгсгөл хүртэлх мөр |
| **Cost Tracking** | Helicone / LiteLLM Proxy / Custom | Загвар, функц, хэрэглэгч, tenant бүрээр бодит хугацааны токен зардал тооцоолох |
| **Quality Metrics** | Langfuse Scores / Custom Evals | Hallucination rate, factuality score, хэрэглэгчийн үнэлгээ (+/-) |
| **Alerting** | Grafana / PagerDuty / Custom | Өртгийн огцом өсөлт, SLA хоцролт, алдааны хувь ихсэхэд дохио өгөх |
| **Logs** | OpenTelemetry + Axiom / Datadog | Дебаг хийх зорилготой бүтэцлэгдсэн лог (PII шүүлттэй) |

### 2. Хянах үндсэн хэмжүүрүүд (`LLMCallMetrics` ба `GenAISpanAttributes`)
- **Токен ба Өртөг**: `promptTokens`, `completionTokens`, `cachedTokens`, `totalCost`, `cacheHitRate`.
- **Хурд ба Хоцролт**: `timeToFirstToken` (TTFT), `totalLatency` (P50/P95/P99), `tokensPerSecond`.
- **Чанарын дохио**: `userFeedback` (`positive | negative`), `hallucinationDetected`, `toolCallSuccess`, `retryCount`.
- **OpenTelemetry GenAI Span Attributes**: `gen_ai.system`, `gen_ai.request.model`, `gen_ai.response.model`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, `gen_ai.usage.cached_tokens`, `gen_ai.fallback_triggered`.

### 3. Аюулгүй байдал, Гажуудал илрүүлэлт ба Circuit-Breaker
1. **PII-Scrubbing Span Processor**: Лог болон Langfuse/OTLP руу илгээхээс өмнө `gen_ai.prompt` болон `gen_ai.completion` доторх имэйл (`[REDACTED_EMAIL]`), Bearer токен (`Bearer [REDACTED_TOKEN]`), банкны карт (`[REDACTED_PAN]`) зэрэг хувийн мэдээллийг regex-ээр цэвэрлэнэ (GDPR/PDPA нийцэл).
2. **Cost Anomaly Detection (`detectCostAnomalies`)**:
   - Хоосон массив дээр 0-д хуваахаас сэргийлнэ (`if (metrics.length === 0) return []`).
   - Өдрийн нийт зардал `dailyBudget`-аас хэтэрвэл `daily_budget_exceeded` (critical), дундаж `cacheHitRate` нь хүлээгдэж буй хэмжээний 70%-иас доош унавал `cache_hit_drop` (warning) сэрэмжлүүлэг үүсгэнэ.
3. **Per-Tenant Budget Circuit-Breaker (`evaluateTenantModelBudget`)**:
   - `dailySpendUsd >= dailyHardCapUsd` -> `HARD_CAP_CIRCUIT_OPEN` (`allowed: false`).
   - `dailySpendUsd >= dailySoftCapUsd` -> `SOFT_CAP_DOWNGRADE` (`allowed: true`, загварыг `gemini-3.8-flash` руу бууруулна).
   - Хэвийн үед -> `NORMAL_TIER`.
4. **Fallback Telemetry Tagging**: Үндсэн загвар (`Gemini 4 Pro` эсвэл `Claude Opus 5.5`) нөөц загвар (`Gemini 3.8 Flash` эсвэл `Claude Opus 4.6`) руу шилжих бүрд `fallbackTriggered: true` гэж тэмдэглэнэ.

### 4. AI Operations Dashboard Бүтэц
- **Cost Center**: Загвар бүрийн өдрийн зардал, функц бүрийн өртөг, cache hit чиг хандлага, tenant бүрийн токен хэмжээ.
- **Quality**: 24 цагийн hallucination rate, хэрэглэгчийн +/- санал, tool call амжилтын хувь, retry rate.
- **Performance**: P50/P95/P99 latency, tokens/second, TTFT тархалт, provider бүрийн алдааны хувь.

## Практикт хэрэглэх нь
- Чатбот, код үүсгэгч, AI туслах зэрэг LLM-тэй аливаа функцийг продакшнд гаргахын өмнө SDK дуудалт бүрийг Langfuse эсвэл OpenTelemetry-ээр бүрэн мөрдөхөд ашиглана.
- AI API төлбөр гэнэт өссөн шалтгааныг функц, хэрэглэгч эсвэл кэшийн уналтаар (cache hit drop) мөшгөж илрүүлэхэд хэрэглэнэ.
- Хариултын чанар муудах, хий үзэгдэл (hallucination) нэмэгдэх эсвэл provider-ийн fallback давтамжийг SLA хяналтаар баталгаажуулахад ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[LLM FinOps Router]]
- [[Local SLM Edge AI Expert]]
- [[KV-Cache Prefix Optimizer]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\llm-observability-expert\SKILL.md`
