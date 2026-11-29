---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/agentic-m2m-settlement)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Agentic M2M Settlement

## Гол санаа
**Agentic M2M Settlement** нь олон агентын сүрэгт нэг агент нөгөө мэргэшсэн агентад (жишээ нь red teaming, формаль баталгаажуулалт, өгөгдөл цуглуулалт) даалгавар хөлслөн гүйцэтгүүлэхэд хүний гар оролцоогүйгээр найдвартай төлбөр тооцоо хийдэг үйлдвэрлэлийн **A2A (Agent-to-Agent)** болон **A2I (Agent-to-Infrastructure)** санхүүгийн протокол юм. Энэ нь **Dual-Rail Clearing** (Фиат + Стейблкойн), **Critic-Validated Milestone Escrow** болон **FinOps Killswitches**-ийг хослуулснаар хяналтгүй төсөв шатаах болон давхар зарцуулалтаас (*double-spend*) бүрэн сэргийлдэг.

## Дэлгэрэнгүй

### 1. Dual-Rail Clearing Архитектур
Swarm Director Treasury нь даалгаврын төрөл, дүнгээс хамааран хоёр төлбөрийн замаар тооцоог гүйцэтгэнэ:

| Төлбөрийн зам (Rail) | Технологи ба Стандарт | Криптограф ба Хамгаалалт |
| :--- | :--- | :--- |
| **1. Fiat Rail** | **Bank Indonesia SNAP BI** & **DOKU Payment Gateway** (динамик QRIS, Virtual Account: BCA, Mandiri, BRI, BNI) | 1-р шат: `RSA-SHA256`-аар гарын үсэг зурсан B2B access token (`/v1.0/access-token/b2b`); 2-р шат: `HTTPMethod:EndpointUrl:AccessToken:SHA256(MinifiedBody):X-TIMESTAMP` дээр суурилсан `HMAC-SHA512` үйлчилгээний гарын үсэг; 3-р шат: атомик idempotency |
| **2. Stablecoin Micro-Rail** | **USDC** via **Base / Arbitrum (ERC-4337 Smart Accounts)** + Paymaster | Цагийн хязгаартай *session key*, хурдны хязгаар (*velocity cap*, ж.нь 2 цагийн цонхонд гүйлгээ тус бүр макс `$0.25`), зөвшөөрөгдсөн хаягийн жагсаалт (*allowlist*), **HTTP 402 / `x402-v1`** сорил-хариу протокол |

### 2. HTTP 402 & `x402` Автоном Төлбөрийн Урсгал
Агент төлбөртэй API руу хүсэлт илгээхэд:
1. Сервер `402 Payment Required` ба Base64 кодлогдсон `X-Payment-Required` (`network`, `tokenAddress`, `recipientAddress`, `amountMinor`, `challengeNonce`, `expiresAt`) толгой буцаана.
2. Клиент агент `amountMinor <= maxVelocityMinorPerTx` эсэхийг шалгаж, түр session key-ээр гарын үсэг зурна.
3. `Authorization: x402 <base64_proof>` толгойтойгоор хүсэлтийг давтан илгээж баталгаажуулна.

### 3. FinOps-ийн 4 Хатуу Хаалга ба Escrow Механизм
1. **Hard Spend Envelopes**: Хуваарилсан дээд хязгаараас (`maxBudgetCents`) хэтэрсэн нэхэмжлэлийг escrow-д орохоос өмнө шууд татгалзана.
2. **Cryptographic AP2AP Invoicing**: Ажил гүйцэтгэгч агент нэхэмжлэлийг өвөрмөц `UUIDv7` nonce болон `HMAC-SHA512` гарын үсгээр баталгаажуулна.
3. **Critic Milestone Escrow (`>= 0.85`)**: Санхүүжилт `PENDING` төлөвт түгжигдэх ба бие даасан **Critic Agent** үр дүнгийн чанарыг `criticQualityScore >= 0.85` гэж үнэлсэн үед л `RELEASED` болж шилжинэ; эсрэг тохиолдолд `REFUNDED` болж treasury рүү буцна.
4. **PostgreSQL Row Locks & Idempotency**: Бүх баланс шинэчлэлт `finalize_m2m_escrow()` PL/pgSQL функц дотор `SELECT ... FOR UPDATE` мөрийн түгжээ болон `m2m_idempotency_records` (`external_id` primary key) хүснэгтээр атомик байдлаар хийгдэнэ.

### 4. Хатуу Инвариантууд (Hard Guardrails)
- **Zero Float Currency Arithmetic**: Бүх мөнгөн дүн, шимтгэл, үлдэгдэл тооцоололд `float` ашиглахыг хориглож, зөвхөн бүхэл бага нэгж (`bigint` / `BIGINT` / `NUMERIC(20, 0)`) ашиглана.
- **Session Key Bounds**: M2M гүйлгээ бүр `maxVelocityMinorPerTx`, `dailyCapMinor`, болон `expiresAt` хязгаартай түр түлхүүрээр гүйцэтгэгдэнэ.
- **Аюулгүй байдал ба Чанар**: 0 OWASP Top 10 цоорхой, 0 hardcoded нууц үг, домэйн логикт `>= 90%` branch test coverage, Anti-Slop зөрчилгүй (`node scripts/check-anti-slop.js --strict`).
- **CLI / MCP**: `vibes skill exec agentic-m2m-settlement <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_critic_validate`, `vibes_self_heal`, `vibes_eval_sandbox`, `vibes_verify_invariants`.

## Практикт хэрэглэх нь
- Олон агентын системд нэг агент гаднын эсвэл үе тэнгийн агент, төлбөртэй MCP хэрэгсэл, өгөгдлийн эх сурвалжаас үйлчилгээ худалдан авч төлбөр тооцоо хийх үед.
- Төлбөртэй вэб/API үйлчилгээг агентуудад зориулан **HTTP 402 (`x402`)** микро-төлбөр эсвэл **DOKU SNAP BI** (QRIS/VA) фиат сувгаар холбох үед.
- Агентын хийсэн ажлыг хөндлөнгийн Critic/QA агент баталгаажуулсны дараа л санхүүжилтийг чөлөөлдөг (*milestone escrow*) найдвартай бичил эдийн засаг барих үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Agentic Micro-Economy Architect]]
- [[DOKU Payment Gateway]]
- [[Double-Entry Ledger FinTech Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\agentic-m2m-settlement\SKILL.md`
