---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/rust-programming-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Rust Programming Expert

## Гол санаа
Rust 2024 Edition (v1.88+) дээр санах ойн аюулгүй байдал болон zero-cost abstraction бүхий өндөр гүйцэтгэлтэй систем, CLI, async микросервис (Tokio, Axum 0.8, compile-time verified SQLx) ба WebAssembly модуль бүтээх аргачлал юм. Энэ нь Brown University-ийн **Grounded Conceptual Model of Ownership & Flow-Sensitive Permissions** загвараар borrow-checker-ийн зөрчлийг таамаглалаар бус системтэй оношилж, компиляцийн үеийн баталгаажуулалттай код бичихэд тусалдаг.

## Дэлгэрэнгүй

### 1. Grounded Ownership & Flow-Sensitive Permissions (Brown University Framework)
Rust-ийн borrow checker нь хөтөлбөрийг зам ($\pi$ — variable `x`, dereference `*ptr`, struct field `record.field`, slice/array `slice[i]`) бүр дээрх урсгалд мэдрэмтгий зөвшөөрлөөр үнэлдэг:
- **R (Read)**: Өгөгдөл унших эсвэл хуулах зөвшөөрөл.
- **W (Write)**: Өгөгдлийг байран дээр нь өөрчлөх (mutate) зөвшөөрөл.
- **O (Own)**: Өгөгдлийг шилжүүлэх (move) эсвэл санах ойг чөлөөлөх (drop) зөвшөөрөл.
- **F (Flow)**: Reference-ийг функцийн хүрээнээс гадагш буцаах буюу дамжуулах зөвшөөрөл.

| Үйлдэл | `x` зам (Lender) | `y` reference (Borrower) | `*y` dereference |
| :--- | :--- | :--- | :--- |
| `let mut x = ...;` | Эхлэл: `{R, W, O}` | — | — |
| `let y = &x;` (Shared Borrow) | `W, O` алдана ➔ `{R}` | `{R, O}` | `{R}` |
| `let y = &mut x;` (Mutable Borrow) | `R, W, O` алдана ➔ `{}` (Quarantined) | `{R, O}` | `{R, W}` |
| `let z = &mut *y;` (Reborrow) | `{}` хэвээр | `R, W, O` алдана ➔ `{}` | `{R, W}` алдана ➔ `{}` |
| `z` / `y` сүүлийн ашиглалт (NLL) | `{R, W, O}` сэргэнэ | Устгагдана | Идэвхгүй |

- Borrow checker алдаа илрэхэд таамаглаж lifetime нэмэх эсвэл шаардлагагүй `clone()` хийхийн оронд **Brown's 4-Way Decision Matrix**-аар (жишээ нь quarantine төлөв гэх мэт) системтэй шийдэл гаргана.

### 2. Орчин үеийн Rust стек ба архитектурын хэв маяг
- **Async & Web/API**: **Tokio** async runtime дээр deadlock-гүй олон урсгалт pipeline, **Axum 0.8** (REST/WebSocket), **tonic** (gRPC).
- **Өгөгдлийн сан**: **SQLx** (compile-time verified SQL queries) ба **SeaORM** (`database-orm-expert`).
- **CLI & Desktop/WASM**: **Clap v4** declarative derive macros-оор CLI бүтээх, **Tauri v2** native desktop IPC command бичих (`tauri-expert`), мөн **WASM** руу zero-copy linear memory хязгаартай хөрвүүлэх (`wasm-edge-computing-expert`, `ephemeral-wasm-sandbox-executor`).
- **Type-State Pattern**: Төлөвийн шилжилтийг компиляцийн үед баталгаажуулах, мөн шаардлагатай үед `formal-spec-z3-verifier`, `formal-theorem-verifier-lean4`-аар инвариант нотлох.

### 3. NFR, Аюулгүй байдал ба чанарын инвариант
- Production замуудад `.unwrap()` / `.expect()` ашиглахгүй, `Result<T, E>` алдаа боловсруулалт мөрдөнө.
- P99 API Gateway Latency < 65ms, compile-time баталгаажуулсан SQL, OpenAPI/TypeSpec drift healing, Idempotency keys, RFC 9457 Problem Details гэрээнүүдийг мөрдөнө.
- Шалгалтыг `cargo test`, `vibes verify-gate`, болон `node scripts/check-anti-slop.js --strict` командаар баталгаажуулна.

## Практикт хэрэглэх нь
- Санах ойн аюулгүй байдал ба zero-cost abstraction шаардлагатай систем болон сүлжээний сервис бичих үед.
- Borrow-checker, lifetime, aliasing зөрчлийг Brown University-ийн зөвшөөрлийн загвараар оношилж засах үед.
- Type-State Pattern, Axum 0.8 + Tokio + SQLx сервис, Clap v4 CLI, Tauri v2 backend эсвэл WASM модуль хөгжүүлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Tauri Expert]]
- [[Formal Spec Z3 Verifier]]
- [[API Design Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\rust-programming-expert\SKILL.md`
