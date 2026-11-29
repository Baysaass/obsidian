---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/sovereign-id-compliance-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Sovereign ID Compliance Expert

## Гол санаа
`sovereign-id-compliance-expert` нь Индонез болон Зүүн Өмнөд Азийн (SEA) дижитал системүүдэд зориулсан **UU No. 27 Tahun 2022 (UU PDP)**, **PSE Lingkup Privat (Komdigi)**, болон **POJK / Bank Indonesia SNAP** зохицуулалтуудыг техникийн түвшинд хэрэгжүүлэх архитектур юм. Энэ хандлага нь хууль эрх зүйн шаардлагыг зөвхөн баримт бичиг төдий орхих бус, өгөгдлийн сангийн **PostgreSQL DDL**, өөрчлөгдөшгүй зөвшөөрлийн бүртгэл (`immutable consent ledger`), 72 цагийн өгөгдлийн зөрчлийн SLA, болон нутаг дэвсгэрийн өгөгдөл хадгалалтын (`data residency`) хамгаалалт болгон кодчилдгоороо чухал ач холбогдолтой.

## Дэлгэрэнгүй

### 1. Үндсэн бүрэлдэхүүн хэсгүүд ба Эрх зүйн үндэс
- **UU PDP No. 27/2022 (Personal Data Protection Law)**: Хэрэглэгчийн зөвшөөрөл авах, цуцлах, устгах эрх (Pasal 44), хил дамнасан өгөгдөл дамжуулах хяналт (Pasal 56), мөн 3x24 цагийн буюу **72 цагийн** дотор өгөгдлийн зөрчлийг мэдэгдэх SLA-г зохицуулна.
- **Заавал байх эрх зүйн 3 хуудас (Mandatory Legal Trio)**: `/privacy`, `/terms`, болон `/delete-account` хуудсуудыг криптограф аудит бүртгэлтэйгээр бүрэн ажиллагаатай хэрэгжүүлнэ.
- **Data Residency (Нутаг дэвсгэрийн хадгалалт)**: Зөвхөн Индонезийн зөвшөөрөгдсөн бүсүүдэд (`ap-southeast-3`, `asia-southeast2`, `id-jakarta-1`) өгөгдлийг боловсруулж, бусад бүс рүү шилжүүлэхээс өмнө adequacy verification шалгана.

### 2. PostgreSQL Immutable Consent Ledger ба Breach SLA бүтэц
Зөвшөөрлийн бүртгэл болон зөрчлийн мэдэгдлийн хугацааг өгөгдлийн сангийн түвшинд **Row Level Security (RLS)** ашиглан олон түрээслэгч (multi-tenant) тусгаарлалттайгаар хадгалдаг:

```sql
CREATE TABLE IF NOT EXISTS pdp_consent_ledger (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id UUID NOT NULL,
  subject_user_id UUID NOT NULL,
  purpose_code TEXT NOT NULL,
  policy_version TEXT NOT NULL,
  consent_status TEXT NOT NULL CHECK (consent_status IN ('GRANTED', 'WITHDRAWN')),
  lawful_basis TEXT NOT NULL CHECK (lawful_basis IN (
    'CONSENT', 'CONTRACT', 'LEGAL_OBLIGATION',
    'VITAL_INTEREST', 'PUBLIC_INTEREST', 'LEGITIMATE_INTEREST'
  )),
  captured_ip INET NOT NULL,
  proof_sha256 TEXT NOT NULL,
  recorded_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

ALTER TABLE pdp_consent_ledger ENABLE ROW LEVEL SECURITY;
CREATE POLICY pdp_consent_tenant_isolation ON pdp_consent_ledger
  USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS pdp_breach_incidents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id UUID NOT NULL,
  discovered_at TIMESTAMPTZ NOT NULL,
  notification_deadline_at TIMESTAMPTZ GENERATED ALWAYS AS (discovered_at + INTERVAL '72 hours') STORED,
  affected_records_count INTEGER NOT NULL DEFAULT 0,
  notified_authority_at TIMESTAMPTZ,
  notified_subjects_at TIMESTAMPTZ,
  summary TEXT NOT NULL
);
```

### 3. UU PDP Pasal 44 Устгах хүсэлт ба Бүсийн хамгаалалт (TypeScript)
- `ALLOWED_ID_REGIONS` жагсаалтад (`ap-southeast-3`, `asia-southeast2`, `id-jakarta-1`) хамаарах эсэхийг шалгаж, зөрчсөн тохиолдолд UU PDP Pasal 56-ийн алдаа шиднэ.
- Хүсэлт бүрд `PDP-DEL-<UUID>` баримтын дугаар, `SCHEDULED_WITHIN_72H` төлөв, татварын хадгалалтын хязгаарлалт (`retentionHoldApplied`), мөн SHA-256 `proofHash` баталгаажуулалт үүсгэнэ.

### 4. Хамтарсан интеграци ба Инвариантууд
| Чиглэл | Холбогдох чадвар ба үүрэг |
| :--- | :--- |
| **Нууцлалын стандарт** | `compliance-gdpr-privacy-expert` — UU PDP-г GDPR Art. 17, Apple App Store 5.1.1(v), Google Play Data Safety-тэй уялдуулах |
| **Санхүү, төлбөр** | `doku-payment-gateway` — BI SNAP толгой хэсэг ба санхүүгийн гүйлгээний хадгалалт |
| **Өгөгдлийн сан & Хандалт** | `database-orm-expert` (RLS ба миграци), `fga-rebac-authorization-expert` (DPO ба PII хандалт), `zero-trust-secret-vault` (PII шифрлэлтийн түлхүүр эргүүлэх) |
| **Чанарын баталгаа** | `anti-slop` — `/privacy`, `/terms`, `/delete-account` хуудсууд хоосон загваргүй бүрэн ажиллах |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Индонезийн хэрэглэгчдэд үйлчлэх SaaS, FinTech, HealthTech, эсвэл e-commerce систем хөгжүүлэх үед.
- **Зөвшөөрөл ба Зөрчлийн урсгал**: Хэрэглэгчээс хууль ёсны үндэслэл (`lawful_basis`) бүхий зөвшөөрөл авах, цуцлах, эсвэл 72 цагийн дотор өгөгдлийн зөрчлийг мэдэгдэх SLA хяналт бий болгох үед.
- **Хэрэгжүүлэх зөвлөмж**: PII болон consent хүснэгтүүдэд 100% RLS идэвхжүүлж, орон нутгийн бүсийн (`ap-southeast-3` / `asia-southeast2`) хамгаалалтыг API давхаргад заавал шалгана. CLI: `vibes skill exec sovereign-id-compliance-expert <audit|eval|verify|generate|blueprint>`.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Compliance GDPR Privacy Expert]]
- [[DOKU Payment Gateway]]
- [[Database ORM Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\sovereign-id-compliance-expert\SKILL.md`
