---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/wordpress-headless-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# WordPress Headless Expert

## Гол санаа
`wordpress-headless-expert` нь WordPress-ийг контентын удирдлагын (backend CMS) давхарга болгон тусгаарлаж, орчин үеийн Next.js 16 эсвэл Astro 7+ frontend-тэй холбон ажиллуулах **Headless / Decoupled Architecture**-ийн үйлдвэрлэлийн стандарт юм. Энэхүү бүтэц нь **WPGraphQL**, **ACF Pro** (Advanced Custom Fields), **Faust.js**, Yoast/RankMath SEO синхрончлол болон WooCommerce headless шийдлүүдийг нэгтгэдэг. Ингэснээр редакторын танил WordPress орчныг хадгалахын зэрэгцээ edge caching-ээр $< 100\text{ ms}$ TTFB хурд, webhook-д суурилсан шуурхай ISR шинэчлэлт болон өндөр аюулгүй байдлыг зэрэг хангадаг.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалт ба инвариантууд (Hard Guardrails)
- **Authenticated Mutation Endpoint Invariant**: Headless mutation, preview route болон ноорог (draft) контентын хандалт заавал криптограф гарын үсэг буюу JWT, Application Passwords, эсвэл Webhook secret баталгаажуулалттай байна; баталгаажуулалтгүй mutation/draft endpoint нээхийг хатуу хориглоно.
- **On-Demand Tagged ISR Revalidation**: WordPress дээр нийтлэл шинэчлэгдэхэд webhook-ээр тодорхой cache tag (`revalidateTag('wordpress')` эсвэл `res.revalidate()`) цохиж шинэчилнэ; хүсэлт бүрд WordPress REST API руу polling хийх эсвэл бүх cache-ийг бөөнөөр нь устгахыг хориглоно.
- **Typed WPGraphQL Schema Contract**: Frontend өгөгдөл таталт бүхэн төрөлжсөн GraphQL query (`gql` / `TypedDocumentNode`) ашиглана; түүхий SQL injection эсвэл төрөлжүүлээгүй REST хүсэлт хориглоно.
- **Zero Exposed Admin Credentials**: WordPress админ нууц үг, Application Passwords болон webhook secret түлхүүрүүд нийтийн frontend bundle рүү хэзээ ч ил гарахгүй, зөвхөн server-only environment variables дотор хадгалагдана.

### 2. Гүйцэтгэлийн NFR болон Интеграцын гэрээ
- **Edge Cache TTFB**: Контент хуудсуудын edge-cached TTFB $< 100\text{ ms}$ (p95).
- **Webhook Revalidation Propagation**: WordPress дээр publish хийснээс edge cache хүчингүй болох хүртэлх хугацаа $< 1.5\text{ s}$.
- **API Gateway & Error Contract**: P99 API Gateway latency $< 85\text{ ms}$, OpenAPI 3.1 / TypeSpec схемийн нийцэл, **RFC 9457 Problem Details** алдааны формат болон `Idempotency-Key` хяналт.

### 3. Каноник WPGraphQL & Next.js 16 SEO загвар

**Tagged ISR-тай WPGraphQL Fetch**:
```typescript
const res = await fetch(WP_GRAPHQL_ENDPOINT, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ query }),
  next: { tags: ['wordpress:posts'], revalidate: 3600 },
});
```
**Yoast / RankMath SEO Metadata (`generateMetadata`)**:
- GraphQL query дотор `post(id: $slug, idType: SLUG) { title seo { title metaDesc opengraphTitle opengraphDescription opengraphImage { sourceUrl } } }` бүтцээр SEO мета өгөгдлийг татаж, Next.js-ийн `title`, `description`, `openGraph` талбаруудад шууд буулгана.

### 4. Сүлжээний хамтын ажиллагаа (Blue-Ocean Synergy & Verification)
- API схемийн өөрчлөлтийг эвдрэлгүй засварлах `autonomous-api-drift-healer`, төлөвийн шилжилтийг математикаар шалгах `formal-spec-z3-verifier`, төлбөр тооцооны `doku-mcp-server` / `agentic-m2m-settlement` болон `post-quantum-crypto-migrator`-тай хамтран ажиллана.
- Хадгалахын өмнө `vibes verify-gate`, `vibes skill auto-diff --json`, мөн `node scripts/check-anti-slop.js --strict` ажиллуулна.
- **CLI & MCP**: `vibes skill exec wordpress-headless-expert <audit|eval|verify|generate|blueprint>`, MCP: `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Одоо байгаа WordPress сайтыг Next.js 16 эсвэл Astro 7+ ашиглан decoupled headless систем рүү шилжүүлэх үед ашиглана.
- WPGraphQL болон ACF Pro талбаруудын бүлгээс төрөлжсөн өгөгдөл татаж, Yoast/RankMath SEO мета өгөгдлийг орчин үеийн frontend Metadata API-тай холбоход хэрэглэнэ.
- WordPress-ийн нийтлэл гарах үйл явдалд тулгуурлан on-demand ISR cache шинэчлэлт болон аюулгүй preview урсгал тохируулахад ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Next.js App Router]]
- [[Headless CMS Architecture]]
- [[API Design & RFC 9457]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\wordpress-headless-expert\SKILL.md`
