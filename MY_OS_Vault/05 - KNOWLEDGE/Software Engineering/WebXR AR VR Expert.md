---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/webxr-ar-vr-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# WebXR AR VR Expert

## Гол санаа
`webxr-ar-vr-expert` нь **WebXR Device API** ашиглан вэб хөтөч дээр өндөр гүйцэтгэлтэй Virtual Reality (VR), Mixed Reality (MR) болон Augmented Reality (AR) орон зайн аппликейшн бүтээх үйлдвэрлэлийн стандарт удирдамж юм. Энэхүү мэдлэг нь **Meta Quest 3/3S**, **Apple Vision Pro (visionOS)** болон гар утасны AR (Android / iOS WebKit) төхөөрөмжүүдийг хамарч, Babylon.js болон React Three Fiber (`@react-three/xr`) дээр суурилдаг. Хэрэглэгчийн дотор муухайрах (simulator/motion sickness) эрсдэлийг тэглэхийн тулд 72/90/120 FPS тогтвортой хурд, Fixed Foveated Rendering (FFR) болон 3D world-space интерфэйсийг хатуу шаарддагаараа чухал.

## Дэлгэрэнгүй

### 1. Зорилтот төхөөрөмж ба WebXR горимууд

| Төхөөрөмж / Платформ | Session Mode | Гол боломжууд |
| :--- | :--- | :--- |
| **Meta Quest 3 / 3S** | `immersive-vr`, `immersive-ar` | Бүрэн өнгөт стерео passthrough, нарийвчлалтай hand tracking, Fixed Foveation level 0–3 |
| **Apple Vision Pro (visionOS)** | `immersive-vr`, `immersive-ar` | Eye-gaze + pinch харилцан үйлчлэл, 90/120Hz дэлгэц, нууцлалын хатуу хамгаалалттай hand tracking |
| **Mobile AR (Android / iOS WebKit)** | `immersive-ar` | Гадаргуугийн hit-testing, орчны гэрлийн үнэлгээ, шуурхай хавтгай илрүүлэлт (plane detection) |

### 2. Хатуу хамгаалалт ба гүйцэтгэлийн инвариантууд (Hard Guardrails)
1. **Strict Framerate Stability & FFR Enforcement**: WebXR аппликейшн 72/90/120 FPS (Meta Quest 3 болон Apple Vision Pro дээр 90 FPS буюу P99 frame latency $< 11.1\text{ ms}$)-ийг тасралтгүй барина. Гар утасны/бие даасан headset дээр **Fixed Foveated Rendering (FFR)** level $\ge 1$ заавал идэвхжүүлнэ (захын харааны fragment shader нягтралыг бууруулснаар GPU ачааллыг 20–30% хэмнэнэ).
2. **Zero 2D HTML Overlays in Immersive Sessions**: Иммерсив WebXR сешний дотор энгийн 2D HTML DOM элементүүд харагддаггүй тул бүх HUD, цэс болон диалогийг 3D world-space хавтгай mesh эсвэл динамик canvas texture хэлбэрээр бүтээнэ.
3. **Mandatory Hit-Test Null Checks**: AR Hit-Test 0 үр дүн буцаасан үед `(0, 0, 0)` координат дээр обьект үүсгэхийг хориглоно; обьект байрлуулах үйлдлийг зөвхөн баталгаажсан hit үр дүнгээр нээнэ.

### 3. Каноник хэрэгжүүлэлтийн хэв маяг (Babylon.js & `@react-three/xr`)

**Babylon.js WebXR (`@babylonjs/core`)**:
```typescript
const xr: WebXRDefaultExperience = await scene.createDefaultXRExperienceAsync({
  uiOptions: { sessionMode: 'immersive-ar', referenceSpaceType: 'local-floor' },
  optionalFeatures: ['hit-test', 'hand-tracking', 'anchors', 'plane-detection', 'mesh-detection']
});

const fm = xr.baseExperience.featuresManager;
fm.enableFeature(WebXRFeatureName.FOVEATION, 'latest', { foveationLevel: 2 });
const handTracking = fm.enableFeature(WebXRFeatureName.HAND_TRACKING, 'latest', {
  xrInput: xr.input,
  jointMeshes: { invisible: false, scaleFactor: 1 }
});
const hitTest = fm.enableFeature(WebXRFeatureName.HIT_TESTING, 'latest', {
  testOnPointerDownOnly: false
});
```
- **Spatial Reticle байршуулалт**: `hitTest.onHitTestResultObservable` дотор `results.length > 0` шалгасны дараа `results[0].transformationMatrix.decompose(...)`-оор reticle-ийн байрлал, эргэлт, масштабыг шинэчилж, хэрэглэгч tap/pinch хийхэд зөвхөн `reticle.isVisible` үед шинэ mesh байрлуулна (`box.position.y += 0.125` зэргээр гадаргуу дээр тэгш суулгана). Ашиглаж дууссаны дараа observer, mesh, material-ийг `.dispose()` хийж цэвэрлэнэ.

**React Three Fiber (`@react-three/xr`)**:
```tsx
const store = createXRStore({ foveation: 1, handTracking: true });
// <button onClick={() => store.enterAR()}>Enter Mixed Reality</button>
// <Canvas><XR store={store}><Controllers /><Hands />...</XR></Canvas>
```

### 4. Баталгаажуулалт ба CLI/MCP
- **Anti-Slop шалгалт**: `node scripts/check-anti-slop.js --strict` ашиглан дутуу placeholder-гүй бүрэн код гаргана.
- **CLI & MCP**: `vibes skill exec webxr-ar-vr-expert <audit|eval|verify|generate|blueprint>`, MCP: `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Вэб дээр суурилсан VR, AR эсвэл Mixed Reality (Spatial Computing) аппликейшн хөгжүүлэхэд ашиглана.
- `immersive-vr` эсвэл `immersive-ar` WebXR сешн эхлүүлэх, Hand Tracking (үе мөчний байрлал, pinch дохио) болон контроллерийн харилцан үйлчлэл нэмэхэд хэрэглэнэ.
- Бодит ертөнцийн шал, ширээ, ханан дээр AR Hit-Testing ашиглан 3D загвар байрлуулах болон headset дээрх frame rate-ийг FFR-ээр оновчлоход ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Web 3D Graphics]]
- [[GLSL & Spatial Shaders]]
- [[Performance Web Vitals]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\webxr-ar-vr-expert\SKILL.md`
