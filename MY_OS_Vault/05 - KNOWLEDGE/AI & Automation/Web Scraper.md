---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/web-scraper)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Web Scraper

## Гол санаа
**Agentic Web Scraper** нь орчин үеийн JavaScript-ээр рендер хийдэг SPA вэб сайтууд болон Shadow DOM бүтэцтэй хуудсуудаас **Crawl4AI v4** болон **Firecrawl** ашиглан цэвэр, LLM-д ээлтэй Markdown болон бүтэцлэгдсэн JSON өгөгдөл гарган авах арга зүй юм. Хэврэг CSS selector-оос хамаарахын оронд **Observe → Analyze → Act → Loop** зарчмаар LLM өөрөө хуудасны төлөвт үндэслэн дараагийн үйлдлийг удирддаг бөгөөд зэрэгцээ хүсэлтийн хязгаарлалт, `robots.txt` хүндэтгэл, анти-бот хамгаалалт болон санах ойн аюулгүй байдлыг хатуу мөрддөг.

## Дэлгэрэнгүй

### 1. DOM-оос LLM-д ээлтэй Markdown болгох үндсэн хэрэгслүүд
- **Crawl4AI v4 (Async Python)**: `AsyncWebCrawler`, `BrowserConfig(headless=True, bypass_csp=True)`, `CrawlerRunConfig(cache_mode=CacheMode.ENABLED, remove_overlay_elements=True, word_count_threshold=50)` ашиглан `result.markdown.fit_markdown` цэвэр Markdown гаргана.
- **Firecrawl (Managed API + Pydantic Schema)**: `app.scrape_url(url, formats=["extract", "markdown"], extract={"schema": ExtractionSchema.model_json_schema()})` хэлбэрээр нэг дуудалтаар цэвэр Markdown болон JSON schema-д нийцсэн бүтэцлэгдсэн өгөгдөл авна.

### 2. Agentic Extraction Loop (LLM-ээр удирдуулах давталт)
Эвдэрч гэмтэмтгий CSS selector бичихийн оронд LLM хуудасны одоогийн төлөвийг уншиж шийдвэр гаргана:
1. **Observe**: Scraper нь тухайн DOM-ийг цэвэр Markdown болгон хувиргана.
2. **Analyze**: LLM нь Markdown-ийг шинжилж, шаардлагатай өгөгдөл эсвэл дараагийн үйлдлийг (жишээ нь "Load More товч дарах") тодорхойлно.
3. **Act**: LLM нь `COMPLETE` (өгөгдөл буцаах), `CLICK`, эсвэл `NAVIGATE` команд өгнө.
4. **Loop**: Зорилго биелтэл давтана.

### 3. Anti-Bot хамгаалалт ба Dynamic Shadow DOM
- **Анти-бот стратеги**: Хамгаалалттай endpoint руу энгийн `axios`, `python-requests`, patch хийгээгүй Playwright-аар шууд хандахыг хориглоно; шаардлагатай үед residential proxy эргүүлэлт (rotation), `playwright-stealth` / fingerprint masking (WebGL, Canvas, User-Agent), болон санамсаргүй сааталтай хүн шиг харилцаа ашиглана.
- **Shadow DOM нэвтрэлт**: Playwright дээр CSS piercing selector (`page.locator('my-web-component >> css=.internal-element').text_content()`) эсвэл DOM модыг рекурсивээр гүйлгэх скрипт ашиглана.

### 4. Хатуу хязгаарлалт, NFR ба ёс зүйн шалгах хуудас
| Хэмжигдэхүүн / Дүрэм | Заавал мөрдөх хязгаар ба инвариант |
| :--- | :--- |
| **Concurrency Throttling** | Багц scraping нь анхдагчаар **`C ≤ 5`** зэрэгцээ хүсэлтийн хязгаар, rate limiting, exponential backoff-той байна (хязгааргүй `Promise.all(urls.map(scrape))` хориотой). |
| **DOM-to-Markdown цэвэрлэгээ** | Inline `<script>`, `<style>`, SVG path өгөгдөл, tracking pixel-ийг устгаж **≥ 95% signal-to-noise** харьцаа барина. |
| **Memory Safety** | Ажлын worker бүр өгөгдөл авсны дараа browser context хуудсыг шууд чөлөөлж process RSS-ийг **`< 512 MB`** түвшинд барина. |
| **Robots & Rate Limit Gate** | `robots.txt`-ийн `Disallow` дүрмийг шалгаж, HTTP `429 Too Many Requests` / `Retry-After` ирмэгц шууд зогсооно; хувийн мэдээллийг зөвшөөрөлгүй цуглуулахгүй; ойлгомжтой `User-Agent` ашиглана. |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Шинжилгээ, AI сургалт эсвэл RAG pipeline-д зориулж вэб сайтаас бүтэцлэгдсэн өгөгдөл болон цэвэр Markdown цуглуулах; динамик JavaScript SPA эсвэл Shadow DOM-той хуудсыг боловсруулах; LLM-ээр удирдуулсан автомат өгөгдөл олборлох давталт бүтээх үед.
- **Хэрэгжүүлэх зөвлөмж**:
  1. Эхлээд `robots.txt` болон зорилтот хуудасны бүтцийг шалгаж, статик эсвэл SPA эсэхээс хамааран `Crawl4AI` эсвэл `Firecrawl` сонгох.
  2. Багц таталтад зэрэгцээ урсгалыг `≤ 5` болгож хязгаарлан, хуудас бүрийн дараа browser context-ийг хаах.
  3. Хэрэв CAPTCHA эсвэл эрх зүйн хязгаарлалт тулгарвал тойрч гарах (bypass) бус, зөвшөөрөгдсөн API/эх сурвалж руу шилжих.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Browser Automation Expert]]
- [[Deep Research Analyst]]
- [[Data Pipeline ETL Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\web-scraper\SKILL.md`
