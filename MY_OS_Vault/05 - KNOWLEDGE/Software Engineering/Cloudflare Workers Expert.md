---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/cloudflare-workers-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Cloudflare Workers Expert

## Гол санаа
Cloudflare Workers Expert нь V8 isolates дээр суурилсан Cloudflare Workers экосистемийг ашиглан дэлхий даяар тархсан, cold start-гүй full-stack edge аппликейшн бүтээх цогц архитектурын мэдлэг юм. Үүнд Hono v4 фреймворк, D1 (edge SQLite), KV (тархсан кэш), R2 (egress төлбөргүй S3-тэй нийцтэй storage), Queues (асинхрон дараалал), Durable Objects (stateful edge), Hyperdrive (database connection pooling), болон Workers AI зэрэг бүрэлдэхүүнүүдийг нэгдсэн `wrangler.toml` тохиргоогоор зохион байгуулах зарчим ордог.

## Дэлгэрэнгүй
### Cloudflare Workers экосистемийн бүрэлдэхүүнүүд

| Үйлчилгээ | Үндсэн үүрэг | Ижил төстэй систем (Аналоги) |
| :--- | :--- | :--- |
| **Workers** | V8 isolates дээрх serverless edge runtime | AWS Lambda@Edge |
| **D1** | Edge SQLite өгөгдлийн сан (read replicas, PITR, 10GB хүртэл) | PlanetScale / Turso |
| **KV** | Тархсан key-value санах ой (read-heavy, <25MB утга) | Redis (hot cache) |
| **R2** | Egress төлбөргүй object storage (S3-compatible) | AWS S3 |
| **Queues** | Асинхрон мессеж дараалал, batch болон Dead Letter Queue | AWS SQS / BullMQ |
| **Durable Objects** | Stateful edge болон SQLite (`ctx.storage.sql`), WebSocket Hibernation | Stateful Actors |
| **Hyperdrive** | Гадаад PostgreSQL/MySQL-д зориулсан connection pooling | PgBouncer (edge) |
| **Workers AI** | Cold start-гүй edge AI inference | Replicate / Together AI |

### 2026 оны гол шинэчлэлтүүд ба Тохиргоо (`wrangler.toml`)
- **D1 GA, Queues GA, Hyperdrive GA, Workers AI Stable**: Бүгд production бэлэн болсон.
- **Durable Objects Hibernation & SQLite Storage**: Идэвхгүй үед тооцооллын зардалгүй унтаж (`this.ctx.acceptWebSocket(server)`), ACID SQLite (`this.ctx.storage.sql.exec(...)`) ашигладаг.
- **Workers Static Assets & Node.js Compat**: `compatibility_flags = ["nodejs_compat_v2"]` ашиглан `node:crypto`, `node:buffer`, `node:streams` модулийг шууд дуудна.

Төсөл үүсгэх үндсэн команд:
```bash
npm create cloudflare@latest my-app -- --framework=hono
wrangler d1 migrations create my-app-db create_products
wrangler d1 migrations apply my-app-db
```

### Үндсэн кодын загварууд (Core Patterns)
1. **Hono v4 + Bindings**: `new Hono<{ Bindings: Bindings }>()` ашиглан `DB`, `CACHE`, `STORAGE`, `EMAIL_QUEUE`, `AI`, `HYPERDRIVE`-ийг төрлийн аюулгүй (type-safe) холбоно.
2. **D1 Prepared Statements**: SQL injection-оос сэргийлэхийн тулд `c.env.DB.prepare('SELECT ... WHERE key = ?').bind(key).all()` хэлбэрээр ажиллана.
3. **KV Cache-Aside**: Эхлээд `c.env.CACHE.get(key, 'json')` шалгаж, байхгүй бол D1-ээс татаад `{ expirationTtl: 3600 }` хугацаатай кэшлэнэ.
4. **R2 Upload**: `c.env.STORAGE.put(key, file.stream(), { httpMetadata: { contentType: file.type } })` ашиглана.
5. **Queue Consumer & Unified Export**: HTTP `fetch: app.fetch` болон `async queue(batch, env, ctx)` функцүүдийг хамтад нь export хийж, мессеж бүрийг `message.ack()` эсвэл `message.retry({ delaySeconds: 30 })`-аар удирдана.
6. **Hyperdrive**: `new Client({ connectionString: c.env.HYPERDRIVE.connectionString })` ашигласнаар хүсэлт бүрт 50–200ms cold TCP/TLS холболтын саатлыг арилгана.

### Хатуу хязгаарлалтууд ба Эсрэг хэв маяг (Hard Guardrails & Anti-Patterns)
- **Prepared & Bound D1 Statements Only**: Raw string interpolation хийхийг хатуу хориглоно.
- **Non-Blocking Background Tasks (`ctx.waitUntil`)**: Хариу буцаасны дараах лог, аналитик, кэш шинэчлэлтийг `c.executionCtx.waitUntil(promise)` дотор хийнэ.
- **Zero Mutable Isolate Globals**: Нэг V8 isolate олон зэрэгцээ хүсэлт боловсруулдаг тул модуль түвшний хувьсагчид хэрэглэгч/tenant-ын төлөв хадгалахыг хориглоно.
- **Зайлсхийх зүйлс**: 25MB-аас том файлыг KV-д хадгалах (R2 ашиглах), Hyperdrive-гүйгээр шууд DB холболт нээх, хүнд синхрон тооцооллыг Worker CPU хязгаар (free 10–30ms, paid 30s) дотор хийх (Queues руу шилжүүлэх), мөн бодит өгөгдөлтэй шалгахдаа `wrangler dev --remote`-ийг алгасах.

## Практикт хэрэглэх нь
- Cloudflare Workers болон Hono v4 дээр P99 < 85ms хоцрогдолтой serverless edge API бүтээх үед.
- Edge түвшинд SQLite (D1), distributed cache (KV), том файл хадгалалт (R2), асинхрон дараалал (Queues) болон stateful rate limiting / quota удирдлага (Durable Objects) шаардлагатай үед.
- Гадаад PostgreSQL/MySQL санг edge-ээс хурдан дуудах (Hyperdrive) болон Workers AI-аар LLM inference хийх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Cloud Hosting Expert]]
- [[JS Backend Expert]]
- [[Database ORM Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\cloudflare-workers-expert\SKILL.md`
