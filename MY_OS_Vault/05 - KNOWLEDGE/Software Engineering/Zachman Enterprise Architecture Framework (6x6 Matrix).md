---
type: knowledge
created: 2026-11-28
source: "Zachman Enterprise Architecture Framework (6-Column x 4-Row Core Matrix & Traceability Theory)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Zachman Enterprise Architecture Framework (6x6 Matrix)

## Гол санаа
Zachman Enterprise Architecture Framework нь байгууллагын мэдээллийн системийг 6 суурь асуулт (**What, How, Where, Who, When, Why**) болон 6 хэтийн төлөвийн түвшний огтлолцлоор (нийт 36 нүд) бүтэцлэн зураглах онтологийн стандарт юм. Стратеги болон системийн архитектурын баримтжуулалтад гол цөм болох эхний **4 мөр × 6 багана (24 нүд)**-ийг ашигласнаар бизнесийн дүрэм, өгөгдлийн загвар, програм хангамжийн логик болон физик дэд бүтцийн хооронд 100% хоёр чиглэлтэй мөшгих чадвар (**End-to-End Traceability**) бий болдог.

## Дэлгэрэнгүй

### 1. Zachman Матрицын Бүтэц (6 Багана × 4 Үндсэн Мөр)
Бүрэн Zachman матриц нь 6 мөртэй байдаг ч 5, 6-р мөр (Tool Configuration / Functioning Enterprise буюу шууд хэрэгжүүлэлтийн код ба өдөр тутмын DevOps ажиллагаа) нь тусдаа инженерийн/үйл ажиллагааны баримтад тусдаг тул архитектурын зураглалд дараах **24 нүд (4 мөр × 6 багана)**-ийг цөм болгон авч үздэг:

| Түвшин (Perspective / Row) | **What** (Өгөгдөл) | **How** (Процесс) | **Where** (Сүлжээ/Байршил) | **Who** (Үүрэг/Хандалт) | **When** (Цаг/Үйл явдал) | **Why** (Зорилго/Дүрэм) |
|---|---|---|---|---|---|---|
| **1. Scope** *(Стратеги / Удирдлага)* | Бизнесийн үндсэн объектууд (Entities, Contracts, Ledgers) | Үндсэн үйл ажиллагааны чадамжууд (Core Capabilities) | Системийн цар хүрээ (Internal Network, Mobile, Web, External) | Оролцогч талууд (Users, Management, Regulators, Partners) | Бизнесийн мөчлөг (Daily, Monthly, Quarterly, Annual) | Стратегийн зорилго (Өсөлт, Зардлын хяналт, Хууль/Compliance) |
| **2. Business Concepts** *(Бизнес эзэн)* | Семантик домэйн загвар (Semantic Entities, Hierarchies, Rules) | Бизнесийн ажлын урсгал (Onboarding, Calculation, Settlement) | Мэдээллийн урсгал (Client Apps ↔ Core Portal ↔ ERP ↔ Partners) | Бизнесийн дүрүүд (Roles, Owners, Approvers, Operators) | Бизнесийн хуваарь (Billing cycle, Review windows) | Бизнесийн бодлого ба босго дүрэм (Eligibility, Thresholds) |
| **3. System Logic** *(Архитектор)* | Логик өгөгдлийн загвар (ERD, Normalized Tables, Relations) | Хэрэглээний архитектур (Microservices, API Endpoints, Workers) | Системийн байрлал (Cloud Servers, Middleware, DMZ бүс) | Системийн хандалт (RBAC, Claims, Audit Logs) | Системийн үйл явдал (Cron Jobs, Webhooks, Message Queues) | Логик дүрмүүд (Validation constraints, TTL, Tax/Fee rules) |
| **4. Technology Physics** *(Инженер)* | Физик өгөгдлийн загвар (PostgreSQL DDL, Indexes, Constraints) | Технологийн шийдэл (Runtime, REST/JSON, Batch Files) | Сүлжээний дэд бүтэц (VPC, Load Balancer, SSL/TLS, IP Whitelist) | Физик аюулгүй байдал (JWT, OAuth2, API Keys, 2FA/OTP) | Техникийн хугацаа (Timeouts, Retry backoff, Async execution) | Техник хамгаалалт (Idempotency, Transaction Rollback) |

### 2. Багана тус бүрийн Архитектурын Задаргаа (Row 2 & Row 3 Focus)

1. **WHAT — Өгөгдлийн Архитектур (Data Architecture)**:
   - Бизнес объектоос логик ERD, улмаар физик DDL хүртэлх шилжилтийг тодорхойлно.
   - Үндсэн хэв маяг: **Master Entities** (хэрэглэгч/түнш), **Hierarchy / Tree Nodes** (`parent_id` эсвэл `upline_id` бүхий эцэг-хүү бүтэц), **Transactional Records** (гэрээ, захиалга), **Calculation / Ledger Records** (тооцоолол, шимтгэлийн мөрүүд), **Batch Outputs** (нэгтгэл файл).
   - **Data Integrity Invariant**: Эрх бүхий гадаад эсвэл үндсэн бүртгэлийн системээс (`System of Record`) баталгаажсан ID ирээгүй тохиолдолд хоосон буюу хуурамч бичлэг үүсгэхгүй байх хатуу хязгаарлалт тавина.
2. **HOW — Процессын Архитектур (Process & Function)**:
   - Бизнесийн алхмуудыг API болон асинхрон worker-ууд руу буулгана: **Onboarding Flow** (бүртгэл ба баталгаажуулалт), **Structure/Tree Management** (урилга ба холбоос), **Heavy Calculation Pipeline** (тогтмол хугацааны тооцоолол), **Settlement / Payout Flow** (төлбөр эсвэл багц гүйлгээ бэлтгэх).
3. **WHERE — Сүлжээ ба Интеграцийн Архитектур (Network & Topology)**:
   - Фронтэнд суваг (Mobile/Web), үндсэн бүртгэлийн бааз (`System of Record`), хүнд тооцооллын тусгаарлагдсан worker (`Compute/Worker Service`), болон гадны интеграци (Auth Provider, ERP, Payment/Bank Gateway) хоорондын хил хязгаарыг тодорхойлно.
   - Сүлжээний түвшинд VPC тусгаарлалт, DMZ бүс, Load Balancer болон TLS шифрлэлтээр хамгаална.
4. **WHO — Үүрэг, Эрх ба Аудит (Identity & Access)**:
   - Бизнес дүрүүдийг **RBAC (Role-Based Access Control)** эрхийн матрицад хөрвүүлнэ.
   - Хэн, хэзээ, ямар баталгаажуулалт хийснийг `auth_audit_logs` төрлийн өөрчлөгддөггүй аудитын бүртгэлээр хадгална.
5. **WHEN — Цаг хугацаа ба Үйл явдлын Архитектур (Time & Events)**:
   - Бизнесийн тогтмол мөчлөгийг **Cron Jobs**, гадаад системийн хариуг **Webhooks**, дотоод ачаалал тэнцвэржүүлэлтийг **Message Queues** болгон хэрэгжүүлнэ.
6. **WHY — Зорилго ба Бизнес Дүрэм (Motivation & Business Rules)**:
   - Стратегийн зорилгыг тодорхой бизнес босго (eligibility threshold), зөвшөөрлийн хязгаар (expiration TTL), тооцооллын томьёо, болон алдааны үед өгөгдлийг буцаах (**Rollback**) техник дүрмүүдэд задлан буулгана.

### 3. Загалмайлсан Уялдаа ба Эрсдэлийн Аудит (Traceability & Risk Management)
Zachman Framework-ийн хамгийн хүчирхэг давуу тал нь аливаа алдаа эсвэл зохицуулалтын шаардлагыг матриц даяар мөшгих (Cross-Column / Cross-Row Traceability) чадвар юм:

```mermaid
flowchart LR
    WHY["WHY (Row 2-3): Бизнес дүрэм ба босго"] --> HOW["HOW (Row 3-4): Worker / Validation код"]
    HOW --> WHEN["WHEN (Row 3-4): Cron / Event trigger"]
    WHEN --> WHAT["WHAT (Row 3-4): DB хүснэгт ба Status"]
    WHAT --> WHO["WHO (Row 3-4): RBAC & Audit Logs"]
```

- **Тооцооллын гажуудлыг мөшгих (Operational Incident Traceability)**:
  1. **WHY**: Аль бизнес дүрэм эсвэл эрхийн босго зөрчигдсөнийг тогтоох.
  2. **HOW**: Тооцооллын worker доторх нөхцөлт шалгалт (`if` condition / filter) алдаатай эсэхийг шалгах.
  3. **WHEN**: Хуваарьт ажил (`Cron job`) буруу цонх эсвэл буруу дарааллаар ажилласан эсэхийг нягтлах.
  4. **WHAT**: Холбогдох хүснэгтэд бичигдсэн буруу бичлэгийг `PENDING` (баталгаажаагүй) төлөвт нь **Rollback** хийж дахин тооцоолох.
- **Зохицуулалтын аудит (Compliance Audit Traceability)**:
  1. **WHY (Row 2)**: Эрх зүй ба дотоод бодлогын шаардлага ("Зөвхөн баталгаажсан эрхтэй этгээд гүйлгээнд орно").
  2. **WHAT (Row 3)**: ERD дэх `status` болон гадаад системтэй баталгаажсан лавлагаа ID талбарыг харуулах.
  3. **HOW (Row 4)**: Тооцооллын функц (`calculate...()`) нь төлөв `ACTIVE` биш бичлэгийг алгасдаг кодын баталгааг гаргах.
  4. **WHO (Row 3)**: `auth_audit_logs` шүүж тухайн бичлэгийг ямар оператор, хэзээ баталгаажуулсныг нотлох.

## Практикт хэрэглэх нь
- **Байгууллагын шинэ систем эхлүүлэх үед**: Код бичиж эхлэхээс өмнө 6 багана × 4 мөрийн матрицыг бөглөснөөр бизнес баг (Scope/Business) болон инженерийн баг (Logic/Physics) нэг хэлээр ярьж, орхигдсон шаардлагаас (жишээ нь audit log эсвэл rollback дүрэм) сэргийлнэ.
- **Олон баг (In-house + Outsource) хамтрах үед**: Хөгжүүлэлтийн баг солигдсон ч системийн архитектур, өгөгдлийн урсгал болон бизнесийн зорилгын хоорондох уялдааг алдагдуулахгүй авч явах үндсэн лавлах баримт болгон ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/AI & Automation/Studio System Architecture Refactoring & Modularity]]
- [[05 - KNOWLEDGE/Software Engineering/ERPNext & Modern Modular ERP Patterns]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\abc20f55-60d4-41cb-a5f8-dddea0484357\zachman_framework_architecture.md`
- `C:\Users\uskhu\.gemini\antigravity\brain\abc20f55-60d4-41cb-a5f8-dddea0484357\zachman_corporate_architecture.md`
