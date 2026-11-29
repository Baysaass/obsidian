---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/domain-driven-design-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Domain Driven Design Expert

## Гол санаа
**Domain-Driven Design (DDD)** нь бизнесийн нарийн төвөгтэй логикийг програм хангамжийн бүтцэд цэвэр, тусгаарлагдсан байдлаар буулгах **Strategic Design** болон **Tactical Design**-ий цогц арга зүй юм. Энэ нь **Bounded Context**, **Ubiquitous Language**, **Anti-Corruption Layer (ACL)** зэрэг стратегийн хил хязгаарыг **Value Object**, **Aggregate Root**, **Domain Event**, **Specification**, болон **Transactional Outbox** зэрэг тактикийн загваруудтай хослуулдаг. Үүний үр дүнд бизнесийн дүрэм ORM болон HTTP framework-оос бүрэн ангид байж, өгөгдлийн бүрэн бүтэн байдал (consistency) болон нэгжийн тестийн (unit test) найдвартай ажиллагаа хангагдана.

## Дэлгэрэнгүй

### 1. Strategic & Tactical DDD загварын матриц

| DDD загвар | Архитектурын үүрэг | Хил хязгаарын дүрэм | Татгалзах Anti-Pattern |
| :--- | :--- | :--- | :--- |
| **Bounded Context** | Бие даасан утга зүйн хил (`Billing`, `Identity`, `Catalog`) | Бусад контексттэй зөвхөн Domain Events эсвэл ACL-ээр харилцана | Microservice хооронд хувирдаг ORM загваруудыг шууд хуваалцах |
| **Value Object** | Хувиршгүй (immutable) домэйн хэмжүүр (`Money`, `Percentage`, `EmailAddress`) | Үүсгэх үед шалгагдана; ID-аар биш бүтцийн утгаар тэнцүү эсэхийг шалгана | Primitive Obsession (мөнгийг энгийн `number`, статусыг дурын `string`-ээр дамжуулах) |
| **Aggregate Root** | Транзакцийн тогтвортой байдлын хил (`OrderAggregate`, `InvoiceAggregate`) | 1 транзакци = 1 Aggregate Root; гаднаас зөвхөн ID-аар холбогдоно | Дэд entity-г шууд өөрчлөх эсвэл 1 lock дотор 5 aggregate зэрэг засах |
| **Anti-Corruption Layer (ACL)** | Гадны 3-р талын өгөгдлийг (Stripe/DOKU/Legacy) цэвэр Domain төрөл рүү хөрвүүлнэ | Infrastructure давхаргад (`src/infrastructure/acl/`) байрлана | Гадны webhook DTO бүтцийг үндсэн Domain Entity рүү оруулах |

### 2. Тактикийн гол загварууд
- **Immutable Value Object (`Money`)**: Мөнгөн дүнг IEEE-754 `number` бутархай тоогоор бус, `bigint` minor unit-ээр (ж.нь цен/цент) хадгалж, үүсгэх үед сөрөг дүн болон валютын зөрүүг хориглоно (`Money.fromMinorUnits`, `add()`, `equals()`).
- **Aggregate Root ба Domain Events**: Бизнесийн төлөвийн шилжилт (ж.нь `OrderAggregate.markAsPaid()`) зөвхөн Aggregate Root-ийн аргаар хийгдэж, дотоод `version`-ийг нэмэгдүүлэн `DomainEvent` (ж.нь `order.paid.v1`) бичнэ.
- **Transactional Outbox ба Event Dispatcher**: `AggregateRoot` нь өөрчлөлтийн явцад `uncommittedEvents` жагсаалтад event цуглуулж, `pullDomainEvents()`-ээр гаргаж Outbox хүснэгтэд бичсэнээр бусад Bounded Context руу найдвартай (eventual consistency) дамжуулна.
- **Composable Specification Pattern**: Нарийн төвөгтэй бизнесийн шүүлт, нөхцөлийг дахин ашиглах боломжтой, нэгжийн тестээр шалгах `ISpecification<T>` (`isSatisfiedBy`, `and`) объектуудад тусгаарлана.
- **Anti-Corruption Layer (ACL)**: Гадаад төлбөрийн гарц эсвэл legacy ERP-ийн JSON-г инфраструктурын хил дээр `zod` схемээр баталгаажуулж (`PaymentGatewayAclTranslator.toDomainCommand`), зөвхөн дотоод домэйн команд болон `Money` төрөл болгон хувиргана.
- **Optimistic Concurrency Control**: Хадгалалт хийх бүрд `version`-ийг шалгаж (`WHERE id = $1 AND version = $2`), зөрчил гарвал `OptimisticConcurrencyError` шиднэ.

### 3. Хатуу хязгаарлалтууд (Hard Guardrails & Production Checklist)
- **Domain давхаргын цэвэр байдал**: `src/domain/` доторх файлууд `drizzle-orm`, `@prisma/client`, `typeorm` зэрэг ORM, `next`, `hono`, `express` зэрэг HTTP framework, эсвэл cloud SDK огт импортлох ёсгүй. Бүх логик санах ойд (in-memory) цэвэр unit test хийгдэх боломжтой байна.
- **Нэг транзакцид нэг Aggregate Root**: Нэг өгөгдлийн сангийн транзакцид дээд тал нь 1 Aggregate Root өөрчилнө; бусад aggregate-д үзүүлэх нөлөө Domain Events-ээр асинхрон дамжина.
- **Aggregate Root-оор дамжсан хандалт ба Repository**: Дэд entity-г гаднаас шууд засахгүй, зөвхөн Aggregate Root тус бүрд (`IOrderRepository`) нэг Repository интерфэйс үүсгэнэ.
- **Заавал Optimistic Locking**: Repository `save()` үйлдэл бүр `version` баганыг атом байдлаар шалгаж ахиулна.

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Олон төлөвийн шилжилт, санхүүгийн дүрэм, олон дэд систем (Billing, Orders, Identity) бүхий дунд болон том хэмжээний систем загварчлах үед (ялангуяа Anemic Domain Model буюу зөвхөн getter/setter бүхий загвараас зайлсхийх үед).
- **Алхамчилсан хэрэгжүүлэлт**:
  1. Эхлээд системийг **Bounded Context**-уудад хувааж Ubiquitous Language тогтооно.
  2. `src/domain/` хавтсанд ORM-аас ангид `Value Object` (`Money` гэх мэт `bigint` суурьтай) болон `AggregateRoot` бичнэ.
  3. Гадны API/webhook бүрийн өмнө `src/infrastructure/acl/` давхаргад `zod` бүхий ACL орчуулагч байрлуулна.
  4. Repository давхаргад `version` шалгалт болон Transactional Outbox бичилтийг нэгтгэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Double Entry Ledger Fintech Expert]]
- [[05 - KNOWLEDGE/Business & Marketing/DOKU Payment Gateway & SNAP BI]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\domain-driven-design-expert\SKILL.md`
