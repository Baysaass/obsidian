---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-add-unit-test)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Add Unit Test

## Гол санаа
**Dart Add Unit Test** нь `package:test` (болон Flutter төсөлд `package:flutter_test`) ашиглан функц, метод, классын логикийг системтэйгээр шалгах нэгж тестийн (unit test) стандарт аргачлал юм. Тестийн файлуудыг `lib/` бүтцийн толин тусгал болгон `test/` хавтсанд `_test.dart` өргөтгөлтэйгөөр зохион байгуулснаар код өөрчлөгдөх бүрт алдаа буюу regression гарах эрсдэлийг найдвартай хянадаг. Мөн хамаарал буюу dependency injection бүхий кодыг `package:mockito`-оор орлуулан (mocking) тусгаарлаж шалгах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Тестийн файлын бүтэц (Structuring Test Files)
- Бүх нэгж тестийн кодыг багцын үндсэн `test/` хавтсанд байрлуулж, `lib/` хавтасны бүтцийг яг дагаж тольдуулна.
- Бүх тестийн файлын нэрийн төгсгөлд заавал `_test.dart` залгах ёстой (жишээ нь: `lib/src/utils.dart` → `test/src/utils_test.dart`).
- Интеграцийн тестийг (integration tests) багцын үндсэн `integration_test/` хавтсанд байрлуулна.

### 2. Тест бичих үндсэн хэрэгслүүд (Writing Tests)
- **Импорт:** Цэвэр Dart бол `package:test/test.dart`, Flutter төсөл бол `package:flutter_test/flutter_test.dart` импортлоно.
- **Бүлэглэл ба Кейс:** Холбоотой тестүүдийг ерөнхий орчноор нь `group()` функц дотор нэгтгэж, тус бүрийн тохиолдлыг `test()` функцээр тодорхойлно.
- **Шалгалт (Assertions):** Үр дүнг `expect()` болон matcher функцүүдээр (`equals()`, `isTrue`, `isNotNull`, `greaterThan()`, `throwsA()` гэх мэт) баталгаажуулна.
- **Асинхрон тест:** Стандарт `async`/`await` синтакс ашиглах ба test runner нь `Future` дуусахыг автоматаар хүлээдэг.
- **Бэлтгэл ба Цэвэрлэгээ:** Тест бүрийн өмнө болон дараах нөөцийг `setUp()`, `tearDown()` callback-уудаар удирдана.
- **Mock хийх (`package:mockito`):** Dependency injection ашигладаг классыг тестлэхэд `@GenerateNiceMocks([MockSpec<ApiClient>()])` ашиглан `dart run build_runner build` командаар mock үүсгэж, `when(...).thenAnswer(...)` болон `verify(...).called(1)`-ээр дуудалтыг шалгана.

### 3. Тест ажиллуулах командууд (Executing Tests)
```bash
# Цэвэр Dart төсөл дээр
dart test

# Flutter төсөл дээр
flutter test

# Интеграцийн тест ажиллуулах (энгийн test runner үүнийг алгасдаг тул замыг заавал заана)
dart test integration_test
flutter test integration_test
```

### 4. Хэрэгжүүлэх дараалал ба Жишээ код
**Дараалал (Workflow):**
1. `test/` дотор `_test.dart` төгсгөлтэй файл үүсгэх.
2. `package:test/test.dart` болон шалгах санг импортлох.
3. `main()` функц тодорхойлох.
4. `setUp()` ашиглан нийтлэг нөөц эсвэл mock-уудыг бэлтгэх.
5. `group()` дотор функциональ байдлаар `test()` тохиолдлуудыг бичих.
6. `dart test` эсвэл `flutter test` ажиллуулж, stack trace-ийг шалган засах давталт (Feedback Loop) хийх.

```dart
import 'package:test/test.dart';
import 'package:my_package/calculator.dart';

void main() {
  group('Calculator', () {
    late Calculator calc;

    setUp(() {
      calc = Calculator();
    });

    test('adds two numbers correctly', () {
      expect(calc.add(2, 3), equals(5));
    });

    test('handles asynchronous operations', () async {
      final result = await calc.fetchRemoteValue();
      expect(result, isNotNull);
      expect(result, greaterThan(0));
    });
  });
}
```

```dart
// Mockito ашигласан жишээ (dart run build_runner build командаар mock үүсгэнэ)
import 'package:test/test.dart';
import 'package:mockito/mockito.dart';
import 'package:mockito/annotations.dart';
import 'package:my_package/api_client.dart';
import 'package:my_package/data_service.dart';

@GenerateNiceMocks([MockSpec<ApiClient>()])
import 'data_service_test.mocks.dart';

void main() {
  group('DataService', () {
    late MockApiClient mockApiClient;
    late DataService dataService;

    setUp(() {
      mockApiClient = MockApiClient();
      dataService = DataService(apiClient: mockApiClient);
    });

    test('returns parsed data on successful API call', () async {
      when(mockApiClient.get('/data')).thenAnswer((_) async => '{"id": 1}');
      final result = await dataService.fetchData();
      expect(result.id, equals(1));
      verify(mockApiClient.get('/data')).called(1);
    });
  });
}
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Шинэ бизнес логик, функц, класс бичих, эсвэл илэрсэн алдааг (bug) зассаны дараа ижил алдаа дахин гарахгүй байх (regression-free) баталгаажуулалт үүсгэх үед заавал ашиглана.
- **Хэрэгжүүлэх зөвлөмж:** Mock үүсгэх шаардлагатай үед `@GenerateNiceMocks` аннотацийн дараа үүсэх `*.mocks.dart` файлыг импортлож, шинэ mock нэмэх бүрт `dart run build_runner build` командыг дахин ажиллуулж хэвших хэрэгтэй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Collect Coverage]]
- [[Dart Fix Runtime Errors]]
- [[Dart Build CLI App]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-add-unit-test\SKILL.md`
