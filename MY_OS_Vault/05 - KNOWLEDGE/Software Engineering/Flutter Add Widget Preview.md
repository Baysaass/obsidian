---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-add-widget-preview)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Add Widget Preview

## Гол санаа
`Flutter Add Widget Preview` нь Flutter-ийн `widget_previews.dart` болон `@Preview` / `MultiPreview` аннотаци ашиглан UI бүрэлдэхүүн хэсгүүдийг бүтэн аппликейшний контекстээс тусгаарлан бодит цаг хугацаанд харах, турших аргачлал юм. Дизайны тууштай байдал, олон төрлийн theme (light/dark), текст томруулалт, хэмжээний хязгаарлалтыг хурдан давталтаар шалгахад чухал үүрэгтэй. Widget Previewer нь веб орчинд ажилладаг тул `dart:io`/`dart:ffi`-ийн хязгаарлалт болон package-д суурилсан asset замыг зөв зохицуулах шаардлагатай.

## Дэлгэрэнгүй

### 1. Үндсэн шаардлага ба ангилал
- **Импорт**: `import 'package:flutter/widget_previews.dart';`
- **Зорилтот элемент (`Target Elements`)**: Заавал шаардагдах аргументгүй (`no required arguments`), `Widget` эсвэл `WidgetBuilder` буцаадаг top-level функц, статик метод, эсвэл public widget конструктор/factory дээр `@Preview` тавина.
- **Олон тохиргоо ба өргөтгөл**:
  - Нэг зорилт дээр олон `@Preview` давхар тавьж эсвэл `MultiPreview` өргөтгөж олон хувилбарыг нэг дор үүсгэнэ.
  - `Preview` классыг өргөтгөн дахин ашиглагддаг custom annotation үүсгэж болно.
  - `transform()` методыг override хийснээр `const` конструктор дотор боломжгүй динамик нэр (`'$name - ${preview.brightness!.name}'`) зэрэг runtime өөрчлөлт хийнэ.

### 2. `@Preview` аннотацийн параметрүүд

| Параметр | Тайлбар |
| :--- | :--- |
| `name` | Preview хувилбарын тайлбар нэр |
| `group` | Холбоотой preview-үүдийг бүлэглэх нэр |
| `size` | `Size` объектоор хиймэл хэмжээсийн хязгаар өгөх |
| `textScaleFactor` | Фонтын хэмжээний масштаб |
| `wrapper` | State эсвэл inherited widget оруулах wrapper функц |
| `theme` | `PreviewThemeData` дэд класс буцаах функц (давхарлан хэрэглэх боломжтой) |
| `brightness` | Анхны theme горим (`Brightness.light` эсвэл `Brightness.dark`) |
| `localizations` | Хэл, бүс нутгийн тохиргоо оноох функц |

### 3. Веб орчны хязгаарлалт ба шийдэл
- **No Native APIs**: `dart:io` эсвэл `dart:ffi` ашигладаг native plugin болон дам хамаарал нь веб preview орчинд exception шиддэг тул conditional import эсвэл wrapper ашиглан mock хийнэ.
- **Asset Paths**: `dart:ui`-ийн `fromAsset` API-д `assets/my_image.png` биш `packages/my_package_name/assets/my_image.png` гэсэн package зам ашиглана.
- **Public Callbacks**: Код үүсгэлтийн шаардлагаар аннотацид өгөх callback аргумент нь `public` бөгөөд `const` байх ёстой.
- **Constraints**: Хэмжээс заагаагүй (`unconstrained`) widget нь анхдагчаар дэлгэцийн тал орчим хэмжээтэй харагддаг тул `size` параметрээр тодорхой хязгаар өгнө.
- **Build Caching**: Previewer нь build-ийг төслийн root дээрх `.widget_preview/` хавтсанд кэшлэнэ.

### 4. Жишээ код (`PreviewThemeData` ба `MultiPreview`)
```dart
import 'package:flutter/widget_previews.dart';
import 'package:flutter/material.dart';

/// Light болон Dark горимын preview автоматаар үүсгэнэ.
final class MultiBrightnessPreview extends MultiPreview {
  const MultiBrightnessPreview({required this.name});

  final String name;

  @override
  List<Preview> get previews => const [
        Preview(brightness: Brightness.light),
        Preview(brightness: Brightness.dark),
      ];

  @override
  List<Preview> transform() {
    final previews = super.transform();
    return previews.map((preview) {
      final builder = preview.toBuilder()
        ..group = 'Brightness'
        ..name = '$name - ${preview.brightness!.name}';
      return builder.toPreview();
    }).toList();
  }
}

@MultiBrightnessPreview(name: 'Primary Card')
Widget cardPreview() => const Card(
      child: Padding(
        padding: EdgeInsets.all(8.0),
        child: Text('Content'),
      ),
    );
```

### 5. Ажиллуулах ба давталтын урсгал
- **IDE (Android Studio, IntelliJ, VS Code + Flutter 3.47+)**: IDE нээхэд автоматаар асна; хажуугийн самбарын `"Flutter Widget Preview"` цэснээс харна. Бусад файлын preview-г харах бол `"Filter previews by selected file"` товчийг унтраана.
- **CLI**: Төслийн root дээр `flutter widget-preview start` ажиллуулж Chrome орчинд нээнэ.
- **State дахин ачаалах**: Глобал/статик төлөв өөрчилсөн бол баруун доод талын global hot restart; зөвхөн тухайн картын төлөвийг сэргээх бол preview картын тусдаа hot restart товчийг дарна.

## Практикт хэрэглэх нь
- Шинэ UI компонент бүтээх эсвэл одоо байгаа дэлгэцийн загварыг шинэчлэх үед бүтэн аппыг дахин бүтээлгүйгээр хурдан визуал шалгалт хийхэд ашиглана.
- Олон компонент дээр ижил theme, хэмжээ эсвэл light/dark горим шалгах шаардлагатай бол `Preview` эсвэл `MultiPreview` дэд класс үүсгэж код давхардлыг арилгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Add Widget Test]]
- [[Flutter Add Integration Test]]
- [[Flutter Build Responsive Layout]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-add-widget-preview\SKILL.md`
