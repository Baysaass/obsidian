---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/glsl-shader-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Web Shaders (GLSL, WGSL, TSL & Three.js)

## Гол санаа
Орчин үеийн вэб 3D график болон GPU тооцоололд Three Shading Language (**TSL**), **WebGPU WGSL**, болон уламжлалт **GLSL (ES 3.0)** шейдерүүдийг системтэйгээр бүтээж, оновчлох нь гүйцэтгэлийн гол тулгуур юм. TSL нь төрөл-аюулгүй (type-safe) JavaScript/TypeScript мод бүтцээр бичигдэж **WGSL (WebGPU)** болон **GLSL (WebGL2)** руу автоматаар хөрвүүлдэг бол **WGSL Compute Shaders** нь зураглал (rasterization)-гүйгээр олон мянган GPU thread-ээр зэрэгцээ физик, бөөмсийн симуляци хийх боломжийг олгодог. GPU-ийн warp архитектурт нийцсэн салаалалтгүй (branchless) математик ба зөв санах ойн зэрэгцүүлэлт нь P99 frame latency < 16.6ms (>= 60 FPS / 120 FPS XR) байлгах үндэс болдог.

## Дэлгэрэнгүй

### 1. Орчин үеийн Вэб Шейдерийн Парадигмууд

| Парадигм | Зорилтот API | Гол давуу тал | Ашиглах тохиолдол |
| :--- | :--- | :--- | :--- |
| **TSL (Three Shading Language)** | WebGPU + WebGL2 | Node модыг WGSL ба GLSL рүү хөрвүүлнэ; type-safe JS/TS синтакс. | Орчин үеийн Three.js (r170+) материал ба post-processing-ийн үндсэн стандарт. |
| **WGSL (WebGPU Shading Language)** | WebGPU native | GPU санах ойн шууд хандалт, бүтэцлэгдсэн storage buffer, atomic үйлдлүүд. | Цэвэр WebGPU апп, Babylon.js WebGPU compute, custom WebGPU pipeline. |
| **Compute Shaders** | WebGPU | GPGPU тооцоолол; rasterization болон vertex buffer-гүйгээр ажиллана. | 100,000+ particle систем, cloth physics, fluid simulation, GPU boids. |
| **GLSL (ES 3.0)** | WebGL2 fallback | Хуучин техник хангамж дээрх өргөн нийцтэй байдал. | Хуучин Three.js/Babylon.js төслүүд ба fallback pipeline. |

### 2. Three Shading Language (TSL) Node Систем
TSL нь тэмдэгт мөр залгадаг GLSL-ийг модульчлагдсан `Fn`, `uniform`, `NodeMaterial` илэрхийллээр орлуулдаг:

```typescript
import * as THREE from 'three/webgpu';
import { Fn, vec3, color, uv, time, positionLocal, sin, uniform } from 'three/tsl';

const uFrequency = uniform(3.0);
const uSpeed = uniform(1.5);

const waterWave = Fn(([freq, spd]) => {
  const coord = uv();
  return sin(coord.x.mul(freq).add(time.mul(spd)))
    .add(sin(coord.y.mul(freq).add(time.mul(spd))))
    .mul(0.5);
});

const oceanMaterial = new THREE.MeshStandardNodeMaterial();
oceanMaterial.positionNode = Fn(() => {
  const wave = waterWave(uFrequency, uSpeed);
  return positionLocal.add(vec3(0.0, wave.mul(0.2), 0.0));
})();
oceanMaterial.colorNode = Fn(() => {
  const wave = waterWave(uFrequency, uSpeed);
  return color(0x004488).mix(color(0x88eeff), wave.add(0.5));
})();
```

### 3. WebGPU Compute Shaders (TSL ба Native WGSL)
* **TSL Compute Kernel**: `StorageBufferAttribute` ба `storage(..., 'vec3', count)` ашиглан `instanceIndex`-ээр GPU дээр зэрэгцээ тооцоолол хийж `.compute(PARTICLE_COUNT)` дуудна (`renderer.compute(computeParticles)`).
* **Babylon.js ба Native WGSL**: `NodeMaterial` болон `ComputeShader` ашиглан `@group(0) @binding(...) var<storage, read_write>` буферууд дээр `@compute @workgroup_size(64, 1, 1)` цөмийг `@builtin(global_invocation_id)` индексээр гүйцэтгэнэ.
* **Branchless Advection**: WGSL цөмд үхсэн бөөмсийг дахин үүсгэхдээ `if/else`-ийн оронд `select(falseVal, trueVal, condition)` ашиглана (`p.pos = select(p.pos + p.vel * params.deltaTime, respawnPos, isDead);`).

### 4. GPU Архитектурын Гүйцэтгэлийн Дүрэм ба Хатуу Хамгаалалт (Hard Guardrails)
1. **Branching Divergence-ийг арилгах**: GPU thread-үүд lockstep warp-аар (NVIDIA: 32, AMD/Apple: 32–64 thread) ажилладаг тул `if/else` салаалалт хоёр замыг дараалан гүйцэтгэж хурдыг унагаана. Оронд нь `step()`, `smoothstep()`, `mix()`, `clamp()`, эсвэл WGSL `select()` ашиглана:
   ```glsl
   // БУРУУ: Warp салаалалт үүсгэнэ
   if (vDepth > 0.5) { color = vec3(1.0); } else { color = vec3(0.0); }

   // ЗӨВ: Branchless step функц
   color = vec3(step(0.5, vDepth));
   ```
2. **WebGPU Buffer Alignment (`std140` / `std430`)**: WGSL-ийн бүх `uniform` бүтэц 16-byte зэрэгцүүлэлтийн дүрмийг мөрдөнө (`vec3` нь 16 byte хүртэл pad хийгдэнэ); `SimParams` зэрэг struct дотор `pad : f32` талбарыг ил тодорхойлно.
3. **Precision Management**: Гар утас болон fallback GLSL шейдерийн fragment шатны эхэнд precision заавал зарлана (`precision highp float;` эсвэл `precision mediump float;`). Өнгө, normal, UV-д `mediump` (16-bit float, 2x арифметик хурд) ашиглаж, world-space координат ба гүний тооцоололд `highp` (32-bit float) үлдээнэ.
4. **CPU / Vertex шат руу шилжүүлэх**: Mesh-ийн хэмжээнд тогтмол эсвэл vertex хооронд шугаман өөрчлөгдөх утгууд (матрицын урвуу, статик гэрлийн чиглэл)-ыг олон сая пиксел бүхий fragment шейдер дотор бүү тооцоол.
5. **Процедурал Editorial Shader**: Stock зураггүйгээр 5-Octave Domain-Warped FBM (`fbm()`), film grain (`hash()`), болон органик `revealMask(uv, progress)` ашиглан кейс-стади хавтас, бүрэн дэлгэцийн бүтээлч дүрслэл хийж болно.

### 5. Зохицуулалт ба Чанарын Стандарт
* **Холбогдох ур чадварууд**: `web-3d-graphics-expert`, `web-game-engine-expert`, `ui-ux-pro-max`, `visual-ui-auditor`, `anti-slop`, `performance-web-vitals`, `webxr-ar-vr-expert`, `svg-animation-motion-expert`.
* **NFR ба Anti-Slop шаардлага**: P99 Frame Render Latency < 16.6ms (>= 60 FPS / 120 FPS XR), fragment давталтад branch divergence тэг байх, хямд neon glow ба оновчгүй бүтэн дэлгэцийн blur-ийг хориглоно (`node scripts/check-anti-slop.js --strict`).

## Практикт хэрэглэх нь
* Three.js эсвэл Babylon.js дээр тусгай (custom) shader material бичих үед.
* Хуучин GLSL шейдерүүдийг Three Shading Language (TSL) эсвэл WebGPU WGSL рүү шилжүүлэхэд.
* WebGPU Compute Shader (`@compute` workgroup, storage buffer) ашиглан бөөмс, шингэн, даавуу, boids зэрэг GPU симуляци бүтээхэд.
* Шингэн симуляци, volumetric үүл, noise-д суурилсан газарзүй (terrain), holographic shield эсвэл bloom, chromatic aberration, SSAO/GTAO, depth of field зэрэг post-processing эффект хийхэд.
* GPU-ийн гацалт, thread divergence, болон ALU зааврын тоог оновчлох шаардлага гарсан үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Web 3D Graphics & WebGPU]]
- [[Performance & Core Web Vitals]]
- [[Visual UI Auditing & Anti-Slop]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\glsl-shader-expert\SKILL.md`
