---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ai-llm-integration-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# AI LLM Integration Expert

## Гол санаа
**AI & LLM Integration Expert** нь орчин үеийн програм хангамжийн архитектурт frontier reasoning загварууд, **Model Context Protocol (MCP)**, олон давхаргат агентын санах ой, дэвшилтэт RAG, тасралтгүй мультимодаль streaming болон **FinOps** зардлын оновчлолыг production түвшинд нэгтгэх стандарт удирдамж юм. Энэ нь загварын сэтгэхүй (`<think>`) ба эцсийн хариуг тусгаарлах, token-level grammar mask-аар бүтэцлэгдсэн JSON гаргах, мөн загварын хүртээмжийн тасалдлаас сэргийлсэн автомат fallback гинжин хэлхээг хангахад оршино.

## Дэлгэрэнгүй

### 1. Frontier загваруудын чадамж ба Fallback каскад (Late-2026)

| Provider / Model | Tier | Context | Үндсэн давуу тал ба Fallback |
| :--- | :--- | :--- | :--- |
| **xAI Grok 4.7 / 4.6 High Fast** | High Fast | 256K / 128K | Sub-second TTFT, live web search, хурдан test-debug давталт |
| **Cursor Composer 2.5 Fast** | Fast | 200K | Native AST diff engine, олон файлын синхрон refactoring |
| **Google Gemini 4 Argon / Pro** | Medium / High | 2M+ / 2M–10M | Бүхэл repo контекст, native caching, мультимодаль live (`-> Fallback: Gemini 3.8 Flash`) |
| **OpenAI GPT-5.6 Sol** | Medium | 500K | Хатуу JSON схем, OpenAPI баталгаажуулалт, tool-calling |
| **Anthropic Claude Opus 5.5** | Medium | 500K | Гүнзгий архитектур ба домэйн загварчлал (`-> Fallback: Claude Opus 4.6`) |
| **Anthropic Claude Sonnet 5.5 / Fable 5.1** | High | 500K | 64K extended thinking, zero-slop fullstack код / Terminal-Bench SOTA & cache-pinning |
| **Muse Wonder / DeepSeek-R1 Pro** | High | 300K / 128K | Бүтээлч UI дизайн / Open-weights математик ба нарийн AST хувиргалт |

### 2. Архитектурын 10 үндсэн чиглэл

1. **Hybrid Reasoning & Streaming Token Handling**:
   - Vercel AI SDK 5.x/6.x дээр `fullStream`-ийн `part.type === 'reasoning'` урсгалыг `text-delta`-аас салгаж, эвхэгддэг UI accordion руу дамжуулна. `max_tokens` хэтэрч `<think>` хаагдаагүй бол төсвийг нэмж дахин оролдох буюу хаах блок нэмнэ.
   - Провайдер бүрийн тохиргоо: Anthropic `thinking: { type: 'enabled', budgetTokens }`, Google `thinkingConfig`, OpenAI `reasoning_effort: "high"`.
2. **Model Context Protocol (MCP) — Streamable HTTP & Sampling**:
   - Локал `stdio`-ийн оронд үүлэн орчинд **Streamable HTTP** (хоёр чиглэлт JSON-RPC streaming over HTTP POST/SSE hybrid) ашиглана.
   - **MCP Sampling** нь tool серверт API түлхүүр тараалгүйгээр host клиентээс LLM completion хүсэх боломж олгоно; endpoint-уудыг OAuth 2.1 bearer token + Zod схемээр хамгаална.
3. **Agentic Memory Architecture**:
   - Working memory (in-context) -> Semantic memory (`pgvector` HNSW / Qdrant) -> Episodic memory (`Mem0` / `Letta`) -> Knowledge graph (multi-hop entity triples).
4. **Advanced RAG & Late Chunking Pipeline**:
   - Semantic chunking (`500–1000` token, 10% overlap) эсвэл **Late Chunking** -> Embeddings (`text-embedding-3-large`, `gemini-embedding-004`, `bge-large-en-v1.5`) -> Hybrid Search (dense cosine + sparse BM25 / PostgreSQL `tsvector`) -> Cross-Encoder Reranking (Cohere Rerank 3 / FlashRank).
   - **Cache vs RAG шийдвэр**: Баримтын багц `< 200K` token дотор тогтвортой бөгөөд олон дахин асуугддаг бол RAG chunking-ийн оронд **Native Context Caching** сонгоно.
5. **Continuous Multimodal Streaming (Astra Paradigm)**:
   - Gemini Multimodal Live (`BidiGenerateContent` WebSocket) эсвэл OpenAI Realtime API (`wss://api.openai.com/v1/realtime`) ашиглан `< 200ms` хоцрогдолтой live perception loop хийнэ.
6. **Computer-Using Agents (CUA)**:
   - Screen capture -> Vision model -> Mouse/keyboard үйлдэл (`click at x,y`) -> Баталгаажуулалтын давталт; аюултай үйлдэл дээр confirmation gate ба sandbox шаардлагатай.
7. **Episodic & Spatio-Temporal Memory**: Видео фрейм хоорондын байршил ба цаг хугацааны дарааллыг хянаж, богино хугацааны ажиглалтыг тогтмол нэгтгэн хадгална.
8. **Narrative Simulation & Character AI (Fable Paradigm)**: Big Five зан чанарын вектор, emotional valence ба хуваалцсан world-state графаар харилцан ярианы тууштай байдлыг барина.
9. **FinOps, Context Caching & Dynamic Model Routing**:
   - `> 32K` token статик prompt/кодын санг provider-native cache (`cachedContent`, Anthropic ephemeral cache, OpenAI prefix cache)-д хадгалж зардлыг **90% хүртэл** бууруулна.
   - Нарийн төвөгтэй байдлаар Flash vs Pro руу чиглүүлэх router, Redis/vector дээрх **Semantic Caching**, tenant token quota ашиглана.
10. **Structured Output & Guardrails**: Token-level grammar mask (`response_format: { type: "json_schema" }`), Zod баталгаажуулалт, rate limiting, circuit breaker.

### 3. Заавал баримтлах хамгаалалт ба NFR (Hard Guardrails & Invariants)
- **Reasoning Stream тусгаарлалт**: Түүхий `<think>` тагуудыг нийтийн markdown хариу руу хэзээ ч холихгүй.
- **Grammar Mask JSON**: Бүтэцлэгдсэн өгөгдлийг зөвхөн `json_schema` эсвэл хатуу Zod-оор авна (regex-ээр задлах хориотой).
- **Mandatory Availability Fallback**: Raw `429`/`503` алдаа унагахын оронд автомат fallback руу шилжин `ModelAvailabilityError` төрлөөр удирдана.
- **Prompt Interpolation хорио**: Хэрэглэгчийн оролтыг хэзээ ч system prompt руу шууд залгахгүй, `{ role: 'user', content }` мессеж хэлбэрээр тусад нь дамжуулна.
- **NFR зорилт**: `TTFT < 800ms`, `P99 Stream Token Latency < 25ms`, 100% schema нийцэл.

## Практикт хэрэглэх нь
- **AI бүтээгдэхүүн ба копайлот хөгжүүлэхэд**: Vercel AI SDK 5.x/6.x, LangGraph эсвэл Google ADK ашиглан reasoning streaming, structured outputs, fallback загварыг анхнаас нь суурилуул.
- **MCP сервер/клиент холбох үед**: Алсын серверт `stdio` биш Streamable HTTP + OAuth 2.1 + Zod validation ашигла.
- **Зардал ба хурд оновчлох үед**: Тогтмол prompt prefix-ийг cache хийж, хөнгөн ангилал/шүүлтийг Flash загвар руу, гүн сэтгэлгээг Pro/Sonnet руу чиглүүл (`vibes skill exec ai-llm-integration-expert <audit|eval|verify|generate|blueprint>`).

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Agentic Memory Architect]]
- [[Agentic Micro Economy Architect]]
- [[Antigravity Customizations (Hooks, Rules, Skills, MCP)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ai-llm-integration-expert\SKILL.md`
