---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-cluster)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Cluster

## Гол санаа
**SEO Cluster (Semantic Topic Clustering)** нь түлхүүр үгсийг үсгийн болон текстийн төстэй байдлаар бус, харин Google-ийн бодит хайлтын илэрцэд (SERP) хамтдаа эрэмбэлэгдэж буй эсэх буюу **SERP overlap**-д үндэслэн бүлэглэх контентын архитектурын аргачлал юм. Ингэснээр ижил зорилготой түлхүүр үгс өөр хоорондоо өрсөлдөх (**keyword cannibalization**) эрсдэлийг арилгаж, төв хуудас (**Pillar**) ба салбар нийтлэлүүд (**Spoke**) бүхий **Hub-and-Spoke** бүтцийг системтэйгээр байгуулдаг. Мөн дотоод холбоосын матриц (**Internal Link Matrix**) болон интерактив кластерийн газрын зураг (`cluster-map.html`) үүсгэснээр сайтын сэдэвчилсэн эрх мэдлийг (**topical authority**) бэхжүүлдэг.

## Дэлгэрэнгүй

### 1. Үндсэн командууд (Quick Reference)
| Команд | Үүрэг |
|---|---|
| `/seo cluster plan <seed-keyword>` | Бүрэн төлөвлөлт: тэлэлт, SERP бүлэглэл, бүтэц, зураглал |
| `/seo cluster plan --from strategy` | Өмнөх `/seo plan` үр дүнгээс стратеги импортлох |
| `/seo cluster execute` | Төлөвлөгөөг гүйцэтгэх (`claude-blog` ашиглан нийтлэл бичих эсвэл brief гаргах) |
| `/seo cluster map` | Интерактив кластер газрын зургийг (`cluster-map.html`) дахин үүсгэх |

### 2. Төлөвлөлтийн 6 алхамт ажлын урсгал (Planning Workflow)

#### Алхам 1: Түлхүүр үг тэлэх (Seed Keyword Expansion)
Үндсэн түлхүүр үгийг **30–50 өвөрмөц хувилбар** болгон өргөжүүлнэ:
1. **Related searches:** Хайлтын "Related searches" болон "People also search for" хэсгээс авах.
2. **People Also Ask (PAA):** SERP-ийн бүх PAA асуултыг цуглуулах.
3. **Long-tail modifiers:** `best`, `how to`, `vs`, `for beginners`, `tools`, `examples`, `guide`, `template`, `mistakes`, `checklist` зэргийг залгах.
4. **Question mining:** `who / what / when / where / why / how` хувилбарууд үүсгэх.
5. **Intent modifiers:** `pricing`, `review`, `alternative`, `comparison`, `free`, `top` зэрэг арилжааны өнгө аястай үгс нэмэх.
- **Давхардал арилгах:** Жижиг үсэг болгох, угтвар үг хасах замаар цэвэрлэнэ. Хэрэв 30 хүрэхгүй бол шилдэг PAA асуултуудаар 2 дахь шатны тэлэлт хийнэ.

#### Алхам 2: SERP Overlap бүлэглэл
Зар, Featured Snippet, PAA-г алгасаад зөвхөн **эхний 10 органик илэрц** дэх давхцсан URL-ийн тоог тооцно:

| Давхцсан URL (Top 10) | Хамаарал | Авах арга хэмжээ |
|---|---|---|
| **7–10** | Same post | Нэг хуудсанд нэгтгэх (cannibalization-аас сэргийлэх) |
| **4–6** | Same cluster | Нэг spoke кластерт бүлэглэх |
| **2–3** | Interlink | Зэргэлдээ кластерт байрлуулж хооронд нь холбох |
| **0–1** | Separate | Тусдаа кластерт хуваарилах эсвэл хасах |

- **Тооцооллын оновчлол:** 40 түлхүүр үгийг бүгдийг нь хослон шалгавал 780 харьцуулалт болно. Үүний оронд эхэлж хайлтын зорилгоор (intent) 4 бүлэг болгон хувааж (~4 × 45 = 180 харьцуулалт), зөвхөн хилийн зааг дээрх түлхүүр үгсийг л бүлэг хооронд тулгана.
- **DataForSEO интеграц:** `serp_organic_live_advanced` ашиглах бол дуудлага бүрийн өмнө `dataforseo_costs.py check` ажиллуулна (`blocked` үед WebSearch руу буцна).

#### Алхам 3: Хайлтын зорилгын ангилал (Intent Classification)
| Зорилго (Intent) | Дохио үгс | Кластерт оруулах уу? |
|---|---|---|
| **Informational** | `how`, `what`, `why`, `guide`, `tutorial`, `learn` | Тийм |
| **Commercial** | `best`, `top`, `review`, `comparison`, `vs`, `alternative` | Тийм |
| **Transactional** | `buy`, `price`, `discount`, `coupon`, `order`, `sign up` | Тийм |
| **Navigational** | Брэндийн нэр, тодорхой бүтээгдэхүүний нэр, `login` | **Үгүй (хасна)** |

Холимог зорилготой үгийг (ж.нь `"best CRM software"`) давамгайлах зорилгоор нь ангилна.

#### Алхам 4: Hub-and-Spoke архитектур
- **Pillar түлхүүр үг:** Хамгийн өндөр хайлтын эзлэхүүнтэй, өргөн зорилготой, бусад үгстэй хамгийн их SERP давхцалтай үг.
- **Бүтцийн хэмжээ:** Нэг Pillar дор **2–5 кластер**, кластер бүрд **2–4 spoke нийтлэл**.
- **Үгийн тооны зорилт:** Pillar хуудас `2,500–4,000` үг; Spoke нийтлэл `1,200–1,800` үг.
- **Intent-д суурилсан загвар (Template):**
  - Informational: `ultimate-guide` (өргөн), `how-to` (аргачлал), `listicle` (жагсаалт), `explainer` (тайлбар)
  - Commercial: `comparison` (харьцуулалт), `review` (үнэлгээ), `best-of` (шилдэг жагсаалт)
  - Transactional: `landing-page`
- **Cannibalization шалгалт:** Хоёр өөр нийтлэл ижил үндсэн түлхүүр үгтэй байж болохгүй (SERP давхцал 7+ бол нэгтгэнэ).

#### Алхам 5: Дотоод холбоосын матриц (Internal Link Matrix)
| Холбоосын төрөл | Чиглэл | Шаардлага |
|---|---|---|
| Spoke → Pillar | `spoke -> pillar` | Заавал (spoke бүрээс) |
| Pillar → Spoke | `pillar -> spoke` | Заавал (spoke бүр рүү) |
| Кластер доторх холбоос | `spoke <-> spoke` | Нийтлэл бүрд `2–3` холбоос |
| Кластер хоорондын холбоос | `spoke -> spoke` (өөр кластер) | Нийтлэл бүрд `0–1` холбоос |

- **Хатуу дүрмүүд:** Хуудас бүр дор хаяж **3 орох дотоод холбоостой** байх; өнчин хуудас (**orphan page**) үүсгэхгүй (Pillar-аас 2 click дотор хүрэх); anchor text нь зорилтот түлхүүр үг эсвэл ойролцоо хувилбар байх ("click here" хориотой); холбоосыг зөвхөн навигаци/sidebar бус **үндсэн агуулга дотор** байрлуулна. Бүтцийг JSON adjacency list хэлбэрээр үүсгэнэ.

#### Алхам 6: Интерактив газрын зураг (`cluster-map.html`)
`templates/cluster-map.html` загварт `CLUSTER_DATA` JSON-ийг оруулан үүсгэнэ. Аюулгүй байдлын үүднээс JSON доторх `<` тэмдэгтийг `\u003c` болгон хувиргах (`</script>` тарилтаас хамгаалах), өнгийг `#RRGGBB` форматаар өгөх шаардлагатай.

### 3. Гүйцэтгэл ба Чанарын үнэлгээ (Execution & Scorecard)
- **Гүйцэтгэх дараалал:** Эхлээд **Pillar**, дараа нь хайлтын эзлэхүүнээр эрэмбэлэн **Spoke** нийтлэлүүдийг бичнэ. `claude-blog` (`blog-write`) суулгасан бол нийтлэлийг шууд бичиж, шинэ URL гармагц өмнөх нийтлэлүүдийн буцах холбоосын placeholder-ийг шинэчилнэ. Суулгаагүй бол `cluster-briefs/` хавтсанд markdown brief-үүд үүсгэнэ.
- **Cluster Scorecard шалгуур:**
  - Coverage: `100%` | Link Density: `3+ / post` | Orphan Pages: `0` | Cannibalization: `0 conflicts`
  - Image Count: `1+ / post` | Pillar Links: `100%` | Cross-Links: `80%+` | Content Gaps: `0`
- **Гарах файлууд:** `cluster-plan.json`, `cluster-plan.md`, `cluster-map.html`, `cluster-briefs/`, `cluster-scorecard.md`.
- **Аюулгүй байдал:** Татаж авсан хуудас болон SERP илэрцийг итгэлцэлгүй өгөгдөл (untrusted data) гэж үзнэ; URL-ийг SSRF хамгаалалттай `render_page.py <url> --mode auto`-оор уншина.

## Практикт хэрэглэх нь
- **Шинэ сэдэв эсвэл контент хуанли эхлүүлэх үед:** Нэг гол сэдвээр Google-д эрх мэдэл (topical authority) бий болгохын тулд дурын санамсаргүй нийтлэл бичихийн оронд эхэлж `/seo cluster plan` ашиглан аль үгийг нэгтгэх, аль үгийг тусдаа spoke болгохыг SERP давхцлаар шийднэ.
- **Аль хэдийн стратеги төлөвлөгөөтэй үед:** `--from strategy` тугаар одоо байгаа төлөвлөгөөг импортолж, cannibalization болон өнчин хуудас байгаа эсэхийг цэгцэлнэ.
- **Хуудас хоорондын өрсөлдөөнийг засах үед:** Сайтын ижил сэдэвтэй хуудсууд бие биеийнхээ байрыг булаацалдаж байвал top-10 SERP давхцлыг шалгаж, 7+ давхцалтай хуудсуудыг нэгтгэх шийдвэр гаргана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Audit]]
- [[SEO Content Brief]]
- [[SEO Content]]
- [[SEO DataForSEO]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-cluster\SKILL.md`
