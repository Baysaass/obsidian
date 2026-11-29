---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-dataforseo)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO DataForSEO

## Гол санаа
**SEO DataForSEO** нь DataForSEO MCP серверээр дамжуулан бодит цагийн хайлтын илэрц (SERP), түлхүүр үгийн эзлэхүүн ба хүндрэл, backlink профиль, on-page техникийн аудит, өрсөлдөгчийн урсгал болон AI хайлтын харагдац (**GEO / LLM mention tracking**)-ийг татах систем юм. Нийт **9 API модуль, 79+ MCP хэрэгслийг** хамардаг бөгөөд дуудлага бүр төлбөртэй тул заавал **төсвийн хяналтын механизм (Cost Guardrails)**-тай хослуулж ашигладаг. Ингэснээр статик таамаглалаас илүү бодит, хэмжигдэхүйц зах зээлийн өгөгдөлд суурилсан SEO шийдвэр гаргах боломж олгодог.

## Дэлгэрэнгүй

### 1. Урьдчилсан нөхцөл ба Зардлын хамгаалалт (Cost Guardrails)
- **Суулгах:** `./extensions/dataforseo/install.sh`. Хэрэглэхийн өмнө `serp_organic_live_advanced` зэрэг MCP хэрэгсэл холбогдсон эсэхийг шалгана.
- **API хэмнэлт:** Ганц дуудлага олон хийхийн оронд bulk endpoint ашиглах, анхдагчаар `US / English` (`location_code=2840`, `language_code=en`) хэрэглэх, ижил өгөгдлийг дахин татахгүй байх, том backlink/keyword crawl-ийн өмнө анхааруулах.
- **Заавал хийх зардлын шалгалт:** Дуудлага бүрийн өмнө болон дараа:
  ```bash
  "${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run dataforseo_costs.py check <endpoint> [--count N]
  # Төлөв: "approved" -> үргэлжлүүлэх | "needs_approval" -> хэрэглэгчээс асуух | "blocked" -> өдрийн лимит тул зогсоох
  "${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run dataforseo_costs.py log <endpoint> <actual_cost>
  ```
- **Зардлын командууд:** `/seo dataforseo costs today`, `/seo dataforseo costs summary`, `/seo dataforseo costs config --mode threshold --threshold 0.50`.
- **Анхааруулга:** `site:` болон `filetype:` оператортой хайлт нь **5x API зардал** гаргадаг.

### 2. Гол модулиуд ба MCP хэрэгслүүд

| Чиглэл | Гол командууд | Гол MCP хэрэгслүүд & Тайлбар |
|---|---|---|
| **SERP Analysis** | `serp`, `serp-youtube`, `youtube`, `serp-images` | `serp_organic_live_advanced` (Google, Bing, Yahoo — `se` параметрээр), `serp_youtube_organic_live_advanced`, `serp_youtube_video_{info,comments,subtitles}_live_advanced`. *(Чухал: pinned `dataforseo-mcp-server@2.8.10`-д Google Images SERP хэрэгсэл байхгүй тул зөвхөн `serp_organic_live_advanced`-ийн `images` элементийг ашиглана.)* |
| **Keyword Research** | `keywords`, `volume`, `difficulty`, `intent`, `trends` | `dataforseo_labs_google_keyword_{ideas,suggestions,related_keywords}`, `kw_data_google_ads_search_volume`, `dataforseo_labs_bulk_keyword_difficulty` (0–100), `dataforseo_labs_search_intent`, `kw_data_google_trends_explore` |
| **Domain & Competitor** | `backlinks`, `competitors`, `ranked`, `intersection`, `traffic`, `subdomains`, `top-searches` | `backlinks_{summary,backlinks,anchors,referring_domains,bulk_spam_score,timeseries_summary}`, `dataforseo_labs_google_{competitors_domain,domain_rank_overview,ranked_keywords,relevant_pages,domain_intersection,subdomains,top_searches}`, `dataforseo_labs_bulk_traffic_estimation`, `backlinks_domain_intersection` (2–20 домэйн) |
| **Technical / On-Page** | `onpage`, `tech`, `whois` | `on_page_instant_pages`, `on_page_content_parsing`, `on_page_lighthouse` (CWV + гүйцэтгэл), `domain_analytics_technologies_domain_technologies`, `domain_analytics_whois_overview` |
| **Content & Local** | `content`, `listings` | `content_analysis_{search,summary,phrase_trends}`, `business_data_business_listings_search` |
| **AI Visibility / GEO** | `ai-scrape`, `ai-mentions` | `ai_optimization_chat_gpt_scraper` (ChatGPT-ийн эшлэл шалгах), `ai_opt_llm_ment_{search,top_domains,top_pages,agg_metrics,cross_agg_metrics}` (LLM-үүд дэх брэнд ба хуудасны дурдалт) |

### 3. Бусад SEO ур чадваруудтай хорших нь (Cross-Skill Integration)
- **`seo-audit` / `seo-page`:** Бодит SERP байрлал, backlink болон on-page өгөгдөл нийлүүлнэ.
- **`seo-technical`:** `on_page_instant_pages`, `on_page_lighthouse` ба технологийн стек илрүүлэхэд ашиглана.
- **`seo-content` / `seo-content-brief`:** Бодит хайлтын эзлэхүүн, хүндрэл, зорилго болон өрсөлдөгчийн контент задаргаа гаргана.
- **`seo-cluster`:** SERP overlap тооцоололд `serp_organic_live_advanced` ашиглана.
- **`seo-geo`:** `ai_optimization_chat_gpt_scraper` болон `ai_opt_llm_ment_search`-аар LLM харагдцыг хэмжинэ.
- **`seo-plan`:** Өрсөлдөгч домэйн, түлхүүр үгийн огтлолцол (`domain_intersection`), урсгалын тооцоолол гаргана.

### 4. Гаралт ба Алдааны зохицуулалт
- **Формат:** Харьцуулсан хүснэгт ашиглаж, асуудлыг `Critical > High > Medium > Low`-оор эрэмбэлнэ. Статик шинжилгээнээс ялгахын тулд эх сурвалжийг `"DataForSEO (live)"` гэж заавал тэмдэглэнэ.
- **Алдаа гарвал:** Өгөгдөл олдохгүй үед таамаглахгүй (`"no data found"` гэж тайлагнана); байршлын код буруу бол locations lookup хэрэгслээр шалгана; гадаад API-ийн хариуг мөн адил untrusted data гэж үзнэ.

## Практикт хэрэглэх нь
- **Таамаглал бус бодит тоо хэрэгтэй үед:** Шинэ зах зээлд орох, түлхүүр үг сонгох, эсвэл 2–20 өрсөлдөгчийн ашиглаж буй түлхүүр үг ба backlink-ийн огтлолцлыг (`intersection`) олоход ашиглана.
- **GEO буюу AI хайлтын харагдац хэмжих үед:** `/seo dataforseo ai-scrape` болон `ai-mentions`-аар ChatGPT, Claude, Perplexity зэрэг LLM-үүд тухайн сэдвээр аль домэйн, аль хуудсыг эш татаж байгааг шууд шалгана.
- **Зардлаа хянах шаардлагатай үед:** Том хэмжээний аудит хийхийн өмнө `costs config --mode threshold`-оор босго тохируулж, үнэтэй `site:`/`filetype:` шүүлтүүрээс сэргийлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Audit]]
- [[SEO Cluster]]
- [[SEO Content]]
- [[SEO Content Brief]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-dataforseo\SKILL.md`
