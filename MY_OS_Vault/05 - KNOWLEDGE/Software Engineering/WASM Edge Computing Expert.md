---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/wasm-edge-computing-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# WASM Edge Computing Expert

## Гол санаа
**WASM Edge Computing Expert** нь **WebAssembly (WASM)** болон **WASI 0.2 (Preview 2) Component Model**-ийг ашиглан Edge орчин (Cloudflare Workers, Fermyon Spin, Fastly Compute) болон хөтчийн Web Worker дотор миллисекундээс бага cold-start-тай, тусгаарлагдсан, өндөр гүйцэтгэлтэй тооцоолол гүйцэтгэх инженерийн арга зүй юм. Энэ нь JavaScript-ийн үндсэн thread-ийг гацаахгүйгээр CPU-ачаалалтай ажлуудыг (криптограф, зураг/PDF боловсруулалт, AST шинжилгээ, физик симуляци) Rust/Go WASM модуль руу шилжүүлж, **WIT (WebAssembly Interface Types)** гэрээ болон **zero-copy linear memory** дамжуулалтаар аюулгүй бөгөөд хурдан ажиллуулах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Орчин ба Toolchain сонголтын матриц
| Зорилтот орчин (Target) | Санал болгох Toolchain | Интерфейс стандарт | Cold Start | Binary хязгаар |
| :--- | :--- | :--- | :---: | :---: |
| **Browser / Web Worker** | Rust + `wasm-pack` (`wasm32-unknown-unknown`) | `wasm-bindgen` | ~2–5 ms | < 300 KB (Brotli) |
| **Cloudflare Workers** | Rust `workers-rs` эсвэл импортолсон `.wasm` | JS Host Bindings | < 1 ms | < 10 MB |
| **Fermyon Spin / Wasmtime** | Rust `cargo component` (`wasm32-wasip2`) | WASI 0.2 (`wasi:http/proxy`) | < 0.5 ms | < 2 MB |
| **Polyglot Host Plugins** | Rust / Go / Zig + **Extism** | Host PDK / Shared Linear Memory | < 1 ms | < 1 MB |

### 2. WASI 0.2 Component Model ба `WIT` гэрээ
WASI 0.2 нь түүхий санах ойн заагч (raw pointer ABI)-ийн оронд хатуу төрөлжсөн **WebAssembly Interface Types (WIT)** ашигладаг:
```wit
// wit/world.wit
package vibes:crypto-engine@1.0.0;

interface payload-signer {
  record signature-result {
    algorithm: string,
    digest-hex: string,
    verified: bool,
  }
  sign-payload: func(payload: list<u8>, secret-key: string) -> result<signature-result, string>;
}

world edge-signer {
  export payload-signer;
}
```

### 3. Rust WASM оновчлол ба Zero-Copy дамжуулалт
- **Binary хэмжээг багасгах (`Cargo.toml`)**: `[profile.release]` хэсэгт `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true` тохируулж, дараа нь `wasm-opt -Oz` ажиллуулна.
- **FFI дуудлагыг цөөлөх**: Давталт дотор нэг нэг элементээр FFI дуудахын оронд `Uint8Array` эсвэл `Float32Array` бүхэл slice (`&[u8]`) дамжуулж, JS-WASM хил давах зардлыг багасгана.
- **Web Worker тусгаарлалт**: Хүнд WASM тооцооллыг хэзээ ч хөтчийн үндсэн UI thread дээр синхроноор дуудахгүй; тусгай Web Worker дотор `WebAssembly.instantiateStreaming`-ээр ачаална.

### 4. Санах ойн аюулгүй байдал ба Leak хамгаалалт
- **Bounded Linear Memory**: Олон түрээслэгчтэй (multi-tenant) эсвэл найдваргүй WASM модулиудад `WebAssembly.Memory({ initial, maximum, shared })` ашиглан хуудасны (`1 page = 64 KiB`) дээд хязгаарыг хатуу заана.
- **Explicit `.free()` + `FinalizationRegistry`**: `wasm-bindgen`-ээр буцаагдсан Rust бүтцүүдийг `try / finally` дотор заавал `.free()` дуудаж чөлөөлнө; нэмэлт хамгаалалтаар `FinalizationRegistry` бүртгэж болно.

### 5. Хатуу хязгаарлалт ба шалгах хуудас (Hard Guardrails & Checklist)
- **Zero Main-Thread Blocking**: CPU их шаарддаг WASM kernel нь зөвхөн Web Worker эсвэл Edge Isolate дотор ажиллана (`INP < 50ms` хадгалах).
- **Explicit `.free()`**: `wasm-bindgen` heap handle бүрийг JavaScript талд заавал чөлөөлж linear memory leak-ээс сэргийлнэ.
- **Hard Linear Memory Ceilings**: `WebAssembly.Memory`-ийн `maximum` хязгаар тодорхой байна.
- **Bulk Slice Transfers**: Давталт доторх FFI-ийн оронд нэг удаагийн тасралтгүй typed array slice ашиглана.
- **COOP/COEP Isolation**: `SharedArrayBuffer`-тэй олон урсгалт (multi-threaded) WASM ашиглах үед `Cross-Origin-Opener-Policy: same-origin` болон `Cross-Origin-Embedder-Policy: require-corp` HTTP header-үүдийг заавал тохируулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Криптограф hash/гарын үсэг, зураг/PDF боловсруулалт, AST parsing, физик симуляци, вектор квантизаци зэрэг CPU-эрчимтэй ажлыг JS-ээс Rust/Go WASM руу шилжүүлэх; sub-millisecond cold-start-тай WASI 0.2 edge функц байршуулах; Wasmtime эсвэл Extism ашиглан capability-based тусгаарлагдсан plugin систем зохиох үед.
- **Хэрэгжүүлэх дараалал**:
  1. Орчноосоо хамаарч `wasm-pack`, `workers-rs`, `cargo component` (`wasm32-wasip2`), эсвэл `Extism`-ийг сонгох.
  2. WIT эсвэл `wasm-bindgen` интерфейсийг бүхэл буфер (`&[u8]`) дамжуулахаар зохиомжлох.
  3. Хөтчийн хэрэглээнд Web Worker + `try/finally` `.free()` + release profile (`lto = true`, `wasm-opt -Oz`) тохиргоог баталгаажуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Web Game Engine Expert]]
- [[Web 3D Graphics Expert]]
- [[Cloudflare Workers Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\wasm-edge-computing-expert\SKILL.md`
