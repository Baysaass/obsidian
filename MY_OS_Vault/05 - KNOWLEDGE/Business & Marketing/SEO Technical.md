---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-technical)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Technical

## Гол санаа
Техникийн SEO аудит нь вэбсайтын мөлхөх боломж (crawlability), индексжих чадвар (indexability), аюулгүй байдал, URL бүтэц, гар утасны нийцэл, Core Web Vitals, JavaScript rendering, structured data болон IndexNow протоколыг системтэйгээр шалгадаг. Энэхүү ур чадвар нь 2025–2026 оны AI crawler удирдлага, Googlebot-ийн 2MB HTML татах хязгаар, back-button hijacking хориг болон JS SEO-ийн шинэчлэгдсэн дүрмүүдийг тусган, зөвхөн бодитоор хэмжигдсэн үзүүлэлтүүдэд тулгуурлан оноо өгдөг.

## Дэлгэрэнгүй

### 9 Үндсэн ангилал (Categories)
1. **Crawlability**:
   - `robots.txt` болон `sitemap_discovery.py <url> --json` шалгалт, 3 товшилтын гүн (crawl depth ≤ 3), >10k хуудастай сайтын crawl budget.
   - **Googlebot татах хязгаар**: HTML-ийн эхний **2MB**, PDF-ийн эхний **64MB**-ийг татдаг тул base64 зураг, том CSS/JS нь үндсэн контент болон JSON-LD-г хязгаараас гадагш түлхэх эрсдэлтэй.
   - **Crawl rate & AMP**: Crawl rate автоматаар тохируулагдана (Search Console-ийн гарын авлагын тохиргоо 2024 оны 1-р сард устсан). AMP нь тусдаа эрэмбийн давуу талгүй бөгөөд 2026-07-01-ээс шууд нийтлэгчийн AMP URL руу илгээдэг болсон.
   - **AI Crawler удирдлага (`robots.txt`)**: Сургалт болон хайлтын ишлэлийг (citability) ялгаж зохицуулна:
     - OpenAI: `GPTBot` (сургалт) vs `OAI-SearchBot` (ChatGPT Search ишлэл) vs `ChatGPT-User` (хэрэглэгчийн шууд хандалт).
     - Anthropic: `ClaudeBot` (сургалт) vs `Claude-SearchBot` (хайлтын ишлэл).
     - Google: `Google-Extended` (Gemini сургалт/grounding — Хайлтын индекс болон AI Overviews-т нөлөөлөхгүй) vs `Googlebot` (Хайлт). Харин `Google-Agent`, `Google-GeminiNotebook`, `Google Messages` зэрэг user-triggered fetcher нь `robots.txt`-ийг дагадаггүй тул серверийн хандалтын хяналт хэрэгтэй; `Web Bot Auth` (RFC 9421) нь `Signature-Agent` толгойгоор баталгаажуулдаг.
     - Бусад: `PerplexityBot`, `Bytespider`, `Applebot-Extended` (Apple Intelligence сургалт — Siri/Safari-д нөлөөлөхгүй), `CCBot`.
2. **Indexability**:
   - Self-referencing canonical (зассан canonical-ийг Google дахин үнэлэхэд **2 долоо хоног** хүртэл хугацаа орно), давхардал, нимгэн контент, `<a href>` дээр суурилсан pagination (`rel=next/prev`-ийг Google ашиглахгүй), `hreflang`, index bloat.
3. **Security & Stack Exposure**:
   - `transport_check.py <url>` ашиглан TLS гэрчилгээ, HTTPS чиглүүлэлт, `CSP`, `HSTS`, `X-Frame-Options`, `X-Content-Type-Options`, `Referrer-Policy` шалгана (`page_checks.py` нь `mixed-content` илрүүлнэ).
   - **Back-button hijacking** (`history.pushState`/`replaceState`): 2026-04-13-нд спам бодлогод орж, 2026-06-15-аас хойш шууд шийтгэл (Critical) ногдуулдаг болсон.
   - **Server stack CVE exposure**: Зөвхөн хэвийн HTTP хариунаас (`X-Powered-By`, `PHPSESSID`, `wp-json`, `_next/static`) уншиж мэдэгдэнэ (жишээ нь PHP RCE CVE-2026-109618 / CVE-2026-109619); хэзээ ч fuzz хийхгүй, exploit илгээхгүй.
4. **URL Structure**: Цэвэр зураастай URL, логик шатлал, дээд тал нь 1 алхам 301 redirect, >100 тэмдэгт урттай URL-ийг тэмдэглэх, тогтмол trailing slash.
5. **Mobile Optimization & Page Experience**:
   - Mobile-first indexing (`Googlebot Smartphone`) тул **mobile/desktop content parity** (ижил контент, robots, title/meta, structured data) хамгийн чухал.
   - Touch target нь WCAG 2.2 AA-д ≥24×24 CSS px (тав тухтай зөвлөмж 48×48px), хөндлөн гүйлгээгүй байх, түвэгтэй popup/interstitial гаргахгүй байх, үндсэн контентыг tab/accordion дотор нуухгүй байх.
   - Зөвхөн **Core Web Vitals** болон **HTTPS** (хөнгөн дохио) эрэмбэд шууд нөлөөлдөг; Search Console-ийн тусдаа Page Experience тайлан хасагдсан.
6. **Core Web Vitals (75th percentile field data)**:
   - **LCP** (Largest Contentful Paint): ≤ 2.5s
   - **INP** (Interaction to Next Paint): ≤ 200ms (2024-03-12-нд FID-ийг орлосон, FID-ийг бүрмөсөн дурдахгүй)
   - **CLS** (Cumulative Layout Shift): ≤ 0.1
7. **Structured Data**: JSON-LD (давуу эрхтэй), Microdata, RDFa илрүүлэлт (нарийвчилсан шалгалтыг `seo-schema` хийнэ).
8. **JavaScript Rendering**:
   - `render_page.py <url> --mode always --json --max-text 2000` ажиллуулж `js_gap`-ийг шалгана (`title_changed`, `canonical_changed`, `meta_robots_changed` зөрчилдөөнийг илрүүлнэ). Dynamic rendering-ийг техникийн өр (technical debt) гэж үзнэ.
   - **2025 оны 12-р сарын JS SEO дүрмүүд**: Raw HTML ба JS-ээр орсон canonical зөрвөл Google алийг нь ч сонгож магадгүй; raw HTML-д `noindex` байвал JS арилгасан ч Google тооцож магадгүй; HTTP 200 биш хуудсанд Google JS ажиллуулдаггүй; чухал structured data, title, canonical, robots-ийг эхний SSR/SSG HTML-д өгөх ёстой.
9. **IndexNow Protocol**: Bing, Yandex, Naver зэрэг хайлтын системд хурдан индексжүүлэх дэмжлэгийг шалгана.

### Agentic Browsing & Дотоод хост шалгах
- Agent-friendly байдлын нарийвчилсан шалгалтыг `seo-agentic` (`/seo agentic <url>`) хариуцдаг; техникийн аудитад зөвхөн raw HTML-д контент дутуу эсэх болон `robots.txt` 5xx алдаа өгч байгаа эсэхийг тэмдэглэнэ (`agent_ux_check.py`).
- `url_safety` нь анхдагчаар loopback/private IP-ийг хориглодог; pre-deployment шалгахад хэрэглэгч `CLAUDE_SEO_LOCAL_TARGETS`, sandbox проксид `CLAUDE_SEO_TRUSTED_PROXIES` тохируулна.
- Google API байвал `pagespeed_check.py`, `crux_history.py --form-factor PHONE`, `gsc_inspect.py` ашиглана. Хэмжээгүй ангилалд оноо өгөхгүй, `"not measured"` гэж бичнэ.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Хэрэглэгч техникийн SEO аудит, crawling, indexing, JS rendering, Core Web Vitals, аюулгүй байдал, эсвэл сайтын хурдны талаар асуух үед ашиглана (контентын стратеги болон backlinks хамаарахгүй).
- **Зарчим**: Бодит хэмжилтийн скриптүүдийг (`sitemap_discovery.py`, `transport_check.py`, `render_page.py`, `pagespeed_check.py`) ашиглаж, татаж авсан гадаад хуудсыг итгэлгүй өгөгдөл гэж үзнэ; асуудлыг Critical / High / Medium / Low зэрэглэлээр гаргана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Sitemap]]
- [[SEO Shopify]]
- [[Search Experience Optimization (SXO)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-technical\SKILL.md`
