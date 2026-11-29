---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/compliance-gdpr-privacy-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Compliance GDPR Privacy Expert

## Гол санаа
Compliance GDPR Privacy Expert нь **GDPR (Европын Холбоо)**, **CCPA/CPRA (Калифорни)**, болон **UU PDP No. 27/2022 (Индонез)** зэрэг хувийн мэдээллийн хамгаалалтын хууль тогтоомжийг продакшн системд **privacy-by-design** зарчмаар хэрэгжүүлэх инженерийн стандарт юм. Энэхүү арга нь татвар, санхүүгийн давхар бичилттэй дэвтрийг (**immutable financial ledgers**) устгалгүйгээр *"Мартагдах эрх"* (**Right to be Forgotten**)-ийг хэрэгжүүлэх **Crypto-Shredding + PII Tombstoning**, мөн хайлт хийх боломжтой шифрлэгдсэн өгөгдлийн **AES-256-GCM + HMAC-SHA256 Blind Index** загваруудыг тодорхойлдог. Түүнчлэн гуравдагч талын tracker-ийг зөвшөөрөл өгтөл хаах **Default-Deny Consent Gate**, лог дахь PII-г автоматаар нуух, мөн бүх апп дээр **Legal & Privacy Trio** маршрутуудыг заавал байлгах шаардлагыг мөрдүүлнэ.

## Дэлгэрэнгүй

### 1. Зохицуулалтын хяналтын матриц (Regulatory Privacy Controls Matrix)
| Хууль зүйн шаардлага | Буруу хандлага (Хууль зөрчсөн / Эрсдэлтэй) | Орчин үеийн инженерийн загвар (2026) |
|---|---|---|
| **Right to Erasure (Art. 17 GDPR / Pasal 43 UU PDP)** | `DELETE FROM users CASCADE` (татварын нэхэмжлэх, дэвтрийн бүрэн бүтэн байдлыг устгана) | **Crypto-Shredding + PII Tombstoning**: Хэрэглэгчийн PII баганыг арчиж, тухайн хэрэглэгчийн DEK түлхүүрийг устган, санхүүгийн дүнг хэвээр үлдээнэ |
| **Хайлттай шифрлэгдсэн PII (NIK / SSN / Email)** | `WHERE nik = $1` ажиллуулахын тулд энгийн текстээр хадгалах | **AES-256-GCM Ciphertext + HMAC-SHA256 Blind Index** (`nik_bidx`) |
| **Analytics & Marketing Tracking** | Зөвшөөрлийн баннер дарахаас өмнө tracker ачаалах | **Default-Deny Consent Gate**: `policy_version` бүхий opt-in баталгаажтал гуравдагч талын скриптийг блоклох |
| **Observability & Error Logs** | `req.body` эсвэл `user` объектийг stdout/Sentry руу шууд бичих | **Path-Based Structured Redaction** (`pino` `redact` → `[REDACTED_PII]`) |

### 2. Crypto-Shredding ба PII Tombstoning загвар
Хэрэглэгч устгуулах хүсэлт гаргахад нэг транзакц дотор дараах 4 алхмыг гүйцэтгэнэ:
1. Хэрэглэгчийн бичлэгийн `name`, `email` (`erased-${pseudoHash}@anonymized.invalid`), `phone_number`, `national_id_ciphertext`, `national_id_bidx`, `billing_address`, `ip_address` (`0.0.0.0`) талбаруудыг аноним болгож, `is_anonymized = TRUE` тэмдэглэнэ (гадаад түлхүүрийн холбоос эвдрэхгүй).
2. `subject_encryption_keys` хүснэгтээс хэрэглэгчийн түлхүүрийг устгана (**Crypto-Shredding** — хуучин нөөц хуулбар дахь өгөгдөл ч уншигдах боломжгүй болно).
3. `user_sessions`, `oauth_accounts`, WebAuthn эрхийг цуцална.
4. `privacy_audit_logs` руу зөвхөн `HMAC-SHA256` (`pepperSecret` ≥ 32 тэмдэгт) псевдо-ID (`pseudoHash`) бүхий аудит бичлэг үлдээнэ.

### 3. Хайлттай шифрлэлт (AES-256-GCM + Keyed HMAC-SHA256 Blind Index)
- **Хэвийнжүүлэлт**: `rawValue.trim().toLowerCase().replace(/[\s-]/g, '')`.
- **Ciphertext**: Санамсаргүй 12-byte IV ашиглан `aes-256-gcm`-ээр шифрлэж, `subjectId`-г AAD (`setAAD`) болгож холбоно.
- **Түлхүүрийн тусгаарлалт (Hard Guardrail)**: Шифрлэлтийн 32-byte түлхүүр (`encryptionKeyHex`) болон blind index-ийн `HMAC-SHA256` түлхүүр (`blindIndexKeyHex`) хэзээ ч давхцах ёсгүй; мөн NIK/SSN зэрэг бага орон зайтай дугаар дээр давсгүй энгийн `SHA-256` ашиглахыг хатуу хориглоно (rainbow-table халдлагаас сэргийлнэ).

### 4. Зөвшөөрлийн өгөгдлийн сан ба Logger Redaction
- **`user_privacy_consents` хүснэгт**: `user_id`, `consent_type` (`MARKETING`, `ANALYTICS`, `TERMS_OF_SERVICE`), `is_granted`, `policy_version`, `ip_address`, `granted_at` багануудаар зөвшөөрлийн түүхийг хадгална.
- **Pino Logger**: `redact.paths` дотор `email`, `password`, `token`, `creditCard`, `nationalId`, `nik`, `authorization`, `*.email`, `*.password`, `*.phone_number`, `req.headers.authorization`, `req.headers.cookie`-г тохируулж, `censor: '[REDACTED_PII]'` болгоно.

### 5. Заавал байх Legal & Privacy Trio (Web & Mobile)
Бүх шинэ аппликейшн дараах 3 амьд маршрутыг заавал агуулна (Google Play Data Safety & Apple App Store Guideline 5.1.1(v) шаардлага):
1. **Privacy Policy** (`/privacy` эсвэл `/privacy-policy`) — Цуглуулах PII, хуулийн үндэслэл, cookie, subprocessor, хэрэглэгчийн эрх.
2. **Terms & Conditions** (`/terms` эсвэл `/terms-and-conditions`) — Хэрэглэх нөхцөл, төлбөр, хариуцлага, хуулийн харьяалал.
3. **Public Data Deletion Page & In-App Flow** (`/delete-account` эсвэл `/data-deletion`) — Аппыг дахин суулгахгүйгээр устгуулах хүсэлт илгээх нээлттэй URL + апп доторх давхар баталгаажуулалт бүхий товч (`POST /api/privacy/data-deletion` → Zod баталгаажуулалт → Crypto-Shredding).

### 6. Продакшн шалгах хуудас ба Invariants
- Санхүүгийн дэвтрийн мөрийг хэзээ ч `DELETE` хийхгүй (5–10 жилийн татварын хадгалалт).
- OWASP Top 10 цоорхой 0, hardcoded нууц үг 0, домэйн логикийн тестийн хамралт ≥ 90%, Anti-Slop шалгалт (`node scripts/check-anti-slop.js --strict`).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Шинэ SaaS, веб эсвэл мобайл апп эхлүүлэх бүрт; хэрэглэгчийн эмзэг мэдээлэл (И-мэйл, Утас, Регистр/NIK/SSN) хадгалах, устгах (*Right to be Forgotten*), зөвшөөрөл удирдах, эсвэл App Store / Play Store-д апп оруулах бэлтгэл хийхэд.
- **Хэрэгжүүлэх дараалал**:
  1. Апп бүрт `/privacy`, `/terms`, `/delete-account` (болон `POST /api/privacy/data-deletion`) урсгалыг анхнаас нь угсарна.
  2. Эмзэг талбар бүрийг `AES-256-GCM` + тусдаа түлхүүртэй `HMAC-SHA256` blind index-ээр хадгална.
  3. Лог болон LLM prompt руу дамжих өгөгдөлд Pino `redact` шүүлтүүр тавина.
  4. Аналитик, маркетингийн скриптийг `user_privacy_consents`-ийн баталгаажсан зөвшөөрөл хүртэл хаана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Composable MACH Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\compliance-gdpr-privacy-expert\SKILL.md`
