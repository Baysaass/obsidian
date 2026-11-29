---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-agentic)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Agentic

## Гол санаа
**SEO Agentic** (Agentic Browsing Readiness) нь хэрэглэгчийн өмнөөс веб хуудсаар аялж, маягт бөглөж, үйлдэл гүйцэтгэдэг AI агентуудад (ChatGPT's browser, Gemini in Chrome, Claude in Chrome, Comet, Edge) вебсайтыг ээлтэй, ашиглагдахуйц болгох аудит ба засварын тогтолцоо юм. Гол зарчим нь **agent readiness = accessibility + performance + access policy** бөгөөд түүний дээр Markdown болон discovery давхарга (`llms.txt`, `ai-catalog.json`, `/.well-known`) нэмэгддэг. Харин **WebMCP** нь маягт эсвэл гүйлгээтэй сайтуудад зориулсан нэмэлт сайжруулалт (optional enhancement) болохоос суурь биш юм (WebKit эсэргүүцдэг, Mozilla төвийг сахисан, зөвхөн ChatGPT desktop өгөгдмөлөөр tool дууддаг).

## Дэлгэрэнгүй

### 1. Үндсэн командууд
- `/seo agentic <url>` — Бүрэн agent-readiness аудит (үндсэн горим).
- `/seo agentic lighthouse <url | file.json>` — Lighthouse Agentic Browsing `X/N` үр дүнг тайлбарлах.
- `/seo agentic fix <url>` — `robots.txt` `Content-Signal`, `llms.txt`, `ai-catalog.json`, WebMCP засварын ноорог бэлдэх.
- `/seo agentic refresh` — `references/vendor-matrix.md` дахь хугацаатай баримтуудыг дахин баталгаажуулах.

### 2. Аудит хийх дараалал (6 алхамт урсгал)
Бүх алхмын JSON гаралтыг тайланд зориулан хадгална:
1. **Lighthouse fraction:** `"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run lighthouse_agentic.py <url> --strategy both --json` (PSI v5 `category=AGENTIC_BROWSING` ашиглана; хадгалсан тайланд `--from-json <file>` хэрэглэнэ). Оноог **яг тооцоолсон `X/N` бутархай хэлбэрээр** тайлагнана (`N` ихдээ 6, N/A болон мэдээллийн чанартай аудит хасагддаг тул хэзээ ч хувь руу хөрвүүлэхгүй, `N`-ийг таамаглахгүй).
2. **HTTP болон markup шалгалт:** `"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run agentic_check.py <url> --json` (server-rendered контент, AI агент бүрийн `robots.txt` бүлэг ба `Content-Signal`, `llms.txt`, Markdown хүргэлт, `ai-catalog.json`, `/.well-known` баримтууд, WebMCP markup).
3. **Accessibility tree:** `"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run agent_ux_check.py <url> --json` (0–100 хоорондох локал heuristic; үүнийг Lighthouse бутархайнаас тусад нь тайлагнана).
4. **WAF зан төлөв (зөвхөн зөвшөөрөлтэй үед):** Хэрэглэгч сайтыг удирддаг эсвэл шалгах зөвшөөрлөө баталгаажуулсан үед 2-р алхамд `--ua-matrix` нэмнэ. Үүнийг бодит агент блоклогдсон баталгаа биш, харин **баталгаажаагүй (unverified) урсгалд** хэрхэн хандаж байгаагийн шинж гэж үзнэ.
5. **Commerce (зөвхөн e-commerce сайтуудад):** `well-known:ucp` илэрвэл тэмдэглэж, гүнзгий шинжилгээг `seo-ecommerce` (`ucp_check.py`) ур чадварт шилжүүлнэ.
6. **Нэмэлт давхар шалгалт:** Хэрэглэгч хүсвэл Cloudflare-ийн `isitagentready.com`-оор жишиж болох ч үүнийг стандартын сорил (conformance test) биш, нэг операторын аргачлал гэж үзнэ.

### 3. Тэргүүлэх чиглэлүүдийн матриц (Priorities)

| Зэрэглэл | Шалгах зүйл | Tool check ID |
|---|---|---|
| **P0** | Хүртээмжтэй нэр (accessible names), зөв role, интерактив элемент tree-ээс нуугдаагүй байх | Lighthouse `agent-accessibility-tree`, `agent_ux_check.py` |
| **P0** | `CLS` <= `0.1` байх | Lighthouse `cumulative-layout-shift` |
| **P0** | Үндсэн агуулга JavaScript-гүйгээр харагдах | `server-rendered` |
| **P0** | `robots.txt` нээлттэй, AI зорилго бүрээр тодорхой бүлэгтэй байх | `robots-reachable`, `robots-ai-groups` |
| **P0** | WAF нь баталгаажсан бот, гарын үсэгтэй агентийг нэвтрүүлэх; контент дээр CAPTCHA тавихгүй байх | `waf-ua-matrix` + WAF logs |
| **P1** | Хувийн замуудыг `robots.txt`-ээр бус authentication-оор хамгаалах (хэрэглэгчийн өдөөсөн агент `robots.txt`-г үл тоож магадгүй) | `robots-user-agents` |
| **P1** | Хамааралтай бүлэг бүрт `Content-Signal` байх (байхгүй бол info, дутуу бол warn) | `content-signal` |
| **P1** | Lighthouse дүрэмд нийцсэн `llms.txt` | `llms-txt` |
| **P1** | `.md` URL эсвэл `Accept: text/markdown` + `Vary: Accept` header-ээр Markdown өгөх | `markdown-delivery` |
| **P1** | Тогтвортой, харагдахуйц баталгаажуулах төлөв; зөвхөн hover-оор нээгдэх цэс эсвэл focus trap-гүй байх | Гар аргаар шалгах |
| **P1 (гүйлгээ) / P2** | Одоо байгаа handler-тэй холбосон imperative WebMCP tools ба аюулгүй байдал (logging, confirmation, skip-confirmation зааваргүй байх) | `webmcp-tools`, Lighthouse `webmcp-registered-tools` |
| **P2** | WebMCP-г хуучин `navigator` бус `document.modelContext` дээр бүртгэх | `webmcp-entry-point` |
| **P2** | API ажиллуулдаг бол API Catalog болон OAuth метадата | `well-known:api-catalog` |

### 4. Алдаа ба Онцгой тохиолдлыг зохицуулах дүрэм
- **PSI quota дууссан эсвэл key байхгүй:** Мэдэгдэж `/seo google setup` санал болгоод 2 ба 3-р алхмаар үргэлжлүүлнэ; эсвэл локал `npx lighthouse@latest <url> --only-categories=agentic-browsing --output=json` ажиллуулж `--from-json` өгнө.
- **Chromium байхгүй (`score_status: unavailable`):** `agent_ux_check.py`-г боломжгүй гэж тэмдэглээд Lighthouse `agent-accessibility-tree`-д найдна; client-rendered хуудасны хоосон app shell дээр `html_findings`-г бүү ашигла (зөвхөн `server-rendered` давсан үед хэрэглэнэ).
- **WebMCP тооллогын зөрүү:** `registerTool_call_sites` нь дуудлагын цэгийг тоолдог тул жинхэнэ tool-ийн тоог Lighthouse `webmcp-registered-tools`-оор тайлагнана.
- **`robots.txt` 429 хариу өгөх (`inconclusive: true`):** Үүнийг хэзээ ч "robots.txt байхгүй" эсвэл "бүгдийг зөвшөөрсөн" гэж тайлагнахгүй; "шалгагдаагүй" гэж тэмдэглээд дараа дахин шалгана.
- **Хуучин тайлан:** Lighthouse 13.2-оос өмнөх тайланд `agentic-browsing` ангилал байхгүй тул шинэ хувилбараар дахин авна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Хэрэглэгч "AI агентууд манай сайтыг ашиглаж эсвэл уншиж чадах уу?", "`llms.txt` болон `WebMCP` тохируулах", эсвэл Lighthouse-ийн `Agentic Browsing` оноог тайлбарлуулах үед ашиглана.
- **Ялгах хязгаар:** AI хайлтын эшлэл болон брэндийн дохиог (`AI citability`, `brand signals`) шинжлэх бол `seo-geo` руу, худалдааны протоколын гүнзгийрүүлсэн шалгалтыг (`UCP`) `seo-ecommerce` руу чиглүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[Comprehensive SEO Audit Framework]]
- [[SEO Audit]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-agentic\SKILL.md`
