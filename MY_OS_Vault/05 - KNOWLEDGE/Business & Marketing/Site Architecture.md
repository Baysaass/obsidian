---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/site-architecture)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Site Architecture

## Гол санаа
Site Architecture буюу вэбсайтын мэдээллийн бүтэц (information architecture) нь хэрэглэгчид зорьсон мэдээллээ хурдан олох, хайлтын системүүд (SEO) сайтыг үр дүнтэй индексжүүлэх боломжийг бүрдүүлдэг хуудасны шатлал (hierarchy), навигац, URL загвар болон дотоод холбоос (internal linking)-ын цогц төлөвлөлт юм. Сайтыг шинээр төлөвлөх эсвэл дахин зохион байгуулахдаа хэт гүнзгий давхарлахаас зайлсхийж (3-Click Rule), URL болон breadcrumb-ийн уялдааг хадгалан, өнчин хуудас (orphan pages) үүсгэхгүй байх нь гол зорилго юм.

## Дэлгэрэнгүй

### 1. Сайтын төрлөөрх эхлэх бүтэц (Site Types & Starting Points)
| Сайтын төрөл | Ердийн гүн | Гол хэсгүүд | URL загвар |
| :--- | :--- | :--- | :--- |
| **SaaS marketing** | 2–3 levels | Home, Features, Pricing, Blog, Docs | `/features/name`, `/blog/slug` |
| **Content/blog** | 2–3 levels | Home, Blog, Categories, About | `/blog/slug`, `/category/slug` |
| **E-commerce** | 3–4 levels | Home, Categories, Products, Cart | `/category/subcategory/product` |
| **Documentation** | 3–4 levels | Home, Guides, API Reference | `/docs/section/page` |
| **Hybrid SaaS+content** | 3–4 levels | Home, Product, Blog, Resources, Docs | `/product/feature`, `/blog/slug` |
| **Small business** | 1–2 levels | Home, Services, About, Contact | `/services/name` |

### 2. Хуудасны шатлал (Page Hierarchy Design)
- **The 3-Click Rule:** Хэрэглэгч нүүр хуудаснаас (Homepage) аливаа чухал хуудсанд 3 товшилтын дотор хүрдэг байх; чухал хуудсууд 4+ түвшинд далдлагдах ёсгүй.
- **Flat vs. Moderate vs. Deep:**
  - *Flat (2 levels):* Жижиг сайт, портфолио — энгийн боловч өргөжихөд хязгаарлагдмал.
  - *Moderate (3 levels):* Ихэнх SaaS, контент сайт — гүн болон олдоцын (findability) оновчтой тэнцвэр.
  - *Deep (4+ levels):* E-commerce, том баримт бичиг — сайн өргөждөг ч контент далдлагдах эрсдэлтэй.
  - *Ерөнхий дүрэм:* Навигац цэвэр байгаа нөхцөлд аль болох flat байлга; хэрэв dropdown цэсэнд 20+ зүйл орвол шатлалын нэг түвшин нэм.
- **Шатлалын түвшин:** `L0` (`/`), `L1` (`/features`, `/blog`, `/pricing`), `L2` (`/features/analytics`, `/blog/seo-guide`), `L3+` (`/docs/api/authentication`).
- **Диаграмын сонголт:** Хурдан бүтцийн ноорогт ASCII Tree, харин харааны танилцуулга болон навигацын бүс (Header/Footer Nav) харуулахад Mermaid `graph TD` ашиглана.

### 3. Навигац ба URL бүтцийн дүрэм (Navigation & URL Structure)
- **Header Nav:** Үндсэн цэсэд **хамгийн ихдээ 4–7 зүйл**, баруун талд нь CTA товч (жишээ нь `"Start Free Trial"`), зүүн талд нүүр хуудас руу холбогдох лого, чухал хуудсууд эхэндээ; mega menu бол 3–4 баганаас хэтрүүлэхгүй.
- **Footer Organization:** `Product` (Features, Pricing, Integrations, Changelog), `Resources` (Blog, Case Studies, Templates, Docs), `Company` (About, Careers, Contact, Press), `Legal` (Privacy, Terms, Security).
- **Breadcrumb-URL уялдаа:** Breadcrumb нь URL-ийн шатлалыг яг тусгана (`Home > Features > Analytics` ↔ `/features/analytics`). Одоогийн хуудаснаас бусад бүх сегмент товшиж болох холбоос байна.
- **URL-ийн 6 зарчим:**
  1. Хүн уншихад ойлгомжтой (`/features/analytics`, `/f/a123` биш)
  2. Доогуур зураас биш зураас (hyphens: `/blog/seo-guide`)
  3. Сайтын шатлалыг тусгах
  4. Trailing slash-ийн нэг бодлого мөрдөх
  5. Бүх үсэг жижиг (lowercase) байх (`/About` → `/about` redirect)
  6. Богино бөгөөд утга илэрхийлэхүйц байх
- **Түгээмэл алдаанууд:** Блог URL-д огноо оруулах (`/blog/2024/01/15/...`), хэт гүн давхарлах, хуучин URL өөрчлөхдөө `301 redirect` хийхгүй байх, ID эсвэл query parameter (`?id=123`) ашиглах, эцэг зам хольж бичих (`/features/...` ба `/product/...`).

### 4. Дотоод холбоосын стратеги (Internal Linking & Hub-and-Spoke)
- **Холбоосын 4 төрөл:** *Navigational* (header/footer/sidebar), *Contextual* (эх доторх холбоос), *Hub-and-spoke* (кластер контентыг төв хуудастай холбох), *Cross-section* (feature хуудсыг case study-тай холбох).
- **Дотоод холбоосын дүрэм:**
  1. Өнчин хуудасгүй (no orphan pages) — хуудас бүр дор хаяж 1 дотоод орох холбоостой байх.
  2. Тайлбарласан anchor text ашиглах (`"click here"` биш).
  3. 1000 үг тутамд ойролцоогоор **5–10 дотоод холбоос**.
  4. Гол хуудсууд (Homepage, key features, pricing) руу илүү олон холбоос өгөх.
  5. Бүх хуудсанд breadcrumb болон "Related Posts" хэсэг ашиглах.
- **Link Audit Checklist:**
  - [ ] Хуудас бүрд дор хаяж нэг inbound internal link бий
  - [ ] Эвдэрсэн дотоод холбоос (404) байхгүй
  - [ ] Anchor text тодорхой, утгатай
  - [ ] Чухал хуудсууд хамгийн олон inbound link-тэй
  - [ ] Breadcrumbs болон cross-section холбоосууд хэрэгжсэн

### 5. Стандарт гаралтын бүтэц (Deliverables)
1. **Page Hierarchy (ASCII Tree)** — URL бүхий бүтэн бүтэц
2. **Visual Sitemap (Mermaid `graph TD`)** — Nav zone subgraph-уудтай
3. **URL Map Table** — `Page | URL | Parent | Nav Location | Priority`
4. **Navigation Spec** — Header, Footer, Sidebar, Breadcrumb
5. **Internal Linking Plan** — Hub/spoke, cross-section боломжууд, orphan page аудит

## Практикт хэрэглэх нь
- Шинэ вэбсайт төлөвлөх, одоогийн сайтын бүтцийг шинэчлэх (restructure), аль хуудсууд хэрэгтэй болон хаана байрлахыг шийдэх, эсвэл URL бүтэц, навигац, дотоод холбоос, шилжилт (migration + 301 redirects) төлөвлөх үед ашиглана.
- Эхлээд `.agents/product-marketing.md`-г шалгаж, бизнесийн зорилго, сайтын төрөл, одоогийн болон төлөвлөж буй хуудасны тоо, хамгийн чухал 5 хуудас, хадгалах шаардлагатай хуучин URL-уудыг цуглуулна.
- Контент кластер төлөвлөх бол `content-strategy`, XML sitemap болон индексжүүлэлт бол `seo-audit`, бүтэцлэгдсэн өгөгдөл (breadcrumb schema) бол `schema` мэдлэгтэй хослуулан хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[05 - KNOWLEDGE/Business & Marketing/SEO Audit|SEO Audit]]
- [[05 - KNOWLEDGE/Business & Marketing/Content Strategy|Content Strategy]]
- [[05 - KNOWLEDGE/Business & Marketing/Schema|Schema]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\site-architecture\SKILL.md`
