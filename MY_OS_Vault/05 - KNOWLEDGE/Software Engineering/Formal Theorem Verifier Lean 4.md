---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/formal-theorem-verifier-lean4)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Formal Theorem Verifier Lean 4

## Гол санаа
Unit болон integration тестүүд нь зөвхөн шалгасан замуудад алдаа байгааг л илрүүлж чадах болохоос захын тохиолдлуудад (edge cases) алдаа огт байхгүй гэдгийг математикаар баталгаажуулж чадахгүй. **Formal Theorem Verifier Lean 4** нь санхүүгийн бүртгэлийн дэвтэр (fintech ledgers), ухаалаг гэрээ (smart contracts), криптограф протокол, болон төлбөр тооцооны төлөвийн машинууд (billing state machines) зэрэг өндөр эрсдэлтэй системүүдэд зориулсан математик баталгаажуулалтын хатуу шүүлтүүр (Mathematical Zero-Hallucination Gate) юм. Энэ нь **Interactive Theorem Proving (ITP)** аргаар домайны инвариантуудыг Lean 4 теорем болгон кодчилж, `sorry` эсвэл баталгаажаагүй `axiom` ашигласан өөрчлөлтийг CI/PR шатанд шууд хориглодог.

## Дэлгэрэнгүй

### Үндсэн гурван тулгуур
1. **Interactive Theorem Proving (ITP)**: Домайны чухал инвариантуудыг Lean 4-ийн албан ёсны теорем болон inductive төрлүүд (`inductive`, `structure`) болгон томьёолно.
2. **Automated Tactic Verification**: `lake build` эсвэл Lean 4 REPL subprocess ажиллуулж, `simp`, `omega`, `bv_decide`, `induction`, `rfl` зэрэг тактикуудаар баталгааг автоматаар шалгана.
3. **Formal Invariant Translation**: TypeScript эсвэл Rust хэл дээрх төлөвийн машинуудыг Dafny болон Lean 4 лемма руу хөрвүүлж, баталгаа амжилтгүй болох эсвэл `sorry` агуулсан тохиолдолд PR нэгтгэхийг (merge) татгалзана.

### Заавал баримтлах хатуу хязгаарлалтууд (Hard Guardrails)
- **Zero `sorry` or `admit` Stubs**: `sorry`, `admit` эсвэл дутуу баталгаа агуулсан Lean 4 файлыг хэзээ ч merge хийхгүй; CI дээр `warningAsError = true` (`-DwarningAsError=true`) горимоор хөрвүүлнэ.
- **Zero Custom Unchecked Axioms**: Баталгааны үүргийг алгасах зорилгоор дурын `axiom` зарлахгүй; таамаглалуудыг теоремын нөхцөл (hypotheses) болгон ил тод загварчилна.
- **Exact Integer & BitVector Arithmetic**: Валют, дансны үлдэгдэл, протоколын тоолуурыг `Float` төрлөөр биш, харин `Int`, `Nat`, эсвэл тогтмол өргөнтэй `BitVec n` төрлөөр загварчилна.
- **Pinned Toolchain & Mathlib Revision**: `lean-toolchain` файлд Lean хөрвүүлэгчийн яг тодорхой хувилбарыг, `lakefile.toml` файлд `mathlib`-ийн тодорхой Git revision-ийг түгжинэ (`autoImplicit = false`).
- **Decidable Tactics First**: Баталгааг хурдан бөгөөд арчлахад хялбар байлгахын тулд детерминистик шийдлийн аргуудыг түрүүнд ашиглана:
  - `omega` — шугаман бүхэл тооны арифметик (linear integer arithmetic)
  - `bv_decide` — тогтмол өргөнтэй бит-вектор (bit-blasting for `BitVec`)
  - `decide` — төгсгөлөг шийдэгдэх нөхцөлүүд (finite decidable propositions)
- **Spec-to-Implementation Conformance Bridge**: Батлагдсан Lean 4 теорем бүрийг продакшн кодын эсрэг ажиллах property-based conformance тесттэй (`fast-check` эсвэл `proptest`) хослуулна.

### Гол баталгаажуулалтын загварууд (Production Blueprints)

1. **Давхар бичилтийн тэнцэл (`balance_conservation`)**: Бүх бичилтийн `debit = credit` байвал нийт үлдэгдлийн нийлбэр `0` байхыг жагсаалтын индукцээр (`induction entries`) батална.
```lean
theorem balance_conservation (entries : List LedgerEntry)
    (h : ∀ e ∈ entries, e.debit = e.credit) :
    balanceSum entries = 0 := by
  induction entries with
  | nil => rfl
  | cons head tail ih =>
    have h_head : head.debit = head.credit := h head (List.Mem.head tail)
    have h_tail : ∀ e ∈ tail, e.debit = e.credit := fun e mem => h e (List.Mem.tail head mem)
    unfold balanceSum
    simp [h_head]
    exact ih h_tail
```

2. **Шилжүүлгийн хадгалалт ба сөрөг бус үлдэгдэл (`omega`)**: Мөнгөн шилжүүлэг нь нийт мөнгөний нийлбэрийг өөрчлөхгүй бөгөөд үлдэгдлийг сөрөг болгохгүйг `split <;> omega` тактикаар батална.
3. **Төлөвийн машины аюулгүй байдал (`canceled_is_absorbing`)**: Захиалга `.canceled` төлөвт орсон бол бусад үйл явдлаар (`SubEvent`) буцаж `.pastDue` эсвэл өөр төлөвт шилжихгүйг `cases ev <;> rfl` ашиглан батална.
4. **64-битийн overflow хамгаалалт (`bv_decide`)**: `BitVec 64` дээрх шимтгэлийн тооцоо үндсэн дүнгээс хэтрэхгүйг `bv_decide`-аар шалгана.
5. **Автомат CI шүүлтүүр (`Lean4VerifierEngine`)**:
   - Эхлээд `/\b(sorry|axiom)\b/` regex шалгалтаар хуурамч эсвэл дутуу баталгааг шууд буцаана.
   - Дараа нь `lean <file>` subprocess дуудаж `code === 0 && stderr.trim().length === 0` үед л баталгаажсанд тооцно.

### Гүйцэтгэл ба Интеграцчилал
- **Model Cascade**: `Gemini 4 Carbon`, `Gemini 4 Neon`, `Grok 4.7 High Fast`, `Claude Sonnet 5.5 High`, `Gemini 4 Pro` (Fallback: `Gemini 3.8 Flash`, `Claude Opus 4.6`, `Grok 4.6 High Fast`).
- **CLI & MCP**: `vibes skill exec formal-theorem-verifier-lean4 <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_critic_validate`, `vibes_verify_invariants`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Санхүүгийн ledger, дансны шилжүүлэг, давхар бичилтийн (double-entry) баланс хадгалалтыг математикаар батлах шаардлагатай үед.
  - Subscription/billing-ийн төлөвийн шилжилтүүдэд хориотой шилжилт (жишээ нь `canceled` -> `pastDue`) үүсэхгүй байх баталгаа гаргахад.
  - 64-битийн тооцоолол, шимтгэл бодолтод integer overflow болон wrap-around гарахгүйг нотлох үед.
- **Хэрэгжүүлэх дараалал**:
  1. `lean-toolchain` болон `lakefile.toml` (`warningAsError = true`, `autoImplicit = false`) тохируулна.
  2. Валют болон төлөвийг `Int`, `Nat`, `BitVec n`, `inductive` төрлөөр тодорхойлно.
  3. `omega`, `bv_decide`, `induction` ашиглан теоремоо баталж, `sorry`/`axiom` огт байхгүйг шалгана.
  4. Продакшн TypeScript/Rust код дээр `fast-check` эсвэл `proptest`-ээр ижил инвариантыг давхар шалгаж conformance гүүр үүсгэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Formal Spec Z3 Verifier]]
- [[Double-Entry Ledger FinTech Expert]]
- [[Property & Mutation Testing Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\formal-theorem-verifier-lean4\SKILL.md`
