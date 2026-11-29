---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/web-3d-graphics-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Web 3D Graphics Expert

## Гол санаа
**Web 3D Graphics Expert** нь хөтчийн орчинд **WebGPU-first** (автомат WebGL2 fallback-тай) өндөр нарийвчлалтай, тогтвортой frame-rate-тэй 3D дүрслэл болон **3Dviz Protocol** буюу орон зайн үндэслэлтэй инженерчлэлийг хослуулах цогц арга зүй юм. Энэ нь **Three.js (r170+) `WebGPURenderer` ба TSL (Three Shading Language)**, **Babylon.js `WebGPUEngine`** (Snapshot Rendering, Gaussian Splatting, CSG 2.0), болон **OGL** зэрэг хөдөлгүүрүүдийг ашиглан зүгээр нэг гоёл чимэглэлийн бус, **3 хэмжээст урлал (Silhouette, Construction, Surface)** ба шинжлэх ухааны үнэн зөв байдлыг хангасан 3D үзэгдэл бүтээхэд чиглэдэг.

## Дэлгэрэнгүй

### 1. 3Dviz орон зайн сэтгэлгээ ба бүтээн байгуулалтын 10 алхам
1. **Intent & Visual Direction**: Үзэгч юу ойлгож, мэдэрч, хийх ёстойг болон харах зайг (overview, inspection, macro close-up) тодорхойлох.
2. **Object Reasoning (The 3 Scales)**: Үндсэн объектын (hero object) силуэт, пропорц, холбоос, гадаргуугийн шинжийг эхэлж шийдэх.
3. **Grounded Representation & Scientific Truth**: Шинжлэх ухаан/инженерийн дүрслэлд **Claim → Mathematical Model → Rendered Visual** гинжин хэлхээг баталгаажуулж, физик нэгж ба масштабыг ил харуулах.
4. **Construction Routing**: Шууд kit ашиглах, kit өөрчлөх, custom геометр/rig бичих, CAD/scan ашиглах, эсвэл hybrid хослуулах маршрутыг сонгох.
5. **Join Continuity & Topology**: Холбоос хэсгүүдэд тасралтгүй арьс (continuous skin), давхарласан бүрээс, эсвэл артикуляцитай механик үе эсэхийг шийдэх (`mergeGeometries` нь CSG union биш тул дотор талын далд полигоныг устгахгүйг анхаарах).
6. **Material & Lighting Direction**: PBR материалын ялгаатай шинж (металл, зөөлөн эд, чулуу, шил) ба гэрлийн чиглэлээр хэлбэрийг тодруулах.
7. **Physical Interaction & Spatial Constraints**: Collider нь дээвэр, далавч зэрэг харагдах mesh-ийг бүрэн бүрхэх; физик алхмыг `1 / 60` сек тогтмол алхмын аккумлятороор (`accumulatedTime`, clamped `Math.min(frameDelta, 0.1)`) салгах.
8. **Real Output Inspection**: Бодит хөтчийн viewport дээр олон өнцгөөс (overview, oblique, close-up) заавал шалгах.
9. **Visual Review (16-Point 3D Anti-Slop Checklist)**: Бүтцийн гажиг, хөвсөн геометр, хуурамч bloom-аар халхавчилсан алдааг засах.
10. **Honest Reporting**: Математик загвар, тоон баталгаажуулалт, уран сайхны хялбарчлалыг тодорхой зааглах.

### 2. Объект урлалын 3 хэмжээс (The 3 Scales of Object Craft)
| Хэмжээс | Шалгуур ба зарчим | Анхаарах алдаа |
| :--- | :--- | :--- |
| **Silhouette** | Өнгө, гэрэлгүйгээр цэвэр хар-цагаанаар харахад танигдах; хүрээ өөрчлөх хэсгийг normal map бус **бодит геометр**-ээр хийх. | Ижил суурь mesh-ийг зөвхөн өнгөөр ялгах. |
| **Construction** | Холбоосын зузаан, давхцал, эргэлтийн зай (clearance), цэвэр топологи. | Санамсаргүй оёдол (seam), хөвсөн хуяг/хавтан, дотоод илүү полигон. |
| **Surface** | Зөвхөн камерт харагдах зайд тохирсон PBR бүтэц ба элэгдэл. | Бүх гадаргууд жигд random procedural noise цацах. |

### 3. Орчин үеийн WebGPU хөдөлгүүр ба GPU оновчлол
- **Three.js WebGPU + TSL**: `three/webgpu` ба `three/tsl` ашигласнаар TSL Node Material нь WebGPU дээр **WGSL**, fallback үед **GLSL** болж хөрвүүлэгддэг.
- **Babylon.js WebGPUEngine**: `snapshotRendering = true` (CPU draw call-ийг 10x хүртэл хурдасгана), `GaussianSplattingMesh` (`.spz`/`.splat`/`.ply`), болон `CSG2` manifold boolean загварчлал.
- **Shared-Canvas DOM-Synced WebGL (`OGL` + `data-gl`)**: Хуудас бүрд зөвхөн **нэг shared `#gl` canvas** (`z-index: 0`) ашиглаж, олон WebGL контекст нээх хязгаарлалтаас (8–16) зайлсхийнэ; `html.gl-on [data-gl] { background: none !important; }` дүрэм мөрдөнө.
- **GPU Asset Pipeline**:
  - Текстур шахалт (75–85% VRAM хэмнэнэ): `npx @gltf-transform/cli optimize input.glb output.glb --texture-compress ktx2`
  - Геометр шахалт (WASM дээр Draco-аас 10x хурдан): `npx @gltf-transform/cli meshopt input.glb output.glb`

### 4. Хатуу хязгаарлалт (Hard Guardrails)
1. **Zero Per-Frame Allocations**: `setAnimationLoop` / `useFrame` дотор `new THREE.Vector3()`, `Matrix4`, `Quaternion`, `Object3D` үүсгэхгүй; модулийн түвшинд `scratchDummy` дахин ашиглана (`InstancedMesh` дээр 10,000+ объект шинэчлэхэд GC саатал тэглэнэ).
2. **Bounded `dpr <= 2`**: `renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2))` эсвэл `<Canvas dpr={[1, 2]}>` ашиглах.
3. **Explicit `.dispose()`**: Unmount хийхэд `BufferGeometry`, `Material`, `Texture`, `RenderTarget`-ийг заавал цэвэрлэх.
4. **Fixed-Timestep Physics & `prefers-reduced-motion: reduce`**: Физик тооцооллыг render FPS-ээс салгаж, хөдөлгөөн багасгах хэрэглэгчийн тохиргоог хүндэтгэх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: `three/webgpu`, `@react-three/fiber`, `@babylonjs/core`, `playcanvas`, `@tresjs/core`, `@threlte/core` ашиглан WebGPU/WebGL 3D үзэгдэл, шинжлэх ухааны дүрслэл, TSL/WGSL shader эсвэл процедур геометр бүтээх; `.glb` ассетыг KTX2/Meshopt-оор шахах; FPS уналт, VRAM leak, эсвэл 3D загварын бүтцийн алдааг засах үед.
- **Хэрэгжүүлэх зөвлөмж**:
  1. Загварчлалыг эхлээд **Silhouette → Construction → Surface** дарааллаар шалгаж, текстур нэмэхээс өмнө хэлбэр ба холбоосыг засах.
  2. Бүх `.glb` файлыг KTX2 + Meshopt pipeline-аар оруулж, `InstancedMesh` болон `.dispose()` цэвэрлэгээг заавал хэрэгжүүлэх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Web Game Engine Expert]]
- [[WASM Edge Computing Expert]]
- [[Senior Frontend]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\web-3d-graphics-expert\SKILL.md`
