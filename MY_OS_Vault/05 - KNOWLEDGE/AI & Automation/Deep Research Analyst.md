---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/deep-research-analyst)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Deep Research Analyst

## Гол санаа
**Deep Research Analyst** нь энгийн нэг удаагийн хайлтаас (one-shot RAG) ялгаатай нь зорилгод чиглэсэн бие даасан (autonomous) давталттай судалгааны pipeline-ийг зохион бүтээх, ажиллуулах арга зүй юм. Энэ нь цогц асуултыг олон өнцгөөс дэд асуултуудад задалж, эх сурвалжуудыг автоматаар цуглуулан (crawling/scraping), найдвартай байдлаар нь үнэлж, дор хаяж хоёр бие даасан эх сурвалжаар баталгаажуулан (**fact triangulation**) баримтын граф (evidence graph) ба ишлэлтэй тайлан бүтээдэг. Ингэснээр өндөр эрсдэлтэй техникийн болон бизнесийн баримтжуулалт дахь LLM-ийн зохиомол алдааг (hallucination) арилгана.

## Дэлгэрэнгүй

### 1. Оркестраци ба Swarm Синерги
- **Дээд шатны удирдлага (Upstream):** `brainstorming` болон `zero-to-prod-orchestrator` (Phase 1 — Product Discovery, PRD & Architecture Selection)-ийн дор ажиллаж, код бичихээс өмнө техникийн тодорхойгүй байдлыг (technical unknowns) арилгана.
- **Хамтран ажиллах ур чадварууд (Downstream):** `web-scraper` (anti-bot давж өгөгдөл татах), `browser-automation-expert` (headless хөтчөөр баримт цуглуулах), `prd-architect` (судалгааны үр дүнг PRD/NFR-д тусгах), `multi-agent-orchestration` (Fan-Out / Fan-In судалгааны swarm дахь Lead Intelligence Subagent), `session-memory-manager` (судалгааны dossier ба checkpoint хадгалах), мөн `synthetic-data-finetuning-expert`, `graph-rag-knowledge-expert`.

### 2. Deep Research-ийн 4 үе шаттай үйл ажиллагааны урсгал
```text
1. QUERY DECOMPOSITION & HYPOTHESIS FORMULATION
   [User Objective] ──► [Query Expander] ──┬──► Sub-query A (Technical Specs)
                                           ├──► Sub-query B (Benchmarks & Limitations)
                                           └──► Sub-query C (Community Issues & Regressions)

2. RECURSIVE SOURCE DISCOVERY & CRAWLING
   [Sub-queries] ──► [Crawl4AI / Firecrawl / SerpAPI] ──► Raw Markdown / HTML Sources

3. SOURCE CREDIBILITY & FACT TRIANGULATION
   Raw Documents ──► [Evidence Evaluator] ──► Triangulate Facts (>= 2 Independent Sources)
                                          ──► Discard Low-Trust / SEO-Spam Content

4. EVIDENCE GRAPH SYNTHESIS & REPORTING
   Verified Facts ──► [Synthesizer Node] ──► Structured Report with Clickable Markdown Citations
```

### 3. Техникийн гол бүрэлдэхүүн хэсгүүд
- **Recursive Query Decomposer (TypeScript / Zod):** Vercel AI SDK-ийн `generateObject` болон `zod` схем ашиглан хэрэглэгчийн зорилгыг давхцалгүй 3–6 (4–6) нарийвчилсан хайлтын вектор болгон задална (`focus`: `'architecture' | 'benchmarks' | 'security' | 'pitfalls'`, `expectedSourceType`: `'docs' | 'github_repo' | 'benchmark_paper'`). Загвар сонголтод `gemini-4-argon` үндсэн, олдохгүй үед `gemini-3.8-flash` руу автоматаар шилжих fallback-тай.
- **Autonomous Extraction (Python / Crawl4AI / Pydantic AI):** `AsyncWebCrawler` болон `CrawlerRunConfig(cache_mode=CacheMode.BYPASS)` ашиглан хуудсыг Markdown болгон татаж, `pydantic_ai.Agent` (`result_type=list[ResearchFinding]`) ашиглан `claim`, `confidence` ($0 \dots 1$), `source_url`, `corroborating_sources` талбаруудтай бүтэцлэгдсэн үр дүн гаргана.
- **Vector Store Caching & Deduplication:** Давхар crawl хийхээс сэргийлж `pgvector` эсвэл дотоод `FAISS` дээр embedding хадгалах, cosine similarity-аар давхардлыг арилгах, хурдан өөрчлөгддөг API баримтад TTL (Time-To-Live) хүчингүй болголт ашиглана.
- **Episodic Research Memory:** `session-memory-manager` ашиглан өмнөх судалгааны dossier болон хуримтлагдсан мэдлэгийн графыг хадгалж, шинэ асуултуудтай солбицуулан шалгана.

### 4. Эх сурвалжийн итгэлцлийн шатлал ба Хатуу хязгаарлалт (Guardrails)
- **Tier 1 (Хамгийн өндөр итгэлцэл):** Албан ёсны баримт бичиг, эх кодын сан (repos), peer-reviewed benchmark, RFC.
- **Tier 2 (Дунд итгэлцэл):** Инженерийн бодит блогууд (жишээ нь Uber, Netflix, Cloudflare), maintainer-ийн нийтлэлүүд.
- **Tier 3 (Заавал баталгаажуулах):** Форумын хэлэлцүүлэг, сошиал урсгал, баталгаажаагүй заавар.

**Хатуу дүрэм (Declarative Invariants):**
1. **Заавал олон эх сурвалжийн триангуляци:** Өндөр ач холбогдолтой мэдэгдлүүд (latency, breaking changes, API хязгаар) дор хаяж **2 бие даасан эх сурвалжаар** баталгаажсан байх ёстой; ганц эх сурвалжтай бол `status: 'unverified'` гэж тэмдэглэнэ.
2. **Бодит URL ишлэл:** Ишлэл бүр нээгдэх боломжтой бодит URL-тэй байна. Хуурамч линк зохиохыг хатуу хориглоно.
3. **Таамгаар benchmark тоо зохиохыг хориглох:** Эмпирик эх сурвалжгүйгээр "300% хурдан" гэх мэт тоо зохиож бичихгүй.
4. **Бүтэцлэгдсэн Evidence Dossier загвар:** Тайлан нь `Executive Summary`, `Evidence Matrix` (Technical Claim, Verified Status, Confidence 0-100%, Primary Source, Corroborating Source), `Trade-off Analysis & Key Risks`, `Recommended Architectural Decision` хэсгүүдтэй байна.
5. **NFR & Anti-Slop шаардлага:** Fact triangulation хувь $\ge 90\%$, $100\%$ дарж орох Markdown URL ишлэлтэй; CLI: `vibes skill exec deep-research-analyst <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- Архитектурын шийдвэр гаргахаас өмнө олон эх сурвалжаас баталгаажсан судалгаа хийх, сангууд (libraries), өгөгдлийн сангийн хөдөлгүүр эсвэл үүлэн дэд бүтцийг эмпирик өгөгдлөөр харьцуулах үед ашиглана.
- Өрсөлдөгчийн шинжилгээ, бие даасан судалгааны агент хөгжүүлэх, эсвэл олон хуудас вэб мэдээллийг ишлэлтэй, баталгаатай техникийн тайлан болгон нэгтгэхэд тохиромжтой.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Multi-Agent Orchestration]]
- [[GraphRAG Knowledge Expert]]
- [[Web Scraper]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\deep-research-analyst\SKILL.md`
