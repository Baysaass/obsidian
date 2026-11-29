---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/search-engine-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Search Engine Expert

## Гол санаа
`search-engine-expert` нь энгийн SQL `LIKE %query%` шүүлтүүрээс давж, олон сая бичлэг дээр 50 мс-ээс бага (P99 < 15 мс) хоцрогдолтой бүтэн текст хайлт (Full-Text Search), үсгийн алдаа тэсвэрлэх autocomplete, олон талт шүүлтүүр (faceted navigation) болон холимог хайлтыг (hybrid search) бүтээх инженерийн удирдамж юм. Энэ нь нэмэлт дэд бүтэцгүй **PostgreSQL FTS** (`tsvector`, GIN, `pg_trgm`), тусгай хурдан хайлтын хөдөлгүүр (**Typesense**, **Meilisearch**, **OpenSearch/Elasticsearch**), болон түлхүүр үг ба вектор хайлтыг онооны зөрүүгүй нэгтгэх **Reciprocal Rank Fusion (RRF)** загваруудыг шаталсан түвшингээр нэгтгэдэг. Мөн шууд схем өөрчлөхөөс зайлсхийж, **Blue/Green Collection Alias** ашиглан тэг зогсолттой дахин индексжүүлэх (zero-downtime reindexing) архитектурыг заадаг.

## Дэлгэрэнгүй

### 1. Level 1: Native PostgreSQL Full-Text Search (Нэмэлт дэд бүтэцгүй)
PostgreSQL дээр `pg_trgm` өргөтгөл болон `GENERATED ALWAYS AS ... STORED` багана ашиглан жинлэгдсэн `tsvector` ба fuzzy хайлтыг хослуулна:

```sql
CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE IF NOT EXISTS articles (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title VARCHAR(255) NOT NULL,
  content TEXT NOT NULL,
  category VARCHAR(64) NOT NULL,
  search_tokens TSVECTOR GENERATED ALWAYS AS (
    setweight(to_tsvector('english', coalesce(title, '')), 'A') ||
    setweight(to_tsvector('english', coalesce(content, '')), 'B')
  ) STORED
);

CREATE INDEX IF NOT EXISTS idx_articles_fts ON articles USING GIN (search_tokens);
CREATE INDEX IF NOT EXISTS idx_articles_title_trgm ON articles USING GIN (title gin_trgm_ops);
```
- `ts_rank_cd(search_tokens, websearch_to_tsquery('english', :query))` ба `similarity(title, :query)` ашиглан зэрэглэл тооцож, `WHERE search_tokens @@ ... OR title % :query` нөхцөлөөр алдаатай бичилтийг (typo fallback) давхар шүүнэ.

### 2. Level 2: Тусгай хайлтын хөдөлгүүр (Typesense)
И-коммерс болон өндөр хурдны autocomplete дээр `query_by`, `query_by_weights`, `filter_by`, `facet_by`, `num_typos: 2` тохиргоотой Typesense клиент ашиглана:
- Талбаруудын ач холбогдлыг `query_by_weights: '3,2,1'` (`name,description,brand`) хэлбэрээр жинлэнэ.
- `facet_by: 'category,brand,price'` болон `sort_by: '_text_match:desc,rating:desc'` ашиглан бүтээгдэхүүний шүүлтүүртэй хайлт хийнэ.

### 3. Level 3: Reciprocal Rank Fusion (RRF) холимог хайлт
BM25 (лексик) болон Dense Vector (утга зүй) хайлтын онооны масштаб өөр өөр тул шууд min-max хэвийн болголт (score normalization) хийхийн оронд **Reciprocal Rank Fusion (RRF)** томьёог ашиглана:

$$\text{RRF Score}(d) = \sum_{m \in M} \frac{1}{60 + r_m(d)}$$

Энд $r_m(d)$ нь $m$ систем (BM25 эсвэл Vector) доторх $d$ баримтын 1-ээс эхэлсэн байр (rank), $k = 60$ нь тогтмол утга юм. TypeScript дээр `fuseHybridSearchResults(lexicalHits, vectorHits, kConstant = 60, topK = 24)` функцээр хоёр жагсаалтын ID-аар `Map`-д оноог нь нэмж эрэмбэлнэ.

### 4. Level 4: Тэг зогсолттой дахин индексжүүлэлт (Blue/Green Alias Reindexer)
Ажиллаж байгаа хайлтын коллекцийн схемийг газар дээр нь (in-place) өөрчлөхийг хориглоно:
1. Цагийн тэмдэгттэй шинэ сүүдрийн коллекц (`${aliasName}_v_${timestamp}`) үүсгэнэ.
2. Баримтуудыг шинэ коллекц руу `action: 'upsert'`-ээр бөөнөөр нь импортлоно.
3. Одоогийн alias-ийн зааж буй хуучин коллекцийн нэрийг авна.
4. `aliasName`-ийг шинэ коллекц руу атомик байдлаар шилжүүлж (flip), дараа нь хуучин коллекцийг устгана.

### 5. Аюулгүй байдал, NFR ба баталгаажуулалт (Invariants)
- **Anti-Commodity ба өгөгдлийн сангийн шаардлага**: Олон түрээслэгчтэй (multi-tenant) хүснэгт дээр 100% PostgreSQL **Row Level Security (RLS)**, бүх Foreign Key дээр тодорхой **B-Tree индекс**, `vibes db:eval` санах ойн DDL симуляци, болон ReBAC эрхийн шалгалт заавал хийнэ.
- **Гүйцэтгэлийн босго**: P99 Query Latency `< 15ms`, API Gateway P99 `< 85ms`.
- **Шалгалтын хэрэгслүүд**: `vibes verify-gate`, `node scripts/check-anti-slop.js --strict`, мөн `vibes skill exec search-engine-expert <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- Энгийн `LIKE` хайлтаас болж өгөгдлийн сан удааширсан үед эхлээд PostgreSQL GIN + `pg_trgm` индексжүүлэлт рүү шилжүүлэхэд ашиглана.
- И-коммерсийн каталог дээр ангилал, үнэ, брэндээр шүүдэг (faceted search) болон үсгийн алдаа засдаг шуурхай autocomplete хийх үед Typesense/Meilisearch бүтцийг хэрэгжүүлнэ.
- Түлхүүр үгийн нарийн тохирол (BM25) ба утга зүйн хайлтыг (Vector RAG) хослуулах үед оноо тохируулах төвөгтэй томьёоны оронд RRF (k=60) алгоритмыг ашиглана.
- Хайлтын схем шинэчлэх шаардлагатай үед үйлчилгээ тасалдахгүй байх Blue/Green alias солилцоог заавал мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Vector DB RAG Expert]]
- [[Database ORM Expert]]
- [[Ecommerce Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\search-engine-expert\SKILL.md`
