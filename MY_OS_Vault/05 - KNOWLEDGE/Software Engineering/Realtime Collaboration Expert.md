---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/realtime-collaboration-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Realtime Collaboration Expert

## Гол санаа
Real-time collaboration систем нь олон хэрэглэгч нэг баримт бичиг эсвэл ажлын талбар дээр зэрэгцэн зөрчилгүй (conflict-free) ажиллах боломжийг олгодог. Үүний тулд state-based болон operation-based CRDT (`Yjs`, `Automerge`, `Loro`), түр зуурын presence/awareness протокол, офлайн хадгалалт (`y-indexeddb`), мөн хэвтээ байдлаар өргөжих WebSocket синк серверийг хослуулан ашигладаг. Бат бөх баталгаажуулалт, хоёртын (binary) дельта шахалт, болон түр зуурын төлөвийг үндсэн өгөгдлөөс тусгаарлах зарчмыг баримталснаар өндөр гүйцэтгэлтэй, найдвартай multiplayer орчин бүрддэг.

## Дэлгэрэнгүй

### 1. Хатуу хязгаарлалтууд (Hard Guardrails / Declarative Invariants)
- **Өрөө бүрт нэвтрэлт ба эрх шалгах**: State vector солилцохоос өмнө Hocuspocus `onAuthenticate` hook дотор JWT танилт болон баримт бүрийн read/write эрхийг баталгаажуулна (унших эрхтэй хэрэглэгчид `connection.readOnly = true` тохируулна).
- **JSON биш хоёртын дельта (Binary Deltas) хадгалах**: CRDT шинэчлэлт бүр дээр `JSON.stringify` дуудахаас зайлсхийж, авсаархан `Uint8Array` шинэчлэлтүүдийг (`Y.encodeStateAsUpdateV2`) нэмж, тогтмол хугацаанд `Y.mergeUpdatesV2`-оор нэгтгэн шахаж хадгална.
- **WebSocket `maxPayload` ба Rate Limits**: Сервер дээр `maxPayload` (жишээ нь `2 * 1024 * 1024` байт) хязгаар тогтоож, хэт том CRDT фрэймээр санах ой дүүргэхээс сэргийлнэ.
- **Түр зуурын Awareness ба Хадгалагдах төлөвийг тусгаарлах**: Хулганы байрлал, сонголтын муж зэргийг хадгалагддаг `Y.Doc` дотор биш, `requestAnimationFrame`-ээр throttle хийсэн `y-protocols/awareness`-ээр дамжуулна (`30Hz`, шугаман интерполяцитай, DB-д хадгалахгүй).
- **Хэрэглэгчийн гарал үүслээр хязгаарлагдсан Undo/Redo**: `Y.UndoManager`-г тодорхой `trackedOrigins` багцтай тохируулж, `Ctrl+Z` дарахад зөвхөн тухайн хэрэглэгчийн өөрийн өөрчлөлтийг буцаана.
- **Серверээс баталгаажсан Awareness Identity**: Клиентээс илгээсэн нэр, ID-д шууд итгэлгүйгээр `userId` болон `displayName`-ийг баталгаажсан WebSocket сесстэй холбоно.

### 2. CRDT & Multiplayer хөдөлгүүр сонгох матриц (2026)

| Хөдөлгүүр / Протокол | Өгөгдлийн загвар (Data Model) | Санах ой ба Сүлжээний хэмжээ | Офлайн нэгтгэл (Offline Merge) | Тохиромжтой хэрэглээ |
| :--- | :--- | :--- | :--- | :--- |
| **Yjs (`y-protocols`)** | Rich Text (`Y.XmlFragment`), `Y.Map`, `Y.Array` | Маш авсаархан хоёртын (`Uint8Array`) | Уугуул (`y-indexeddb` + `Y.mergeUpdates`) | Хамтран бичих редактор (Tiptap/Lexical), цагаан самбар |
| **Loro (Rust / WASM CRDT)** | Rich Text (Fugue + Peritext), Movable Tree, Map | Хурдан WASM zero-copy + time-travel түүх | Суурилагдсан shallow/full snapshot export | Шаталсан мод бүтэц (Figma/Notion-төст блок), хувилбарын граф |
| **Automerge 2.x** | JSON-төст хувиршгүй баримтын мод | Баганан хоёртын шахалт | Бүрэн учир шалтгааны түүхэн DAG | Бүтэцлэгдсэн JSON баримтын Git-төст салбарлалт/нэгтгэл |
| **Liveblocks / PartyKit** | Удирдлагатай edge rooms + Yjs/Storage | Edge WebSocket hibernation | Клиентийн автомат буфер | Multiplayer курсор, сэтгэгдэл, өрөөг хурдан нэвтрүүлэх |

### 3. Production Yjs Binary Sync + Ephemeral Awareness клиент (TypeScript)
- `Y.Doc({ gc: true })` үүсгээд эхлээд `IndexeddbPersistence` ашиглан хөтөч дээр 0ms офлайн ачаалал хийнэ.
- Дараа нь `WebsocketProvider`-аар (`params: { token: authToken }`, `maxBackoffTime: 5000`) баталгаажсан синк кластерт холбогдоно.
- Курсорын хөдөлгөөнийг `requestAnimationFrame` (`rafThrottleId`) ашиглан хязгаарлаж `provider.awareness.setLocalStateField('user', ...)`-р шинэчилнэ.

```typescript
// src/collaboration/yjs-room-manager.ts
this.ydoc = new Y.Doc({ gc: true });
this.localPersistence = new IndexeddbPersistence(`vibes-collab-${params.roomId}`, this.ydoc);
this.provider = new WebsocketProvider(params.wsEndpoint, params.roomId, this.ydoc, {
  params: { token: params.authToken },
  maxBackoffTime: 5000,
});
```

### 4. Гүйцэтгэл ба чанарын шаардлага (NFRs)
- **P99 API Gateway Latency**: `< 85ms`
- **Схем ба Алдааны гэрээ**: OpenAPI 3.1 / TypeSpec хатуу нийцэл, RFC 9457 Problem Details, `Idempotency-Key` хэрэгжилт.
- **Системийн уялдаа**: Реактив store integration, Redis pub/sub бүхий WebSocket кластеринг (`event-driven-architect`), мөн харилцааны CRDT ба реляци Postgres синк (`reactive-sync-engine-expert`)-тай уялдана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Олон хэрэглэгч нэг дор текст редактор, дизайн самбар (whiteboard), эсвэл бүтэцлэгдсэн JSON өгөгдөл дээр бодит цаг хугацаанд хамтран ажиллах болон офлайн горимд засварлаад буцаж синк хийх шаардлагатай үед ашиглана.
- **Хэрхэн хэрэгжүүлэх вэ**:
  1. Баримтын бүтэцдээ тохируулан `Yjs` (rich text/whiteboard), `Loro` (movable tree), эсвэл `Automerge 2.x` (JSON DAG)-аас сонгоно.
  2. Эхнээс нь JWT баталгаажуулалт, `maxPayload` хамгаалалт болон локал `Y.UndoManager` origin тусгаарлалтыг суулгана.
  3. Түр зуурын курсор, presence мэдээллийг `Y.Doc`-д бичихгүйгээр зөвхөн `awareness` сувгаар дамжуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Event-Driven Architect]]
- [[Reactive Sync Engine Expert]]
- [[SSE WebSocket Streaming Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\realtime-collaboration-expert\SKILL.md`
