---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/conversations)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Conversations

## Гол санаа
Conversations (`ConversationService`) нь дотоод Antigravity language server-ийн ил гаргадаг Connect HTTP+JSON протокол дээр суурилсан API бөгөөд скрипт, плагин болон автоматжуулалтаар орон нутгийн харилцан яриаг (conversations) үүсгэх, жагсаах, унших, засах, бүлэглэх, устгах боломжийг олгодог. Энэ нь subagent дуудах зориулалттай бус (үүнд `invoke_subagent` ба `send_message` ашиглана), харин хэрэглэгчийн болон автоматжуулалтын ярианы сан (transcript, annotations, run state)-г программчлан удирдахад зориулагдсан.

## Дэлгэрэнгүй

### 1. Холболт ба Баталгаажуулалт (Calling `ConversationService`)
Shell команд дотор серверийн хаяг болон CSRF токен орчны хувьсагчаар дамжина:
- **Endpoint бүтэц**: `POST http://$ANTIGRAVITY_LS_ADDRESS/product.v1.ConversationService/<Method>`
- **Заавал оруулах толгойнууд (Headers)**:
  - `Content-Type: application/json`
  - `Connect-Protocol-Version: 1`
  - `x-antigravity-csrf-token: $ANTIGRAVITY_CSRF_TOKEN`
- **Орчны хувьсагчууд**:
  - `ANTIGRAVITY_LS_ADDRESS`: `host:port` (схемгүй)
  - `ANTIGRAVITY_CSRF_TOKEN`: CSRF хамгаалалтын токен
  - `ANTIGRAVITY_CONVERSATION_ID`: Дуудаж буй одоогийн ярианы ID
  - `ANTIGRAVITY_PROJECT_ID`: Төслийн ID (хэрэглэж буй бол)
- **Sandbox хязгаарлалт**: Хэрэв терминал sandbox холболтыг хаавал (`"Port ... not allowed for HTTP"` эсвэл HTTP 403), зөвхөн тухайн командыг sandbox-оос гадна (хэрэглэгчийн зөвшөөрөлтэйгөөр) дахин ажиллуулна.

### 2. Гол Методууд (Methods)

| Метод | Үүрэг | Гол оролтын талбарууд | Анхаарах зүйл |
| :--- | :--- | :--- | :--- |
| **`CreateConversation`** | Шинэ яриа үүсгэх (хүсвэл анхны prompt-той) | `projectId`, `environmentId`, `title`, `tags`, `model` (`"flash_lite"`, `"flash"`, `"pro"`), `prompt` | `prompt` хоосон бол idle төлөвт үүснэ |
| **`ListConversations`** | Яриануудыг сүүлд өөрчлөгдсөнөөр жагсаах | `pageSize` (default 20, max 100), `pageToken`, `projectId`, `parentConversationId`, `tags`, `includeArchived` | Archived ба child яриа анхдагчаар харагдахгүй |
| **`GetConversation`** | Нэг ярианы metadata, annotations, run state унших | `conversationId` | `id`, `metadata`, `annotations`, `state` буцаана |
| **`UpdateConversation`** | Хэрэглэгчийн тэмдэглэгээ (`annotations`) шинэчлэх | `conversationId`, `annotations` (`title`, `archived`, `pinned`, `starred`, `tags`, `conversationGroupId`) | Заагаагүй талбарууд хэвээр үлдэнэ |
| **`DeleteConversation`** | Яриа болон бүх агуулгыг бүрмөсөн устгах | `conversationId` | Буцаах боломжгүй; нуух бол `archived: true` ашиглана |

### 3. CLI Жишээ Загварууд (Canonical `curl` Patterns)

**Шинэ яриа үүсгэх (`CreateConversation`):**
```bash
curl -sS -X POST \
  "http://$ANTIGRAVITY_LS_ADDRESS/product.v1.ConversationService/CreateConversation" \
  -H "Content-Type: application/json" \
  -H "Connect-Protocol-Version: 1" \
  -H "x-antigravity-csrf-token: $ANTIGRAVITY_CSRF_TOKEN" \
  -d '{
    "title": "Nightly test triage",
    "model": "flash",
    "tags": ["automation"],
    "prompt": [{"text": "Run the test suite and summarize any failures."}]
  }'
```

**Яриа шинэчлэх (`UpdateConversation`):**
```bash
curl -sS -X POST \
  "http://$ANTIGRAVITY_LS_ADDRESS/product.v1.ConversationService/UpdateConversation" \
  -H "Content-Type: application/json" \
  -H "Connect-Protocol-Version: 1" \
  -H "x-antigravity-csrf-token: $ANTIGRAVITY_CSRF_TOKEN" \
  -d '{
    "conversationId": "<conversation-id>",
    "annotations": {"title": "Auth refactor", "pinned": true}
  }'
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Хэрэглэгч одоогийн болон өмнөх яриануудаа жагсаах, нэр солих, pin/star дарах, tag өгөх, архивлах, устгах, эсвэл гаднын скрипт/автоматжуулалтаас шинэ яриа эхлүүлэх хүсэлт гаргахад ашиглана.
- **Хэзээ ашиглахгүй**: Идэвхтэй эргэлт (turn) дотор дэд агент (subagent) үүсгэж даалгавар өгөхдөө `ConversationService`-г биш, харин `invoke_subagent` болон `send_message` хэрэгслийг ашиглана.
- **Аюулгүй байдлын зөвлөмж**: Өгөгдөл алдахаас сэргийлж шууд `DeleteConversation` дуудахын оронд боломжтой бол `UpdateConversation` ашиглан `"archived": true` болгохыг илүүд үзнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Multi-Agent Orchestration]]
- [[Session Memory Manager]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\conversations\SKILL.md`
