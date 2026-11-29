---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-use-motion)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Motion Workflows

## Гол санаа
`figma-use-motion` нь Figma-ийн `use_figma` MCP хэрэгслээр дизайн node-ууд дээр хөдөлгөөн (animation), manual keyframe, animation style, easing болон timeline үргэлжлэх хугацааг програмчлан удирдах мэдлэгийн багц юм. Статик дизайн үүсгэхээс ялгаатай нь хөдөлгөөний API нь хэрэглэгчийн орчноос хамааран хаалттай (runtime gated) байж болох ба амрах төлөвийг харуулдаг `get_screenshot`-оор хөдөлгөөнийг шалгах боломжгүй байдаг. Тиймээс API идэвхтэй эсэхийг хурдан шалгах, зөвхөн нийтийн (public) зөвшөөрөгдсөн нэршил/талбаруудыг ашиглах, болон шаардлагатай үед `export_video` + `ffmpeg` frame sampling-аар зардал багатай баталгаажуулах нь чухал.

## Дэлгэрэнгүй

### 1. Runtime Gating ба Хязгаарлалтууд
- **Хурдан гарах дүрэм (Bail out fast)**: Motion API нь тухайн хэрэглэгчид идэвхгүй бол `"<name>" is not a supported API` алдаа шиддэг. Энэ үед дахин оролдолгүй (retry хийлгүй) шууд зогсож хэрэглэгчид мэдэгдэнэ.
- **3D ба Custom Styles тусдаа эрхтэй**:
  - 3D эргэлт, хазайлт, гүн (`TRANSFORM_3D_ROTATION_X` / `_Y`) хийхийн өмнө статик 3D орчныг эхэлж бүрдүүлэх ба motion + 3D transform API хоёулаа нээлттэй байх ёстой. Энгийн 2D хөдөлгөөнд 3D эрх шаардахгүй.
  - `TextStagger`-ийг ашиглахын өмнө заавал `figma.motion.figmaAnimationStyles()`-аас хайж илрүүлнэ; олдохгүй бол текстийн хөдөлгөөн энэ сессэд боломжгүйг тайлбарлах ба дур мэдэн бүх layer-ийн хөдөлгөөнөөр орлуулахгүй.
  - Шинэ `"figma:motion"` preset модулийн эх код зохиох боломжгүй; зөвхөн илэрсэн `TextStagger` доторх Position, Rotation, Scale, Opacity, Blur шинжүүдийг тохируулж болно.
- **`skillNames` лог**: `use_figma` дуудахдаа `figma-use` болон `figma-use-motion`-ийг таслалаар тусгаарлан дамжуулна.

### 2. Гол Motion API гадаргуу (API Surface)
| API | Үүрэг |
|---|---|
| `node.manualKeyframeTracks` | Manual keyframe-үүдийг унших/бичих (fill, stroke, effect багтана) |
| `node.applyManualKeyframeTrack(field, track)` / `removeManualKeyframeTrack(field)` | Бүх объектыг дахин бичилгүйгээр нэг track нэмэх, солих, устгах |
| `node.animationStyles` | Node дээр хэрэглэсэн animation style-ийн мета өгөгдөл |
| `node.applyAnimationStyle(styleId, presetData?)` / `removeAnimationStyle(id)` | Style хэрэглэх болон буцаж ирсэн `id`-гаар арилгах |
| `node.timelines` / `node.setTimelineDuration(id, durationSeconds)` | Агуулж буй top-level frame-ийн timeline-ийг секундээр унших/шинэчлэх |
| `node.animations` | Задарсан (resolved) keyframe өгөгдөл (зөвхөн унших, одоогоор manual tracks) |
| `figma.motion.figmaAnimationStyles()` | Figma-ийн үндсэн (first-party) animation style-уудын жагсаалт |
| `figma.getLocalCustomAnimationStylesAsync` / `createCustomAnimationStyle` | Файл дотор хадгалагдах дахин ашиглах custom animation style удирдах |

### 3. Хөдөлгөөн баталгаажуулах (`export_video` + `ffmpeg`)
`get_screenshot` зөвхөн анхны амрах төлөвийг (resting state) харуулдаг тул хөдөлгөөнийг шалгахдаа сервер талд ажилладаг `export_video`-г маш хэмнэлттэй ашиглана (~10 секундээс хэдэн минут зарцуулдаг, өртөг нь `pixels × frames`-ээр өсдөг):
1. **Үе шат (phase)-аа урьдчилан сонгох**: Гөлгөр видео биш, эхлэл/дунд/төгсгөл эсвэл stagger алхам бүрийн 4–6 frame-ийг барих нь хангалттай.
2. **Бага хэмжээнээс эхлэх**: `constraint: { type: 'WIDTH', value: 320 }`, `quality: "low"` ашиглана (жижиг текст бүрэлзвэл `WIDTH`-ийг 768+ болгоно; `constraint` орхивол 1x бүрэн хэмжээгээр гарна).
3. **Бага `fps` тавих**: Ихэвчлэн `fps: 5`, дээд тал нь `10` байхад хангалттай.
4. **Polling ба Frame задлах**: `export_video` нь animation агуулсан **top-level frame** дээр ажиллах ба `jobId` (`status: "processing"`) буцаана. `{ fileKey, jobId }`-гаар дахин дуудаж хүлээнэ. Бэлэн болсон `anim.mp4`-аас үнэгүйгээр локал `ffmpeg -ss <t> -i anim.mp4 -frames:v 1 frame_<t>.png` командаар бүх шаардлагатай frame-ийг задалж, бүх алдааг нэг багцаар засаад дахин экспорт хийнэ. Энгийн өөрчлөлт дээр export алгасна.

### 4. Pre-Flight Checklist
- [ ] Easing нь дотоод нэр (`OUT_CUBIC`) биш нийтийн `{ type: 'EASE_OUT', easingFunctionCubicBezier?: …, easingFunctionSpring?: … }` бүтэцтэй байх.
- [ ] Ease-in-out нь `EASE_IN_OUT` гэх буруу хувилбар биш, яг `EASE_IN_AND_OUT` (эсвэл `EASE_IN_AND_OUT_BACK`) enum байх.
- [ ] Хөдөлгөөн өгч буй node нь хуудасны шууд хүүхэд болох **top-level frame биш**, түүний доторх дэд node-ууд байх.
- [ ] Timeline хугацаа нь секундээр өгөгдөнө; зөвхөн `setTimelineDuration`-аар сунгах ба хэрэглэгч хүсээгүй бол богиносгохгүй.
- [ ] Текстийн хөдөлгөөн дээр `TextStagger` ашиглаж, тэмдэгт/формат/wrap-ийг хэвээр хадгална (`duration` нь нэг тэмдэгтийн биш нийт stagger үргэлжлэх хугацаа).
- [ ] Transform keyframe талбарууд нь `MOTION_*` дотоод нэр биш нийтийн нэршил (`TRANSLATION_X`, `TRANSLATION_Y`, `ROTATION`, `SCALE_X`, `SCALE_Y`, `SCALE_XY`) байх.
- [ ] Өөрчлөгдсөн node ID-уудыг заавал буцаах.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Figma файл доторх элементүүдэд keyframe нэмэх/засах, өнгө ба effect animate хийх, `TextStagger`-аар typewriter эсвэл үсэг/үг/мөрөөр гарч ирэх хөдөлгөөн хийх, локал custom animation style үүсгэж удирдах, эсвэл timeline уртыг тохируулах үед (статик дизайн дээр `figma-use` дангаараа хангалттай).
- **Хэрэглээний зөвлөмж**: Хөдөлгөөний API хаалттай алдаа гарвал шууд зогсох; `export_video`-г зөвхөн нарийн тайминг болон давхцлыг нүдээр баталгаажуулах шаардлагатай үед бага нягтрал, бага fps-ээр ажиллуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma FigJam Diagramming via MCP]]
- [[Figma Slides Creation via MCP]]
- [[Figma Weave Workflows]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-use-motion\SKILL.md`
