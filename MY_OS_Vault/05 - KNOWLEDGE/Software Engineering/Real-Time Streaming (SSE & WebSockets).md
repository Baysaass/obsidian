---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/sse-websocket-streaming-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Real-Time Streaming (SSE & WebSockets)

## Гол санаа
`sse-websocket-streaming-expert` нь бодит цагийн өгөгдөл дамжуулалт (real-time push) болон хоёр чиглэлт урсгалын (bidirectional streaming) бүтээгдэхүүний түвшний инженерийн стандарт юм. Энэ нь LLM-ийн токен урсгал болон мэдэгдэлд зориулсан `Last-Event-ID` сэргээлттэй **Server-Sent Events (SSE)**, олон сервер хооронд тэлэх **Redis Pub/Sub / Streams** суурьтай **WebSockets**, мөн сая сая идэвхгүй холболтыг бага санах ойгоор барих **Cloudflare Durable Objects WebSocket Hibernation** загваруудыг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. Дамжуулалтын технологи сонгох матриц
| Технологи | Чиглэл | Протокол | Дахин холболт | Тохиромжтой хэрэглээ |
| :--- | :--- | :--- | :--- | :--- |
| **Server-Sent Events (SSE)** | Сервер → Клиент | HTTP/2 & HTTP/3 | Төрөлхийн (`Last-Event-ID`) | AI token streaming, шууд мэдэгдэл, статус болон үнийн урсгал |
| **WebSockets** | Хоёр чиглэлт (Full-Duplex) | `ws://` / `wss://` (TCP Upgrade) | Гараар backoff + heartbeat | Чат өрөө, олон тоглогчтой тоглоом, хамтын самбар |
| **WebTransport** | Хоёр чиглэлт (Streams + Datagrams) | HTTP/3 QUIC (`UDP`) | Апп удирдана | Бага хоцрогдолтой тоглоомын сүлжээ, шууд медиа дамжуулалт |
| **HTTP Chunked Stream** | Сервер → Клиент | `Transfer-Encoding: chunked` | Хүсэлт тус бүрээр | NDJSON бөөн экспорт, React Server Component (RSC) урсгал |

### 2. Заавал мөрдөх хамгаалалтын дүрэм (Hard Guardrails)
- **Reverse Proxy Buffering унтраах**: NGINX, Cloudflare, AWS ALB зэрэг прокси нь chunk-ийг саатуулахгүйн тулд SSE хариу бүрд `X-Accel-Buffering: no` болон `Cache-Control: no-cache, no-transform` толгойг заавал тавина.
- **Keep-Alive Heartbeat (`15-25s`)**: Прокси 60–100 секундийн дараа сул холболтыг таслахаас сэргийлж 15–25 секунд тутамд `event: ping` илгээж, `stream.onAbort()` / `finally` дотор `setInterval`-ийг заавал цэвэрлэнэ.
- **`Last-Event-ID` Cursor Replay**: Найдвартай SSE үйл явдлуудад дараалсан `id:` оноож, клиент дахин холбогдоход `Last-Event-ID` толгойгоор орхигдсон өгөгдлийг Redis Streams-ээс нөхөн дамжуулна.
- **WebSocket DoS ба Ачааллын хяналт**: Орох фрэймийн хэмжээг (`maxPayloadLength`) хязгаарлаж, сокет бүрд token-bucket хурдны хязгаарлагч (`SocketRateLimiter`: жишээ нь `capacity = 30`, `refillPerSecond = 10`) тавина.
- **Олон сервер хоорондын синк ба Backpressure**: Хэвтээ өргөтгөл (multi-replica) дээр Redis Pub/Sub эсвэл Durable Objects ашиглан өрөөний мэдээллийг түгээх ба их хэмжээний өгөгдөлд `TransformStream` дээр хязгаарлагдмал `highWaterMark` тавьж серверийн RAM дүүрэхээс хамгаална.

### 3. Хэрэгжүүлэлтийн гол загварууд
- **Hono SSE Server (`streamSSE`)**: `X-Tenant-Id` шалгаад, missed events replay хийн, 15s тутам heartbeat илгээнэ.
- **POST SSE Browser Client (`streamPostSSE`)**: Энгийн `EventSource` нь зөвхөн `GET` дэмждэг тул `Authorization` толгой болон JSON `body` илгээх LLM чат урсгалд `fetch()` + `response.body.pipeThrough(new TextDecoderStream()).getReader()` ашиглан `\n\n` заагаар фрэйм задлан уншина.
- **Cloudflare Durable Objects Hibernation**: `ws.serializeAttachment()` болон `this.state.acceptWebSocket(ws, tags)` ашиглан идэвхгүй үед санах ой зарцуулалгүй сая сая WebSocket холболтыг барьж, `webSocketMessage()` үед сэрээн `getWebSockets(tag)`-аар дамжуулна.

### 4. Шалгах хуудас (Verification Checklist)
- [ ] SSE endpoint-ууд `X-Accel-Buffering: no` болон `Cache-Control: no-cache, no-transform` толгойтой байх.
- [ ] Сул холболтууд 15–25 секунд тутамд `: ping` эсвэл `event: ping` илгээдэг байх.
- [ ] Дахин холбогдож буй клиент `Last-Event-ID` дамжуулж өгөгдөл алдахгүй сэргээдэг байх.
- [ ] WebSocket сервер нь `maxPayloadLength` болон сокет бүрийн rate-limit-ийг хэрэгжүүлсэн байх.
- [ ] Олон инстанцтай WebSocket нь Redis Streams/Pub-Sub эсвэл Cloudflare Durable Objects-аар синк хийдэг байх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шууд мэдэгдлийн урсгал, санхүүгийн захиалгын самбар, телеметрийн хяналт, LLM-ийн `<think>` болон токен дамжуулалт, эсвэл хоёр чиглэлт чат, хамтын засварлагч бүтээх үед.
- **Хэрэгжүүлэх зөвлөмж**: Нэг чиглэлтэй өгөгдөл болон AI streaming дээр WebSocket-оос илүү энгийн, HTTP/2-3 дээр сайн ажилладаг SSE-г тэргүүнд сонго; харин өндөр давтамжтай хоёр чиглэлт харилцаанд WebSockets эсвэл Durable Objects ашигла. CLI: `vibes skill exec sse-websocket-streaming-expert <audit|eval|verify|generate|blueprint>`.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[JS Backend Expert]]
- [[Vercel AI SDK Expert]]
- [[Realtime Collaboration Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\sse-websocket-streaming-expert\SKILL.md`
