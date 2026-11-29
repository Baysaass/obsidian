---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/ai-seo)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# AI Search Optimization (AI SEO & LLM Citations)

## Гол санаа
AI Search Optimization (AEO / GEO) нь контентыг Google AI Overviews, ChatGPT, Perplexity, Claude, Gemini, Copilot зэрэг AI хайлтын системүүдэд илрэхүйц, сугалан авахуйц (extractable), иш татахуйц (citable) болгох арга зүй юм. Уламжлалт SEO нь эхний хуудсанд эрэмбэлэгдэхэд (rank) төвлөрдөг бол AI SEO нь AI-ийн хариултад **эх сурвалжаар иш татагдах (cited)**, улмаар худалдан авагчийн **санал болгох жагсаалтад (recommended shortlist)** багтахад чиглэдэг. Үүний тулд контентын тодорхой бүтэц, Princeton GEO судалгаагаар батлагдсан эрх мэдлийн дохио, гуравдагч этгээдийн зөвшилцөл болон AI агентад уншигдах машины файлыг хослуулан ашиглах шаардлагатай.

## Дэлгэрэнгүй

### 1. AI хайлтын платформуудын ялгаа ба Индекс шалгах
Платформ бүр өөр өөр индекс дээр ажилладаг тул эхлээд хуудас тухайн индекст орсон эсэхийг шалгана:

| Платформ | Эх сурвалж сонголт | Индекс шалгах суваг |
| :--- | :--- | :--- |
| **Google AI Overviews / Gemini** | Core Search эрэмбэ + Knowledge Graph | Google Search Console (Generative AI performance report: impressions-ээр) |
| **ChatGPT (Search) / Copilot** | Өргөн хүрээний веб, `site:` ба албан ёсны эх сурвалж | Bing Webmaster Tools |
| **Perplexity** | Өөрийн индекс + Google, шинэ бөгөөд бүтэцтэй контент | Өөрийн индекс + Google |
| **Claude** | Сургалтын өгөгдөл + Brave Search | `search.brave.com` (`search.brave.com/submit-url`) |

- **Google-ийн албан ёсны байр суурь vs Бусад AI**: Google нь AI Overviews-д зориулж тусгай файл эсвэл контентыг жижиглэх (chunking) шаардлагагүй, зөвхөн хүмүүст зориулсан E-E-A-T чанартай контент бичихийг зөвлөдөг (тусдаа AI-д зориулсан хувилбар нь *scaled content abuse* эрсдэлтэй). Харин ChatGPT, Claude, Perplexity нь сугалан авахад хялбар 40–60 үгтэй хариултын блок, хүснэгт, `llms.txt`, `/pricing.md`-ийг идэвхтэй ашигладаг.
- **Query Fan-Out**: Google болон ChatGPT нь нэг асуултын дор 5–10 холбогдох дэд асуултыг зэрэг үүсгэн хайдаг тул ганц түлхүүр үгэнд биш, сэдвийн бүтэн кластерт (topical authority) хариулсан хуудас бүтээх нь чухал.

### 2. Оновчлолын 3 тулгуур (Structure, Authority, Presence)

1. **Structure (Сугалан авахуйц бүтэц)**:
   - Хэсэг бүрийг шууд хариултаар эхлүүлж, гол хариултын хэсгийг богино (40–60 үг жишиг) байлгана.
   - Хүний асуудаг хэллэгээр H2/H3 гарчиг өгч, харьцуулалтыг хүснэгтээр, алхмуудыг дугаарласан жагсаалтаар бичнэ.
   - Блокын хэв маяг: Definition, Step-by-step, Comparison table, Pros/Cons, FAQ, Statistic block.

2. **Authority (Иш татахуйц итгэлцэл — Princeton GEO судалгаа, KDD 2024)**:
   - **Ишлэл/эш таталт нэмэх (Add quotations)**: +41% харагдах байдлын өсөлт (мэргэжилтний нэр, албан тушаалтай).
   - **Тоон баримт нэмэх (Add statistics)**: +31% (эх сурвалж, огноотой бодит тоо).
   - **Урсгал ба уншигдах байдал (Fluency optimization)**: +28% (Fluency + Statistics хослол хамгийн өндөр үр дүнтэй).
   - **Эх сурвалж дурдах (Cite sources)**: +27%, **Мэргэжлийн нэр томьёо**: +18%, **Ойлгомжтой тайлбар**: +14%.
   - **Keyword stuffing**: **-8%** — AI харагдах байдлыг шууд бууруулдаг.
   - Нэмэлтээр: `"Last updated: [date]"` буюу шинэлэг байдлын огноо, E-E-A-T зохиогчийн намтар.

3. **Presence (AI-ийн хардаг сувгууд ба Зөвшилцөл)**:
   - **Citation ≠ Recommendation**: Иш татагдах нь контент ашигтай байсныг харуулдаг бол худалдан авагчийн зөвлөмжийн жагсаалтад (shortlist) орох эсэх нь G2, Capterra, Wikipedia, Reddit, LinkedIn, YouTube (transcript, captions, chapters, description), подкаст зэрэг гуравдагч этгээдийн зөвшилцлөөс хамаардаг.
   - Бүх гуравдагч этгээдийн профайлд байр суурь (positioning) болон сегментээ вебсайтын About хуудастай ижил, тууштай бичнэ.

### 3. AI Бот хандалт ба Машинд уншигдах файлууд
- **Crawler-уудыг зорилгоор нь ялгах (`robots.txt`)**:
  - Хайлт/илрүүлэлт (Search discovery): `OAI-SearchBot`, `PerplexityBot`, `Claude-SearchBot`, `meta-webindexer`.
  - Хэрэглэгчийн хүсэлтээр татах: `ChatGPT-User`, `Claude-User`, `Perplexity-User`, `meta-externalfetcher`.
  - Загвар сургалт (Training): `GPTBot`, `ClaudeBot`, `meta-externalagent`; Google-ийн бүтээгдэхүүний хяналт: `Google-Extended`. (Сургалтын ботыг хаахдаа хайлтын ботыг санамсаргүй хаахаас сэргийлэх).
- **Агентад зориулсан файлууд ба HTML**:
  - `/pricing.md` (эсвэл `/pricing.txt`): Үнийн дүн, хязгаар, багцын ялгааг JS/login-гүй цэвэр markdown хэлбэрээр нийтэлнэ.
  - `/llms.txt`, `/okf/` (Open Knowledge Format), Schema markup (`Article`, `HowTo`, `FAQPage`, `Product`, `ItemList`, `Organization`).
  - **Agentic Experiences**: Цэвэр semantic HTML (`<main>`, `<nav>`, `<article>`, `<button>`), accessibility tree, үнэлгээ/нотлох баримтыг зураг биш текст хэлбэрээр гаргана.

### 4. Хэмжилт ба Нийтлэг алдаанууд
- AI хариулт **non-deterministic** (санамсаргүй хэлбэлзэлтэй) тул асуулт бүрийг платформ дээр **3–5 удаа** ажиллуулж, дурдагдсан хувь (`cited 3/5, n=5`) хэлбэрээр сар бүр хянана (Otterly AI, Peec AI, ZipTie, LLMrefs, Profound, Search Console).
- **Зайлсхийх алдаанууд**: Чухал контентыг gate/PDF эсвэл хүнд JS-ийн цаана нуух, огноогүй/зохиогчгүй хуудас, үнийг зөвхөн "Contact sales" болгох, keyword stuffing хийх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: ChatGPT, Perplexity, Google AI Overviews дээр брэнд эсвэл бүтээгдэхүүн иш татагдахгүй байх, өрсөлдөгч илүү олон удаа санал болгогдож буй шалтгааныг шинжлэх, `llms.txt` / `/pricing.md` нэвтрүүлэх, эсвэл AI худалдан авагч агентад (agent-readable site) зориулан сайтаа бэлдэх үед.
- **Хэрэгжүүлэх дараалал**: Эхлээд Google, Bing, Brave индекст орсон эсэх болон `robots.txt` бот зөвшөөрлийг шалгана. Дараа нь худалдан авалтын 10–20 гол асуултыг 3–5 удаа давтан тестэлж дутагдлыг тодорхойлно. Эцэст нь гол хуудсуудаа тодорхой хариултын блок, эх сурвалжтай статистик, `/pricing.md` болон гуравдагч этгээдийн профайлын нэгдмэл байдлаар шинэчилнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[Analytics]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\ai-seo\SKILL.md`
