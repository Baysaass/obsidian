---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/cloud-hosting-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Cloud Hosting Expert

## Гол санаа
Cloud Hosting Expert нь орчин үеийн edge болон serverless платформууд (Vercel, Cloudflare Workers & Pages, Railway, Fly.io) дээр multi-tenant SaaS програм болон түүний олон оролтын цэгүүдийг (landing page, үндсэн апп, super admin, API, CDN) байршуулах цогц архитектурын арга зүй юм. Энэхүү хандлага нь платформ бүрийн хүчтэй тал болон cold start-ын ялгааг зөв тооцож, ачааллыг зохистой хуваарилснаар өндөр хурд (Edge TTFB < 50ms), аюулгүй байдал, өргөтгөх чадварыг хангахад чухал ач холбогдолтой.

## Дэлгэрэнгүй
### Платформ сонголтын харьцуулалт (Platform Selection Guide)

| Платформ | Хамгийн тохиромжтой хэрэглээ | Free Tier | Cold Start |
| :--- | :--- | :--- | :--- |
| **Vercel** | Next.js, статик сайт, serverless functions | Тийм | ~200ms |
| **Cloudflare Workers** | Маш бага хоцрогдолтой API (ultra-low latency), edge logic | Тийм (100k req/өдөр) | ~0ms |
| **Cloudflare Pages** | Статик + full-stack (Workers-ээр дамжин) | Тийм | ~0ms |
| **Railway** | Node.js/Go/Python/Bun урт хугацаанд ажиллах (long-running) үйлчилгээ | Тийм ($5/сар кредит) | Байхгүй |
| **Fly.io** | Docker контейнер, дэлхий даяарх тархсан байршуулалт | Тийм (3 shared VM) | ~500ms |
| **Render** | Node.js/Go/Python тогтвортой (persistent) үйлчилгээ | Тийм (унтдаг/spins down) | ~30s |

### Олон оролтын цэгийн архитектур (Multi-Entry Point Deployment Architecture)
SaaS системийн үүрэг бүрийг тусдаа дэд домэйн болон платформд салгаж байршуулна:
- `myapp.com` → Vercel (Marketing/Landing — Next.js static)
- `app.myapp.com` → Vercel (SaaS App — Next.js dynamic)
- `admin.myapp.com` → Vercel (Super Admin — Next.js, хязгаарлагдмал хандалттай)
- `api.myapp.com` → Railway / Fly.io (Backend API — long-running)
- `cdn.myapp.com` → Cloudflare R2 (Статик asset болон хэрэглэгчийн upload)

### Vercel ба Edge Middleware (Tenant Routing & Security Headers)
`vercel.json` тохиргоогоор `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Strict-Transport-Security` зэрэг аюулгүй байдлын толгойг (headers) заавал тохируулна. Харин `middleware.ts`-ээр хүсэлт бүрээс дэд домэйныг задалж, `admin` руу орох үед `admin-session` cookie шалгах, multi-tenant хэрэглэгчийн хувьд `x-tenant-slug` header дамжуулах загвар ашигладаг:

```typescript
export function middleware(request: NextRequest) {
  const hostname = request.headers.get('host') ?? '';
  const subdomain = hostname.split('.')[0];

  if (subdomain === 'admin') {
    const adminToken = request.cookies.get('admin-session')?.value;
    if (!adminToken) return NextResponse.redirect(new URL('/login', request.url));
  }

  if (subdomain !== 'www' && subdomain !== 'app' && subdomain !== 'admin') {
    const response = NextResponse.next();
    response.headers.set('x-tenant-slug', subdomain);
    return response;
  }
  return NextResponse.next();
}
```

### Cloudflare Workers & Workers AI
Hono фреймворк ашиглан edge API бичиж, Cloudflare D1 болон KV-тэй холбохоос гадна **Cloudflare Workers AI**-аар гадаад API дуудахгүйгээр edge дээр шууд AI inference хийдэг:
- `@cf/meta/llama-3.1-8b-instruct` — Хурдан ерөнхий чат (`stream: true` SSE)
- `@cf/mistral/mistral-7b-instruct-v0.2` — Хурдан instruction загвар
- `@cf/baai/bge-small-en-v1.5` — RAG-д зориулсан text embedding
- `@cf/stabilityai/stable-diffusion-xl-base-1.0` — Зураг үүсгэх

### Railway (Bun/Node.js Long-Running Services) ба Нууцлал
Урт хугацаанд тасралтгүй ажиллах үйлчилгээнд `oven/bun:1.2-alpine` дээр суурилсан `Dockerfile` (`bun install --frozen-lockfile`) болон `railway.toml` (`healthcheckPath = "/health"`, `restartPolicyType = "ON_FAILURE"`) ашиглана. Нууц үгийг хэзээ ч `.env` файлаар Git-д commit хийхгүй бөгөөд Vercel secrets panel, `wrangler secret put SECRET_NAME`, эсвэл Railway variable groups-ээр runtime үед дамжуулна.

### Кэш хийх стратеги (Caching Strategy)
- **Vercel / Serverless GET**: `Cache-Control: public, s-maxage=60, stale-while-revalidate=300` header-ийг заавал буцаана.
- **Cloudflare Workers**: `caches.default.match(request)` ашиглан edge кэш шалгана.

### Хатуу хязгаарлалтууд (Hard Guardrails)
1. **Edge Deployment Ephemeral State Invariant**: Vercel Edge, Cloudflare Workers нь локал диск эсвэл урт хугацааны санах ойд (in-process memory) найдахгүй; төлөвийг Cloudflare D1/KV, Supabase, Upstash Redis зэрэг тархсан санд хадгална.
2. **Explicit Cache-Control Headers**: Бүх serverless/edge GET endpoint заавал тодорхой `Cache-Control` header буцаана.
3. **Dedicated Subdomain Routing Isolation**: Маркетинг сайт, tenant апп (`*.app.domain.com`), админ хэсгийг (`admin.domain.com`) тусад нь салгана.
4. **Zero Unencrypted Public Secrets in Containers**: Railway/Fly.io Docker image дотор `.env` болон нууц түлхүүр (`COPY .env`) шингээхийг хориглоно; rootless distroless build болон CycloneDX SBOM attestation баримтална.

## Практикт хэрэглэх нь
- Next.js, Hono, эсвэл Astro програмыг Vercel, Cloudflare, Railway дээр байршуулах үед.
- `app.domain.com`, `admin.domain.com` зэрэг тусгай дэд домэйны чиглүүлэлт (subdomain routing) болон Edge Middleware ашиглан multi-tenant систем зохион байгуулах үед.
- Урт хугацаанд ажиллах backend үйлчилгээг Railway эсвэл Fly.io руу, бага хоцрогдолтой AI inference ачааллыг Cloudflare Workers AI руу гаргах үед.
- Production орчинд edge TTFB (< 50ms P95) болон CDN кэш стратегийг оновчлох үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Cloudflare Workers Expert]]
- [[CI CD DevOps Architect]]
- [[Docker Container Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\cloud-hosting-expert\SKILL.md`
