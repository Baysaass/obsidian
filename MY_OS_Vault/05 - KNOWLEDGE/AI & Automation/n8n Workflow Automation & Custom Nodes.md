---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/n8n-automation-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# n8n Workflow Automation & Custom Nodes

## Гол санаа
Энэхүү мэдлэг нь self-hosted n8n (v1.70+) ашиглан production түвшний, алдаа даах чадвартай ажлын урсгал (workflow automation) болон AI Agent интеграц бүтээх инженерийн стандартыг тодорхойлдог. Redis + BullMQ + Postgres дээр суурилсан Queue Mode өргөтгөл, timing-safe HMAC-SHA256 webhook баталгаажуулалт, idempotency хяналт болон MCP хэрэгслүүдийг холбосноор олон SaaS системийг зардал багатай, найдвартай автоматжуулах боломж бүрдэнэ.

## Дэлгэрэнгүй

### 1. Автоматжуулалтын архитектурын сонголтын матриц
| Ажлын хэв маяг (Workload Pattern) | Санал болгох хөдөлгүүр | Ажиллах горим (Execution Mode) | Шалтгаан |
| :--- | :--- | :--- | :--- |
| **Multi-SaaS Webhook & CRM Sync (< 50k runs/day)** | **n8n Self-Hosted (Queue Mode)** | Redis BullMQ Workers + Postgres | Визуал хяналт, 400+ интеграц, алхам тутмын SaaS төлбөргүй |
| **AI Agent + MCP Tool Chaining with Human Approval** | **n8n AI Agent Node + Wait-for-Webhook** | Postgres-д хадгалагдсан execution state | Worker CPU/RAM барихгүйгээр төлөвийг олон хоног хүлээлгэх боломжтой |
| **Core Financial Ledger эсвэл Sub-10ms API Path** | **Native TypeScript / Temporal** | Хөрвүүлсэн microservice + DB Transaction | Compile-time хатуу төрөл ба ACID өгөгдлийн сангийн тусгаарлалт |

### 2. Криптограф Webhook баталгаажуулалт ба Idempotency Guard
Ирж буй webhook хүсэлт бүрийг гүйцэтгэхээс өмнө HMAC-SHA256 гарын үсгийг `timingSafeEqual`-аар шалгаж, давтагдахаас сэргийлсэн `idempotencyKey` гарган авна:

```typescript
import { createHmac, timingSafeEqual } from 'node:crypto';

export function verifyN8nWebhookSignature(
  rawBody: string,
  signatureHeader: string,
  secret: string
): boolean {
  if (!signatureHeader || !secret) return false;
  const expected = createHmac('sha256', secret).update(rawBody, 'utf8').digest('hex');
  const a = Buffer.from(signatureHeader, 'utf8');
  const b = Buffer.from(expected, 'utf8');
  return a.length === b.length && timingSafeEqual(a, b);
}
```

n8n Code Node дотор `x-signature` эсвэл `x-hub-signature-256` толгойг `$env.WEBHOOK_HMAC_SECRET`-ээр баталгаажуулах загвар:
- `sha256=` угтварыг `replace(/^sha256=/i, '')` ашиглан цэвэрлэнэ.
- `x-request-id` эсвэл `body.id`-аас `eventId` авч `idempotencyKey: \`n8n:webhook:${eventId}\`` үүсгэнэ.
- Гарын үсэг эсвэл нууц түлхүүр зөрвөл дараагийн node руу дамжуулалгүй шууд алдаа шиднэ.

### 3. Production Queue Mode топологи (Docker Compose)
Хэвтээ өргөтгөл (horizontal scaling) хийхийн тулд үндсэн инстанцыг (`n8n-main`) ажилтан процессуудаас (`n8n-worker`) салгаж, Redis болон PostgreSQL-тэй холбоно:

```yaml
services:
  n8n-main:
    image: n8nio/n8n:1.72.1
    restart: unless-stopped
    environment:
      - N8N_ENCRYPTION_KEY=${N8N_ENCRYPTION_KEY}
      - EXECUTIONS_MODE=queue
      - QUEUE_BULL_REDIS_HOST=redis
      - OFFLOAD_MANUAL_EXECUTIONS_TO_WORKERS=true
      - EXECUTIONS_DATA_PRUNE=true
      - EXECUTIONS_DATA_MAX_AGE=168
      - DB_TYPE=postgresdb
      - DB_POSTGRESDB_HOST=postgres
      - DB_POSTGRESDB_DATABASE=n8n
      - DB_POSTGRESDB_USER=n8n
      - DB_POSTGRESDB_PASSWORD=${POSTGRES_PASSWORD}
    ports:
      - "5678:5678"

  n8n-worker:
    image: n8nio/n8n:1.72.1
    restart: unless-stopped
    command: worker --concurrency=10
    environment:
      - N8N_ENCRYPTION_KEY=${N8N_ENCRYPTION_KEY}
      - EXECUTIONS_MODE=queue
      - QUEUE_BULL_REDIS_HOST=redis
      - DB_TYPE=postgresdb
      - DB_POSTGRESDB_HOST=postgres
      - DB_POSTGRESDB_DATABASE=n8n
      - DB_POSTGRESDB_USER=n8n
      - DB_POSTGRESDB_PASSWORD=${POSTGRES_PASSWORD}
```

### 4. Production Инвариантууд ба Чанарын Хяналт
- **Алдааны удирдлага**: Dead-letter error workflows болон RFC 9457 Problem Details алдааны гэрээ ашиглах.
- **API ба Гүйцэтгэл**: P99 API Gateway хоцрогдол $< 85\text{ms}$, OpenAPI 3.1 / TypeSpec схемийн нийцэл, `Idempotency-Key` хэрэгжилт.
- **Түлхүүр ба Нууцлал**: `N8N_ENCRYPTION_KEY` болон webhook нууц түлхүүрүүдийг орчны хувьсагч болон `zero-trust-secret-vault`-аар хамгаалах.

## Практикт хэрэглэх нь
- Өдөрт $< 50,000$ гүйцэтгэлтэй олон SaaS систем, CRM синк эсвэл хүний зөвшөөрөл хүлээдэг (`Wait-for-Webhook`) AI Agent + MCP хэрэгслийн гинжин урсгал бүтээхэд n8n Queue Mode сонгоно.
- Төлбөр тооцоо, захиалга зэрэг гадны webhook хүлээн авах бүрд эхний алхам дээр `timingSafeEqual` ашигласан HMAC-SHA256 шалгалт болон `idempotencyKey` шүүлтүүр тавьж дахин боловсруулалт болон хуурамч дуудалтаас хамгаална.
- Харин санхүүгийн үндсэн дэвтэр (ledger) эсвэл $< 10\text{ms}$ хоцрогдол шаардах цөм API-д n8n ашиглахын оронд Native TypeScript эсвэл Temporal workflow руу шилжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[MCP Server Architecture]]
- [[Event-Driven Architecture & Message Queues]]
- [[Webhook Security & Idempotency]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\n8n-automation-expert\SKILL.md`
