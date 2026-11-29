---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/double-entry-ledger-fintech-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Double Entry Ledger Fintech Expert

## Гол санаа
Санхүүгийн системд мөнгийг `users.balance = users.balance - 100` гэх мэт хувьсдаг (mutable) баганаар хөтлөх нь алдаа, аудитын мөргүй байдал, болон зэрэгцээ урсгалын давхар зарцуулалтад (double-spend) хүргэдэг. **Immutable Double-Entry Accounting Ledger** архитектур нь зөвхөн нэмэлт бичилт хийдэг (**append-only**) журналууд, тэг нийлбэртэй тэнцвэртэй бичилт ($\sum \text{Debits} = \sum \text{Credits}$), хоёр шатлалт барьцаалах/баталгаажуулах төлөв (**two-phase pending/posted escrow holds**), болон `BIGINT` бүхэл тоон тооцоолол дээр суурилдаг. Өндөр ачаалалтай системд **TigerBeetle** болон өдөр тутмын төлбөрийн гарцын тулгалт (**reconciliation**) нь мөнгөний бүрэн бүтэн байдлыг математикийн түвшинд баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Үндсэн 4 инвариант (Core Ledger Invariants)

| Инвариант | Математик / Архитектурын дүрэм | Хэрэгжүүлэх механизм |
| :--- | :--- | :--- |
| **I-01: Zero-Sum Conservation** | Гүйлгээ бүр дор хаяж $\ge 2$ бичилттэй (posting) байх ба валют бүр дээр $\sum \text{debits} - \sum \text{credits} = 0$ байна. | Өгөгдлийн сангийн trigger + аппликейшны транзакци шалгалт |
| **I-02: Strict Immutability** | `ledger_journals` болон `ledger_postings` нь зөвхөн `INSERT` хийдэг (append-only). Залруулга, буцаалтыг сөрөг/нөхөх (compensating reversal) журналаар хийнэ. | PostgreSQL `BEFORE UPDATE OR DELETE` trigger (алдаа шидэх) |
| **I-03: Integer Minor Units** | Бүх мөнгөн дүнг хамгийн бага нэгжээр (IDR sen/rupiah, USD cents) `BIGINT` хэлбэрээр хадгална. `FLOAT`/`DOUBLE`/JS `number` бутархай тоог хориглоно. | `BIGINT NOT NULL CHECK (amount_minor > 0)` |
| **I-04: Canonical Lock Ordering** | AB-BA deadlock үүсгэхгүйн тулд нөлөөлөгдөх данснуудыг UUID өсөх дарааллаар түгжинэ. | `ORDER BY id ASC FOR UPDATE` эрэмбэлсэн түгжилт |

### 2. PostgreSQL Immutable Ledger схем ба Trigger
- **`ledger_accounts`**: `id`, `tenant_id`, `code`, `normal_balance` (`DEBIT`/`CREDIT`), `currency`, `posted_balance_minor` (`BIGINT`), `pending_hold_minor` (`BIGINT`). Боломжит үлдэгдэл: `posted_balance_minor - pending_hold_minor`.
- **`ledger_journals`**: Давхардлаас сэргийлэх цор ганц `idempotency_key VARCHAR(128) UNIQUE NOT NULL`, `reference_type`, `reference_id`.
- **`ledger_postings`**: `journal_id`, `account_id`, `direction` (`DEBIT`/`CREDIT`), `amount_minor` (`> 0`). Гадаад түлхүүр дээр `ON DELETE RESTRICT` тавина.
- **Хамгаалалтын Trigger ба RLS**:
  - `forbid_ledger_mutation()` функцээр `ledger_journals` болон `ledger_postings` дээр `BEFORE UPDATE OR DELETE` үйлдлийг бүрэн хориглоно.
  - Multi-tenant тусгаарлалтад `ENABLE ROW LEVEL SECURITY` болон `tenant_id = current_setting('app.current_tenant_id', true)::uuid` бодлого идэвхжүүлнэ.

### 3. Deadlock-гүй бичилт ба Two-Phase Escrow (TigerBeetle)
- **Тэнцвэр шалгах (`validateBalancedJournal`)**: `postings.length >= 2`, мөр бүрийн `amountMinor > 0n`, мөн `totalDebits === totalCredits` эсэхийг commit хийхийн өмнө шалгана.
- **Түгжих дараалал (`getCanonicalLockOrder`)**: Оролцох `accountId`-уудыг давхардалгүй болгож лексикографик өсөх дарааллаар эрэмбэлж (`ORDER BY id ASC FOR UPDATE`) түгжинэ.
- **Two-Phase Settlement (`PENDING` $\rightarrow$ `POSTED` эсвэл `VOID`)**:
  1. *Authorization Hold*: `flags.pending = true`, `timeoutSeconds` зааж мөнгийг эскроу данс руу түр барьцаална.
  2. *Capture*: `flags.postPendingTransfer = true`, `pendingId` зааж баталгаажуулна.
  3. *Void*: `flags.voidPendingTransfer = true`, `pendingId` зааж барьцааг чөлөөлнө.

### 4. Гадаад гарцын тулгалт (Daily Reconciliation Engine)
- Өдөр бүр гадаад төлбөрийн гарцын (DOKU, Stripe, Xendit) тайланг дотоод `ledger_journals`-тай `referenceId`-аар тулгаж дараах 3 зөрүүг илрүүлнэ:
  - `MISSING_IN_LEDGER`: Гарц дээр төлөгдсөн ч дотоод бүртгэлд ороогүй (алдагдсан webhook).
  - `AMOUNT_MISMATCH`: Дүн эсвэл валют зөрүүтэй.
  - `MISSING_IN_GATEWAY`: Дотоод бүртгэлд бичигдсэн ч гарцын тайланд байхгүй.

### 5. Хатуу хязгаарлалтууд (Hard Guardrails)
- Хэрэглэгчийн өглөгийн данс (customer liability accounts) дээр `posted_balance_minor - pending_hold_minor >= 0` хязгаарлалт шалгана.
- Webhook давтан ирэхэд давхар орлого бичихгүйн тулд `ledger_journals.idempotency_key` заавал шаардана.

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Дижитал хэтэвч (digital wallet), marketplace эскроу, хуваасан төлбөр (split payout), M2M агентын тооцооны систем барих, эсвэл төлбөрийн гарцын webhook-ийг аудит хийх боломжтой санхүүгийн бүртгэлд хөрвүүлэх үед.
- **Хэрэгжүүлэх дараалал**:
  1. `0.1 + 0.2 !== 0.3` алдаанаас сэргийлж бүх санхүүгийн кодод `bigint` болон PostgreSQL `BIGINT` ашиглана.
  2. Append-only хүснэгт + `BEFORE UPDATE OR DELETE` trigger + `ORDER BY id ASC FOR UPDATE` түгжилтийг суурь давхаргад суулгана.
  3. Гадаад шилжүүлгийн өмнө заавал two-phase `PENDING` hold үүсгэж, webhook ирэхэд `capture` эсвэл `void` хийнэ.
  4. Өдөр тутмын `reconcileSettlementBatch` ажлаар гарцын тайлантай тулгалт хийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Business & Marketing/DOKU Payment Gateway & SNAP BI]]
- [[05 - KNOWLEDGE/Software Engineering/Domain Driven Design Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\double-entry-ledger-fintech-expert\SKILL.md`
