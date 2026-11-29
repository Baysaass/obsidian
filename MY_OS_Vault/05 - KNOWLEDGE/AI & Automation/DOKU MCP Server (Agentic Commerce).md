---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/doku-mcp-server)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# DOKU MCP Server (Agentic Commerce)

## Гол санаа
DOKU MCP Server нь **Model Context Protocol (MCP v1.x)** стандартын дагуу DOKU Payment Gateway болон SNAP BI API-уудыг AI агентуудад (Claude Desktop, Antigravity, Cursor, n8n, LangChain) аюулгүйгээр холбодог гүүр юм. Ингэснээр AI агентууд зөвхөн ярилцаад зогсохгүй төлбөрийн линк (DOKU Checkout) үүсгэх, банкны Virtual Account дугаар гаргах, динамик QRIS код бэлтгэх, болон захиалгын төлөвийг бодит цагаар шалгах зэрэг **Agentic Commerce** үйлдлүүдийг бие даан гүйцэтгэх боломжтой болдог. Түлхүүр болон нууц өгөгдөл (`DOKU_SECRET_KEY`) хэзээ ч LLM-ийн payload эсвэл логт ил гарахгүй бөгөөд бүх хүсэлт HMAC-SHA256 гарын үсэг ба хатуу JSON Schema баталгаажуулалтаар хамгаалагддаг.

## Дэлгэрэнгүй

### 1. Үндсэн MCP Tool-үүд (`Key Capabilities & Tools`)

| MCP Tool нэр | Үүрэг болон Endpoint | Гол оролтын параметрүүд |
|---|---|---|
| `create_checkout_payment` | Бүх төлбөрийн арга (VA, CC, QRIS, E-Wallet) дэмжих DOKU Checkout URL үүсгэнэ (`/checkout/v1/payment`) | `amount`, `invoice_number`, `customer_name`, `customer_email`, `customer_phone`, `callback_url`, `payment_method_types`, `payment_due_date` |
| `check_transaction_status` | Бодит цагийн захиалга ба гүйлгээний төлөв шалгана (`/orders/v1/status/{invoice_number}`) | `invoice_number` |
| `create_virtual_account` | Direct SNAP BI API ашиглан банкны Virtual Account дугаар үүсгэнэ | `bank_code`, `amount`, `invoice_number`, `customer_name` |
| `create_qris_payment` | Шууд хэтэвчээр төлөх динамик QRIS код/зураг үүсгэнэ | `amount`, `invoice_number`, `store_name` |

### 2. Клиентийн тохиргоо (`Client Configuration`)
Орчны хувьсагчаар `DOKU_CLIENT_ID`, `DOKU_SECRET_KEY`, болон `DOKU_IS_PRODUCTION` (`"false"` үед `https://api-sandbox.doku.com`, `"true"` үед `https://api.doku.com`) утгыг дамжуулна:
- **Antigravity / Gemini**: Global `~/.gemini/config/mcp.json` (Windows: `%USERPROFILE%\.gemini\config\mcp.json`) эсвэл Workspace `.agents/mcp.json` дотор `mcpServers.doku-payment` блокоор бүртгэнэ.
- **Claude Desktop**: Windows дээр `%APPDATA%\Claude\claude_desktop_config.json`, macOS дээр `~/Library/Application Support/Claude/claude_desktop_config.json` файлд ижил `stdio` серверээр холбоно.

### 3. TypeScript MCP сервер болон DOKU гарын үсэг (`Non-Snap Headers`)
`@modelcontextprotocol/sdk`-ийн `Server` болон `StdioServerTransport` ашиглан TypeScript MCP сервер бичихдээ DOKU-ийн хүсэлт бүрд криптограф гарын үсэг үүсгэнэ:
1. `Request-Id` (`crypto.randomUUID()`) болон `Request-Timestamp` (ISO UTC секунд хүртэлх формат) бэлтгэнэ.
2. Хэрэв body payload байвал SHA-256 hash-ийг base64 болгон `Digest` header-т нэмнэ.
3. `Client-Id`, `Request-Id`, `Request-Timestamp`, `Request-Target` (болон `Digest`) мөрүүдийг `\n`-ээр холбож `SECRET_KEY`-ээр `HMAC-SHA256` гарын үсэг (`HMACSHA256=...`) үүсгэн `Signature` header-т илгээнэ.

### 4. Аюулгүй байдал ба NFR шаардлага
- **Schema баталгаажуулалт**: DOKU gateway руу сүлжээний хүсэлт илгээхээс өмнө бүх tool аргументыг хатуу JSON Schema гэрээгээр шалгана.
- **Zero Secret Exposure**: Tool payload, алдааны мэдэгдэл болон лог дотор plaintext түлхүүр `0` байх ёстой.
- **Дотоод хоцрогдол (Latency)**: MCP tool routing болон serialization хугацаа `≤ 250 ms` (upstream DOKU сүлжээний хугацааг тооцохгүй).
- **Протокол нийцэл**: MCP v1.x спецификацид 100% нийцсэн, OWASP Top 10 эрсдэлгүй байх.

## Практикт хэрэглэх нь
- Claude Desktop, Antigravity, эсвэл Cursor орчинд DOKU MCP серверийг холбож төлбөр үүсгэх/шалгах үед.
- AI Agentic Commerce буюу хэрэглэгчийн чат ярианы дундаас автоматаар Checkout линк, Virtual Account, эсвэл QRIS гаргах урсгал бүтээх үед.
- TypeScript эсвэл Python дээр DOKU Checkout болон SNAP BI API-г ороосон (wrapper) тусгай MCP сервер хөгжүүлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[DOKU Payment Gateway]]
- [[MCP Server Architect]]
- [[Agentic M2M Settlement]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\doku-mcp-server\SKILL.md`
