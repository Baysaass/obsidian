---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/graph-rag-knowledge-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Graph RAG Knowledge Expert

## Гол санаа
**GraphRAG** (Knowledge Graph-augmented Retrieval) нь энгийн вектор хайлт (Pure Vector RAG)-ийн шийдэж чаддаггүй олон шатлалт хамаарлын оюун дүгнэлт (*multi-hop reasoning*), бүхэл корпусын сэдэвчилсэн хураангуй (*global corpus understanding*) болон контекст залгалт хийхэд гардаг хий үзэгдэл (hallucination)-ийг арилгах зорилготой. Neo4j Text2Cypher, бүтэцлэгдсэн entity/relation олборлолт, Microsoft GraphRAG-ийн Leiden бүлэглэлт болон Hybrid Vector + Graph угсралтыг хослуулснаар хайлтын хариулт нь графын тодорхой ирмэг (edge) дээр баталгааждаг. Production орчинд LLM-ийн үүсгэсэн Cypher хайлтыг детерминистик firewall-аар шүүж, хувьсах урттай хайлтыг `[*1..3]` ба `$tenantId`-ээр хязгаарлах нь аюулгүй байдал ба P99 < 15ms хурдны гол нөхцөл юм.

## Дэлгэрэнгүй

### 1. Энгийн Vector RAG ба GraphRAG Харьцуулалт

| Чадамж | Pure Vector Search (RAG) | GraphRAG (Graph + Vector) |
| :--- | :--- | :--- |
| **Шууд төстэй хайлт ("X гэж юу вэ?")** | Хурдан, нарийвчлалтай | Өндөр нарийвчлалтай |
| **Multi-Hop Traversal ("X нь Y-ээр дамжин Z-д хэрхэн нөлөөлөх вэ?")** | Сохор (тасархай хэсгүүд буцаана) | Холбогдсон графын ирмэгүүдийг дагаж шинжилнэ |
| **Global Corpus Query ("Нийт баримтуудын гол сэдэв?")** | Бүтэлгүйтнэ (Top-K chunk-аар хязгаарлагдана) | Шатлалт бүлгийн хураангуй (Hierarchical Community Summaries) |
| **Нарийн төвөгтэй асуултын Hallucination** | Дундаас өндөр (context stitching) | Графын бодит хамаарал дээр суурилан багасна |

### 2. Гол Архитектур ба Хэрэгжүүлэлтийн Загварууд
1. **Text2Cypher ба Schema Grounding (Neo4j + TypeScript)**:
   * Эхлээд `CALL apoc.meta.schema() YIELD value` дуудаж графын бодит бүтцийг LLM-д өгч, зөвхөн унших (`neo4j.session.READ`) горимоор Cypher ажиллуулна.
   * Загварын нөөц шилжилт (Fallback Invariant): `gemini-4-argon` боломжгүй үед `gemini-3.8-flash` руу автоматаар шилжинэ.
2. **Бүтэцлэгдсэн Entity & Relation Олборлолт (Python + Pydantic + Instructor)**:
   * `Entity` (`name`, `type`: `ORGANIZATION | PERSON | TECHNOLOGY | CONCEPT | LOCATION`, `description`) болон `Relationship` (`source_entity`, `target_entity`, `relation_type`: `USES | DEVELOPS | OWNS | LOCATED_IN | DEPENDS_ON`, `weight`) схемээр `temperature=0.0` горимд олборлоно.
3. **Microsoft GraphRAG — Шатлалт Бүлгүүд (Hierarchical Communities)**:
   * *Extraction* (текстийг хувааж entity/relation гаргах) → *Clustering* (**Leiden Algorithm**-аар Level 0 Micro, Level 1 Sub-domain, Level 2 Macro бүлгүүд үүсгэх) → *Summarization* (бүлэг бүрийн хураангуйг урьдчилан бэлдэх) → *Global Search* (inference үед сая сая token уншилгүйгээр бүлгүүдийн хураангуйгаар зэрэгцээ хайх).
4. **Hybrid Vector + 2-Hop Subgraph Context Assembler**:
   * Графын ирмэгүүдийг жингээр нь эрэмбэлж нийт тэмдэгтийн төсвийн (`maxCharBudget = 12000`) 45% хүртэлх хэсэгт багтаан оруулж, үлдсэн төсөвт хамгийн өндөр ижил төстэй (`similarity`) вектор chunk-уудыг нэмнэ.

### 3. Хатуу Хамгаалалт ба Инвариантууд (Hard Guardrails)
1. **Детерминистик Read-Only Cypher Firewall**: LLM-ийн prompt зааварт дангаар бүү итгэ. `session.run()` дуудахын өмнө regex/AST firewall-аар `CREATE`, `MERGE`, `DELETE`, `DETACH`, `SET`, `REMOVE`, `DROP`, `LOAD CSV`, `CALL dbms`, `CALL apoc.periodic` командуудыг заавал хориглоно:
   ```typescript
   const FORBIDDEN_CYPHER_MUTATIONS =
     /\b(CREATE|MERGE|DELETE|DETACH|SET|REMOVE|DROP|LOAD\s+CSV|CALL\s+dbms|CALL\s+apoc\.periodic)\b/i;
   const UNBOUNDED_STAR_HOP = /\[\s*[a-zA-Z0-9_]*\s*\*\s*\]/;
   ```
2. **Хязгаарлагдмал Multi-Hop Гүн**: Хязгааргүй хувьсах урттай хайлт (`-[*]->`) хориглоно; заавал `[*1..3]` гүн ба `LIMIT <= 100` (жишээ нь default `LIMIT 50`) нэмнэ.
3. **Tenant Subgraph Isolation**: Олон түрээслэгчтэй (multi-tenant) орчинд хайлт бүр `$tenantId` параметрийг агуулсан байх ёстой бөгөөд 100% Row Level Security (RLS) мөрдөнө.
4. **Canonical Entity Resolution**: Давхардсан зангилаа үүсэхээс сэргийлж entity нэрийг том үсэг/цэвэрлэгээ (uppercase/trim) болон embedding cosine similarity-ээр нэгтгэсний дараа графт бичнэ.

### 4. Зохицуулалт ба Чанарын Стандарт
* **Холбогдох ур чадварууд**: `vector-db-rag-expert`, `search-engine-expert`, `xerj-search-expert`, `database-orm-expert`, `living-codebase-ast-graph`, `ai-llm-integration-expert`, `context-window-engineer`, `ai-safety-governance-expert`, `prompt-injection-firewall`.
* **NFR & Anti-Slop**: P99 Query Latency < 15ms, Foreign Key бүр дээр B-Tree индекс, placeholder-гүй бүрэн код (`node scripts/check-anti-slop.js --strict`).

## Практикт хэрэглэх нь
* Олон завсрын зангилаагаар холбогдсон entity-үүдийн хоорондын нөлөөллийг мөшгөх multi-hop асуулгатай үед.
* Харилцан нягт холбоотой өгөгдөл дээр энгийн вектор RAG өндөр hallucination өгч байгаа тохиолдолд.
* Олон мянган баримт бичгийг хамарсан бүхэл системийн сэдэвчилсэн хураангуй (global corpus query) хийх шаардлагатай үед.
* Байгууллагын бүтэц, кодын хамаарал, хууль эрх зүйн дүрэм зэрэг тодорхой харилцаа холбоотой мэдлэгийн сан бүтээхэд.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Vector Databases & Deep RAG]]
- [[Neo4j & Cypher Querying]]
- [[Context Window Engineering]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\graph-rag-knowledge-expert\SKILL.md`
