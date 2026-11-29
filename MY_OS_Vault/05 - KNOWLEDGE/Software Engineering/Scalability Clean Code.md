---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/scalability-clean-code)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Scalability Clean Code

## Гол санаа
Scalability & Clean Code нь програм хангамжийг уншихад ойлгомжтой, засварлахад хялбар, алдаа багатай бөгөөд систем өсөхийн хэрээр эвдрэлгүй өргөжихүйц зохион байгуулах архитектурын цогц зарчим юм. Энэ нь уламжлалт SOLID, DRY/YAGNI/KISS зарчмуудыг орчин үеийн Vertical Slice Architecture (VSA), Anti-Slop (хуурамч хоосон кодгүй, урьдчилсан илүү хийсвэрлэлгүй байх) болон хатуу DAG модулийн бүтэцтэй хослуулан техникийн өрийг эхнээс нь хазаарладаг.

## Дэлгэрэнгүй

### 1. Орчин үеийн SOLID зарчмууд
- **SRP (Single Responsibility Principle)**: Модуль/функц бүр өөрчлөгдөх ганцхан шалтгаантай байна. Жишээ нь React/Node орчинд өгөгдөл татах (`useUserQuery()`), хувиргах (`transformUser()`), дүрслэх (`UserCard`) хэсгүүдийг тусгаарлана.
- **OCP (Open/Closed Principle)**: Өргөтгөхөд нээлттэй, өөрчлөхөд хаалттай. Олон `if/else` нөхцөлийг өөрчлөхийн оронд `PaymentProvider` интерфэйс ба strategy pattern ашиглаж шинэ provider-уудыг нэмнэ.
- **DIP (Dependency Inversion Principle)**: Дээд түвшний логик нь доод түвшний бодит DB клиентээс шууд хамаарах бус, `UserRepository` мэт абстракт интерфэйсээс хамаарч dependency injection хийнэ.

### 2. Vertical Slice Architecture (VSA) vs Layered Architecture
Уламжлалт хэвтээ давхаргуудаар (`controllers/`, `services/`, `repositories/`) хуваахын оронд **онцлогоор (feature)** нь босоо зүсэлтээр зохион байгуулна:
```text
features/
  users/
    create-user.handler.ts   # Оролт баталгаажуулалт, бизнес логик, хадгалалт нэг дор
    create-user.schema.ts
    create-user.test.ts
```
- **Давуу тал**: Нэг user story-г мөрдөхийн тулд 3-4 давхарга дамжих шаардлагагүй; функцүүд бие даасан тул нэмэх, устгах, эсвэл дараа нь microservice болгон салгахад байгалийн зааг болдог.

### 3. Clean Code ба Anti-Slop дүрмүүд
- **Функц**: Нэг л зүйлийг сайн хийнэ; < 20 мөр байхыг зорьж, хатуу хязгаар нь дээд тал нь 35 мөр, дээд тал нь 3 байрлалын параметр (`>= 4` бол объект болгож багцална); гаж нөлөөгүй (pure) байх.
- **Нэршил**: Хувьсагч нь нэр үг (`userCount`), функц нь үйл үг (`fetchUser`), boolean нь асуулт хэлбэр (`isActive`, `hasPermission`); товчлолоос зайлсхийх (`ws` биш `workspace`).
- **Тайлбар (Comments)**: Кодын синтаксийг давтаж тайлбарлахгүй (`// increment count`), харин *яагаад* (intent, бизнес инвариант) гэдгийг бичнэ. Муу кодыг тайлбарлах биш дахин бичнэ.
- **DRY / YAGNI / KISS ба Hyper-YAGNI**:
  - Давхардал гаргахгүй (DRY), гэхдээ **Rule of Three** (гурван ялгаатай бодит хэрэглээ гарахаас өмнө) бүрдээгүй бол ерөнхийлөлт, ганц хэрэглээтэй abstract factory эсвэл илүү DTO давхарга үүсгэхгүй.
  - `// TODO`, `// ...` зэрэг дутуу код болон тайлбар болгосон үхмэл кодыг (zombie code) бүрмөсөн устгана (Git түүх хадгална).

### 4. Code Smells ба Refactoring хүснэгт

| Code Smell | Шинж тэмдэг | Refactoring арга |
| :--- | :--- | :--- |
| **God Class** | Нэг класс бүх зүйлийг хийдэг | Extract Class, Move Method |
| **Long Method** | Метод > 30 мөр | Extract Method |
| **Feature Envy** | Метод өөр классын өгөгдлийг хэт ашигладаг | Move Method |
| **Data Clumps** | Ижил 3+ параметр байнга хамт явдаг | Introduce Parameter Object |
| **Magic Numbers** | Утгагүй тоо (`if (status === 3)`) | Extract Constant |
| **Shotgun Surgery** | Нэг өөрчлөлт хийхэд олон файл засах шаардлагатай | Move Method, Inline Class |
| **Primitive Obsession** | Домэйн ойлголтод энгийн string/int ашиглах | Replace with Value Object |

### 5. Архитектурын шийдвэрийн хүрээ ба Хатуу инвариантууд
Шийдвэр гаргах 4 асуулт: (1) Юу хамт өөрчлөгддөг вэ? (2) Юу бие даан deploy хийгдэх вэ? (3) Аль хэсэг өөр scaling шаардлагатай вэ? (4) Багийн хэмжээ хэд вэ (эхлээд monolith, шаардлагатай үед салга).
- **Хатуу шалгуурууд**: Цикл хамааралгүй цэвэр Directed Acyclic Graph (DAG, `madge`-аар шалгах), функц бүрийн cyclomatic complexity <= 10, 0 zombie код, `node scripts/check-anti-slop.js --strict` шалгалтаар 100% тэнцэх.

## Практикт хэрэглэх нь
- Ойлгож өөрчлөхөд хэцүү болсон хуучин кодыг refactor хийх, code smell (God Class, Long Method, Shotgun Surgery) илрүүлж засах үед ашиглана.
- Шинэ feature эсвэл үйлчилгээ эхлүүлэхдээ Layered болон Vertical Slice Architecture-ийн алийг сонгохоо шийдэхэд хэрэглэнэ.
- Кодын чанарын аудит хийж, цикл хамаарал, илүү хийсвэрлэл, дутуу кодыг арилгахад мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Domain-Driven Design]]
- [[Anti-Slop]]
- [[Zero Tech Debt]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\scalability-clean-code\SKILL.md`
