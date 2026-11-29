---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/xerj-search-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# XERJ Vector Search & Embedded MCP Engine

## Гол санаа
**XERJ** нь Rust хэл дээр (Apache-2.0 лицензтэй) бичигдсэн, AI-native хайлтын систем, вектор өгөгдлийн сан (HNSW), агентын урт хугацааны санах ой (`/_memory/{ns}`) болон лог шинжилгээг нэгтгэсэн нэгдмэл хөдөлгүүр юм. Ердийн AI системд тусдаа угсардаг Elasticsearch + vector DB + embedding service + memory store гэсэн 4 давхар дэд бүтцийг ганц native binary-аар орлуулж, native REST болон Elasticsearch 8.x wire protocol (`:9200`)-оор харилцдаг. Мөн нэг binary дотроо хамааралгүй **13 native MCP tool**-ийг stdio серверээр (`xerj mcp`) шууд гаргаж өгдгөөрөө AI агентуудын мэдлэг таталт ба санах ойн удирдлагыг эрс хялбарчилдаг.

## Дэлгэрэнгүй

### 1. Үндсэн бүрэлдэхүүн ба чадварууд
- **Zero-Config Autoindex (`xerj autoindex <folder>`)**: Файлын өргөтгөлөөр бус агуулгаар нь таньж (content sniffing), өгөгдлийн төрлийг дээжлэн индекс үүсгэнэ. Гарах код (exit code): `0` (бүрэн амжилттай), `3` (completed-with-junk: амжилттай, корпус хадгалагдсан), `4` (хэрэглэгчийн шийдвэр шаардлагатай).
- **Data Map (`xerj autoindex map`)**: Автомат индексийн каталогийг уншиж, датасетын схем, cardinality, семантик талбарууд болон шууд хуулаад ажиллуулах `curl` query-үүдийг гаргана.
- **Agent Episodic Memory (`/_memory/{ns}`)**: Олон шатлалт ярианы болон swarm агентуудад зориулсан namespace-ээр тусгаарлагдсан урт хугацааны санах ой.
- **Embedded MCP Server (`xerj mcp`)**: Нэмэлт хамааралгүй Model Context Protocol stdio сервер.

### 2. Хатуу хамгаалалт, үнэнч байдлын дүрэм ба NFR
- **Mandatory Autoindex Dry-Run Inspection**: Диск рүү бичихээс өмнө файлын хязгаар болон илүүц файлын (junk accounting) тооцоог шалгахын тулд `xerj autoindex`-ийг заавал `--dry-run`-аар эхэлж ажиллуулна.
- **Namespace-Sanitized Memory Boundaries**: `/_memory/{ns}` үйлдлүүд нь tenant хоорондын санах ой алдагдах эсвэл directory traversal хийхээс сэргийлж namespace identifier-ийг заавал цэвэрлэж (sanitize) тусгаарлана.
- **ES 8.x Wire Protocol 0-Failure Conformance**: `:9200` порт нь хуучирсан ES 6/7 төрөлгүйгээр Elasticsearch 8.x wire response стандартыг 100% (0-failure conformance gate) мөрдөнө.
- **Embedding Mode Transparency**: Анхдагч (default) embedder нь **lexical feature-hashing** юм; `--embed-mode neural` (Candle BERT) идэвхжүүлээгүй л бол анхдагч гаралтыг хэзээ ч neural/transformer embedding гэж тайлбарлаж болохгүй.
- **Deterministic Link Graph & Verified Benchmarks**: `xerj_brain_*` нь бүтэн граф өгөгдлийн сан бус deterministic link index ажиллуулдаг; хурдны үзүүлэлтийг зөвхөн `scripts/bench/` эсвэл `demo/playbooks/SCORECARD.md`-аас эш татна.
- **NFR гэрээ**: 10 сая хүртэлх бичлэгтэй корпуст P99 хайлтын хоцрогдол $< 15\text{ ms}$; Reciprocal Rank Fusion (RRF) нарийвчлал $\text{MRR} \ge 0.88$.

### 3. Суурилагдсан 13 Native MCP Tool

| MCP Tool | Төрөл | Үүрэг |
| :--- | :--- | :--- |
| `xerj_search` | Thin Proxy | Индексжсэн талбарууд дахь BM25 full-text хайлт |
| `xerj_semantic_search` | Thin Proxy | Семантик хайлт (анхдагчаар lexical hash; `--embed-mode neural` үед Candle BERT) |
| `xerj_vector_search` | Thin Proxy | Хадгалагдсан HNSW граф + exact rescoring-оор dense vector хайлт |
| `xerj_hybrid_search` | Thin Proxy | BM25 түлхүүр үг ба dense vector оноог **RRF**-ээр нэгтгэх |
| `xerj_memory_store` | Thin Proxy | `/_memory/{ns}` namespace руу агентын санах ой хадгалах |
| `xerj_memory_recall` | Thin Proxy | `/_memory/{ns}`-ээс хамааралтай санах ойг дуудах |
| `xerj_brain_overview` | Thin Proxy | Deterministic link графын ерөнхий топологи харах |
| `xerj_brain_ego` | Thin Proxy | Нэг зангилааны ego-network болон орох/гарах холбоосыг асуух |
| `xerj_brain_link` | Thin Proxy | Хоёр объектын хооронд чиглэлтэй семантик холбоос нэмэх |
| `xerj_brain_unlink` | Thin Proxy | Хоёр объектын хоорондох чиглэлтэй холбоосыг устгах |
| `xerj_plan` | Thin Proxy | Дүрэмд суурилсан deterministic query planner (`POST /_ask`) дуудах |
| `xerj_map` | Catalog Reader | Autoindex каталог болон индексийн талбарын зураглал буцаах |
| `xerj_code_search` | Rich Pipeline | Хуучралт шалгах (staleness check) болон лицензийн заалттай код хайлт |

### 4. MCP тохиргоо ба CLI
```json
{
  "mcpServers": {
    "xerj": {
      "command": "xerj",
      "args": ["mcp"],
      "env": { "XERJ_URL": "http://localhost:9200" }
    }
  }
}
```
*(Windows дээр PATH-д байхгүй бол `%LOCALAPPDATA%\Programs\xerj\xerj.exe` бүтэн зам ашиглаж, шаардлагатай бол `"XERJ_AUTH": "ApiKey <key>"` нэмнэ.)*

## Практикт хэрэглэх нь
- Төслийн хайлт, RAG (BM25 + Vector RRF) болон AI агентын санах ойг ганц хөнгөн Rust binary-аар шийдэхэд ашиглана.
- Antigravity IDE, Claude Desktop эсвэл Cursor-т XERJ-ийн 13 MCP tool-ийг холбож, код хайх, санах ой хадгалах/дуудах болон баримт бичиг индексжүүлэхэд хэрэглэнэ.
- Elasticsearch 8.x-тэй нийцтэй `:9200` endpoint шаардлагатай хөгжүүлэлт эсвэл дотоод лог/өгөгдлийн санг `--dry-run` шалгалтаар аюулгүй индексжүүлэхэд ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Vector DB & RAG]]
- [[Agentic Memory Architecture]]
- [[Model Context Protocol (MCP)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\xerj-search-expert\SKILL.md`
