---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/doku-payment-gateway)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# DOKU Payment Gateway & SNAP BI

## Гол санаа
DOKU Payment Gateway нь цахим худалдаа болон SaaS системд олон сувгийн төлбөрийг нэгдсэн байдлаар хүлээн авах, эсвэл Индонезийн Төв Банкны (Bank Indonesia) заавал мөрдөх **SNAP BI** нээлттэй банкны стандартаар шууд (Host-to-Host) холбогдох боломжийг олгодог. Интеграци нь **DOKU Checkout** (бэлэн төлбөрийн хуудас болон modal) болон **Direct API** (SNAP BI ба Non-SNAP сувгууд) гэсэн хоёр үндсэн загварт хуваагддаг. Протокол тус бүр ялгаатай криптограф гарын үсэг (`HMAC-SHA256`, `RSA-SHA256`, `HMAC-SHA512`), replay хамгаалалт, болон өгөгдлийн сангийн атом шилжилтийг шаарддаг тул буруу гарын үсэг болон давхар цэнэглэлтийн эрсдэлээс сэргийлэх нь чухал.

## Дэлгэрэнгүй

### 1. Интеграцийн архитектурын харьцуулалт

| Хэмжигдэхүүн | DOKU Checkout (Hosted / Modal) | Direct API (SNAP BI Standard) | Direct API (Non-SNAP) |
| :--- | :--- | :--- | :--- |
| **Үндсэн хэрэглээ** | E-commerce, SaaS billing, хурдан олон суваг нэвтрүүлэх | Апп доторх захиалгат банкны UI, динамик VA, шууд QRIS | Non-PCI DSS картын хуудас, OVO push төлбөр |
| **Дэмжих сувгууд** | Бүх суваг 1 API-д (VA, CC, QRIS, E-Wallet, Alfa/Indomaret, Paylater, Direct Debit) | Тусгай endpoint: Bank Virtual Account, QRIS, Direct Debit | Credit Card 3DS, OVO Push, LinkAja, Paylater (Kredivo/Akulaku) |
| **Frontend ажиллагаа** | Хамгийн бага: URL руу шилжүүлэх эсвэл `loadJokulCheckout()` modal | Их: Суваг бүрд захиалгат UI хөгжүүлнэ | Дунд: Iframe/redirect эсвэл утасны дугаар авах |
| **Гарын үсгийн алгоритм** | `HMACSHA256` + body `Digest` | `HMAC-SHA512` (Гүйлгээ) + `RSA-SHA256` (B2B Token) | `HMACSHA256` + `Digest` (Card) эсвэл SHA256 checksum (OVO) |
| **Endpoint суурь** | `/checkout/v1/payment` | `/virtual-accounts/bi-snap-va/v1.1/...`, `/snap-adapter/b2b/v1.0/qr/...` | `/credit-card/v1/payment-page`, `/ovo-emoney/v1/payment` |
| **Төлөв шалгах** | `GET /orders/v1/status/{invoice_number}` | Сувгийн тусгай статус (`/transfer-va/status`, `/qr-mpm-query`) | `GET /orders/v1/status/{invoice_number}` |

### 2. Орчны хаяг ба SDK
- **Sandbox API**: `https://api-sandbox.doku.com` | Dashboard: `https://sandbox.doku.com` | Simulator: `https://sandbox.doku.com/gtw-config-v2/simulator`
- **Production API**: `https://api.doku.com` | Dashboard: `https://dashboard.doku.com`
- **Frontend Modal JS SDK**:
  - Sandbox: `https://sandbox.doku.com/jokul-checkout-js/v1/jokul-checkout-1.0.0.js`
  - Production: `https://jokul.doku.com/jokul-checkout-js/v1/jokul-checkout-1.0.0.js`

### 3. DOKU Checkout (Non-SNAP HMAC-SHA256)
- **Endpoint**: `POST /checkout/v1/payment`
- **Заавал шаардагдах Header-үүд**: `Client-Id`, `Request-Id` (UUID), `Request-Timestamp` (ISO8601 UTC+0 `YYYY-MM-DDTHH:mm:ssZ`, миллисекундгүй), `Signature: HMACSHA256=...`, `Content-Type: application/json`.
- **Гарын үсэг үүсгэх томьёо**:
  1. `Digest = base64(sha256(JSON.stringify(body)))`
  2. Component мөр: `Client-Id:{client_id}\nRequest-Id:{request_id}\nRequest-Timestamp:{timestamp}\nRequest-Target:{request_target}\nDigest:{digest}`
  3. `Signature = HMACSHA256=${base64(hmacSha256(secretKey, component))}`
  - *Тайлбар*: `GET /orders/v1/status/{invoice_number}` хүсэлт дээр `Digest` мөрийг оролцуулахгүй.
- **Төлөвүүд**: `order.status` (`ORDER_GENERATED`, `ORDER_EXPIRED`, `ORDER_RECOVERED`), `transaction.status` (`PENDING`, `SUCCESS`, `FAILED`, `EXPIRED`, `REFUNDED`).
- **Frontend горимууд**:
  - **Popup Modal**: `window.loadJokulCheckout(data.paymentUrl)` (responsive харагдахын тулд `<meta name="viewport" content="width=device-width, initial-scale=1">` заавал).
  - **Direct Redirect**: `window.location.href = data.paymentUrl`.

### 4. SNAP BI Standard (Host-to-Host)
1. **B2B Access Token авах** (`POST /authorization/v1/access-token/b2b`):
   - Header: `X-CLIENT-KEY`, `X-TIMESTAMP`, `X-SIGNATURE`.
   - `X-SIGNATURE = base64(RSA-SHA256(PrivateKeyPEM, "${clientId}|${timestamp}"))`.
   - Body: `{"grantType": "client_credentials"}`. Буцаах `accessToken` нь **900 секунд** хүчинтэй.
2. **Гүйлгээний Endpoint гарын үсэг (`HMAC-SHA512`)**:
   - `BodyHash = hex(sha256(minifiedBody)).toLowerCase()`
   - `StringToSign = "${METHOD}:${endpointPath}:${accessToken}:${BodyHash}:${timestamp}"`
   - `X-SIGNATURE = base64(hmacSha512(clientSecret, StringToSign))`
   - **Заавал илгээх Header**: `Authorization: Bearer {token}`, `X-PARTNER-ID`, `X-EXTERNAL-ID` (давтагдашгүй), `X-TIMESTAMP`, `X-SIGNATURE`, `CHANNEL-ID: H2H`.
3. **Direct Virtual Account (`/virtual-accounts/bi-snap-va/v1.1/...`)**:
   - Үүсгэх: `POST .../transfer-va/create-va` (DGPC буюу DOKU үүсгэх, эсвэл MGPC буюу худалдаачин BIN дүрмээр өөрөө үүсгэх).
   - Billing төрлүүд: `FIX_BILL`, `NO_BILL`, `BILL_VARIABLE_AMOUNT`, `PARTIAL_AMOUNT` (BNI, CIMB, Danamon).
   - Засвар/Устгах: `PUT .../transfer-va/update-va`, `DELETE .../transfer-va/delete-va`.
4. **Direct QRIS (`/snap-adapter/b2b/v1.0/qr/...`)**:
   - Үүсгэх: `POST .../qr/qr-mpm-generate` (`amount.value` нь `"10000.00"` форматтай, `qrContent` EMVCo тэмдэгт мөр буцаана).
   - Шалгах/Цуцлах/Буцаах: `qr-mpm-query`, `qr-expire`, `qr-mpm-refund`.

### 5. Non-SNAP Direct сувгууд
- **Credit Card Payment Page** (`POST /credit-card/v1/payment-page`): Non-SNAP `HMAC-SHA256` + `Digest` ашиглан 3D-Secure хуудас руу чиглүүлнэ (`"SALE"` эсвэл `"AUTHORIZE"`).
- **OVO Push Payment** (`POST /ovo-emoney/v1/payment`): `check_sum = hex(sha256("${amount}${clientId}${invoiceNumber}${ovoId}${secretKey}"))`. Хэрэглэгч утсан дээрээ баталгаажуулах тул backend хүсэлт **70 секунд** хүртэл хүлээх timeout-тай байх ёстой.

### 6. Хамгаалалт, Webhook баталгаажуулалт ба Атом төлбөр баталгаажуулалт (Hard Guardrails)
- **Протоколын ялгаа**: Non-SNAP Checkout дээр `HMAC-SHA256` (`Digest`), SNAP BI Direct дээр `RSA-SHA256` (B2B token) + `HMAC-SHA512` (lowercase hex SHA-256 body hash) хатуу ялгаж хэрэглэнэ.
- **Constant-Time шалгалт ба Replay цонх**: Webhook хүлээн авахдаа `Request-Timestamp` нь UTC форматтай эсэхийг шалгаж **300 секундээс** хэтэрсэн хүсэлтийг буцаана. `crypto.timingSafeEqual` дуудахын өмнө заавал `receivedBuf.byteLength === expectedBuf.byteLength` нөхцөлийг шалгаж `RangeError`-аас сэргийлнэ. Webhook-ийн `Request-Target` нь merchant-ийн өөрийн endpoint зам (жишээ нь `/api/webhooks/doku/checkout`) байна.
- **Давтагдашгүй ID ба Атом SQL шилжилт**:
  1. `doku_webhook_events` хүснэгтэд `ON CONFLICT (request_id) DO NOTHING` ашиглан `Request-Id` / `X-EXTERNAL-ID`-аар давхардлыг шүүнэ.
  2. Захиалгын төлөвийг `WHERE invoice_number = $1 AND amount_idr = $2 AND status = 'PENDING'` нөхцөлтэй атом `UPDATE`-аар `'SUCCESS'` болгож давхар цэнэглэлтийг (double top-up race condition) хаана.

## Практикт хэрэглэх нь
- **Хурдан олон суваг нэвтрүүлэх үед**: E-commerce эсвэл SaaS төлбөрийн урсгалд бүх банкны VA, QRIS, карт, цахим хэтэвчийг нэг дор дэмжих бол **DOKU Checkout** (`Modal` эсвэл `Redirect`) ашиглана.
- **Апп доторх захиалгат UI шаардлагатай үед**: Хэрэглэгчийг гадны хуудас руу гаргахгүйгээр өөрийн апп дотор динамик VA дугаар эсвэл QRIS зураг харуулах бол **SNAP BI Direct API** ашиглаж, `CHANNEL-ID: H2H` болон `RSA-SHA256` / `HMAC-SHA512` хослолыг хэрэгжүүлнэ.
- **Production гаргахын өмнө**: Webhook endpoint-ийн replay цонх (`<= 300s`), `timingSafeEqual` урт шалгалт, мөнгөн дүнгийн тохиргоо (`amount_idr = $2`), болон OVO push-ийн 70 секундийн timeout-ийг заавал DOKU Sandbox Simulator дээр шалгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[05 - KNOWLEDGE/Software Engineering/Double Entry Ledger Fintech Expert]]
- [[05 - KNOWLEDGE/Software Engineering/Domain Driven Design Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\doku-payment-gateway\SKILL.md`
