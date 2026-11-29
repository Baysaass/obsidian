---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/email-notification-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Email Notification Expert

## Гол санаа
Найдвартай имэйл илгээлт ба олон сувгийн мэдэгдлийн систем (`email & notification pipeline`) нь API хүсэлтийг гацаахгүй асинхрон дараалал (`BullMQ`/`Inngest`), төрөлжсөн загварын хөдөлгүүр (`React Email`/`MJML`), мөн хатуу DNS баталгаажуулалт (`SPF`, `DKIM`, `DMARC`) дээр тогтдог. Имэйл, апп доторх мэдэгдэл (`in-app notifications`), болон гар утасны push мэдэгдлийг (`Expo Push`/`FCM`/`APNs`/`iOS Live Activities`) нэгдсэн, idempotent, аюулгүй байдлын стандартад нийцсэн архитектураар зохион байгуулснаар спам шүүлтүүрт орох, давхар мэдэгдэл илгээх болон хууль эрх зүйн зөрчлөөс сэргийлнэ.

## Дэлгэрэнгүй

### 1. Имэйл үйлчилгээ үзүүлэгч сонгох матриц
| Үйлчилгээ | Хамгийн тохиромжтой хэрэглээ | Гол давуу тал | Үнийн загвар |
| :--- | :--- | :--- | :--- |
| **Resend** | Орчин үеийн апп, React Email | Хөгжүүлэгчийн DX, React компонент загвар | Имэйлээр (үнэгүй 3k/сар) |
| **Postmark** | Зөвхөн transactional имэйл | Хамгийн өндөр deliverability, тусгай IP | Имэйлээр (үнэгүй 100/сар) |
| **AWS SES** | Их хэмжээ, зардал хэмнэлт | Том хэмжээнд хамгийн хямд ($0.10 / 1000 имэйл) | Имэйлээр |
| **SendGrid** | Маркетинг + Transactional | Бүрэн маркетингийн багц, аналитик | Шаталсан багц |
| **Plunk** | Өөрөө байршуулах (Self-hosted) | Бүрэн хяналт, vendor lock-in байхгүй | Үнэгүй (self-hosted) |

### 2. Имэйл хүрэлт (Deliverability) ба DNS бүртгэлүүд
Имэйл inbox-д 100% хүрэхийн тулд өөрийн домэйн дээр дараах DNS бүртгэлүүдийг заавал тохируулна:
```text
# SPF — Илгээх эрхтэй серверийг баталгаажуулах
TXT    @                 "v=spf1 include:_spf.resend.com ~all"

# DKIM — Криптограф гарын үсэг
CNAME  resend._domainkey resend._domainkey.yourdomain.com

# DMARC — Баталгаажуулалт амжилтгүй үеийн бодлого (хамгийн багадаа p=quarantine)
TXT    _dmarc            "v=DMARC1; p=quarantine; rua=mailto:dmarc@yourdomain.com; pct=100"

# Return-Path — Буцаалт (bounce) хүлээн авах дэд домэйн
CNAME  bounce            feedback-smtp.us-east-1.amazonses.com
```

### 3. Архитектурын хатуу дүрмүүд (Hard Guardrails)
1. **HTML Sanitization & Typed Templates**: Хэрэглэгчийн динамик өгөгдлийг имэйлд оруулахдаа заавал `React Email` (`@react-email/components`) эсвэл `MJML` ашиглана; цэвэр тэмдэгт мөр залгах (`<div>Hello ${name}</div>`) нь injection эрсдэлтэй тул хориотой. Мөн үргэлж `text` (plain-text fallback) хувилбарыг хамт илгээнэ.
2. **Асинхрон дараалал ба Idempotency**: API маршрут дотор имэйл шууд (synchronously) илгээхгүй. `BullMQ` (exponential backoff, concurrency, rate limiter) эсвэл `Inngest` ашиглаж, сүлжээний дахин оролдлогын үед давхардахаас сэргийлэн эх үйл явдлаас гаргасан `Idempotency-Key` заавал дамжуулна.
3. **One-Click Unsubscribe (RFC 8058 / CAN-SPAM / GDPR)**: Маркетинг, тойм имэйл бүрд `List-Unsubscribe` болон `List-Unsubscribe-Post: List-Unsubscribe=One-Click` толгой мэдээлэл болон токен баталгаажуулалттай `POST` endpoint хэрэгжүүлнэ.
4. **Webhook гарын үсэг баталгаажуулалт**: Bounce, delivery, complaint хүлээн авах webhook endpoint нь боловсруулалт хийхээс өмнө криптограф гарын үсэг (`Svix`, `HMAC-SHA256`) заавал шалгана.

### 4. Апп доторх ба Гар утасны мэдэгдэл
- **In-App Notifications**: PostgreSQL/Drizzle дээр `notifications` хүснэгт (`id`, `userId`, `type`, `title`, `message`, `actionUrl`, `isRead`, `createdAt`) үүсгэж, `TanStack Query`-ийн `refetchInterval: 30_000` (эсвэл WebSocket/SSE)-аар уншигдаагүй тоог харуулна.
- **Mobile Push**: `expo-notifications` ашиглан push token-ийг `userId`-тай холбож хадгалах, token эргэлтийг удирдах, мөн захиалга/хүргэлтийн шууд төлөвийг `iOS Live Activities` / `ActivityKit`-ээр шинэчилнэ.
- **NFR Зорилт**: P95 имэйл хүргэлтийн хоцрогдол `< 2s`, SPF/DKIM/DMARC 100% нийцэл, имэйл дотор нууц үг илгээхгүй (зөвхөн хугацаатай reset link).

## Практикт хэрэглэх нь
- Бүртгэл баталгаажуулах, нууц үг сэргээх, нэхэмжлэх/баримт, багийн урилга зэрэг transactional имэйл систем угсрах үед.
- `React Email` эсвэл `MJML` ашиглан олон имэйл клиент дээр зөв харагдах загвар бүтээж, `Resend`, `Postmark`, `AWS SES`-тэй холбох үед.
- Их хэмжээний имэйл илгээлтийг `BullMQ`/`Inngest` дарааллаар удирдах, bounce/complaint зохицуулах болон `SPF/DKIM/DMARC` тохируулах үед.
- Вэб болон гар утасны апп-д нэгдсэн мэдэгдлийн төв (notification bell, push, unsubscribe preference) бүтээх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Emails]]
- [[Async Queue Temporal Expert]]
- [[Authentication Identity Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\email-notification-expert\SKILL.md`
