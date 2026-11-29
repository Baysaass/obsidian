---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/property-mutation-testing-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Property Mutation Testing Expert

## Гол санаа
**Property-Based Testing** (алгебрын шинж чанар ба инвариант дээр тулгуурлан олон мянган санамсаргүй оролт үүсгэж шалгах) болон **Mutation Testing** (кодод зориудаар жижиг алдаа буюу "mutant" суулгаад тестүүд түүнийг барьж чадаж байгаа эсэхийг хэмжих) нь уламжлалт жишээнд суурилсан тест болон line coverage-ийн хуурамч итгэлийг илчлэх хоёр дэвшилтэт арга юм. Эдгээрийг хослуулснаар edge case-үүд болон сул бичигдсэн assertion-үүдийг системтэйгээр илрүүлж, санхүү, аюулгүй байдал, бизнесийн цөм логикийн найдвартай байдлыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Property-Based Testing (`fast-check` + Vitest)
Тодорхой нэг жишээ (`expect(add(2, 3)).toBe(5)`) бичихийн оронд БҮХ боломжит оролтод биелэх ёстой түгээмэл шинж чанарыг (`fc.assert(fc.property(...))`) тодорхойлно. Мөн алдаа гарсан тохиолдолд `fast-check` нь анхны том оролтыг хамгийн бага хувилбар руу **shrinking** хийж өгдөг.

#### Түгээмэл Property Загварууд (Common Property Patterns)
| Загвар (Pattern) | Математик шинж чанар | Жишээ |
| :--- | :--- | :--- |
| **Roundtrip** | `decode(encode(x)) === x` | JSON serialize/deserialize, URL encode/decode |
| **Idempotency** | `f(f(x)) === f(x)` | Эрэмбэлэлт (sorting), нормчлол, давхардал арилгах |
| **Commutativity** | `f(a, b) === f(b, a)` | Олонлогийн нэгдэл, нэмэх үйлдэл, тохиргоо нэгтгэх |
| **Invariant** | `property(f(x))` үргэлж үнэн | Эрэмбэлэгдсэн массивын урт ба эрэмбэ хадгалагдах |
| **Equivalence** | `f_optimized(x) === f_reference(x)` | Оновчилсон код ба энгийн загвар кодын үр дүн тэнцүү байх |

#### Stateful Model-Based Testing (`fc.commands` & `fc.modelRun`)
Санхүүгийн данс (ledger), сагс, rate limiter зэрэг төлөвтэй (stateful) системийг шалгахдаа `fc.Command<Model, Real>` ангиуд тодорхойлж, санамсаргүй үйлдлийн дарааллыг хялбаршуулсан лавлах загвартай (`WalletModel`) зэрэг ажиллуулж төлөвийн гажуудал, сөрөг үлдэгдэл зэргийг илрүүлнэ.

### 2. Mutation Testing (`Stryker`)
Stryker нь эх кодод хил хязгаарын (`>=` → `>`), арифметикийн (`*` → `/`, `+`), хамаарлын (`> 0` → `>= 0`, `< 0`) болон логикийн (`→ false`) мутаци хийдэг. Хэрэв мутацийн дараа тест **амжилттай давсан** хэвээр байвал тухайн mutant "амьд үлдсэн" (survived) гэсэн үг бөгөөд энэ нь тестийн чанар дутуу буюу P1 төрлийн цоорхой байгааг илтгэнэ.

```json
// stryker.config.json (чухал хэсгүүд)
{
  "mutate": ["src/**/*.ts", "!src/**/*.test.ts", "!src/**/*.spec.ts"],
  "testRunner": "vitest",
  "thresholds": { "high": 90, "low": 70, "break": 60 },
  "concurrency": 4,
  "timeoutMS": 10000
}
```

#### Контекст тус бүрийн Mutation Score зорилтот босго (Kill Rate)
| Контекст | Хамгийн бага Kill Rate | Шалтгаан |
| :--- | :--- | :--- |
| **Санхүүгийн тооцоолол (Financial)** | ≥ 95% | Амьд үлдсэн mutant бүр мөнгөн алдагдлын эрсдэлтэй |
| **Authentication / Authorization** | ≥ 95% | Аюулгүй байдлын онцгой чухал логик |
| **Үндсэн бизнесийн домэйн** | ≥ 85% | Бизнесийн өндөр нөлөө бүхий логик |
| **Utility функцүүд** | ≥ 80% | Дунд зэргийн эрсдэл |
| **UI rendering логик** | ≥ 70% | Бага эрсдэл, visual regression тестээр нөхөгдөнө |

### Hard Guardrails ба Зайлсхийх алдаанууд
- **Хамгийн багадаа 200 гүйлт:** Цэвэр функцүүдийг `fc.assert(fc.property(...))` ашиглан дор хаяж `200` (`numRuns`) удаагийн оролтоор шалгана.
- **IEEE-754 хязгаарлалт:** Тоон проперти тестэд `fc.double()` / `fc.float()` ашиглахдаа `{ noNaN: true, noDefaultInfinity: true }` тохиргоо заавал тавина.
- **CI Break Threshold:** Stryker дээр `thresholds.break >= 75` (billing/auth зам дээр `>= 95`) тохируулж, амьд үлдсэн mutant CI-г унагадаг болгоно.
- **Shrunk Counterexample хадгалах:** Алдаа илрүүлсэн хамгийн бага shrunk жишээг байнгын regression тест болгон хадгална.
- **Хүрээ хязгаарлах:** Mutation testing нь тооцооллын хувьд өндөр өртөгтэй тул бүх код дээр бус, зөвхөн `src/domain/`, `src/auth/`, `src/billing/` гэх мэт чухал замууд дээр ажиллуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Code coverage >80% байгаа ч production дээр алдаа гарсаар байх үед; санхүү, эмнэлэг, эрх хамгаалалтын онцгой чухал логик бичих үед; эсвэл дата хувиргалт, serialization/deserialization, математик тооцоолол, stateful ledger шалгах үед.
- **Хэрэгжүүлэх дараалал:** Эхлээд AI ашиглан функцийн алгебрын шинж чанаруудыг тодорхойлж `fast-check` тест бичээд, дараа нь чухал модулиуд дээр Stryker ажиллуулж амьд үлдсэн mutant бүрийг устгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Production Ready Hardener]]
- [[Autonomous TDD Debugger]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\property-mutation-testing-expert\SKILL.md`
