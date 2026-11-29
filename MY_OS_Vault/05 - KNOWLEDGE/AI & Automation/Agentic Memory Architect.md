---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/agentic-memory-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Agentic Memory Architect

## Гол санаа
**Agentic Memory Architecture** нь бие даасан AI агентуудад энгийн context window-ийн хязгаараас давж, олон сессийн (cross-session) туршид хэрэглэгчийн мэдээлэл, шийдвэр, харилцан хамаарлыг тасралтгүй санах боломжийг олгодог олон давхаргат (multi-tier) санах ойн систем юм. Энэ нь богино хугацааны working memory, сессийн граф, хэрэглэгчид харьяалагдах episodic memory болон домэйны мэдлэгийн сан (semantic/procedural memory)-г нэгтгэснээр агентад хүнтэй төстэй тасралтгүй санамж олгохын зэрэгцээ token-ийн төсвийг хянаж чаддаг. Үр дүнд нь агент давтан тайлбар шаардахгүйгээр хувийн тохиргоог хадгалж, нарийвчлалтай хариу өгөх чадвартай болдог.

## Дэлгэрэнгүй

### 1. Санах ойн 4 давхаргат архитектур (Memory Tier Architecture)

| Давхарга | Нэршил | Хадгалалтын хугацаа ба хэмжээ | Технологи ба хэрэгжүүлэлт |
| :--- | :--- | :--- | :--- |
| **TIER 0** | **In-Context Working Memory** | Одоогийн харилцан яриа (≤ 128K tokens); сесс дуусахад устана | LLM дуудалт дахь түүхий `messages` массив |
| **TIER 1** | **Session Memory** | Хэдэн цагаас хэдэн өдөр | Redis эсвэл **Zep v2** (session + entity & temporal graph) |
| **TIER 2** | **Episodic Memory** | Хэдэн долоо хоногоос сар (cross-session, user-scoped) | **Mem0 v2** (`Memory.add()` / `Memory.search()`) + **pgvector HNSW** |
| **TIER 3** | **Semantic / Procedural Memory** | Байнгын (agent knowledge base) | `pgvector` + бүтэцлэгдсэн KB хүснэгтүүд (RAG pipeline) |

### 2. Гол технологиуд ба интеграцийн хэв маяг

1. **Mem0 v2 (Cross-Session Episodic Memory)**:
   - Харилцан ярианаас entity, сонголт (preferences), баримтуудыг автоматаар ялган авч хадгалдаг санах ойн давхарга (`pip install mem0ai` эсвэл `pip install mem0ai[oss]`).
   - Үндсэн CRUD үйлдлүүд: `memory.add(messages, user_id=...)`, `memory.search(query, user_id=..., limit=top_k)`, `memory.get_all(user_id=...)`, `memory.update(memory_id, data=...)`, `memory.delete(memory_id)`, `memory.delete_all(user_id=...)`.
   - Agent loop дотор эхлээд `recall_memories()` дуудаж `score > 0.7` шүүлтүүрээр system prompt-д нэмээд, хариу гарсны дараа `add_conversation_memory()`-ээр дараагийн сессд хадгална.

2. **Letta / MemGPT (Unbounded In-Context Memory Management)**:
   - LLM нь `core_memory_append`, `core_memory_replace`, `archival_memory_insert`, `archival_memory_search` зэрэг tool дуудалтаар өөрийн `core_memory` (жишээ нь `human`, `persona` блокууд) болон `archival_memory`-г удирддаг (`pip install letta-client`, `letta server start` on `:8283`).

3. **Zep v2 (Temporal Memory & User Knowledge Graph)**:
   - Цаг хугацааны мэдрэмжтэй (temporal awareness) сессийн хураангуй (`zep.memory.get()`) болон хэрэглэгчийн мэдлэгийн граф (`zep.graph.search(scope="edges", reranker="rrf")`) бүтээж, Tier 1-ийг Tier 2-той холбодог (`pip install zep-cloud`).

4. **PostgreSQL `pgvector` + HNSW Index (Tier 2/3 Storage)**:
   - Сая сая embedding дунд миллисекундын түвшинд cosine similarity хайлт хийхэд `IVFFlat`-аас илүү recall@10 өгдөг HNSW индекс ашиглана:

```sql
CREATE EXTENSION IF NOT EXISTS vector;

CREATE TABLE agent_memories (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      TEXT NOT NULL,
    agent_id     TEXT,
    content      TEXT NOT NULL,
    embedding    VECTOR(1536) NOT NULL,
    tier         SMALLINT NOT NULL DEFAULT 2,
    source       TEXT NOT NULL DEFAULT 'conversation',
    metadata     JSONB NOT NULL DEFAULT '{}',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at   TIMESTAMPTZ
);

CREATE INDEX idx_memories_embedding_hnsw ON agent_memories
USING hnsw (embedding vector_cosine_ops)
WITH (m = 16, ef_construction = 64);

CREATE INDEX idx_memories_user_id ON agent_memories (user_id);
CREATE INDEX idx_memories_user_created ON agent_memories (user_id, created_at DESC);
```

### 3. Заавал баримтлах хамгаалалт ба NFR хязгаарлалт (Hard Guardrails & Invariants)
- **User & Tenant Scoping**: Бүх semantic, episodic, working memory хайлт нь заавал хоосон бус `user_id` эсвэл `tenantId` шүүлтүүртэй байх (`WHERE user_id = $1`). Tenant хоорондын хязгааргүй скан хориотой.
- **Relevance Threshold (`similarity >= 0.70`)**: Context window бохирдох ба хийсвэрлэл (memory drift)-ээс сэргийлж cosine similarity доод хязгаарыг `0.70`-аас багагүй тогтооно (`1 - (embedding <=> $1::vector) >= 0.70`).
- **Deterministic TTL**: Түр зуурын episodic working memory нь санах ойн хэт тэлэлт болон хуучирсан контекст давтагдахаас сэргийлж `expires_at` эсвэл TTL бодлоготой байна.
- **GDPR / PDP Art. 17 Right-to-Forget**: Атомик `purgeUserMemory(userId)` урсгал нь Mem0, `pgvector`/Qdrant болон граф сангуудаас хэрэглэгчийн бүх өгөгдлийг бүрэн устгах баталгаатай байна.
- **Гүйцэтгэлийн зорилт**: HNSW `Recall@10 >= 99%`, Vector Search Latency `P99 < 15ms`.

## Практикт хэрэглэх нь
- **Хэрэглэгчийг олон сессийн турш санах шаардлагатай үед**: Хэрэглэгчийн сонголт, төслийн түүх, өмнөх шийдвэрийг дараагийн уулзалтад автоматаар санах туслах (assistant) бүтээхэд **Tier 2 (Mem0 + pgvector)** ашигла.
- **Урт хугацааны судалгаа эсвэл тасралтгүй ажиллах агент бүтээхэд**: Агент өөрөө санах ойгоо tool-оор засварлах шаардлагатай бол **Letta**, сессийн явцад харилцан хамаарлын граф үүсгэх бол **Zep v2** ашигла.
- **Хосолмол RAG + Episodic санамж**: `buildMemoryAugmentedPrompt` хэв маягаар `pgvector` болон `Mem0`-оос зэрэгцээ татаж (`Promise.all`), оноогоор нь эрэмбэлж шилдэг 8 санамжийг system prompt-д шигтгэ.
- **CLI & MCP шалгалт**: `vibes skill exec agentic-memory-architect <audit|eval|verify|generate|blueprint>` болон `node scripts/check-anti-slop.js --strict`-ээр шалга.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[AI LLM Integration Expert]]
- [[Vector DB & RAG]]
- [[Context Window Engineering]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\agentic-memory-architect\SKILL.md`
