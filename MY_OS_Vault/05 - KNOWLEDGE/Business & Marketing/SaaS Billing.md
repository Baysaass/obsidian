---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/saas-billing)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SaaS Billing

## Гол санаа
**SaaS Billing** нь захиалгын төлөвийн машин (subscription state machine), webhook-ийн аюулгүй баталгаажуулалт, өгөгдлийн сангийн атомик idempotent синхрончлол болон олон төрлийн төлбөрийн гарцыг (Stripe, Polar.sh, LemonSqueezy, Paddle, DOKU, Midtrans, PayPal) найдвартай нэгтгэх стандарт юм. Энэ нь race condition, хуурамч webhook болон эрхийн төлөвийн зөрүүнээс сэргийлж, орлогын урсгалыг тасралтгүй, аудит хийхэд бэлэн байлгадаг.

## Дэлгэрэнгүй

### 1. 2026 оны төлбөрийн үйлчилгээ үзүүлэгчдийн харьцуулалт
| Үйлчилгээ үзүүлэгч | Тохиромжтой хэрэглээ | Open Source | Merchant of Record (MoR) |
| :--- | :--- | :--- | :--- |
| **Stripe** | Enterprise, глобал, нарийн төвөгтэй billing | Үгүй | Үгүй |
| **Polar.sh** | Developer-first, open-source бүтээгдэхүүн | Тийм | Тийм (сонголтоор) |
| **LemonSqueezy** | Indie hackers, энгийн үнэ, глобал | Үгүй | Тийм |
| **Paddle** | B2B SaaS, EU VAT нийцэл | Үгүй | Тийм |
| **DOKU (Checkout & SNAP BI)** | Индонез ба Зүүн Өмнөд Ази enterprise, QRIS, VA | Үгүй | Үгүй |
| **Midtrans** | Зүүн Өмнөд Ази / Индонез | Үгүй | Үгүй |
| **PayPal** | Глобал хэрэглэгчийн итгэлцэл | Үгүй | Үгүй |

- **Merchant of Record (MoR)**: Татварын нийцэл (VAT, GST), chargeback болон хууль эрх зүйн хариуцлагыг үйлчилгээ үзүүлэгч өөр дээрээ авдаг тул санхүүгийн тусдаа хэлтэсгүй жижиг багт тохиромжтой.

### 2. Захиалгын төлөвийн машин ба Webhook баталгаажуулалт
- **Stripe Subscription State Machine**:
```text
FREE ──subscribe──> TRIALING ──trial_ends──> ACTIVE
                                              │
                              ┌───────────────┤
                              │               │
                         payment fails    cancel
                              │               │
                          PAST_DUE        CANCELED
                              │
                         3 failed retries
                              │
                          CANCELED
```

- **Polar.sh Checkout ба Webhook (Next.js App Router)**: `@polar-sh/sdk` ашиглан `polar.checkouts.custom.create(...)`-ээр checkout үүсгэж, webhook дээр `validateEvent(body, req.headers, process.env.POLAR_WEBHOOK_SECRET!)` ашиглан гарын үсэг шалгаад `WebhookVerificationError` барина.

```typescript
import { validateEvent, WebhookVerificationError } from "@polar-sh/sdk/webhooks";

export async function POST(req: Request) {
  const body = await req.text();
  try {
    const event = validateEvent(body, req.headers, process.env.POLAR_WEBHOOK_SECRET!);
    switch (event.type) {
      case "subscription.created":
      case "subscription.updated":
        await syncSubscription(event.data);
        break;
      case "subscription.canceled":
        await cancelSubscription(event.data.id);
        break;
    }
    return new Response(null, { status: 200 });
  } catch (e) {
    if (e instanceof WebhookVerificationError) {
      return new Response("Invalid signature", { status: 403 });
    }
    throw e;
  }
}
```

### 3. Системийн уялдаа ба аюулгүй байдлын инвариант
- **Холбогдох домэйн**: `database-orm-expert` / `saas-multi-tenant` (DB атомик синхрончлол), `double-entry-ledger-fintech-expert` (бүртгэл), `async-queue-temporal-expert` + `pdf-document-generation-expert` (автомат татварын нэхэмжлэх/баримт PDF), `doku-payment-gateway`, `zero-trust-secret-vault`.
- **NFR ба шалгалт**: OWASP Top 10 эрсдэлгүй, 0 hardcoded secret, домэйн логикт >= 90% branch coverage, sandbox баталгаажуулалт (`vibes sandbox --verify`, `vibes verify-gate`, `node scripts/check-anti-slop.js --strict`).

## Практикт хэрэглэх нь
- Stripe, Polar.sh, LemonSqueezy, Paddle, DOKU (Checkout / SNAP BI), Midtrans, эсвэл PayPal-ийг SaaS аппликейшнд холбох үед (мөн орон нутгийн хөгжүүлэгчдэд Static-to-Dynamic QRIS хувилбар ашиглах үед).
- Захиалгын төлөвийн машин (`active -> past_due -> canceled -> reactivated`), usage-based/metered billing, эсвэл customer billing portal бүтээх үед.
- Гарын үсэг баталгаажуулалт ба атомик idempotency-тэй webhook handler хэрэгжүүлэх болон одоогийн billing системийн аюулгүй байдлыг аудит хийх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SaaS Architect]]
- [[DOKU Payment Gateway]]
- [[Double-Entry Ledger FinTech Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\saas-billing\SKILL.md`
