---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/api-design-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# API Design Expert

## Гол санаа
**API Design Expert** нь продакшн түвшний API-г **REST**, **GraphQL**, **gRPC** болон **tRPC** протоколоор оновчтой загварчлах, **OpenAPI 3.1**-ээр баримтжуулах, мөн хэрэглэгчийг эвдэлгүйгээр (non-breaking) хувьсган хөгжүүлэх архитектурын стандарт юм. Энэхүү ур чадвар нь протокол сонголтын зөв шийдвэр гаргалт, RFC 9457 стандартын алдааны бүтэц, `Idempotency-Key` болон Redis дээр суурилсан rate limiting-ийг нэгтгэж найдвартай гэрээ (contract-first) үүсгэдэг. Ингэснээр микросервис болон клиент хоорондын интеграц алдаагүй, хурдан бөгөөд аюулгүй ажиллах үндэс бүрдэнэ.

## Дэлгэрэнгүй

### 1. API Протокол сонголтын матриц

| Шалгуур | REST | GraphQL | gRPC | tRPC |
| :--- | :--- | :--- | :--- | :--- |
| **Type Safety** | Гар аргаар (OpenAPI) | Схемээр баталгаажсан | Protobuf | End-to-end TypeScript |
| **Гүйцэтгэл** | Сайн | Сайн | Маш сайн (HTTP/2) | Сайн |
| **Browser дэмжлэг** | Native | Native | Proxy шаардлагатай | Зөвхөн TS/JS |
| **Streaming** | SSE / WebSocket | Subscriptions | Native хоёр чиглэлт | SSE |
| **Хамгийн тохиромжтой** | Нийтийн API, мобайл | Нарийн өгөгдлийн граф | Микросервис хооронд | Next.js full-stack |

### 2. REST API-ийн нэршил, семантик ба хариу бүтэц
- **Нөөцийн нэршил**: Үйл үг (`/getPosts`, `/createPost`) биш, нэр үг ашиглана (`GET /api/v1/posts`, `GET /api/v1/posts/{id}`, `GET /api/v1/posts/{id}/comments`).
- **HTTP методуудын шинж чанар**: `GET` (Safe, Idempotent), `POST` (Safe биш, Idempotent биш), `PUT` (бүхэлд нь солих, Idempotent), `PATCH` (хэсэгчлэн шинэчлэх, Idempotent биш), `DELETE` (Idempotent).
- **HTTP төлөвийн кодууд**: `200 OK`, `201 Created` (`Location` толгойтой), `204 No Content`, `400 Bad Request`, `401 Unauthorized`, `403 Forbidden`, `404 Not Found`, `409 Conflict`, `422 Unprocessable Entity`, `429 Too Many Requests` (`Retry-After` толгойтой), `500 Internal Server Error`.
- **Хувилбаржуулалт (Versioning)**: Нийтийн API-д URL зам (`/api/v1/users`) эсвэл Header (`Accept: application/vnd.example.v2+json`) ашиглана; query parameter (`?version=2`) продакшнд ашиглахгүй. Сонголтот талбар, шинэ endpoint нэмэх нь non-breaking; талбар хасах/нэр солих, төрөл өөрчлөх нь шинэ хувилбар шаардана.

### 3. Заавал мөрдөх гэрээ ба аюулгүй байдлын хэв маяг
1. **RFC 9457 Problem Details**: 2xx биш бүх алдааны хариу `application/problem+json` форматаар (`type`, `title`, `status`, `detail`, `instance`, `errors`) буцаагдах ба серверийн stack trace, SQL алдааг ил гаргахыг хориглоно.
2. **Idempotency-Key (Мутацийн хамгаалалт)**: Төлбөр, кредит шилжүүлэг, захиалга үүсгэх POST/PATCH endpoint-ууд `Idempotency-Key` толгойг шалгаж, Redis кэшэд (жишээ нь 86400 секунд / 24 цаг) хариуг хадгалснаар давхар гүйлгээнээс сэргийлнэ.
3. **Тодорхой URI хувилбар ба Pagination**: Бүх жагсаалтын endpoint нь хязгаарлагдмал `limit` ба `cursor` (эсвэл keyset) хуудаслалттай байх ба хязгааргүй массив буцаахыг хориглоно.
4. **Sliding Window Rate Limiting & tRPC**: Upstash Redis-ээр минутад 100 хүсэлт гэх мэт хязгаарлалт тавьж `429` ба `X-RateLimit-*` толгойг буцаана. TypeScript монорепо дотор `initTRPC` ба `zod` ашиглан код үүсгэлтгүйгээр төгсгөлөөс төгсгөл хүртэл төрлийн аюулгүй байдлыг (end-to-end type safety) хангана.
5. **OpenAPI 3.1.0 & NFR**: `openapi: "3.1.0"` схем ба TypeSpec-ийн яг ижил байдал (strict schema parity), мөн P99 API Gateway хоцрогдол `< 85ms` байх зорилт тавина.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шинэ REST/GraphQL/gRPC/tRPC API зохиомжлох, одоо байгаа API-г клиент эвдэлгүй өргөтгөх, OpenAPI 3.1 баримт бичиг бичих, rate limiting, idempotency эсвэл HMAC гарын үсэгтэй webhook систем бүтээх үед ашиглана.
- **Хэрэгжүүлэх дараалал**:
  1. Хэрэглэгчийн төрөл ба гүйцэтгэлийн шаардлагаар протоколоо сонгох (нийтийн API бол REST + OpenAPI 3.1, TS монорепо бол tRPC, дотоод сервис бол gRPC).
  2. Бүх мутаци дээр `Idempotency-Key`, жагсаалт дээр cursor pagination, алдаан дээр RFC 9457 бүтэц загварчлах.
  3. Sliding-window rate limit болон URL хувилбаржуулалтыг gateway эсвэл middleware түвшинд нэвтрүүлэх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Gateway Proxy Expert]]
- [[Angular Expert]]
- [[OpenAPI 3.1]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\api-design-expert\SKILL.md`
