---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/fga-rebac-authorization-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# FGA ReBAC Authorization Expert

## Гол санаа
**Relationship-Based Access Control (ReBAC)** нь **Google Zanzibar** загвар дээр суурилсан нарийн ширхэгтэй зөвшөөрлийн (**Fine-Grained Authorization — FGA**) архитектур бөгөөд энгийн `user.role === 'admin'` шалгалтаас хальж, байгууллага $\rightarrow$ хавтас $\rightarrow$ баримт бичиг гэх мэт шаталсан хамаарлыг `(user, relation, object)` tuple хэлбэрээр загварчилдаг. Энэ хандлага нь **OpenFGA**, **SpiceDB**, **Permify** зэрэг системээр дамжуулан саб-миллисекундын хурдтай эрх шалгах (`Check(user, relation, object)`) болон **Permission-Aware Vector RAG** хайлтыг аюулгүй хэрэгжүүлэх боломжийг олгодог. Ингэснээр нарийн төвөгтэй SQL join-оос зайлсхийж, AI агент зөвшөөрөлгүй хэрэглэгчид нууц баримт задруулахаас сэргийлнэ.

## Дэлгэрэнгүй

### Зөвшөөрлийн парадигмын сонголтын матриц

| Парадигм | Хөдөлгүүрийн жишээ | Нарийвчлал | Хамгийн тохиромжтой хэрэглээ |
| :--- | :--- | :---: | :--- |
| **RBAC (Role-Based)** | Custom JWT claims, Clerk Org Roles | Бүдүүвчлэн (Coarse) | Энгийн tenant дүрүүд (`owner`, `admin`, `member`) |
| **ABAC (Attribute-Based)** | AWS Cedar, Cerbos, OPA | Дунд–Өндөр | Контекст дүрэм (IP хүрээ, цагийн цонх, хэлтэс, зарцуулалтын хязгаар) |
| **ReBAC (Relationship-Based)** | OpenFGA, SpiceDB (Zanzibar) | Маш нарийн (Ultra-Fine) | Google Drive / Notion / Linear шиг шаталсан нөөц хуваалцах ба граф хамаарал |

### Заавал мөрдөх хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Production орчинд `authorizationModelId`-г түгжих**: `OpenFgaClient` тохируулахдаа өөрчлөгддөггүй (immutable) `authorizationModelId` заавал өгнө; эс бөгөөс схемийн засвар амьд эрх шалгалтыг санамсаргүй өөрчилнө.
2. **N+1 шалгалтын давталтыг арилгах**: `for` болон `.map()` дотор `.check()` дуудахгүй. Тодорхой объектын багцад `batchCheck`, жагсаалт шүүхэд `listObjects` ашиглаж ганц сүлжээний хүсэлтээр гүйцэтгэнэ.
3. **`user:*` wildcard-д давуу эрх олгохгүй байх**: Нийтийн `user:*` субъектийг зөвхөн унших эрхээр (`viewer`) хязгаарлана; хэзээ ч `owner`, `admin`, `editor`, `can_write`-тай холбохгүй.
4. **Vector RAG хайлтыг урьдчилан шүүх (Pre-Filter)**: `pgvector` хайлт хийхийн өмнө `listObjects`-оор зөвшөөрөгдсөн баримтын ID-г тодорхойлж `WHERE document_id = ANY($1)` шүүлтүүр тавина. Хайлтын дараа top-K үр дүнг шүүх нь үр дүнг хоослох (top-K starvation) эрсдэлтэй.
5. **Tuple синхрончлолд Transactional Outbox ашиглах**: Үндсэн өгөгдлийн өөрчлөлттэй нэг ACID транзакц дотор PostgreSQL outbox хүснэгтэд tuple өөрчлөлтийг бичиж (`FOR UPDATE SKIP LOCKED`), дараа нь OpenFGA/SpiceDB руу idempotent байдлаар дамжуулна.
6. **Write-to-Read замд Consistency Token дамжуулах**: Эрх цуцалсны дараа хуучин кэшээс зөвшөөрөл өгдөг **"New Enemy"** эмзэг байдлаас сэргийлэхийн тулд SpiceDB дээр `ZedToken` (`atExactSnapshot`), OpenFGA дээр `ConsistencyPreference.HigherConsistency` дамжуулна.

### Үндсэн загварчлал ба хэрэгжүүлэлтийн хэв маяг

#### 1. OpenFGA Authorization Model DSL (Шаталсан өвлөл)
```dsl
model
  schema 1.1

type user

type organization
  relations
    define admin: [user]
    define member: [user] or admin

type folder
  relations
    define org: [organization]
    define owner: [user]
    define editor: [user] or owner or admin from org
    define viewer: [user] or editor or member from org

type document
  relations
    define parent_folder: [folder]
    define owner: [user]
    define can_write: [user] or owner or editor from parent_folder
    define can_read: [user] or can_write or viewer from parent_folder
```

#### 2. OpenFGA + CEL нөхцөлтэй ABAC хослуулах
Хугацаа нь дуусдаг гэрээт ажилтны эрх эсвэл IP хязгаарлалтыг Google CEL нөхцөлөөр загварчилна:
```dsl
condition non_expired_grant(current_time: timestamp, expires_at: timestamp) {
  current_time < expires_at
}
```

#### 3. TypeScript дээр `batchCheck` ба `listObjects` ашиглалт
- Нэг баримт шалгах: `fgaClient.check({ user: \`user:${userId}\`, relation, object: \`document:${documentId}\` })`
- RAG-д зориулсан урьдчилсан жагсаалт: `fgaClient.listObjects({ user: \`user:${userId}\`, relation: 'can_read', type: 'document' })`
- Олон баримтыг нэг дор шалгах: `fga.batchCheck({ checks }, { consistency: ConsistencyPreference.HigherConsistency })`

#### 4. PostgreSQL Transactional Outbox ба CI регрессийн тест
- `public.fga_tuple_outbox` хүснэгтэд `operation IN ('WRITE', 'DELETE')`, `user_key`, `relation`, `object_key`, `processed_at` баганууд болон `tenant_id` RLS бодлого, `WHERE processed_at IS NULL` хэсэгчилсэн индекс үүсгэнэ.
- PR бүрийн CI дээр `fga model test --tests fga/tests/document-model.fga.yaml` ажиллуулж өвлөл болон эрхийн тусгаарлалтыг шалгана.

### Баталгаажуулалтын шалгах хуудас
- [ ] Нөөц өөрчлөх endpoint бүр IDOR-оос хамгаалж объектын түвшний эрх (`Check(user, can_write, object)`) шалгадаг байх.
- [ ] Vector RAG нь LLM контекст руу өгөгдөл оруулахаас өмнө `WHERE document_id = ANY($1)` шүүлт хийдэг байх.
- [ ] Үндсэн өгөгдөл устахад харгалзах relationship tuple-үүд saga/outbox-оор атомик байдлаар устдаг байх.
- [ ] Зөвшөөрөл өөрчлөгдсөний дараа `ZedToken` эсвэл `HIGHER_CONSISTENCY` дамжуулж New Enemy эрсдэлийг хаадаг байх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Workspace $\rightarrow$ Project $\rightarrow$ Document гэх мэт шаталсан өвлөлтэй B2B SaaS эрхийн систем зохиомжлох, OpenFGA/SpiceDB/AWS Cedar-ийг API middleware-д холбох, `pgvector`/RAG хайлтын хоолойд баримтын түвшний хандалтын хяналт тавих, эсвэл гүнзгий SQL join-ийг relationship tuple-ээр солих үед ашиглана.
- **Зөвлөмж**: RBAC-аас ReBAC руу шилжихдээ эхлээд OpenFGA `.fga` моделийг бичиж YAML регрессийн тестээр баталгаажуулаад, дараа нь outbox хүснэгтээр өгөгдлийн сантай синхрончилно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Authentication & Identity]]
- [[Vector DB & Permission-Aware RAG]]
- [[PostgreSQL Row-Level Security]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\fga-rebac-authorization-expert\SKILL.md`
