---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/payment-gateway-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Payment Gateway Expert

## Гол санаа
Stripe, PayPal, Xendit, Midtrans, болон DOKU SNAP BI зэрэг төлбөрийн гарцуудыг орчин үеийн SaaS платформд нэгтгэхэд **криптограф гарын үсгийн шалгалт**, **түүхий (raw) request body боловсруулалт**, болон **атомик идемпотент байдал (atomic idempotency)** нь хамгийн чухал суурь зарчим юм. Давхар гүйлгээ (double fulfillment) болон race condition-оос сэргийлэхийн тулд `findUnique` дангаар нь шалгахын оронд өгөгдлийн сангийн атомик шинэчлэлт (`UPDATE ... WHERE status = 'PENDING'`) эсвэл inbox хүснэгт ашиглах шаардлагатай. Мөн клиент талын үнэ, төлөвийн мэдээлэлд хэзээ ч итгэхгүй байж, нууц түлхүүрийг зөвхөн сервер талд тусгаарласнаар санхүүгийн системийн найдвартай байдлыг хангана.

## Дэлгэрэнгүй

### 1. Үндсэн зарчмууд (Core Principles)
- **Raw Body Ingestion**: Webhook гарын үсэг шалгахад JSON-ийг parse хийж дахин serialize хийвэл түлхүүрийн дараалал өөрчлөгдөж шалгалт унана. Заавал түүхий буфер/текст (`req.text()` Fetch API дээр эсвэл `express.raw({ type: 'application/json' })`) авна.
- **Timing-Safe Signature Verification**: Гарын үсгийг `crypto.timingSafeEqual` ашиглан харьцуулна:
  - **DOKU Checkout**: `HMAC-SHA256` + SHA-256 Base64 `Digest` (`Client-Id`, `Request-Id`, `Request-Timestamp`, `Request-Target`, `Digest` мөрүүдийг `\n`-ээр холбосон).
  - **DOKU SNAP BI Direct API**: `HMAC-SHA512` (`POST:${path}:${token}:${sha256HexLower}:${timestamp}` мөрөөр) + ISO8601 timestamp.
  - **Stripe**: `HMAC-SHA256` (raw body дээр).
  - **Midtrans**: `SHA-512` (`rawBody + secret`).
- **Atomic Idempotency & Race Condition Prevention**: Зэрэгцээ ирэх webhook retry-ууд давхар эрх олгохоос сэргийлж зөвхөн `findUnique` хийх биш, `WHERE status = 'PENDING'` нөхцөлтэй атомик шинэчлэлт эсвэл `SELECT ... FOR UPDATE` / `SKIP LOCKED` ашиглана.
- **Early `200 OK` Acknowledgment**: Шалгагдсан боловч аль хэдийн боловсруулагдсан (`updated.count === 0`) webhook дээр дахин дахин оролдохыг зогсоохын тулд шууд `200 OK` буцаана.
- **Subscription State Machine**: Нийлүүлэгчийн `trialing`, `active`, `past_due`, `canceled` төлөвүүдийг дотоод SaaS төлөвийн машинтай яг тааруулж синхрончилно.

### 2. Хатуу хязгаарлалтууд (Hard Guardrails)
1. **Mandatory Raw-Body Signature Verification**: Parse хийгээгүй raw body дээр `crypto.timingSafeEqual` ашиглан гарын үсэг шалгахгүйгээр webhook боловсруулахыг хатуу хориглоно.
2. **Atomic Idempotent Mutation**: `PENDING` $\to$ `PAID` шилжилт нь заавал `WHERE status = 'PENDING'` нөхцөлтэй атомик үйлдэл эсвэл `payment_webhook_inbox` хүснэгтээр дамжина.
3. **Deterministic Idempotency Key**: Гадагш илгээх бүх payment intent/charge хүсэлтүүд захиалгын ID эсвэл tenant transaction key-ээс гаргасан детерминист `Idempotency-Key` (UUID) дамжуулна.
4. **Zero Client-Side Secret Exposure**: `STRIPE_SECRET_KEY`, `DOKU_SECRET_KEY` зэрэг түлхүүрүүдэд `NEXT_PUBLIC_`, `VITE_` угтвар өгөх эсвэл клиент кодод дурдахыг хориглоно.

### 3. Каноник SNAP BI Webhook ба Атомик шинэчлэлт (Next.js App Router)

```typescript
const rawBody = await req.text();
const bodyHash = crypto.createHash('sha256').update(rawBody, 'utf8').digest('hex').toLowerCase();
const stringToSign = `POST:${path}:${token}:${bodyHash}:${timestamp}`;
const calculatedSig = crypto
  .createHmac('sha512', process.env.DOKU_SECRET_KEY!)
  .update(stringToSign, 'utf8')
  .digest('base64');

if (!crypto.timingSafeEqual(Buffer.from(receivedSig), Buffer.from(calculatedSig))) {
  return new Response('Invalid Signature', { status: 401 });
}

const updated = await db.transaction.updateMany({
  where: { invoiceNumber, status: 'PENDING' },
  data: { status: 'PAID', paidAt: new Date(), externalReference },
});

if (updated.count === 0) {
  return new Response(JSON.stringify({ status: 'ALREADY_PROCESSED' }), { status: 200 });
}
await grantUserSubscription(invoiceNumber);
```

### 4. PostgreSQL Webhook Inbox DDL
Давхардсан эсвэл дахин боловсруулах шаардлагатай эвентүүдийг найдвартай дарааллаар зохицуулахад:
- `payment_webhook_inbox` хүснэгт (`id` UUID PK, `tenant_id`, `provider`, `idempotency_key` `UNIQUE`, `raw_payload` `JSONB`, `status` DEFAULT `'PENDING'`, `attempt_count`, `processed_at`).
- `CREATE INDEX idx_webhook_inbox_pending ON payment_webhook_inbox (status, created_at) WHERE status = 'PENDING';`
- **Row Level Security (RLS)** идэвхжүүлнэ.

### Хэрэгжүүлэлтийн шалгах хуудас (Implementation Checklist)
- [ ] Тусдаа raw Webhook endpoint (`/api/webhooks/stripe`, `/api/webhooks/doku/checkout`) үүсгэх.
- [ ] Гарын үсэг шалгахад зөвхөн unparsed raw body string ашиглах.
- [ ] Гарцын протоколын дагуу зөв алгоритм (`HMAC-SHA256 + Digest` эсвэл `HMAC-SHA512`) хэрэглэх.
- [ ] Race condition арилгах атомик `WHERE status = 'PENDING'` шинэчлэлт хийх.
- [ ] Давхардсан webhook-д шууд HTTP `200 OK` буцаах.
- [ ] Нэхэмжлэх үүсгэх, имэйл илгээх зэрэг хүнд ажлыг BullMQ/Temporal дараалал руу шилжүүлэх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: SaaS төлбөрийн систем, checkout урсгал, захиалга/багц сунгалт (subscription lifecycle) эсвэл Stripe, PayPal, Xendit, Midtrans, DOKU SNAP BI-ийн webhook боловсруулалт бичих үед.
- **Хэрэглээний зөвлөмж**: Төлбөр баталгаажсаны дараа хийгдэх PDF баримт үүсгэх, имэйл явуулах үйлдлийг webhook handler дотор синхроноор хүлээхгүйгээр background queue (BullMQ, Temporal) руу шидвэл webhook timeout-аас сэргийлнэ. Мөн нэвтрэх/төлбөр батлах step-up аюулгүй байдлыг [[Passkeys WebAuthn Identity Expert]]-тэй хослуулж болно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[Paywalls]]
- [[PDF Document Generation Expert]]
- [[Passkeys WebAuthn Identity Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\payment-gateway-expert\SKILL.md`
