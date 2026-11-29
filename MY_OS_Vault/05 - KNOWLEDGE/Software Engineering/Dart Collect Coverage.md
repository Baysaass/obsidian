---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-collect-coverage)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Collect Coverage

## Гол санаа
**Dart Collect Coverage** нь `coverage` багцыг ашиглан Dart болон Flutter төслийн тестийн хамралтыг (test coverage) хэмжиж, түүхий JSON өгөгдөл (`coverage/coverage.json`) болон стандарт **LCOV** тайлан (`coverage/lcov.info`) үүсгэх стандарт аргачлал юм. Автоматжуулсан `test_with_coverage` скрипт нь ихэнх төсөлд шууд ажилладаг бол, нарийн хяналт (function болон branch coverage) шаардлагатай үед VM Service-ээр дамжуулан гараар цуглуулж форматлах боломжийг олгодог. Мөн автоматаар үүссэн код эсвэл тестлэх боломжгүй хэсгийг тусгай коммент удирдамжаар (`coverage:ignore-*`) тайлангаас хасаж хэмжилтийг бодитой байлгадаг.

## Дэлгэрэнгүй

### 1. Тестийн түвшин ба Coverage удирдамжууд (Directives)
Төслийн тестүүд `package:test` эсвэл `flutter_test` дээр суурилан гурван түвшинд явагдана: **Unit Tests** (функц/класс), **Component/Widget Tests** (`package:mockito`-той харилцан үйлчлэл/layout), **Integration Tests** (бүтэн урсгал).

Тодорхой мөр, блок эсвэл бүтэн файлыг хамралтын тооцооноос хасахын тулд дараах коммент удирдамжийг ашиглаж, форматлах үед `--check-ignore` туг дамжуулна:
- Нэг мөр хасах: `// coverage:ignore-line`
- Кодын блок хасах: `// coverage:ignore-start` ... `// coverage:ignore-end`
- Бүтэн файл хасах: `// coverage:ignore-file`

### 2. Автоматжуулсан урсгал (Standard Workflow)
1. **Хөгжүүлэлтийн хамаарал нэмэх (`dev_dependencies`):** Энгийн `dependencies` дотор биш, зөвхөн `dev_dependencies` дотор нэмнэ.
```bash
# Dart төсөлд
dart pub add dev:coverage

# Flutter төсөлд
flutter pub add dev:coverage
```
2. **Тест ажиллуулж LCOV үүсгэх:**
```bash
dart run coverage:test_with_coverage

# Monorepo / Dart workspace бол тестийн хавтсуудыг тодорхой заана
dart run coverage:test_with_coverage -- pkgs/foo/test pkgs/bar/test
```
3. **Гаралтыг баталгаажуулах (Validation):**
- Төслийн үндсэн хавтсанд `coverage/` хавтас үүссэн эсэхийг шалгана.
- `coverage/coverage.json` (түүхий өгөгдөл) болон `coverage/lcov.info` (форматлагдсан LCOV тайлан) хоёр үүссэн байна.
- Хэрэв тодорхой файлын мэдээлэл дутуу байвал тухайн файл тест дотор импортлогдож ажилласан эсэхийг шалгах, эсвэл зориудаар алгасах бол `// coverage:ignore-file` нэмнэ.

### 3. Нарийвчилсан гар урсгал (Advanced Manual Collection)
VM Service, isolate түр зогсоох, эсвэл **function/branch-level coverage** (Dart VM 2.17.0+) авах шаардлагатай үед 3 алхмаар гүйцэтгэнэ:

```bash
# 1. VM service (порт 8181) нээж, гарах үед isolate-ийг түр зогсоон тест ажиллуулах
dart run --pause-isolates-on-exit --disable-service-auth-codes --enable-vm-service=8181 test &

# 2. Түр зогссон VM service-ээс түүхий JSON coverage татах
# (--function-coverage болон --branch-coverage тугийг нэмж болно)
dart run coverage:collect_coverage --wait-paused --uri=http://127.0.0.1:8181/ -o coverage/coverage.json --resume-isolates

# 3. JSON өгөгдлийг ignore удирдамжтайгаар LCOV формат руу хөрвүүлэх
dart run coverage:format_coverage --packages=.dart_tool/package_config.json --lcov -i coverage/coverage.json -o coverage/lcov.info --check-ignore
```

### 4. `pubspec.yaml` ба Ignore ашиглах жишээ
```yaml
name: my_dart_app
environment:
  sdk: ^3.0.0

dependencies:
  path: ^1.8.0

dev_dependencies:
  test: ^1.24.0
  coverage: ^1.15.0
```

```dart
class SystemConfig {
  final String env;
  SystemConfig(this.env);

  // coverage:ignore-start
  void legacyInit() {
    print('Deprecated initialization');
  }
  // coverage:ignore-end

  bool isProduction() {
    if (env == 'prod') return true;
    return false; // coverage:ignore-line
  }
}
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** CI/CD дамжуулгад тестийн хамралтын тайлан (`lcov.info`) үүсгэх, аль функц/мөр тестэд хамрагдаагүй байгааг илрүүлэх, эсвэл branch/function түвшний нарийн шинжилгээ хийх үед ашиглана.
- **Чухал анхааруулга:** CLI програм дээр шууд `exit(N)` дуудвал isolate түр зогсож амжилгүй процесс тасардаг тул `coverage` нь 0% гарна; тиймээс [[Dart Build CLI App]] дээрх дүрмээр `exitCode` ашиглан хэвийн дуусгах шаардлагатай.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Add Unit Test]]
- [[Dart Build CLI App]]
- [[Dart Fix Runtime Errors]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-collect-coverage\SKILL.md`
