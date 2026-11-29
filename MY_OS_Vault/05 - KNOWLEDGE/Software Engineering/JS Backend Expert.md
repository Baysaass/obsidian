---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/js-backend-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# JS Backend Expert

## Гол санаа
**JS Backend Expert** нь **Node.js 24 (LTS)**, **Bun 1.2+**, **Deno 2.x** орчнууд дээр хурдан, өргөтгөх боломжтой, найдвартай JavaScript/TypeScript API болон microservice бүтээх үйлдвэрлэлийн стандарт юм. **Fastify 5**, **Hono** (**Hono RPC**-ээр код үүсгэлтгүй end-to-end type safety), **Express 5**, **NestJS** зэрэг фреймворкуудыг **Drizzle ORM** эсвэл **Prisma 6**, connection pooling, **BullMQ + Redis** арын ажлууд болон **Graceful Shutdown** зэрэг хатуу инвариантуудтай хослуулснаар өндөр ачаалалд тэсвэртэй систем бий болгодог.

## Дэлгэрэнгүй

### 1. Runtime Matrix (Node.js 24 LTS vs Bun 1.2+ vs Deno 2.x)
| Боломж / Runtime | Node.js 24 (LTS) | Bun 1.2+ | Deno 2.x |
| :--- | :--- | :--- | :--- |
| **Модулийн стандарт** | Native ESM / CJS | Native ESM / CJS | Native ESM |
| **`.env` ачаалалт** | Native `--env-file` | Native | Native |
| **TypeScript ажиллуулах** | `--experimental-strip-types` / `tsx` | Native (Zero-config) | Native (Zero-config) |
| **HTTP Server** | `node:http` / `Fastify` | `Bun.serve()` / `Hono` | `Deno.serve()` / `Hono` |
| **Native WebSockets** | Built-in (`WebSocket`) | Built-in (`Bun.serve`) | Built-in (`Deno.upgradeWebSocket`) |
| **Багц удирдлага** | npm / pnpm | bun (built-in) | npm / jsr |
| **Тест гүйцэтгэгч** | `node:test` / Vitest | `bun test` | `deno test` |
| **Edge Deploy** | Vercel Serverless | Railway / Fly.io | Deno Deploy |

### 2. Фреймворкийн сонголт ба загварууд
- **Fastify 5:** Өндөр throughput шаардсан REST API-д тохиромжтой; **TypeBox** эсвэл **Zod**-оор оролт баталгаажуулна.
- **Hono & Hono RPC:** Олон runtime (Node, Bun, Deno, Cloudflare Workers, Vercel Edge) дээр ажиллана. Серверийн төрлийг (`export type AppType = typeof app`) клиент рүү (`hc<AppType>`) шууд дамжуулснаар codegen шаардлагагүй бүрэн type-safe дуудлага хийнэ:
```typescript
// server.ts
import { Hono } from 'hono';
import { zValidator } from '@hono/zod-validator';
import { z } from 'zod';

const app = new Hono()
  .post('/users', zValidator('json', z.object({ name: z.string(), email: z.string().email() })), async (c) => {
    const body = c.req.valid('json');
    const user = await db.user.create({ data: body });
    return c.json(user, 201);
  });

export type AppType = typeof app;
```
- **NestJS:** Том хэмжээний enterprise аппликейшнд зориулсан хатуу модуль бүтэц (Controllers, Providers, Modules), Dependency Injection болон Decorators ашигладаг (`platform-fastify`-аар хурдасгаж болно).
- **Express 5:** Async route handler доторх rejected promise-ийг уугуулаар барьж авдаг (`express-async-errors` шаардлагагүй), хуучин систем шилжүүлэхэд тохиромжтой.
- **Edge Runtime (Cloudflare Workers / Vercel Edge):** Hono-г `app.fetch(request, env)`-ээр ажиллуулна. Хязгаарлалт: Node.js built-in (`fs`, `path`) байхгүй, санах ой хязгаарлагдмал, урт процессгүй тул `fetch`, Web Crypto API, KV/D1/R2 ашиглана.

### 3. Type-Safe Өгөгдлийн давхарга ба Арын ажлууд (Background Jobs)
- **Drizzle ORM:** Serverless/Edge орчинд zero-overhead, SQL маягийн TypeScript query хийхэд давуу.
- **Prisma 6:** Нарийн хамааралтай реляци схем загварчлах, автоматаар үүсэх TypeScript client, `prisma studio`-д тохиромжтой.
- **Connection Pooling:** Serverless орчинд заавал **PgBouncer**, **Supavisor**, эсвэл **Neon Hyperdrive** ашиглана.
- **BullMQ + Redis:** Найдвартай арын ажил (`Queue`, `Worker`), саатал (`delay`), авто-дахин оролдлого болон `concurrency` удирдлага:
```typescript
const connection = new Redis({ maxRetriesPerRequest: null });
const emailQueue = new Queue('email', { connection });
await emailQueue.add('welcome-email', { userId: '123' }, { delay: 1000 });
const worker = new Worker('email', async (job) => {
  await sendWelcomeEmail(job.data.userId);
}, { connection, concurrency: 5 });
```

### 4. Хатуу инвариантууд ба Үйлдвэрлэлийн баталгаа (Hard Guardrails)
1. **Unhandled Rejection & Graceful Shutdown:** Сервер бүр `process.on('unhandledRejection')`, `process.on('uncaughtException')` болон `SIGTERM`, `SIGINT` дохион дээр HTTP сервер, DB pool, Redis worker-үүдийг цэвэр хаах ёстой.
2. **Strict Request Body Validation:** Бүх мутацийн зам (`POST`/`PUT`/`PATCH`) нь домайн логик дуудахын өмнө `Zod`, `TypeBox`, эсвэл `ArkType`-аар оролтыг баталгаажуулна; шалгаагүй түүхий `req.body` ашиглахыг хориглоно.
3. **DB Connection Pool Exhaustion Protection:** Холболтын сан (`max: 20`, `idleTimeoutMillis: 30000`) болон serverless pooler заавал тохируулна.
4. **Structured Error Handling (RFC 9457 Problem Details):** Дотоод SQL/DB stack trace-ийг клиент руу задруулахгүйгээр стандарт **RFC 9457 Problem Details** хэлбэрээр алдаа буцаана.
5. **Гүйцэтгэлийн зорилт (NFR):** P99 API хариу өгөх хугацаа `< 50ms`, оролт бүрд 100% схем баталгаажуулалт, 0 unhandled promise rejection.

## Практикт хэрэглэх нь
- **Шинэ API/Microservice эхлүүлэх үед:** Хурд ба TypeScript-ийн нийцэл чухал бол Bun + Hono (Hono RPC) + Drizzle ORM, том баг болон enterprise бүтэц бол Node.js 24 + NestJS/Fastify + Prisma 6 сонгоно.
- **Edge руу байршуулах үед:** `fs`/`path` хамааралгүй цэвэр Web Standard дээр Hono ашиглаж, өгөгдлийн санд connection pooler холбоно.
- **Ачаалалтай үйлдлийг салгах үед:** И-мэйл, тайлан, webhook боловсруулалтыг HTTP хүсэлтээс тусгаарлаж BullMQ + Redis руу шилжүүлнэ, мөн бүх серверт `SIGTERM`/`SIGINT` цэвэр зогсоолтыг заавал суулгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[HTMX 2.0 Hypermedia Architecture]]
- [[Database ORM & Connection Pooling]]
- [[API Design & OpenAPI 3.1]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\js-backend-expert\SKILL.md`
