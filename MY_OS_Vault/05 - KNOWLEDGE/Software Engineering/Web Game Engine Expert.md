---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/web-game-engine-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Web Game Engine Expert

## Гол санаа
**Web Game Engine Expert** нь хөтөч дээр тогтвортой 60–144+ FPS-ээр ажилладаг арилжааны түвшний 2D ба 3D вэб тоглоом бүтээх архитектурын стандарт юм. Энэ нь хувьсах `requestAnimationFrame` delta-аас үүсдэг физикийн гажиг болон V8 Garbage Collection (GC)-ийн гацалтыг арилгахын тулд **Fixed-Timestep Accumulator + Render Interpolation**, **WASM физикийн хөдөлгүүрүүд** (Rapier 3D, Jolt, Havok), **Zero-GC Object Pooling**, **ECS (Entity Component System)**, **HRTF 3D орон зайн дуу**, болон **WebTransport / WebRTC netcode**-ийг хатуу мөрдүүлдэг.

## Дэлгэрэнгүй

### 1. Орчин үеийн вэб тоглоомын хөдөлгүүр ба физик (2026 Landscape)
| Хөдөлгүүр / Стек | Хэмжээс | Физикийн Backend | Гол давуу тал |
| :--- | :---: | :--- | :--- |
| **PlayCanvas Engine** | 3D | Ammo.js / Rapier WASM | Жижиг runtime (~200KB), mobile-first 60fps, дуу ба оролт суурилагдсан. |
| **Babylon.js + Havok** | 3D | Havok Physics WASM | AAA түвшний физик, native sub-stepping, character controller, convex decomposition. |
| **Three.js / R3F + Rapier / Jolt** | 3D | Rapier 3D (Rust) / Jolt (C++) | Модульчлагдсан, том экосистем, >2,000 rigid body бол Jolt оновчтой. |
| **LittleJS** | 2D | Суурилагдсан хөнгөн физик | Маш жижиг (<50KB), хурдан WebGL/2D canvas, platformer ба game jam-д тохиромжтой. |
| **PixiJS v8** | 2D | Matter.js / Rapier 2D | WebGPU 2D pipeline, мянга мянган sprite-ийг 144 FPS-ээр зурна. |
| **Needle Engine** | 3D | PhysX / Rapier | Unity/Blender-ээс Three.js руу бүрэн lifecycle-тэй экспортлоно. |

### 2. Детерминистик Game Loop: Fixed-Timestep Accumulator
Физик шинэчлэлийг `requestAnimationFrame`-ийн хувьсах `delta`-тай шууд холбох нь 120Hz/144Hz дэлгэц дээр физик нэвт гарах (tunneling) болон чичиргээ үүсгэдэг тул хатуу хориотой. Үүний оронд тогтмол алхам (`FIXED_TIMESTEP = 1 / 60`) ба хоцрогдлын хязгаар (`MAX_FRAME_TIME = 0.25`) ашиглан `alpha` интерполяци бодно:
```typescript
let frameTime = Math.min((currentTime - this.lastTime) / 1000, this.MAX_FRAME_TIME);
this.accumulator += frameTime;
while (this.accumulator >= this.FIXED_TIMESTEP) {
  this.updatePhysics(this.FIXED_TIMESTEP);
  this.accumulator -= this.FIXED_TIMESTEP;
}
const alpha = this.accumulator / this.FIXED_TIMESTEP;
this.render(alpha);
```
- **Collider дүрэм**: Хөдөлдөг динамик биетүүдэд заавал энгийн collider (`Sphere`, `Box`, `Capsule`) ашиглах; `Trimesh`-ийг зөвхөн хөдөлгөөнгүй газар нутагт (static terrain) хэрэглэнэ.

### 3. Zero-GC санах ойн удирдлага ба Object Pooling
- Render/animation tick дотор `new THREE.Vector3()`, `new Quaternion()`, `new Object3D()`, `new Bullet()` зэрэг heap объект үүсгэхийг **хатуу хориглоно**. Модулийн түвшний `_scratchVec` эсвэл `ObjectPool<T>` (`acquire()`, `release()`) ашиглана.
- **WASM Физикийн санах ой**: Rapier, Havok, Jolt дээр үүсгэсэн mesh, collider, body-г entity устах үед заавал санах ойгоос чөлөөлнө (dispose/unregister).

### 4. Оролт, 3D орон зайн дуу ба Multiplayer Netcode
- **Input**: Анхны/гуравдагч биеийн камерт `Pointer Lock` (`requestPointerLock()`), gamepad-д deadzone шүүлт (`Math.abs(val) > 0.15`) хэрэглэнэ.
- **3D Spatial Audio**: Энгийн stereo gain-ийн оронд Web Audio `PannerNode` (`panningModel = 'HRTF'`, `distanceModel = 'inverse'`) эсвэл Three.js `PositionalAudio` ашиглана.
- **Multiplayer Netcode**: WebSocket (TCP) нь пакет гээгдэхэд **Head-of-Line (HoL) blocking** үүсгэдэг тул тоглогчийн хөдөлгөөнд тохирохгүй. Үүний оронд **WebTransport (QUIC)** эсвэл **WebRTC DataChannels** ашиглаж:
  - Байрлал/хурдны тасралтгүй мэдээлэлд → unreliable, unordered datagrams.
  - Гэмтэл, буудлага, чат зэрэг чухал төлөвт → reliable streams.
  - **Client-Side Prediction & Reconciliation**: Клиент товч дармагц дотооддоо симуляци хийж tick дугаараар хадгална, сервер 20Hz–60Hz-ээр баталгаажсан төлөв буцаахад баталгаажаагүй input-уудыг дахин тоглуулж (replay) тааруулна.

### 5. NFR гэрээ ба хатуу хязгаарлалт
- **Frame Budget**: 60 FPS (`16.6 ms` төсөв) эсвэл 120 FPS (`8.3 ms`), **3 ms-ээс хэтэрсэн GC зогсолтгүй**.
- **Физик детерминизм**: Стандарт мөргөлдөөний хурдад 0 tunneling, 0 interpenetration.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: 2D/3D вэб тоглоом эсвэл физик симуляци (`@dimforge/rapier3d`, `jolt-physics`, `@babylonjs/havok`, `@react-three/rapier`) бүтээх, 120Hz/144Hz дээрх game loop-ийн чичиргээг засах, `bitECS`/`miniplex`-ээр ECS хэрэгжүүлэх, Zero-GC object pool, Gamepad/Pointer Lock, HRTF дуу, эсвэл WebTransport/WebRTC multiplayer бичих үед.
- **Хэрэгжүүлэх дараалал**:
  1. Эхлээд Fixed-Timestep Accumulator loop болон scratch/pool бүтцийг суурь болгон тавих.
  2. Динамик объектод primitive collider, статик орчинд trimesh ашиглаж, entity устгахад WASM dispose дуудах.
  3. Сүлжээтэй тоглоомд WebTransport/WebRTC datagram + client-side prediction загварыг хэрэгжүүлэх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Web 3D Graphics Expert]]
- [[WASM Edge Computing Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\web-game-engine-expert\SKILL.md`
