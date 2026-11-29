---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-add-integration-test)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Add Integration Test

## Гол санаа
`Flutter Add Integration Test` нь бодит төхөөрөмж эсвэл эмулятор дээр аппликейшний бүтэн хэрэглэгчийн урсгалыг (`end-to-end`) автоматаар шалгах `integration_test` багц болон `Flutter Driver`-ийн тохиргоог зааварчилдаг. Шууд статик тест бичихийн оронд эхлээд Dart/Flutter MCP серверээр аппыг интерактив байдлаар ажиллуулж widget мод болон харилцан үйлдлийн дарааллыг баталгаажуулснаар тогтвортой, алдаа багатай тест бүтээдэг. Мөн Chrome, Android, Firebase Test Lab дээр ажиллуулах болон timeline гүйцэтгэлийн хэмжилт (`profiling`) хийх загварыг агуулдаг.

## Дэлгэрэнгүй

### 1. Төслийн тохиргоо ба хамаарал (`Setup & Dependencies`)
1. `pubspec.yaml` файлд хөгжүүлэлтийн хамаарлуудыг нэмнэ:
```bash
flutter pub add 'dev:integration_test:{"sdk":"flutter"}'
flutter pub add 'dev:flutter_test:{"sdk":"flutter"}'
```
2. Entry point (`lib/main.dart` эсвэл `lib/main_test.dart`) дотор `package:flutter_driver/driver_extension.dart` импортолж, `runApp()`-аас өмнө `enableFlutterDriverExtension();` дуудна.
3. Тестэд найдвартай олохын тулд чухал widget-үүдэд `ValueKey('login_button')` гэх мэт `Key` онооно.

### 2. MCP-ээр интерактив судалгаа хийх
Статик тест бичихээс өмнө Dart/Flutter MCP хэрэгслээр аппын төлөвийг шалгана:
- `launch_app` (`target: "lib/main_test.dart"`): Аппыг эхлүүлж DTD URI авна.
- `get_widget_tree`: Боломжит `Key`, `Text`, widget `Type`-уудыг илрүүлнэ.
- `tap`, `enter_text`, `scroll`: Хэрэглэгчийн урсгалыг туршина.
- `waitFor` / `get_health`: Шилжилт эсвэл анимацийн үед төлөвийг хүлээж шалгана.
- **Lazy-loaded widget**: `SliverList` эсвэл `ListView` дотор харагдаагүй widget-ийг `scroll` эсвэл `scrollIntoView` хийж mount хийлгэнэ.

### 3. Интеграцийн тест бичих дүрэм ба жишээ
- Тест файлуудыг төслийн үндсэн `integration_test/` хавтсанд `<name>_test.dart` нэршлээр байрлуулна.
- `main()` эхэнд `IntegrationTestWidgetsFlutterBinding.ensureInitialized();` дуудаж, UI-г `pumpWidget()`, анимацийг `pumpAndSettle()`, дэлгэцээс гадуурх элементийг `scrollUntilVisible()` ашиглан шалгана.
- Хуучин `flutter_driver` тест засварлах бол `WidgetTester`-ийн оронд `driver.waitFor()`, `driver.waitForAbsent()`, `driver.tap()`, `driver.scroll()` ашиглана.

**Жишээ (`integration_test/app_test.dart`):**
```dart
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:integration_test/integration_test.dart';
import 'package:my_app/main.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();

  group('End-to-end test', () {
    testWidgets('tap on the floating action button, verify counter', (tester) async {
      await tester.pumpWidget(const MyApp());
      expect(find.text('0'), findsOneWidget);

      final fab = find.byKey(const ValueKey('increment'));
      await tester.tap(fab);
      await tester.pumpAndSettle();

      expect(find.text('1'), findsOneWidget);
    });
  });
}
```

**Host Driver (`test_driver/integration_test.dart`) ба Performance Driver (`test_driver/perf_driver.dart`):**
```dart
// test_driver/integration_test.dart
import 'package:integration_test/integration_test_driver.dart';

Future<void> main() => integrationDriver();
```
`binding.traceAction()` ашиглан гүйцэтгэл хэмжих бол `integrationDriver(responseDataCallback: ...)` дотор `driver.Timeline.fromJson(...)` болон `driver.TimelineSummary.summarize(timeline).writeTimelineToFile(...)` ашиглана.

### 4. Платформ бүрийн ажиллуулах командууд

| Орчин | Команд ба алхам |
| :--- | :--- |
| **Android (Local)** | `flutter drive --driver=test_driver/integration_test.dart --target=integration_test/app_test.dart` |
| **Chrome** | Тусдаа терминалд `chromedriver --port=4444` эхлүүлээд `-d chrome` тугтай `flutter drive` ажиллуулна |
| **Headless Web** | `flutter drive ... -d web-server` |
| **Firebase Test Lab** | 1) `flutter build apk --debug` → 2) `./gradlew app:assembleAndroidTest` → 3) Хоёр APK-г Firebase Test Lab console руу upload хийнэ |

### Шалгах хуудас ба алдаа засах давталт
- Setup (`pubspec.yaml`, `enableFlutterDriverExtension()`, `ValueKey`) → Exploration (`launch_app`, `get_widget_tree`) → Authoring (`integration_test/app_test.dart`, `test_driver/integration_test.dart`) → Execution (`flutter drive`).
- `PumpAndSettleTimedOutException` гарвал төгсгөлгүй анимаци байгаа эсэхийг шалгана; widget олдохгүй бол `scrollUntilVisible` нэмнэ.

## Практикт хэрэглэх нь
- Flutter төсөлд анх удаа E2E интеграцийн тест нэмэх, эсвэл чухал хэрэглэгчийн урсгалыг (нэвтрэлт, жагсаалт гүйлгэх, гүйцэтгэлийн timeline бичих) автоматаар баталгаажуулах үед ашиглана.
- Тест бичихийн өмнө MCP-ээр бодит widget tree-г харж `ValueKey` болон навигацийн төлөвийг баталгаажуулахад тохиромжтой.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Add Widget Test]]
- [[Flutter Add Widget Preview]]
- [[Flutter Apply Architecture Best Practices]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-add-integration-test\SKILL.md`
