---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-add-widget-test)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Add Widget Test

## Гол санаа
`Flutter Add Widget Test` нь `flutter_test` багцын `WidgetTester`, `Finder`, `Matcher` бүрэлдэхүүн хэсгүүдийг ашиглан Flutter UI компонентийн дүрслэл болон хэрэглэгчийн харилцан үйлдлийг (`tap`, `enterText`, `drag`, `scroll`) бүрэлдэхүүн түвшинд шалгах аргачлал юм. Энэ нь бүрэн төхөөрөмж эсвэл эмулятор шаардалгүйгээр хурдан, тусгаарлагдсан орчинд UI-ийн төлөв өөрчлөлтийг баталгаажуулдаг. Зөв frame шинэчлэлтийн функц (`pump` vs `pumpAndSettle`) болон орчны wrapper (`MaterialApp`/`Directionality`) сонгосноор тогтвортой регрессийн тест бичих боломжтой.

## Дэлгэрэнгүй

### 1. Тохиргоо ба 3 үндсэн бүрэлдэхүүн
- **Тохиргоо**: `pubspec.yaml`-ийн `dev_dependencies` хэсэгт `flutter_test` нэмж, тест файлуудыг төслийн `test/` хавтсанд `<name>_test.dart` нэршлээр хадгална.
- **`WidgetTester`**: `testWidgets()` функцээс автоматаар олгогддог, widget модыг үүсгэж харилцан үйлдэл хийдэг үндсэн интерфэйс.
- **`Finder`**: Тест орчноос widget олох хэрэгсэл (`find.text('Submit')`, `find.byType(TextField)`, `find.byKey(Key('submit_btn'))`).
- **`Matcher`**: Олдсон widget-ийн орших эсэх болон төлөвийг баталгаажуулах шалгуур (`findsOneWidget`, `findsNothing`, `findsNWidgets(2)`, `matchesGoldenFile`).

### 2. Харилцан үйлдэл ба Frame удирдлагын дүрэм

| Сценари | Хэрэгжүүлэх арга |
| :--- | :--- |
| **Статик дүрслэл** | `await tester.pumpWidget(...)` дуудаад шууд `expect()` шалгана |
| **Энгийн төлөвийн өөрчлөлт (товч дарах)** | `await tester.tap(finder);` дараа нь `await tester.pump();` дуудаж нэг frame дахин зурна |
| **Анимаци, шилжилт, async шинэчлэлт** | Үйлдэл хийсний дараа (`tester.drag(...)`) хуваарьт frame дуустал `await tester.pumpAndSettle();` дуудна |
| **Текст оруулах** | `await tester.enterText(textFieldFinder, 'Input string');` ашиглана |
| **Урт/динамик жагсаалт доторх элемент** | Харилцан үйлдэл хийхийн өмнө `await tester.scrollUntilVisible(itemFinder, 500.0, scrollable: listFinder);` дуудаж render хийлгэнэ |

### 3. Хэрэгжүүлэх 9 алхамт ажлын урсгал
1. `testWidgets('description', (WidgetTester tester) async { ... })` ашиглан тест тодорхойлно.
2. `await tester.pumpWidget(MyWidget())` дуудна (theme эсвэл чиглэл шаардвал `MaterialApp` эсвэл `Directionality`-аар орооно).
3. Зорилтот элементүүдийн `Finder` үүсгэнэ.
4. Анхны төлөвийг `expect(finder, matcher)` ашиглан баталгаажуулна.
5. Хэрэглэгчийн үйлдэл (`tap`, `enterText`, `drag`) гүйцэтгэнэ.
6. `pump()` эсвэл `pumpAndSettle()` дуудаж модыг шинэчилнэ.
7. Шинэчлэгдсэн төлөвийг `expect()`-ээр дахин шалгана.
8. `flutter test test/your_test_file_test.dart` командаар ажиллуулна.
9. Алдаатай matcher гарвал widget логик эсвэл assertion-ийг засаж давтан шалгана.

### 4. Жишээ код (`test/todo_list_test.dart`)
```dart
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:my_app/todo_list.dart';

void main() {
  testWidgets('Add and remove a todo item', (WidgetTester tester) async {
    await tester.pumpWidget(const TodoList());
    expect(find.byType(ListTile), findsNothing);

    await tester.enterText(find.byType(TextField), 'Buy groceries');
    await tester.tap(find.byType(FloatingActionButton));
    await tester.pump();

    expect(find.text('Buy groceries'), findsOneWidget);

    await tester.drag(find.byType(Dismissible), const Offset(500, 0));
    await tester.pumpAndSettle();

    expect(find.text('Buy groceries'), findsNothing);
  });
}
```

## Практикт хэрэглэх нь
- Тодорхой нэг Flutter widget эсвэл дэлгэц нь өгөгдлийг зөв харуулж, товч дарах, текст бичих, шудрах (`Dismissible`) зэрэг үйлдэлд зөв хариу үзүүлж байгаа эсэхийг шалгахад ашиглана.
- CI/CD дээр хурдан регрессийн тест болгон ажиллуулах үед бүрэн интеграцийн тестээс өмнө UI бүрэлдэхүүн бүрийг баталгаажуулахад хамгийн тохиромжтой.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Add Integration Test]]
- [[Flutter Add Widget Preview]]
- [[Dart Add Unit Test]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-add-widget-test\SKILL.md`
