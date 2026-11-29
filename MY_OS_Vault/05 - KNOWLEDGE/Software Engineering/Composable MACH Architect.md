---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/composable-mach-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Composable MACH Architect

## Гол санаа
Composable MACH Architecture нь **Microservices**, **API-first**, **Cloud-native**, болон **Headless** гэсэн дөрвөн зарчим дээр суурилан тус тусдаа шилдэг (**best-of-breed**) үйлчилгээнүүдийг хооронд нь угсарч өргөтгөх чадвартай байгууллагын систем бүтээх архитектур юм. Танилцуулгын давхаргыг (**presentation**) бизнесийн логикоос бүрэн салгаж, хувилбарчилсан API болон **event-driven** харилцаагаар холбосноор олон төрлийн фронтенд (Web, Mobile, Admin) болон бие даасан багуудыг саадгүй масштаблах боломжийг олгодог. Гэхдээ бүх төсөлд шууд MACH ашиглах бус, системийн цар хүрээнд тааруулан **Monolith**, **Modular Monolith**, эсвэл **MACH**-ийн алийг нь сонгохоо шийдвэрийн матрицаар тодорхойлох ёстой.

## Дэлгэрэнгүй

### 1. MACH Alliance-ийн 4 зарчим ба Шийдвэрийн матриц
- **Microservices**: Бие даан deploy хийгдэх, нэг үүрэгтэй (**single-responsibility**), салангид масштаблагддаг үйлчилгээнүүд.
- **API-first**: Чадамж бүрийг хувилбарчилсан API-аар (REST / GraphQL / gRPC) ил гаргана; API нь хоёрдогч биш үндсэн интерфэйс.
- **Cloud-native**: SaaS-first, автоматаар өргөтгөх (**auto-scaling**), олон бүс нутгийн (**multi-region**) болон edge тооцооллыг ашиглах.
- **Headless**: Фронтенд танилцуулгын давхаргыг бэкенд бизнесийн логикоос 100% тусгаарлах.

| Архитектур | Тохирох нөхцөл (Decision Matrix) |
|---|---|
| **MACH** | Том цар хүрээ, өндөр тохируулга, best-of-breed хэрэгцээ, олон фронтенд |
| **Modular Monolith** | Дунд цар хүрээ, нэгдсэн баг, стандарт шаардлага, үйл ажиллагааны бага төвөгшил |
| **Monolith** | Бага цар хүрээ, хурдан MVP, ганц deployment нэгж |

### 2. Архитектурын үндсэн загварууд (Composition Patterns)
- **Dynamic UI Composition**: **Module Federation v2** (Webpack/Vite `@originjs/vite-plugin-federation`) ашиглан `Shell` хост апп дотор алсын micro-frontend-үүдийг (`React.lazy` + `Suspense`) ажиллах үед нь ачаалах, мөн бэкендээс layout payload тодорхойлдог **Server-Driven UI (SDUI)** ашиглах.
- **Federated API Layer (API Mesh)**: **Apollo Federation v2** (`@key(fields: "id")`, `@shareable`) ашиглан тархсан GraphQL subgraph-уудыг нэгдсэн **supergraph** болгон нэгтгэж, Kong, Traefik эсвэл Cloudflare gateway-ээр чиглүүлэх.
- **Backend-for-Frontend (BFF)**: Cloudflare Workers эсвэл Vercel Edge Middleware дээр **Edge BFF** байрлуулж, дотоод микросервисүүд рүү зэрэгцээ хүсэлт (`Promise.all`) илгээн, тухайн клиентэд (Mobile/Web) тохирсон хөнгөн JSON болгон хувиргаж **over-fetching**-ийг багасгах.
- **Headless Commerce & CMS Stack**: *commercetools, Medusa.js, Saleor*-ийг *Sanity, Contentful*-тэй хослуулж, webhook, event bus, болон CDC-ээр синхрончилж фронтенд дээр зэрэгцүүлэн угсрах.
- **Plugin & Extension Architecture**: `discover → load → initialize → execute → teardown` амьдралын мөчлөгтэй **PluginRegistry** бүтээж, `iframe` эсвэл Web Worker sandbox дотор хязгаарлагдмал контекст дамжуулж ажиллуулах.
- **Event-Driven Composition**: Redis Streams (`xAdd` / `xRead`) эсвэл Kafka ашиглан сул холболт (**loose coupling**) үүсгэх, **Debezium CDC**-ээр бодит цагийн синк хийх, тархсан гүйлгээнд **choreography vs orchestration**, **eventual consistency**, болон **saga pattern** ашиглах.
- **Composable AI Routing**: Оролтын нарийн төвөгтэй байдлаар (`complexityScore`) энгийн даалгаврыг хурдан/хямд загвар руу, гүн сэтгэлгээ шаардсан даалгаврыг хүчирхэг загвар руу чиглүүлж, алдаа гарвал fallback гинж (`Gemini 4 → Gemini 3.8 Flash`, `Claude Opus 5.5 → Claude Opus 4.6`) болон **feature flags**-ээр удирдах.

### 3. Заавал мөрдөх хязгаарлалтууд (Hard Guardrails & NFR)
1. **Strict Database-Per-Service Isolation**: Микросервис бүр өөрийн хувийн өгөгдлийн сантай байна; үйлчилгээ дамнан өөр өгөгдлийн сан руу шууд JOIN хийх эсвэл дундын transactional төлөв бичихийг хатуу хориглоно (зөвхөн хувилбарчилсан API эсвэл event choreography-аар харилцана).
2. **Decoupled Headless Presentation**: Фронтенд компонент бэкенд ORM-ийг шууд дуудахгүй, зөвхөн типжүүлсэн API эсвэл BFF давхаргаар холбогдоно.
3. **Federated Supergraph Composition**: GraphQL/OpenAPI subgraph бүр `@key` зааж, deploy хийхээс өмнө supergraph нэгтгэлийн шалгалт давна (**P99 composition latency < 35ms**).
4. **Contract-Versioned Endpoints**: Үйлчилгээ хоорондын бүх холболт семантик хувилбартай (`/api/v1/`) ба буцах нийцтэй (**backwards-compatible**) байна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Олон фронтендтой (веб, мобайл, админ) том хэмжээний enterprise систем, headless e-commerce + CMS платформ, эсвэл микросервис болон API mesh / BFF архитектур төлөвлөх үед. (Хэрэв жижиг MVP эсвэл ганц багийн дунд төсөл бол хэт хүндрүүлэхээс сэргийлж Monolith эсвэл Modular Monolith сонгоно.)
- **Хэрэгжүүлэх дараалал**:
  1. Эхлээд шийдвэрийн матрицаар MACH шаардлагатай эсэхийг баталгаажуулна.
  2. Домэйн бүрийг тусдаа өгөгдлийн сантай микросервис, `/api/v1/` гэрээ эсвэл Apollo Federation subgraph болгон салгана.
  3. Клиент бүрт Edge BFF үүсгэж, үйлчилгээ хоорондын төлөвийн синхрончлолд Redis Streams/Kafka болон Saga загвар ашиглана.
  4. Фронтенд хэсгийг Module Federation v2 эсвэл SDUI-аар динамик угсарна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Compliance GDPR Privacy Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\composable-mach-architect\SKILL.md`
