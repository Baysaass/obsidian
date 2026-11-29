---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-use-primary-constructors)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Use Primary Constructors

## Гол санаа
Dart-ийн Primary Constructors (Dart 3.13+-д анхдагчаар идэвхтэй, Dart 3.12-т `primary-constructors` туршилтын тугаар ашиглана) нь классын толгой хэсэгт (class header) байгуулагч функц (generative constructor) болон instance талбаруудыг нэг дор зарлах боломжийг олгодог. Энэ нь илүүц давтагдсан бичлэгийг (boilerplate) эрс багасгаж, Primary Initializer Scope-оор дамжуулан талбаруудыг аюулгүй тооцоолж эхлүүлэх, хоосон их биеийг `;` тэмдгээр товчлох, мөн их бие доторх байгуулагчийг `new` болон `factory` товч синтаксаар бичих нөхцөлийг бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. Хувилбарын шаардлага
- **Dart 3.13 ба түүнээс дээш**: Анхдагчаар идэвхтэй.
- **Dart 3.12**: `--enable-experiment=primary-constructors` эсвэл `analysis_options.yaml` дотор `analyzer: enable-experiment: [primary-constructors]` ашиглана.
- **Dart 3.11 ба өмнөх**: Дэмжигдэхгүй.

### 2. Синтаксийн лавлах
- **Үндсэн бичлэг ба параметрийн 3 төрөл**:
  1. **Declaring Parameters (`var` эсвэл `final`)**: Класст автоматаар instance field үүсгэнэ (`class Point(final int x, var int y);`).
  2. **Initializing Parameters (`this.` эсвэл `super.`)**: Одоо байгаа талбар эсвэл эцэг классын параметрийг эхлүүлнэ.
  3. **Regular Parameters (модификаторгүй)**: Талбар үүсгэхгүй, зөвхөн эхлүүлэх үед (field initializer эсвэл `this :` дотор) хүчинтэй.
- **`const` Primary Constructor**: `const` түлхүүр үгийг классын нэрийн **өмнө** тавина:
  ```dart
  class const Point(final int x, final int y);
  extension type const Ext(int x);
  enum const MyEnum(final int x) { entry(1); }
  ```
- **Extension Types**: Заавал primary constructor ашиглана; representation талбар дээр `var` ашиглаж болохгүй (`representation_field_modifier` алдаа), `final` бичээгүй ч автоматаар `final` гэж ойлгогдоно.
- **Хоосон их биеийн цэгтэй таслал (`;`)**: `class C(int x);`, `mixin class MC;`, `mixin M;`, `extension Ext on C;` гэх мэтээр `{}`-ийг орлоно.
- **Их бие доторх хэсэг (`this ...`)**: Assertion болон нэмэлт initializer list эсвэл body бичихдээ `this : assert(x >= 0), y = y * 2;` эсвэл `this { ... }` ашиглана.

### 3. Товчилсон байгуулагчийн синтакс (Abbreviated Concise Syntax)
Класс доторх байгуулагч дээр классын нэрийг давталгүй `new` эсвэл `factory` бичнэ:
| Уламжлалт синтакс | Товчилсон синтакс |
| :--- | :--- |
| `MyClass() {}` | `new() {}` |
| `MyClass.name() {}` | `new name() {}` |
| `const MyClass();` | `const new();` |
| `const MyClass.name();` | `const new name();` |
| `factory MyClass() => ...` | `factory() => ...` |
| `factory MyClass.name() => ...` | `factory name() => ...` |

### 4. Харагдах хүрээ (Scoping) ба Алдааны дүрэм
- **Primary Initializer Scope**: Primary constructor-ийн параметрүүд нь `late` биш талбарын эхлүүлэгч болон `this :` дотор шууд харагдана (`final double area = width * height;`).
- **`late` талбарын хязгаарлалт**: `late` хувьсагч нь байгуулалтын дараа ажилладаг тул primary constructor параметрт хандах боломжгүй (compile-time error).
- **Shadowing**: Primary initializer scope дотор параметр нь ижил нэртэй талбарыг сүүдэрлэнэ; харин `late` эхлүүлэгч дотор параметр харагдахгүй тул талбарыг заана.
- **Redirecting шаардлага**: Primary constructor-той анги (extension type-аас бусад) доторх бусад бүх generative constructor нь заавал primary constructor руу redirect (`new zero() : this(0, 0);`) хийх ёстой.
- **Өөрчлөлт ба давхар эхлүүлэлт хориотой**: Эхлүүлэх үе шатанд параметрт утга оноох (`p++`), эсвэл талбарыг declaration болон `this :` хоёуланд нь зэрэг эхлүүлэх нь compile error болно.

| Алдааны код / Нөхцөл | Шалтгаан | Шийдэл |
| :--- | :--- | :--- |
| **Invalid Late Access** | `late` талбар дотор primary параметрийг дуудах | `late`-ийг болиулах эсвэл өөр non-late талбараар дамжуулах. |
| `fieldInitializedInInitializerAndDeclaration` | Талбарыг зарлахдаа болон `this :` дотор давхар эхлүүлэх | Нэгийг нь устгах. |
| `nonRedirectingGenerativeConstructorWithPrimary` | Primary руу redirect хийхгүй байгуулагч бичих | `: this(...)` болгон redirect хийх эсвэл устгах. |

### 5. Шилжилтийн жишээ (Refactoring)
```dart
// Өмнө
class Rect {
  final double width;
  final double height;
  final double area;
  Rect(this.width, this.height) : assert(width >= 0), area = width * height;
  Rect.square(double side) : this(side, side);
}

// Дараа (Primary Constructor + Concise Redirect)
class Rect(final double width, final double height) {
  final double area = width * height;
  this : assert(width >= 0);
  new square(double side) : this(side, side);
}
```

## Практикт хэрэглэх нь
- Dart 3.13+ төсөл дээр DTO, модель класс, `sealed` дэд төрлүүд, `enum`, `extension type`-ийг цэвэр, богино бичих үед.
- Хуучин классыг `dart fix` болон гарын авлагын дагуу primary constructor эсвэл in-body concise `new(...)` / `factory` синтакс руу шинэчлэх үед.
- `this :` initializer list болон `Primary Initializer Scope` ашиглан тооцоологдсон талбаруудыг цэгцлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Use Pattern Matching]]
- [[Dart Use Doc Examples]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-use-primary-constructors\SKILL.md`
