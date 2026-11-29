---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/context-window-engineer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Context Window Engineer

## Гол санаа
Context Window Engineer нь орчин үеийн LLM-үүдийн хэт том контекст цонхыг (128k-аас 2M+ токен) бүтэцгүй чихэлтгүйгээр оновчтой хуваарилах, сэргээх чадварыг (recall) хадгалах, мөн токен зардлыг бууруулах инженерчлэлийн арга зүй юм. Хэт их өгөгдлийг бүтэцгүй оруулахад үүсдэг **"lost in the middle"** (дунд хэсгийн мэдээлэл гээгдэх) үзэгдэл, токен үрэлгэн зардал болон хий үзэгдэл (hallucination) өсөхөөс урьдчилан сэргийлж, контекстыг тодорхой дараалалтай 5 бүсэд (zones) хувааж, prompt cache-ийн угтварыг хатуу бэхэлдэг (prefix pinning).

## Дэлгэрэнгүй

### 1. Frontier Загваруудын Контекст Багтаамжийн Газрын Зураг (2026)

| Загвар | Түвшин | Max Context | Найдвартай бүс (Effective Recall) | 1M Input токен үнэ | Cache хөнгөлөлт |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Gemini 4 Argon** | Medium | 2,097,152 | ~1.9M (monolithic) | \$0.80 | 75% (native context caching) |
| **Gemini 4 Pro** | High | 2,097,152–10M | ~1.8M (reliable) | \$1.25 | 75% (explicit cache) |
| **Gemini 3.8 Flash (Fallback)** | Fast/Medium | 1,048,576 | ~900k | \$0.10 | 75% (native context caching) |
| **Claude Opus 5.5** | Medium | 500,000 | ~480k | \$10.00 | 90% (prompt cache) |
| **Claude Opus 4.6 (Fallback)** | Medium | 200,000 | ~180k | \$8.00 | 90% (prompt cache) |
| **Claude Sonnet 5.5** | High | 500,000 | ~480k | \$3.00 | 90% (prompt cache) |
| **Claude Fable 5.1** | High | 500,000 | ~480k | \$2.50 | 90% (prompt cache) |
| **GPT-5.6 Sol** | Medium | 500,000 | ~450k | \$1.50 | 50% (prefix cache) |
| **Grok 4.7 High Fast** | High Fast | 256,000 | ~240k | \$0.50 | 80% (prompt cache) |
| **Composer 2.5 Fast** | Fast | 200,000 | ~180k | \$0.30 | 80% (AST diff cache) |

### 2. Контекстыг 5 Бүсэд Хуваах Архитектур (Context Partitioning)
Контекст цонхыг хэзээ ч хавтгай буфер (flat buffer) мэт бүү ашигла; өөрчлөлтийн давтамж болон ач холбогдлоор нь 5 бүсэд ангилна:

| Бүс | Эзлэх хувь | Агуулга | Өөрчлөлтийн шинж |
| :--- | :--- | :--- | :--- |
| **Zone 1: Immutable System Directives** | 1–3% | System prompt, аюулгүй байдлын дүрэм, гаралтын формат | Сессийн дундуур ХЭЗЭЭ Ч өөрчлөгдөхгүй |
| **Zone 2: Static Reference Context** | 10–40% | Codebase схем, API тодорхойлолт, tool жагсаалт, PRD хэсгүүд | Зөвхөн сесс хооронд өөрчлөгдөнө |
| **Zone 3: Retrieved Context** | 20–50% | RAG хэсгүүд, хамааралтай кодын файлууд, хайлтын үр дүн | Хүсэлт бүрд динамикаар орно |
| **Zone 4: Conversation History** | 10–30% | Өмнөх харилцаа, хураангуйлсан контекст, tool-ийн үр дүн | Sliding window + хураангуйлал |
| **Zone 5: Active Query + Scratchpad** | 1–5% | Одоогийн хэрэглэгчийн асуулт, chain-of-thought ажлын талбар | Хамгийн хувьсамтгай, үргэлж сүүлд байна |

### 3. Төсөв Хасах ба Cache Pinning Дүрэм
- **Pruning дараалал**: Контекст дүүрэхэд эхлээд **Zone 4**-ийн хуучин эргэлтүүдийг хураангуйлж эсвэл хасна, дараа нь **Zone 3**-ийн баримтын тоог цөөлнө. **Zone 1 болон Zone 2**-ыг хэзээ ч тайрч хасахгүй.
- **Prompt-Cache Prefix Pinning**: Anthropic ephemeral caching, OpenAI prompt caching болон Gemini `cachedContent` дээр **>= 80%** cache-hit түвшин барихын тулд Zone 1 ба Zone 2 нь байт бүрийн хувьд ижил (byte-identical) дарааллаар эхэнд нь хадгалагдах ёстой.
- **Токен тооллогын алдаа**: Клиент талын токен тооцооллын зөрүү `<= 1%` байх ёстой.

### 4. Төсвийн Интерфэйс ба Загвар (TypeScript)
```typescript
export interface ContextBudget {
  totalCapacity: number;
  zones: {
    systemDirectives: { maxTokens: number; priority: 1 };
    staticReference: { maxTokens: number; priority: 2 };
    retrievedContext: { maxTokens: number; priority: 3 };
    conversationHistory: { maxTokens: number; priority: 4 };
    activeQuery: { maxTokens: number; priority: 5 };
  };
}
```
- **CLI & MCP**: `vibes skill exec context-window-engineer <audit|eval|verify|generate|blueprint>`, `vibes_compile_cache`, `vibes_optimize_budget`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - Нэг хүсэлтэд `> 50k` токен зарцуулдаг AI агент эсвэл апп бүтээж байгаа үед.
  - Урт контекст дээр загвар мэдээлэл мартдаг ("lost in the middle") эсвэл хий үзэгдэл гаргадаг болсон үед.
  - RAG ашиглах уу эсвэл урт контекстод шууд өгөх үү (context stuffing) гэдгийг шийдэх үед.
  - Олон эргэлттэй (multi-turn) агентын гогцоонд токен зардлыг бууруулах шаардлагатай үед.
- **Хэрэгжүүлэх алхам**: Тогтмол заавар болон схемийг Zone 1-2-т байт ижил дарааллаар түгжиж (KV-cache), динамик RAG ба түүхийг Zone 3-4-т хуваарилж, зөвхөн идэвхтэй асуултыг сүүлд (Zone 5) байрлуулна. Swarm Fan-Out үед дэд агентуудад бүх түүхийг бус `<250` токены нарийн `CONTEXT_MAP.md` зүсмэлийг дамжуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[KV Cache Prefix Optimizer]]
- [[Session Memory Manager]]
- [[Vector DB RAG Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\context-window-engineer\SKILL.md`
