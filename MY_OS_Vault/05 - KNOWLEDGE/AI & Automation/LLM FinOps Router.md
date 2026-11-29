---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/llm-finops-router)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# LLM FinOps Router

## Гол санаа
**LLM FinOps & Dynamic Model Router** нь олон загварт (multi-model) AI системийн сарын зардлыг гаралтын чанарыг унагахгүйгээр **40–70% бууруулах**, найдвартай байдлыг нэмэгдүүлэх болон хоцролтыг (latency) оновчлох архитектур юм. Бүх хүсэлтийг хамгийн үнэтэй frontier загвар руу илгээхийн оронд хүсэлтийн нарийн төвөгтэй байдлыг (complexity score) үнэлж хурдан/хямд эсвэл гүн сэтгэх (reasoning) загвар руу динамикаар чиглүүлэх, semantic cache ашиглах, мөн provider fallback болон төсвийн хязгаар (budget caps) тавих нь орчин үеийн AI инженерийн гол зарчим болдог.

## Дэлгэрэнгүй

### 1. Чиглүүлэлтийн үндсэн 3 шийдэл (Routing Stack)
1. **LiteLLM v1.x Proxy**: 100+ LLM provider-т OpenAI-нийцтэй нэгдсэн интерфэйс олгоно.
   - `routing_strategy`: `least-busy`, `simple-shuffle`, `latency-based-routing`, `cost-based-routing`.
   - `fallbacks` ба `context_window_fallbacks`: Өндөр ачаалал, алдаа эсвэл урт контекстийн үед автоматаар нөөц загвар руу шилжинэ (`Gemini 4` -> `Gemini 3.8 Flash`, `Claude Opus 5.5` -> `Claude Opus 4.6`).
   - `cache_params`: Redis semantic cache (`similarity_threshold: 0.92`, `ttl: 600`), мөн Langfuse callback.
   - `virtual_keys`: Агент/хэрэглэгч бүрт `max_budget`, `budget_duration`, `allowed_models` хязгаар тогтооно.
2. **Portkey AI Gateway**: `fallback` болон `loadbalance` (жишээ нь 80% тогтвортой загвар, 20% canary шинэ загвар A/B тест) стратеги, semantic cache, retry (`429, 500, 502, 503`) бодлогыг middleware түвшинд удирдана.
3. **RouteLLM (Stanford)**: Matrix-factorization (`mf`) эсвэл causal-llm ангилагчаар хүчтэй/сул загварын сонголтыг хийж, хүчтэй загварын дуудалтыг **40–85% бууруулна** (жишээ нь `router-mf-0.11875` нь MMLU дээр ~50% хүчтэй загварын дуудалтаар тохируулагдсан).

### 2. Загварын үнийн хүснэгт (Late-2026 Frontier Tiers, USD / 1M tokens)

| Загвар | Input | Output | Cached Input | Үүрэг (Tier) |
| :--- | :--- | :--- | :--- | :--- |
| **Grok 4.7 High Fast** | \$0.50 | \$2.00 | \$0.10 | High Fast |
| **Grok 4.6 High Fast** | \$0.40 | \$1.60 | \$0.08 | High Fast Fallback |
| **Composer 2.5 Fast** | \$0.30 | \$1.20 | \$0.05 | Fast AST Diff / Edit |
| **Gemini 4 Argon Medium** | \$0.80 | \$3.20 | \$0.15 | Medium (2M+ context) |
| **Gemini 3.8 Flash** | \$0.10 | \$0.40 | \$0.025 | Эдийн засгийн Fallback |
| **GPT-5.6 Sol Medium** | \$1.50 | \$6.00 | \$0.35 | Strict Schema / Tools |
| **Claude Sonnet 5.5 High** | \$3.00 | \$15.00 | \$0.30 | Fullstack Reasoning |
| **Claude Fable 5.1 High** | \$2.50 | \$12.50 | \$0.25 | Prompt-Cache Workflow |
| **Gemini 4 Pro** | \$1.25 | \$10.00 | \$0.31 | Reasoning Fallback |
| **Claude Opus 5.5 Medium** | \$10.00 | \$50.00 | \$1.00 | Deep Architecture |
| **Claude Opus 4.6** | \$8.00 | \$40.00 | \$0.80 | Opus Fallback |
| **text-embedding-3-small** | \$0.02 | — | — | Embedding |

### 3. Complexity Scorer & CLI/Code Загвар
```bash
pip install litellm[proxy]
litellm --config litellm_config.yaml --port 4000
```
- **Даалгаврын ангилал**: `classification`, `extraction`, `summarization`, `translation`, `ast_scan` нь **fast** tier рүү; `code_generation`, `reasoning`, `math`, `planning`, `security_audit` болон урт prompt (`> 2000` тэмдэгт) нь **reasoning** tier рүү чиглэнэ.
- **Төсвийн хяналт (Redis Counter)**: `llm:spend:YYYY-MM-DD` түлхүүрээр `incrbyfloat` ашиглан өдрийн зардлыг тоолж, 80%–85% хүрэхэд Slack webhook анхааруулга илгээж, 100% дээр хэмнэлттэй загвар руу downgrade хийнэ.

### 4. Хатуу дүрмүүд ба NFR (Declarative Invariants)
1. **Graceful Degradation**: Төсөв дуусах эсвэл 429/500 алдаа гарахад үйлчилгээг зогсоохын оронд `Gemini 3.8 Flash` эсвэл `Grok 4.6` руу автоматаар шилжүүлнэ.
2. **Immutable Cost Allocation**: Дуудалт бүр `tenantId`, `userId`, `model`, `inputTokens`, `outputTokens`, `cachedTokens`, `costUSD`-г заавал бүртгэнэ.
3. **Semantic Cache Pre-Check**: Давтагддаг, баримтад суурилсан асуултууд эхлээд Redis/in-memory semantic cache-ийг шалгана (зорилт: >= 25%–30% cache hit/offload).
4. **Automated Budget Alerting**: 80% дээр анхааруулга, 100% дээр автомат загвар бууруулах throttling ажиллана.

## Практикт хэрэглэх нь
- Продакшн AI системд сарын API зардал өндөр байгаа үед нарийн төвөгтэй байдлаар загвар ялгах (complexity routing) болон semantic caching нэвтрүүлэхэд ашиглана.
- Ганц AI provider-аас хамаарах эрсдэлийг арилгаж, rate limit болон модел түр тасалдсан үед zero-downtime fallback гинжин хэлхээ угсрахад хэрэглэнэ.
- Олон агент (swarm) эсвэл олон хэрэглэгчтэй SaaS системд tenant/агент тус бүрээр өдрийн төсвийн хязгаар (Virtual Keys / Redis cap) тогтооход ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[LLM Observability Expert]]
- [[Local SLM Edge AI Expert]]
- [[Adaptive Model Cascade]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\llm-finops-router\SKILL.md`
