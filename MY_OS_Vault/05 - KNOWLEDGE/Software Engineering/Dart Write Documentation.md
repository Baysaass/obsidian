---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-write-documentation)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Write Documentation

## Гол санаа
`dart-write-documentation` нь "Effective Dart: Documentation" удирдамжид суурилан Dart код болон public API-ийн баримтжуулалтыг (`///` doc comments) цэвэр, тууштай бичих стандарт дүрмийг тодорхойлдог. Энэ нь Javadoc/TSDoc маягийн илүүц тагуудыг хориглож, оронд нь шууд ойлгогдох бүтэн өгүүлбэр, дөрвөлжин хаалтат холбоос (`[identifier]`), болон зөв байрлалыг шаарддаг. Ингэснээр `dart doc` болон `dart analyze` хэрэгслүүд алдаагүй, уншигч хөгжүүлэгчид шууд хэрэглэгдэхүйц API лавлах үүсгэх боломж бүрдэнэ.

## Дэлгэрэнгүй

### 1. Хамрах хүрээ ба бүтэц (Scope & Structure)
- **Public API-д төвлөрөх**: Зөвхөн олон нийтийн (`public`) зарлалуудыг (library, class, method, variable) баримтжуулна. Тусгайлан заагаагүй бол `_` тэмдгээр эхэлсэн `private` гишүүдийг баримтжуулахгүй.
- **Зөвхөн `///` ашиглах**: Бүх API тайлбарт дараалсан `///` мөр ашиглана; `/** ... */` блок тайлбарыг хориглоно.
- **Бүтэн өгүүлбэр**: Эхний үгийг том үсгээр эхлүүлж (жижиг үсэгтэй identifier биш бол), цэгээр төгсгөнө.
- **Эхний догол мөр (First Paragraph)**: Элементийг хураангуйлсан ганц товч өгүүлбэр байна (`dartdoc` үүнийг жагсаалтын харагдацад шууд авч ашигладаг).
- **Тусгаарлалт**: Эхний хураангуй өгүүлбэрийг үндсэн тайлбараас `///` бүхий хоосон мөрөөр тусгаарлана. `///`-гүй хоосон мөр (`\n`) үлдээвэл doc comment блок тасарна.

### 2. Өнгө аяс ба эхлүүлэх хэлбэр (Tone & Openers)
| Элементийн төрөл | Эхлүүлэх дүрэм | Зөв жишээ | Буруу жишээ |
| :--- | :--- | :--- | :--- |
| **Property / Getter / Setter** | Нэр үгийн хэллэг (Noun phrase) | `/// The radius of the sphere.` | `/// Gets the radius...` |
| **Boolean Property** | `"Whether"` үгээр эхлэх | `/// Whether the connection is active.` | `/// Gets if the connection is active.` |
| **Method / Function** | Гуравдугаар биеийн үйл үг (Third-person verb) | `/// Initializes the database.` | `/// Initialize...` / `/// This method initializes...` |

- **Давхардалгүй байх**: Кодын гарын үсэг (signature) болон нэрийг давтаж бичихгүй (`This class is a...`, `The foo method does...` гэх мэтээс зайлсхийх).

### 3. Хориглосон хэв маяг (Banned Anti-Patterns)
- **Javadoc/TSDoc таг ашиглахгүй**: `@param`, `@return`, `@returns`, `@throws`, `@exception`, `@see`, `@type` зэрэг тагийг огт хэрэглэхгүй. Оронд нь параметрийн нэр, буцаах утга, шидэгдэх алдааг (`Throws a [NetworkException] if...`) өгүүлбэртээ шингээж бичнэ.

### 4. Байрлал ба техник холболт (Placement & Resolution)
- **Annotations (`@override`)**: Doc comment нь metadata annotation-ы **өмнө** байрлана:
  ```dart
  /// Renders the widget to the screen.
  @override
  Widget build(BuildContext context) { ... }
  ```
- **Inherited Documentation**: Хэрэв `@override` гишүүний зан төлөв эцэг класс/интерфейсээс ялгаагүй бол тайлбарыг давтаж бичих шаардлагагүй (`dartdoc` автоматаар өвлөж авна).
- **Getter/Setter хос**: Хоёулаа байвал зөвхөн **getter** дээр тайлбар бичнэ (хоёуланд нь бичвэл анхааруулга гарна).
- **Default Constructor холбох**: Нэргүй үндсэн constructor руу холбохдоо `.new` синтакс ашиглана (`[ClassName.new]`, `[User.new]`).

### 5. Холбоос ба Markdown (Linking & Markdown)
- **Дөрвөлжин хаалт (`[identifier]`)**: Тухайн scope доторх параметр, класс, метод, талбар, top-level функц руу холбохдоо `[]` ашиглана; параметрт backtick (`` ` ``) хэрэглэхгүй.
- **Метод холбоосонд хаалт хийхгүй**: `[String.contains]` гэж бичнэ (`[String.contains()]` биш).
- **Түлхүүр үг ба literal**: `` `null` ``, `` `true` ``, `` `void` `` зэргийг backtick дотор бичнэ, `[]` дотор хийхгүй.
- **Scope-оос гаднах холбоос (`@docImport`)**: Номын санд import хийгдээгүй тэмдэгт рүү холбохын тулд runtime хамаарал нэмэхийн оронд файлын дээд хэсэгт `library;` дээр `@docImport` ашиглана:
  ```dart
  /// @docImport 'package:http/http.dart';
  library;

  /// To use this, you must pass a [Client].
  ```
- **Код блок**: Хэлний шошгыг заавал заана (```` ```dart ````, ```` ```sh ````). Шошгогүй үлдээвэл `dartdoc` буруу таах эрсдэлтэй.

### 6. Баталгаажуулалт (Verification)
1. `dart analyze` ажиллуулж бүх `[identifier]` холбоос `comment_references` анхааруулгагүй зөв заагдаж буйг шалгана.
2. Шаардлагатай бол `dart doc` ажиллуулж үүссэн баримт бичгийн харагдацыг нягтална.

## Практикт хэрэглэх нь
- Dart/Flutter төслийн public package, SDK, эсвэл хуваалцсан модулийн class, метод, getter бичих бүрт ашиглана.
- Код бичих явцад эсвэл PR review дээр Javadoc маягийн `@param`/`@return` бичигдсэн, `@override`-ийн доор doc comment орсон, эсвэл `dart analyze` дээр `comment_references` анхааруулга гарсан үед шууд энэ стандартаар засна.
- Эхний өгүүлбэрийг товч ганц мөр байлгаж, нарийн ширийн нөхцөл ба алдааны тайлбарыг `///` хоосон мөрийн дараах Markdown догол мөрүүдэд бичиж хэвшинэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Dart Expert]]
- [[Dart Run Static Analysis]]
- [[Dart Use Doc Examples]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-write-documentation\SKILL.md`
