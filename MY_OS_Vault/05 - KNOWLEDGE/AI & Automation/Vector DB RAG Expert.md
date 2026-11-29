---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/vector-db-rag-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Vector DB RAG Expert

## Гол санаа
Энэхүү ур чадвар нь өндөр гүйцэтгэлтэй Vector Database (`pgvector 0.8+`, Qdrant, LanceDB, Pinecone) болон Deep RAG (Retrieval-Augmented Generation) хайлтын архитектурыг production түвшинд зохион байгуулах стандарт юм. Уламжлалт энгийн vector хайлт нь контекст тасралт болон түлхүүр үгийн алдаа гаргадаг тул **Contextual Retrieval**, **Reciprocal Rank Fusion (RRF)**, **Cross-Encoder Re-ranking**, болон **Late Chunking** аргуудыг хослуулан хайлтын нарийвчлалыг эрс сайжруулдаг. Ингэснээр HNSW индексийн саатлыг P99 < 12ms болон Recall@10 ≥ 99% түвшинд хадгалж чадна.

## Дэлгэрэнгүй

### 1. Үндсэн чадамжууд ба Архитектурын тулгуурууд
- **`pgvector 0.8+` & `halfvec` / `sparsevec`**: Өндөр хэмжээст векторыг `halfvec` ашиглан хадгалснаар RAM зарцуулалтыг 50% бууруулж, `sparsevec`-ээр BM25 сийрэг векторыг дэмжих ба metadata шүүлтүүртэй iterative HNSW индекс скан хийнэ.
- **Contextual Retrieval (Anthropic 2026 стандарт)**: Chunk бүрийг embed болон BM25 индекс хийхийн өмнө LLM ашиглан 50–100 token бүхий баримтын ерөнхий хам сэдвийг эхэнд нь залгаснаар хайлтын алдааг (failed retrieval rates) 67% хүртэл бууруулдаг.
- **Reciprocal Rank Fusion (RRF)**: Сийрэг түлхүүр үгийн BM25 эрэмбэ болон нягт семантик вектор эрэмбийг дараах томьёогоор нэгтгэдэг ($k = 60$):
  $$RRF(d) = \sum \frac{1}{k + rank(d)}$$
- **Cross-Encoder Re-ranking (Хоёр шатлалт шүүлт)**: Эхлээд хурдан hybrid хайлтаар Top-25–50 нэр дэвшигчийг татаж, дараа нь cross-encoder (FlashRank, BGE-Reranker-v2) загвараар дахин эрэмбэлж Top-3–5 өндөр хамааралтай chunk-ийг ялган NDCG@10 үзүүлэлтийг дээшлүүлнэ.
- **Late Chunking**: Урт баримтыг бүхлээр нь embed хийсний дараа token embedding-үүдийг тус тусын chunk болгон нэгтгэснээр хэсгүүдийн хоорондох баримтын ерөнхий утгыг алдахгүй хадгална.

### 2. Индексийн арчилгаа ба NFR шаардлагууд
- **HNSW индекс ба `REINDEX`**: `m = 16`, `ef_construction = 64` тохиргоотой HNSW индекс бүхий хүснэгтэд нийт мөрийн 10%-иас давсан устгалт (mass deletion) хийсний дараа граф индексийн доройтлоос сэргийлж заавал `REINDEX` эсвэл vacuum төлөвлөх ёстой.
- **Sovereign NFR & Anti-Slop гэрээ**:
  - HNSW P99 Recall@10 ≥ 99%, Vector Search Latency P99 < 12ms.
  - Reciprocal Rank Fusion $k = 60$ тэнцвэрт байдал болон tenant тусгаарлалттай вектор хуваалт (tenant-isolated vector partitions).
  - Модель каскад: Medium / High (`Gemini 4 Neon`, `Gemini 4 Hydrogen`, `Gemini 4 Argon`, `GPT-5.6 Sol Medium`, `Claude Sonnet 5.5 High`); fallback нь `Gemini 3.8 Flash` болон `Claude Opus 4.6`.
  - KV-Cache оновчлол (`kv-cache-prefix-optimizer`): статик заавар ба схемийг prompt-ын эхэнд бэхэлж, Swarm Fan-Out үед `CONTEXT_MAP.md`-аас <250 token бүхий зүсмэл дамжуулна.

### 3. Production кодчиллын жишиг (TypeScript + Drizzle ORM)
Contextual chunk бэлтгэх үндсэн бүтэц:
```typescript
const contextualizedText = `${contextSummary.trim()}\n\n${chunkText}`;
```
RRF Hybrid хайлт (`halfvec` + `ts_rank_cd`, `k = 60`):
```sql
WITH vector_matches AS (
  SELECT id, ROW_NUMBER() OVER (ORDER BY embedding <=> $1::halfvec) AS rank
  FROM documents WHERE status = 'published'
  ORDER BY embedding <=> $1::halfvec LIMIT 50
),
text_matches AS (
  SELECT id, ROW_NUMBER() OVER (ORDER BY ts_rank_cd(fts, websearch_to_tsquery('english', $2)) DESC) AS rank
  FROM documents WHERE fts @@ websearch_to_tsquery('english', $2)
  LIMIT 50
)
SELECT d.id, d.content,
  COALESCE(1.0 / (60 + v.rank), 0.0) + COALESCE(1.0 / (60 + t.rank), 0.0) AS rrf_score
FROM documents d
LEFT JOIN vector_matches v ON d.id = v.id
LEFT JOIN text_matches t ON d.id = t.id
WHERE v.id IS NOT NULL OR t.id IS NOT NULL
ORDER BY rrf_score DESC LIMIT $3;
```

### 4. CLI ба MCP хэрэгслүүд
- **CLI**: `vibes skill exec vector-db-rag-expert <audit|eval|verify|generate|blueprint>`
- **MCP**: `vibes_skill_dispatch`, `vibes_eval_sql`, `vibes_verify_invariants`, `vibes_verify_gate`
- **Шалгалт**: `node scripts/check-anti-slop.js --strict`

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Том хэмжээний мэдлэгийн сан, баримт бичиг дээр суурилсан AI хайлт (`pgvector`, Qdrant, LanceDB, Pinecone) бүтээх, семантик хайлтын алдааг бууруулах, эсвэл hybrid search + re-ranking pipeline зохион байгуулах үед ашиглана.
- **Анхаарах зарчим**:
  1. Урт баримтыг шууд таслахын оронд **Contextual Retrieval** эсвэл **Late Chunking** ашигла.
  2. Зөвхөн вектор зайн хайлтад найдалгүйгээр BM25 + HNSW (`halfvec`) хосолсон **RRF ($k=60$)** ашигла.
  3. Top-25–50 үр дүнг авсны дараа заавал **Cross-Encoder Re-ranking** хийж LLM рүү цөөн (Top-3–5), чанартай контекст илгээ.
  4. Олон хэрэглэгчтэй (multi-tenant) системд өгөгдлийн тусгаарлалтыг хатуу мөрдөж, 10%-иас дээш мөр устгасны дараа HNSW индексийг шинэчил.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Vercel AI SDK Expert]]
- [[Voice AI Realtime Agent]]
- [[Database ORM Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\vector-db-rag-expert\SKILL.md`
