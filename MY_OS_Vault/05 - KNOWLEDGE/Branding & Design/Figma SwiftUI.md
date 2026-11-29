---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-swiftui)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma SwiftUI

## Гол санаа
`figma-swiftui` нь Figma дизайн болон Apple-ийн SwiftUI кодын хооронд хоёр чиглэлд (`Design → Code` ба `Code → Design`) орчуулга хийх чиглүүлэгч (router) ба суурь дүрмийн систем юм. Энэ нь HTML/CSS эсвэл React+Tailwind-ийн абсолют байрлалыг шууд хуулахын оронд дэлгэцийн агшинг үнэний эх сурвалж болгож, iOS-ийн семантик өнгө, SF Symbols болон унаган систем компонентуудыг (`NavigationStack`, `TabView`, `List`) таних зарчимд тулгуурлана.

## Дэлгэрэнгүй
### Чиглэл сонголт (Routing)
| Чиглэл | Тохиолдол | Ашиглах лавлах |
|---|---|---|
| **Design → Code** | Figma файл/фреймээс iOS төсөлд SwiftUI код бичих | `references/design-to-code.md` |
| **Code → Design** | SwiftUI view, дэлгэц, токенийг Figma файл руу оруулах | `references/code-to-design.md` |

*Хэрэв Figma URL болон `.swift` файлууд хоёулаа байгаа мөртлөө чиглэл нь тодорхойгүй бол лавлах уншихаас өмнө хэрэглэгчээс асууж баталгаажуулна.*

### Хоёр чиглэлд мөрдөх 6 дундын зарчим
1. **`get_design_context` унших аргументууд**: Figma уншихдаа `clientLanguages: "swift"`, `clientFrameworks: "swiftui"` гэж дамжуулна.
   - URL задаргаа: `figma.com/design/:fileKey/:fileName?node-id=:nodeId` → `fileKey`-г авч, `nodeId`-ийн `-` тэмдэгтийг `:` болгоно.
   - Салбар URL (`.../branch/:branchKey/:fileName`): `fileKey`-ийн оронд `branchKey`-г ашиглана.
2. **React+Tailwind гаралт нь зөвхөн бүтцийн лавлагаа**: `get_design_context`-ийн гаралт дахь `position: absolute`, пиксел хүрээ, `mix-blend-mode` давхаргуудыг SwiftUI эсвэл Figma руу шууд хөрвүүлэхгүй; **скриншот** бол хоёр чиглэлийн аль алинд нь үнэний эх сурвалж мөн.
3. **iOS HIG семантик өнгө (Tokens, not hex)**:
   - `var(--backgrounds/primary, …)` → `Color(.systemBackground)`
   - `var(--labels/secondary, …)` → `Color.secondary`
   - `var(--separators/non-opaque, …)` → `Color(.separator)`
   - Шууд RGBA/hex утгын оронд SwiftUI дээр систем өнгө, Figma дээр semantic variable collection-той холбоосыг хадгална.
4. **SF Symbols нэрээрээ хоёр талд шилжинэ (Codepoint биш)**:
   - *Design → Code*: `get_design_context` нь `<SFSymbol>{Image(systemName: "...")}</SFSymbol>` хэлбэрээр өгдөг тул тэр нэрийг яг хэвээр ашиглана.
   - *Code → Design*: `use_figma` дотор `figma.util.getSfSymbolCharacter(name)` дуудаж тэмдэгт болгоно — Unicode codepoint-г гараар хайж оруулахгүй.
5. **Унаган iOS хэв маягийг (System Pattern) таних**:
   - Том гарчиг + буцах сум + баруун товч = `NavigationStack` chrome
   - Доод талын icon + label хослол = `TabView`
   - Ижил өндөртэй давтагдах мөрүүд = `List`
   - Эдгээрийг `ZStack`/`HStack`/`.offset()`-оор гараар угсрахын оронд системийн бэлэн бүрэлдэхүүнээр орлуулна.
6. **Code → Design үед хамтрагч ур чадвар ачаалах**: `use_figma` ашиглахын өмнө заавал `figma-use`-ийг ачаална; бүтэн дэлгэц угсрах бол `figma-generate-design`, дизайн систем/компонент үүсгэх бол `figma-generate-library`-г хамт ачаална.

## Практикт хэрэглэх нь
- Swift, SwiftUI, iOS, iPhone, iPad орчинтой холбоотой Figma дизайн → SwiftUI код хөрвүүлэлт эсвэл SwiftUI → Figma тольдох (mirroring) даалгаварт ашиглана.
- Код → дизайн чиглэлд [[Figma MCP Design Manipulation (use_figma)]]-тэй хамт ажилладаг бөгөөд хөдөлгөөн нэмэх шаардлагатай үед [[Figma Implement Motion]]-ийн SwiftUI зөвлөмжтэй уялдана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma MCP Design Manipulation (use_figma)]]
- [[Figma Implement Motion]]
- [[Figma Spec]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-swiftui\SKILL.md`
