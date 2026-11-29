---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/chatbot-messaging-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Chatbot Messaging Expert

## Гол санаа
**Chatbot Messaging Expert** нь **WhatsApp Business Cloud API**, **Telegram Bot API (`grammY`)**, **Discord.js v14**, **Slack Bolt (`Block Kit`)**, болон **LINE Messaging API** зэрэг байгууллагын мессежийн платформууд дээр найдвартай, өргөтгөх боломжтой харилцан ярианы бот болон AI агент систем бүтээх архитектур юм. Энэхүү протокол нь платформуудын хатуу timeout хязгаарлалт (<3 секунд), криптограф webhook баталгаажуулалт, идэвхтэй UI бүрэлдэхүүн (товч, list, modal, inline keyboard), мөн дахин оролдлогоос үүдэх давхардлыг арилгах idempotent боловсруулалтыг стандарт болгон тогтоодог.

## Дэлгэрэнгүй

### 1. Платформуудын харьцуулсан матриц (Platform Quick Reference Matrix)
| Платформ | Протокол | Нэвтрэлт (Auth) | Үндсэн мессежийн төрлүүд | Webhook баталгаажуулалт |
| :--- | :--- | :--- | :--- | :--- |
| **WhatsApp Business** | REST (Meta Cloud API) | System User Token | Text, Interactive Buttons, Lists, Templates | `hub.verify_token` + `hub.challenge` (GET) & `x-hub-signature-256` (POST) |
| **Telegram** | REST (Bot API / grammY) | Bot Token | Text, Photos, Inline Keyboards, Web Apps | Secret token header (`setWebhook`) |
| **Slack** | Events API / Sockets | Bot Token + Signing Secret | Block Kit, Modals, Slash Commands | HMAC-SHA256 (`x-slack-signature`: `v0=...`) |
| **Discord** | Gateway (WebSockets) + REST | Bot Token | Embeds, Select Menus, Slash Commands | Ed25519 signature verification |

### 2. Мессеж боловсруулах каноник загварууд (Canonical Patterns)

**WhatsApp Business Cloud API (Hono / TypeScript) — 3 секундээс дотогш хариулж AI-г асинхрон ажиллуулах:**
```typescript
app.get('/webhook/whatsapp', (c) => {
  const mode = c.req.query('hub.mode');
  const token = c.req.query('hub.verify_token');
  const challenge = c.req.query('hub.challenge');
  if (mode === 'subscribe' && token === process.env.WHATSAPP_VERIFY_TOKEN) {
    return c.text(challenge!, 200);
  }
  return c.text('Forbidden', 403);
});

app.post('/webhook/whatsapp', async (c) => {
  const payload = await c.req.json();
  const message = payload.entry?.[0]?.changes?.[0]?.value?.messages?.[0];
  if (message?.type === 'text') {
    // WhatsApp <3s HTTP 200 шаарддаг тул AI боловсруулалтыг background руу шилжүүлнэ
    c.executionCtx?.waitUntil(handleIncomingWhatsAppMessage(message.from, message.text.body));
  }
  return c.json({ status: 'ok' }, 200);
});
```

**Telegram (`grammY`) ба Slack Bolt:**
- **Telegram (`grammY`)**: `InlineKeyboard().text(...).row().url(...)` ашиглан товч болон Web App холбоос үүсгэж, `bot.callbackQuery(...)` дотор `ctx.answerCallbackQuery()` дуудна.
- **Slack Bolt**: `slackApp.command('/command', async ({ command, ack, respond }) => { await ack(); ... })` бүтцээр 3 секундийн дотор заавал `ack()` илгээж, дараа нь `Block Kit` хариу буцаана.

### 3. Дөрвөн хатуу инвариант (Hard Guardrails)
1. **Immediate Webhook Acknowledgment (< 3s Platform Timeout)**:
   - WhatsApp, Slack, Telegram webhook endpoint-үүд ирсэн хүсэлтийг `< 3 секунд`-ийн дотор (`P95 < 800ms`) HTTP 200 эсвэл `ack()`-аар баталгаажуулж, LLM боловсруулалтыг BullMQ/Temporal эсвэл `waitUntil` зэрэг асинхрон дараалалд шилжүүлнэ. Синхрон LLM дуудалтаар webhook хаахыг хатуу хориглоно.
2. **Mandatory Cryptographic Webhook Signature Verification**:
   - Payload боловсруулахаас өмнө заавал криптограф гарын үсэг шалгана (`x-hub-signature-256` HMAC-SHA256, Slack `x-slack-signature` v0, Telegram secret token). Баталгаажаагүй хүсэлтийг боловсруулахыг хориглоно.
3. **Bounded Session TTL**:
   - Redis эсвэл санах ойд хадгалах харилцан ярианы төлөвт заавал `TTL <= 24 hours` хязгаар тавина.
4. **Idempotent Inbound Message Deduplication**:
   - Платформ webhook дахин илгээх үед давхар хариу өгөхөөс сэргийлж `message.id`, `update_id`, эсвэл `event_id`-г deduplication кэшээр заавал шалгана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - WhatsApp Business дээр харилцагчийн үйлчилгээ эсвэл гүйлгээний мэдэгдлийн бот хийх үед.
  - Telegram дээр inline товчтой, Web App холболттой автомат бот, эсвэл Discord/Slack дээр slash command болон интерактив modal хөгжүүлэх үед.
- **Практик зөвлөмж**:
  - Найдвартай дараалал болон anti-spam хамгаалалтад `async-queue-temporal-expert` ба `rate-limit-abuse-prevention`-ийг, AI хариулт болон RAG-д `ai-llm-integration-expert`-ийг холбон ашигла (`vibes skill exec chatbot-messaging-expert <audit|eval|verify|generate|blueprint>`).
  - Webhook хөгжүүлэлтийн эхний өдрөөс эхлэн idempotency шалгалт болон signature verification middleware-ийг заавал суулга.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[AI LLM Integration Expert]]
- [[Async Queue Temporal Expert]]
- [[Rate Limit Abuse Prevention]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\chatbot-messaging-expert\SKILL.md`
