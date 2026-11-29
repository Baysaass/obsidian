---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ephemeral-wasm-sandbox-executor)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Ephemeral WASM Sandbox Executor

## Гол санаа
Бие даасан AI агентуудын үүсгэсэн динамик код, нарийн төвөгтэй регуляр илэрхийлэл (regex) эсвэл өгөгдлийн сангийн миграцийг хост машин дээр шууд ажиллуулах нь хост файлын систем гэмтэх, Remote Code Execution (RCE), сүлжээгээр өгөгдөл алдах болон ReDoS CPU гацах ноцтой эрсдэл дагуулдаг. Харин Docker контейнер асаах нь $1{,}500\text{–}5{,}000\text{ms}$ хоцрогдол үүсгэж, гүйцэтгэл бүрт хэдэн зуун мегабайт RAM зарцуулдаг тул хурдан давталтад тохиромжгүй. **Ephemeral WASM Sandbox Executor** нь Extism, Wasmtime, болон санах ойн доторх PGlite Postgres зэрэг WebAssembly (WASM) бичил орчинг ашиглан итгэлгүй кодыг $< 5\text{ms}$ хугацаанд хатуу тусгаарлалттайгаар гүйцэтгэж, шууд санах ойгоос чөлөөлдөг.

## Дэлгэрэнгүй
### 1. Орчны тусгаарлалтын харьцуулалт (Runtime Isolation Comparison)

| Хэмжүүр | Docker Container | Node.js `vm` Module | WASM Micro-Runtime (Wasmtime / Extism) | In-Memory WASM DB (PGlite) |
| :--- | :--- | :--- | :--- | :--- |
| **Cold Start Latency** | $1{,}500\text{ms} - 4{,}000\text{ms}$ | $< 1\text{ms}$ | **$< 3\text{ms}$** | **$< 15\text{ms}$** |
| **Memory Overhead** | $100\text{MB} - 500\text{MB}$ | $< 2\text{MB}$ | **$< 8\text{MB}$** | **$< 30\text{MB}$** |
| **Isolation Barrier** | OS Namespaces / cgroups | Сул (Prototype pollution эрсдэлтэй) | **Хатуу (WASM Linear Memory)** | **Isolated In-Memory FS** |
| **CPU Starvation Defense** | OS CPU Shares | Process Event Loop гацах эрсдэлтэй | **Deterministic Fuel Counter** | Transaction Timeout |

### 2. Архитектурын үндсэн урсгал (Ephemeral WASM Sandbox Topology)
1. **Оролт (Untrusted Input)**: AI-ийн үүсгэсэн код, итгэлгүй regex эсвэл SQL миграци орж ирнэ.
2. **Түр зуурын Sandbox асаалт ($< 5\text{ms}$)**:
   - Тогтсон хэмжээтэй шугаман санах ой (Linear Memory Allocation, ж.нь $\le 64\text{MB}$ default, эсвэл $16\text{MB}$ cap).
   - CPU Fuel Quota (ж.нь 100,000 инструкц) буюу хатуу хугацааны хязгаар ($\le 500\text{ms}$).
   - Хост системийн дуудлага тэг (Zero Host System Calls — No FS / No Raw Sockets).
3. **Тусгаарлагдсан гүйцэтгэл**:
   - **WASM JS/Logic Runner**: Тооцоолол болон regex-ийг fuel хязгаартайгаар ажиллуулна.
   - **PGlite WASM DB**: Санах ой доторх PostgreSQL-д миграцийн dry-run хийнэ.
4. **Цэвэр үр дүн ба Instant Memory Eviction**: Үр дүн эсвэл rollback алдааг буцаасны дараа WASM санах ойг тэр даруй чөлөөлж ямар ч үлдэгдэл ул мөр үлдээхгүй.

### 3. Гурван үндсэн инвариант ба Hard Guardrails
- **Deterministic CPU Fueling**: Sandbox дахь логик заавал fuel/gas тоолуур (ж.нь 100,000 unit) эсвэл хатуу timeout ($\le 500\text{ms}$) хэрэглэх ба `while (true)` зэрэг хязгааргүй давталт хостыг гацаахгүйгээр шууд зогсоно.
- **Linear Memory Isolation & Immediate Freeing**: Шугаман санах ой хостоос бүрэн тусгаарлагдаж, гүйцэтгэл дуусмагц RAM-аас чөлөөлөгдөнө.
- **Atomic Database Dry-Run Rollback**: PGlite дээрх SQL миграцийн туршилт заавал `BEGIN ... ROLLBACK` атом транзакц дотор ажиллаж, диск рүү ямар ч байнгын өөрчлөлт бичихгүй.
- **No Ambient Host Privileges**: Хост файлын систем, сүлжээний сокет, environment variable руу хандах эрхийг анхнаас нь хааж, зөвхөн ил тод capability token болон typed shared buffer-аар өгөгдөл солилцоно.

### 4. Каноник хэрэгжүүлэлтийн хэв маяг (Canonical Blueprints)
**In-Memory PostgreSQL Migration Dry-Runner (`@electric-sql/pglite`):**
```typescript
const db = new PGlite();
await db.waitReady;
try {
  await db.query('BEGIN;');
  for (const statement of sqlStatements) {
    if (statement.trim()) await db.query(statement.trim());
  }
  const tablesRes = await db.query<{ tablename: string }>(
    "SELECT tablename FROM pg_tables WHERE schemaname = 'public';"
  );
  await db.query('ROLLBACK;');
  await db.close();
} catch (err) {
  await db.query('ROLLBACK;').catch(() => {});
  await db.close().catch(() => {});
}
```

### 5. Non-Functional Requirements (NFR) ба CLI
- **Cold Sandbox Boot Overhead**: $\le 5\text{ms}$.
- **Execution Overhead**: $\le 2\text{ms}$.
- **Zero Host Leakage**: 10,000 дараалсан гүйцэтгэлд санах ой эсвэл file descriptor алдагдал `0`.
- **CLI Dispatch**: `vibes skill exec ephemeral-wasm-sandbox-executor <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- AI агентын автоматаар үүсгэсэн TypeScript/JavaScript функц, өгөгдөл хувиргах скрипт болон regex илэрхийллийг ReDoS болон RCE эрсдэлгүйгээр шалгах үед ашиглана.
- Өгөгдлийн сангийн DDL/SQL миграцийг бодит сервер болон диск рүү нөлөөлөхгүйгээр PGlite WASM орчинд `BEGIN ... ROLLBACK` хэлбэрээр урьдчилан шалгах (dry-run) үед хэрэгжинэ.
- Олон мянган unit/mutation test эсвэл security fuzzing оролдлогыг Docker-ийн хүнд хоцрогдолгүйгээр хурдан тусгаарлаж ажиллуулахад тохиромжтой.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Error Resilience Expert]]
- [[Event Driven Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ephemeral-wasm-sandbox-executor\SKILL.md`
