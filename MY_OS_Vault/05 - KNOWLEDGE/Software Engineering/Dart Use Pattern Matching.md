---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-use-pattern-matching)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Use Pattern Matching

## Гол санаа
Dart 3-ийн pattern matching, switch expression болон destructuring нь өгөгдлийн бүтцийг (schema) шалгах болон утгыг задалж авах үйлдлийг нэг алхамд аюулгүй гүйцэтгэдэг. Төвөгтэй `if-else` гинж, олон хэлбэртэй JSON задлалт, жагсаалтын индексчилэл болон Algebraic Data Types (`sealed` class)-ийг бүрэн хамааралтай (exhaustive) байдлаар боловсруулахад энэ нь кодыг цэвэр, алдаагүй болгоно. Харин энгийн boolean нөхцөл эсвэл ганц хувьсагчийн төрөл шалгалтад (`is`) илүүц хэрэглэхээс зайлсхийх хэрэгтэй.

## Дэлгэрэнгүй

### 1. Өгөгдлийн бүтцээс хамаарсан Pattern сонголт
- **Deserialized JSON / API payload**: Map, List, Object pattern ашиглан бүтцийг баталгаажуулж утгыг шууд салгаж авна.
- **URL/Зам болон `String.split()` сегмент**: Гараар `.length`, `.first`, `.skip(1)` бичихийн оронд List pattern + rest элемент ашиглана (`['assets', ...final rest]`, `[..., final parent, _]`).
- **Олон хэлбэртэй өгөгдөл (ADT / Polymorphic)**: `sealed` class дээр Object pattern + `switch` expression ашигласнаар компайлер бүх дэд төрлийг шалгасан эсэхийг (exhaustiveness) баталгаажуулна.
- **Олон утга буцаах / Объект задлах**: Record pattern (`var (name, age) = getUserInfo();`) эсвэл олон талбар (3+) дараагийн олон мөрөнд ашиглах, nullable талбарыг promote хийх үед Object pattern (`final RunSpec(:target, :device!, :verbose) = spec;`) хэрэглэнэ.

### 2. Switch Statement vs Switch Expression
| Шинж чанар | Switch Expression | Switch Statement |
| :--- | :--- | :--- |
| **Зорилго** | Утга буцаах (expression) | Үйлдэл буюу side-effect гүйцэтгэх |
| **Синтакс** | `switch (v) { pattern => expr, }` | `switch (v) { case pattern: statements; }` |
| **Дүрэм** | Салаа бүр ганц expression, fallthrough байхгүй, заавал exhaustive байна. | Хоосон `case` дараагийнх руу шилжинэ; хоосон биш `case` автоматаар зогсоно (`break` шаардлагагүй). |

### 3. Үндсэн Pattern-ууд ба дүрэм
- **Logical-or (`||`)**: `p1 || p2` — Хоёр тал ижил нэртэй ба төрөлтэй хувьсагч зарлах ёстой.
- **Logical-and (`&&`)**: `p1 && p2` — Хоёр тал давхцсан хувьсагч зарлаж болохгүй.
- **Relational**: `==`, `!=`, `<`, `>`, `<=`, `>=` + тогтмол утга.
- **Cast (`as`)**: `pattern as Type` — Таарахгүй бол алдаа шиднэ.
- **Null-check (`?`) / Null-assert (`!`)**: `pattern?` нь `null` үед match амжилтгүй болгож non-nullable болгоно; `pattern!` нь `null` үед алдаа шиднэ.
- **Wildcard (`_`)**: Аливаа утгыг тааруулж хаяна.
- **List / Map / Record / Object**: `[a, ...rest]`, `{'key': val}`, `(a, named: b)`, `ClassName(:field)`.

### 4. Жишээ код (List, Sealed Class, Guard)
```dart
// 1. Замын сегмент шалгах (List pattern + rest + guard)
String? resolveAllowedAssetSubpath(List<String> segments) {
  if (segments case ['assets', ...final rest]
      when rest.isNotEmpty && !rest.contains('..')) {
    return rest.join('/');
  }
  return null;
}

// 2. Sealed class ба Exhaustive Switch Expression
sealed class Shape {}
class Square implements Shape { final double length; Square(this.length); }
class Circle implements Shape { final double radius; Circle(this.radius); }

double calculateArea(Shape shape) => switch (shape) {
  Square(length: var l) => l * l,
  Circle(:var radius)   => 3.14159 * radius * radius,
};

// 3. Guard (`when`) ба Logical-or (`||`), хувьсагч солих
var (a, b) = ('left', 'right');
(b, a) = (a, b);
```

### 5. Зохистой тэнцвэр ба Anti-pattern хязгаарууд
1. **Нэг хувьсагчийн promotion-д `is` ашигла**: `if (key case final String k)` гэх мэт илүүц alias үүсгэхгүйгээр `if (key is String && value != null)` бичнэ.
2. **Nullable салааг нэгтгэ**: `String` ба `null`-г ижил буцаах бол тусад нь `null => null` бичилгүй `final String? s => s` гэж бичнэ.
3. **Fast-fail шалгалтыг хадгал**: Буруу өгөгдлийг `if (raw case final Map m)` гээд чимээгүй алгасахын оронд `if (raw is! Map<String, dynamic>) throw FormatException(...)` гэж ил тод алдаа өгнө.
4. **Ганц салаа эсвэл Boolean switch-ээс зайлсхий**: `switch (cond) { true => a, false => b }`-ийн оронд `cond ? a : b` ашиглана.
5. **Ганц талбар / passthrough-д destructure хийхгүй**: Зөвхөн 1–2 талбар унших, ганц функц руу шууд дамжуулах, эсвэл length >= 2 шаарддаг `[first, ..., last]`-ийг урт нь 1 байж болох жагсаалтад хэрэглэхгүй.
6. **JSON Map pattern ба `containsKey` анхаарах зүйл**: `{'key': String? val}` pattern нь runtime дээр `map.containsKey('key')` шалгадаг тул `'key'` огт байхгүй үед `String?` байсан ч таарахгүй. Заавал байх түлхүүрийг pattern-ээр, нэмэлт (optional) түлхүүрийг `map['key'] as String?` байдлаар авна.

## Практикт хэрэглэх нь
- Олон давхар `if-else` шалгалтыг цэгцлэх, JSON болон API хариуг бүтцээр нь шалгаж задлах үед.
- `p.split(path)` эсвэл `uri.pathSegments`-ийг шалгах үед.
- `sealed` class дээр шинэ дэд төрөл нэмэгдэхэд орхигдуулахгүй байх компайл-цагийн хамгаалалт (`dart analyze`) хүсэж байгаа үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Use Path Package]]
- [[Dart Use Primary Constructors]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-use-pattern-matching\SKILL.md`
