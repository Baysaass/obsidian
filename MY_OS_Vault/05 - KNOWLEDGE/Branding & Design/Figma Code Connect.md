---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-code-connect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Code Connect

## Гол санаа
**Figma Code Connect** нь Figma дахь нийтлэгдсэн (published) UI компонентуудыг бодит кодын сангийн компонентуудтай холбох **parserless template (`.figma.ts`)** файлуудыг үүсгэж, арчлах стандарт процесс юм. Энэ ур чадвар нь `figma.connect()` ашигладаг `.figma.tsx` форматыг биш, харин `` figma.code`...` `` tagged template ашигладаг `.figma.ts` файлыг үүсгэдэг гэдгээрээ онцлог. Ингэснээр хөгжүүлэгчид болон AI хэрэгслүүд Figma загвараас шууд зөв prop, import зам, үүрлэсэн (nested) дүрслэл бүхий бодит код авч чадна.

## Дэлгэрэнгүй

### Урьдчилсан нөхцөл ба хатуу хязгаарлалт
- **Зөвхөн `.figma.ts` + `` figma.code`...` ``**: Хэзээ ч `.figma.tsx` эсвэл `figma.connect()` үүсгэхгүй (хэрэв `.figma.tsx` байгаа бол хөндөхгүйгээр `.figma.ts` нэмнэ).
- **Орчны шаардлага**: Figma MCP сервер холбогдсон, компонент Figma Team Library-д **published** хийгдсэн, мөн **Organization** эсвэл **Enterprise** багцтай байх ёстой.
- **URL ба TypeScript**: Figma холбоос заавал `node-id` параметртэй байна. `tsconfig.json`-д `"types": ["@figma/code-connect/figma-types"]` нэмсэн байна.

### 6 алхамт ажлын урсгал
1. **Figma URL задлах**: `fileKey` болон `nodeId`-г салгаж авна (`branch/:branchKey` URL бол `:branchKey`-г `fileKey` болгоно). `nodeId` дахь зураасыг хоёр цэг болгоно (`4185-3778` $\rightarrow$ `4185:3778`).
2. **Холбогдоогүй компонент илрүүлэх**: `get_code_connect_suggestions({ fileKey, nodeId, excludeMappingPrompt: true })` дуудаж буцаасан `mainComponentNodeId`-г авна.
3. **Компонентын шинж чанар татах**: `mainComponentNodeId` бүрээр `get_context_for_code_connect` (`clientFrameworks`, `clientLanguages` нь `figma.config.json` болон төслөөс тодорхойлогдоно) дуудаж `TEXT`, `BOOLEAN`, `VARIANT`, `INSTANCE_SWAP`, `SLOT` жагсаалтыг авна.
4. **Кодын компонентийг олох**: `figma.config.json`-ийн `paths`, `importPaths` болон кодын сангаас тохирох компонентийг олж `Props` интерфейсийг уншин хэрэглэгчээр баталгаажуулна.
5. **`.figma.ts` загвар бичих**: `figma.config.json`-ийн `include` замд `ComponentName.figma.ts` үүсгэнэ.
6. **Шалгах (Validate)**: Бичсэн файлыг буцаан уншиж формат, бүх шинж чанарын бүрэн байдал, төрлийн нийцлийг шалгана.

### Property Mapping ба `instance.*` API

| Figma шинж чанар / Хайлт | Ашиглах метод | Буцах утга / Зориулалт |
| :--- | :--- | :--- |
| `TEXT` | `instance.getString('Name')` | Текст утга (`string`) |
| `BOOLEAN` | `instance.getBoolean('Name', { true: ..., false: ... })` | Boolean эсвэл хөрвүүлсэн утга |
| `VARIANT` | `instance.getEnum('Name', { 'FigmaVal': 'codeVal' })` | Бүх enum утгыг **бүрэн (exhaustive)** буулгах |
| `INSTANCE_SWAP` | `instance.getInstanceSwap('Name')` | `InstanceHandle \| null` (`executeTemplate()` дуудна) |
| `SLOT` | `instance.getSlot('Name')` | `ResultSection[] \| undefined` (чөлөөт контент бүс) |
| Хүүхэд instance | `instance.findInstance('LayerName', opts?)` | `InstanceHandle \| ErrorHandle` |
| Текст давхарга | `instance.findText('LayerName', opts?)` | `TextHandle` (`.textContent`) \| `ErrorHandle` |
| Холбогдсон хүүхэд | `instance.findConnectedInstance('id', opts?)` | `InstanceHandle \| ErrorHandle` |

- `SelectorOptions`: `{ path?: string[], traverseInstances?: boolean }`. Үүрлэсэн instance доторх давхаргыг хайхад `traverseInstances: true` заавал хэрэгтэй.

### Нийтлэг алдаа ба дүрмүүд (Rules & Pitfalls)
1. **Тэмдэгт мөрөөр залгахгүй**: `executeTemplate().example` нь `ResultSection[]` объект тул `+` эсвэл `.join()` ашиглавал `[object Object]` болно. Заавал `` figma.code`${a}${b}` `` дотор интерполяци хийнэ.
2. **`hasCodeConnect()` шалгалт тавихгүй**: Зөвхөн `if (icon && icon.type === 'INSTANCE')` гэж шалгаад шууд `icon.executeTemplate().example` дуудна.
3. **`ErrorHandle`-аас сэргийлэх**: `findInstance()`, `findText()` амжилтгүй үед `null` биш truthy `ErrorHandle` буцаадаг тул заавал `type === 'INSTANCE'` шалгана.
4. **Интерполяцийн дүрэм**: String утгыг хашилтад (`variant="${variant}"`), instance/section-ийг хаалтад (`icon={${iconCode}}`), `getSlot()` үр дүнг шууд tag дотор (`<Card>${content}</Card>`), boolean-ийг нөхцөлөөр (`${disabled ? 'disabled' : ''}`) бичнэ.
5. **Зохиомол prop нэмэхгүй**: Кодын `Props` интерфэйст байхгүй шинж чанар зохиохгүй; тохирох prop байхгүй бол алгасна. Хүүхэд компонентийг хэзээ ч гараар JSX бичиж (hardcode) орлуулахгүй.

### Стандарт `.figma.ts` загварын жишээ
```ts
// url=https://figma.com/design/abc123/MyFile?node-id=42-100
// source=src/components/Button.tsx
// component=Button
import figma from 'figma'
const instance = figma.selectedInstance

const label = instance.getString('Label')
const variant = instance.getEnum('Variant', { 'Primary': 'primary', 'Secondary': 'secondary' })
const disabled = instance.getBoolean('Disabled')
const icon = instance.getInstanceSwap('Icon')
const iconCode = icon && icon.type === 'INSTANCE' ? icon.executeTemplate().example : undefined

export default {
  example: figma.code`<Button variant="${variant}" ${disabled ? 'disabled' : ''} ${iconCode ? figma.code`icon={${iconCode}}` : ''}>${label}</Button>`,
  imports: ['import { Button } from "primitives"'],
  id: 'button',
  metadata: { nestable: true }
}
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Хэрэглэгч Code Connect, Figma компонентийг кодын компоненттой холбох, design-to-code mapping, эсвэл `.figma.ts` файл үүсгэх/шинэчлэх хүсэлт өгөх үед ашиглана.
- **Анхаарах зүйл**: `VARIANT` шинж чанар бүрийн бүх утгыг `getEnum`-д бүрэн жагсаах шаардлагатай; дутуу үлдээсэн утга чимээгүй `undefined` болж эвдэрнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Code Workflows]]
- [[Design System Architecture]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-code-connect\SKILL.md`
