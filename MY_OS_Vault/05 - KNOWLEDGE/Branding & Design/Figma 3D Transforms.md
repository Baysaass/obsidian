---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-3d-transforms)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma 3D Transforms

## Гол санаа
**Figma 3D Transforms** нь энгийн 2D эргүүлэлтээр (`node.rotation`) илэрхийлэх боломжгүй гүн (depth), алслалт (perspective), Z-тэнхлэгийн шилжилт, налалт (tilt), изометрик байрлал, карт эргүүлэх (card flip) болон параллакс давхаргуудыг Figma Plugin API ашиглан бүтээх аргачлал юм. Энэ нь элемент бүрийн `transform3d`, контейнерийн хамтын 3D орон зай болох `scene3d`, мөн эргэх цэг буюу `transformOrigin` гэсэн гурван үндсэн талбарын зөв шатлал дээр тулгуурладаг. Ингэснээр 3D дүрслэл гажилтгүй (frustum эсвэл дэвсгэр огтлолцолгүй) бодитой харагддаг.

## Дэлгэрэнгүй

### 3D хувиргалтын гурван үндсэн талбар

| Талбар | Аль зангилаанд байх | Үүрэг |
| :--- | :--- | :--- |
| `node.transform3d` | Дурын node | Элементийн тухайн 3D байрлал ба эргэлт |
| `node.scene3d` | Зөвхөн `FRAME` / `COMPONENT` / `INSTANCE` | Доторх хүүхэд элементүүдийн хуваалцах 3D орон зай |
| `node.transformOrigin` | Дурын node | Эргэлт хийх тулгуур цэг (pivot point) |

### Талбар бүрийн бүтэц ба дүрэм
1. **`transform3d` (Per-element pose)**:
   - Бичих бүтэц: `{ type: 'FIXED_ORDER', translateZ, rotateX, rotateY, rotateZ, backfaceVisible?, visible? }`.
   - `translateZ` болон гурван `rotate*` (градусаар) заавал шаардлагатай; `backfaceVisible`, `visible` нь сонголттой бөгөөд анхдагчаар `true`.
   - Энд **`perspective` болон X/Y шилжилт байхгүй**: X/Y байрлалыг `node.x` / `node.y`-аар өгч, дараа нь `transform3d` ашиглана. Эргэлт нь Z $\rightarrow$ Y $\rightarrow$ X дарааллаар хийгдэж, `translateZ` нь хамгийн сүүлд **эцэг контейнерийн** Z тэнхлэгийн дагуу үйлчилнэ.
   - Утга онооход бүхэл объект солигддог тул нэг тэнхлэгийг өөрчлөхдөө одоогийн утгыг уншиж spread (`...`) хийж буцааж бичнэ. `{ type: 'NONE' }` нь 3D хувиргалтыг арилгана. `type: 'FREEFORM'` (CSS `matrix3d`-аас импортлогдсон) нь зөвхөн уншигдах (read-only) төрөл юм.
2. **`scene3d` (Контейнерийн 3D орон зай)**:
   - Бичих бүтэц: `{ perspective, preserve3d, visible? }` (зөвхөн `FRAME`, `COMPONENT`, `INSTANCE` дээр).
   - `preserve3d: true` үед хүүхдүүд нэг 3D орон зайг хуваалцаж гүнээрээ давхцах боломжтой; `preserve3d: false` (анхдагч) үед хүүхдүүд контейнерийн хавтгай дээр бууна. `null`/`undefined` бичиж цэвэрлэнэ.
3. **`transformOrigin` (Эргэх цэг)**:
   - Бичих бүтэц: `{ x: { unit, value }, y: { unit, value } }`, `unit` нь `'PERCENT'` (50 = төв) эсвэл `'PIXELS'` байна.

### Алслалт (Perspective) тогтоох дараалал
1. **Тодорхой заавар хүндэтгэх**: Хэрэглэгч perspective хүсвэл эерэг зай, orthographic / isometric / "no perspective" гэвэл `perspective: -1` ашиглана.
2. **Автомат perspective**: Бодит орон зай, гүн, дэлгэцээс товойх/цаашлах утга илэрхийлсэн эсвэл **ганц node зөвхөн X эсвэл Y тэнхлэгээр эргэх** үед автоматаар perspective нэмнэ.
3. **Эргэлзээтэй үед**: Шинэ хүсэлтэд perspective нэмэх эсэхийг асуух ба хариугүй үргэлжлүүлэх бол perspective-гүй (`-1`) хийнэ. Эерэг perspective-ийн зайг тухайн объект/сцений хамгийн урт хэмжээсийн **80%-аас багагүй** байхаар сонгоно.

### Бүтцийн хатуу дүрмүүд ба Gotchas
- **Дэвсгэртэй эцэг (Filled parent) дотор тусгаарлах**: Fill-тэй контейнер дээр шууд `preserve3d: true` тавибал эргэсэн хүүхэд дэвсгэрийг нэвт зүснэ. Иймд дэвсгэртэй эцгийг `preserve3d: false` (perspective-ийг эндээ хадгална) үлдээж, дотор нь ил тод завсрын frame үүсгэж `preserve3d: true` болгоно.
- **Нэг давхаргад `scene3d` perspective ба `transform3d`-г хамт тавихгүй**: Хэрэв нэг node аль алиныг нь зэрэг агуулбал perspective эхэлж хүүхдүүдэд суугаад дараа нь хувирдаг тул куб нь **frustum** (огтлогдсон пирамид) болж гажина. Гаднах контейнер `scene3d`, завсрын frame `transform3d`, дотор нь хүүхдүүд байрлана.
- **`preserve3d: true` frame дээр opacity, blend mode, effects, clipping ажиллахгүй**: Бүлгээр нь бүдгэрүүлэх бол `preserve3d: false` өвөг зангилаа эсвэл тусдаа тунгалаг wrapper дээр тавина.
- **Түлхүүр үгсийг тэмдэг болгох**:
  - Хойш налах ("tilt it back") $\rightarrow$ эерэг `rotateX`; урагш налах $\rightarrow$ сөрөг `rotateX`.
  - Хажуу тийш эргүүлэх $\rightarrow$ `rotateY`.
  - Хаалга/ном шиг ирмэгээр нээгдэх $\rightarrow$ `transformOrigin`-ийг нугасны ирмэгт (`x: 0%, y: 50%` гэх мэт) шилжүүлнэ.
  - Картын хоёр тал эргүүлэх (card flip) $\rightarrow$ урд/ар тал дээр `backfaceVisible: false` тохируулж, ар талыг `rotateY: 180` болгоно.
- **Анимац ба орчны шалгалт**: Хөдөлгөөнтэй бол `manualKeyframeTracks` болон `animationStyles`-ийг уншиж `figma-use-motion` ур чадвартай хослуулна. `node.transform3d === undefined` буцаавал тухайн орчинд 3D хувиргалт идэвхгүй байна гэсэн үг; `use_figma` дуудахаас өмнө `figma-use` ур чадварыг ачаална.

### Жишээ код (Plugin API)
```javascript
const container = await figma.getNodeByIdAsync('123:456'); // FRAME
container.scene3d = { perspective: 800, preserve3d: true };
for (let i = 0; i < container.children.length; i++) {
  const child = container.children[i];
  child.transform3d = {
    type: 'FIXED_ORDER',
    translateZ: 10 * i,
    rotateX: 0,
    rotateY: 25 * i,
    rotateZ: 0
  };
}
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Figma дээр гүн, алслалт, карт эргүүлэлт, параллакс давхарга, изометрик болон 6 талт куб, 3D тойруулга (carousel) хийх үед ашиглана. Харин хавтгай дээрх энгийн эргэлтэд 2D `rotation` ашиглана.
- **Баталгаажуулалт**: Тохируулсны дараа `transform3d` / `scene3d` утгыг буцааж уншихаас гадна зураг экспорт хийж (render) эргэлтийн тэмдэг (+/-) болон гүний давхцлыг нүдээр шалгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Use & Plugin API]]
- [[Figma Motion & Keyframes]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-3d-transforms\SKILL.md`
