---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/formal-spec-z3-verifier)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Formal Spec Z3 Verifier

## Гол санаа
Нэгжийн тестүүд (`unit tests`) нь боломжит оролтуудын зөвхөн $N$ тооны түүврийг л шалгадаг бол санхүүгийн бүртгэл (`double-entry ledger`), захиалгын төлөвийн машин (`subscription state machine`), болон олон түрээслэгчийн эрхийн зааг (`multi-tenant RBAC`) зэрэг өндөр эрсдэлтэй системд хязгааргүй олон оролтын орон зайд ($O(\infty)$) уралдааны нөхцөл (`race condition`) ба захын алдаа нуугддаг. **Formal Specification & SMT Verification** нь чанарын баталгаажуулалтыг түүврийн тестээс **математик теорем баталгаа** руу шилжүүлж, Microsoft Z3, TLA+, Dafny ашиглан системийн үл хувирах шинжүүд (`invariants`) бүх боломжит төлөвт үнэн болохыг бүрэн нотолдог.

## Дэлгэрэнгүй

### 1. Албан ёсны баталгаажуулалтын 4 тулгуур (`The 4 Pillars`)
1. **Real Z3 SMT Solver (WASM / Python)**: Симбол хувьсагч (`Int`, `Bool`, `EnumSort`) болон шилжилтийн дүрмийг тодорхойлоод, үл хувирах шинжийг үгүйсгэх горимоор (`solver.add(Not(Invariant))`) шалгана:
   - Хэрэв `unsat` (unsatisfiable) буцаавал тухайн шинж бүх хязгааргүй оролтод **математикийн хувьд батлагдсан** гэж үзнэ.
   - Хэрэв `sat` буцаавал Z3 нь инвариантыг эвдэж буй яг тодорхой **сөрөг жишээг (`counter-example model`)** гарган өгч алдааг илчилнэ.
2. **TLA+ Specification**: Тархмал систем ба микросервисийн зэрэгцээ ажиллагаа (`distributed concurrency`), төлөвийн шилжилт, цаг хугацааны шинжийг (`temporal properties`) загварчилж `deadlock` болон төлөвийн эвдрэл гарахгүйг батална.
3. **Dafny Contract-First Verification**: Урьдчилсан нөхцөл (`requires`), дараах нөхцөл (`ensures`), давталтын инварианттай алгоритмыг баталж, C#, Java, эсвэл JavaScript код руу шууд хөрвүүлнэ.
4. **PostgreSQL DDL Constraint Compilation**: Батлагдсан инвариантуудыг зөвхөн тайлбар болгож үлдээхгүй, өгөгдлийн сангийн схемийн түвшинд шууд хөрвүүлнэ (`CREATE DOMAIN ... CHECK (VALUE >= 0)`, `CHECK`, `EXCLUDE USING`, мөн гүйлгээний тэнцэл шалгах `DEFERRABLE INITIALLY DEFERRED` constraint trigger).

### 2. Баталгаажуулалтын урсгал ба Блюпринтүүд
- **Санхүүгийн шилжүүлэг (`z3-solver` TypeScript WASM)**: Бүх мөнгөн дүнг бүхэл атомын нэгжээр (`cents`/`satoshis >= 0`) авч, `Money Conservation` ($\text{initialTotal} == \text{finalTotal}$) ба `Solvency` ($\text{finalSource} \ge 0 \land \text{finalDest} \ge 0$)-ийг `Not(totalSystemInvariant)` замаар шалган `unsat` гаргана.
- **Захиалгын төлөвийн машин (`Python z3`)**: `TRIAL`, `ACTIVE`, `PAST_DUE`, `CANCELED` төлөвүүдийг `EnumSort`-оор загварчилж, жишээ нь `Implies(And(s_current == CANCELED, s_next == ACTIVE), payment_verified)` инвариант зөрчигдөх эсэхийг шалгана.

### 3. Хатуу хамгаалалтын дүрмүүд (`Hard Guardrails`)
- **Сөрөг жишээг хаах хаалга**: `solver.add(Not(invariant))` нь заавал `unsat` байх ёстой; `sat` гарвал сөрөг жишээг гарган авч баригдсан алдаа (`blocking failure`) гэж үзнэ.
- **Хугацааны хязгаар (`Timeout Enforcement`)**: Комбинаторын тэсрэлт болон гацалтаас сэргийлж Z3 дуудалт бүрд тодорхой хугацааны хязгаар (`solver.set("timeout", 10000)` буюу $\le 10\text{s}$ эсвэл `rlimit`) тогтооно.
- **Хоосон баталгаа хориглох**: Батлалтыг хиймлээр хялбарчилдаг хязгаарлалтгүй аксиом (`assume true`) бичихийг хориглож, теорем батлахаас өмнө загварын тогтвортой байдлыг шалгана.
- **DDL рүү шууд хөрвүүлэх**: Батлагдсан инвариантуудыг PostgreSQL `CHECK` болон `CONSTRAINT TRIGGER` хэлбэрээр бодит схемд суулгана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Double-entry санхүүгийн дэвтэр, SaaS төлбөр тооцоо ба захиалгын төлөвийн машин (`billing state machine`), олон түрээслэгчийн хандалтын хяналт (`RBAC`/`RLS`), эсвэл тархмал зэрэгцээ гүйлгээний логикийг баталгаажуулах үед.
- **Хэрэгжүүлэх зөвлөмж:**
  - Мөнгөн дүнг хөвөгч таслалтай тоогоор (`float`) бус, заавал бүхэл атомын нэгжээр (`BIGINT` / `Int.const`) загварчилж нарийвчлалын алдаанаас сэргийлэх.
  - Z3 эсвэл TLA+-аар илрүүлсэн инвариант бүрийг PostgreSQL-ийн `CHECK` хязгаарлалт ба хойшлуулсан триггер (`DEFERRABLE INITIALLY DEFERRED`) болгон буулгах.
  - CI/CD шатанд `z3-solver` (Node/WASM) эсвэл `z3` (Python) скриптийг $\le 10$ секундийн timeout-тайгаар автоматаар ажиллуулж төлөвийн регрессийг хаах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Double Entry Ledger Fintech Expert]]
- [[SaaS Billing]]
- [[Property Mutation Testing Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\formal-spec-z3-verifier\SKILL.md`
