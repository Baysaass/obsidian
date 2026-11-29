---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-generate-test-mocks)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Generate Test Mocks

## Гол санаа
Dart програмд API client, өгөгдлийн сан зэрэг гадаад хамаарлыг (external dependencies) `package:mockito` болон `build_runner` ашиглан автомат mock объект үүсгэж тусгаарлан тестлэх аргачлал юм. Системийн тестлэгдэж буй хэсгийг (system under test) гадаад орчноос тусгаарласнаар тестүүд хурдан, тогтвортой бөгөөд дахин давтагдах боломжтой (deterministic) болдог. Dependency injection зарчмаар гадаад сервисийг constructor-оор дамжуулах нь mock солих үндсэн суурь болдог.

## Дэлгэрэнгүй

### 1. Тестлэхэд ээлтэй бүтэц ба хамаарлын тохиргоо
- **Dependency Injection:** Гадаад сервисүүдийг (жишээ нь `http.Client`) классын дотор шууд үүсгэхийн оронд constructor-оор дамжуулна. URL-ийг `Uri.parse(string)` ашиглан `Uri` объект хэлбэрээр илэрхийлнэ.
- **Namespace хамгаалалт:** HTTP санг нэрийн давхцлаас сэргийлж угтвартай импорт хийнэ: `import 'package:http/http.dart' as http;`.
- **Багц нэмэх CLI командууд:**
  ```bash
  dart pub add http
  dart pub add dev:test dev:mockito dev:build_runner
  ```

### 2. Mock үүсгэх (`@GenerateNiceMocks` ба `build_runner`)
- Дутуу stub-ийн алдаанаас зайлсхийхийн тулд `@GenerateMocks`-ийн оронд үргэлж `@GenerateNiceMocks([MockSpec<Type>()])` ашиглана.
- Аннотацийг тест файлын импортын хэсэгт байрлуулж, үүсгэгдэх `.mocks.dart` файлыг импортлоод код үүсгэгчийг ажиллуулна:
  ```dart
  @GenerateNiceMocks([MockSpec<http.Client>()])
  import 'api_service_test.mocks.dart';
  ```
  ```bash
  dart run build_runner build
  ```

### 3. Stubbing болон Verification-ий дүрмүүд
| Үйлдэл | Ашиглах API | Чухал анхаарах зүйл |
| :--- | :--- | :--- |
| Синхрон stub | `when(mock.method()).thenReturn(value)` | Зөвхөн синхрон буцаалттай функцэд |
| Асинхрон stub | `when(mock.method()).thenAnswer((_) async => value)` | **Заавал:** `Future` болон `Stream` буцаадаг функцэд хэзээ ч `thenReturn` бүү ашигла (`ArgumentError` гарна) |
| Дуудалт шалгах | `verify(mock.method()).called(1)` | Зөв тоо болон аргументаар дуудагдсаныг баталгаажуулна |
| Аргумент тохируулагч | `any`, `anyNamed`, `captureAny` | Уян хатан шалгалт ба stubbing-д ашиглана |

### 4. Каноник жишээ (`ApiService` ба `MockClient`)
```dart
// lib/api_service.dart
class ApiService {
  final http.Client client;
  ApiService(this.client);

  Future<String> fetchData(String urlString) async {
    final response = await client.get(Uri.parse(urlString));
    if (response.statusCode == 200) {
      return jsonDecode(response.body)['data'];
    }
    throw Exception('Failed to load data');
  }
}
```
```dart
// test/api_service_test.dart
group('ApiService', () {
  late ApiService apiService;
  late MockClient mockHttpClient;

  setUp(() {
    mockHttpClient = MockClient();
    apiService = ApiService(mockHttpClient);
  });

  test('returns data if the http call completes successfully', () async {
    when(mockHttpClient.get(any)).thenAnswer(
      (_) async => http.Response('{"data": "Success"}', 200),
    );

    final result = await apiService.fetchData('https://api.example.com/data');
    expect(result, 'Success');
    verify(mockHttpClient.get(Uri.parse('https://api.example.com/data'))).called(1);
  });
});
```

### 5. Ажлын дараалал ба алдаа засах гогцоо
1. Mock хийх гадаад хамаарлыг тодорхойлж constructor-оор inject хийх.
2. Тест файлд `@GenerateNiceMocks([MockSpec<Dependency>()])` болон `.mocks.dart` импорт нэмэх.
3. `dart run build_runner build` ажиллуулах (амжилтгүй бол файлын нэр `.mocks.dart` импорттой яг таарч байгаа эсэхийг шалгах).
4. `group()`, `test()`, `when()`, `verify()`, `expect()` ашиглан тест бичих.
5. `dart test` ажиллуулах (санамсаргүй null алдаа гарвал `@GenerateNiceMocks` эсэхийг, async `ArgumentError` гарвал `thenAnswer` болгосон эсэхийг шалгах).

## Практикт хэрэглэх нь
- HTTP API дуудалт, өгөгдлийн сангийн repository, эсвэл гадаад SDK ашигладаг Dart/Flutter классын unit test бичих үед хэрэглэнэ.
- Сүлжээний бодит хүсэлт явуулалгүйгээр 200 OK, 404 Not Found, exception зэрэг бүх салбар нөхцөлийг CI болон локал орчинд хурдан шалгахад ашиглана.
- Тест бичихийн өмнө тухайн класс гадаад хамаарлаа constructor-аар авдаг (injectable) эсэхийг заавал эхлээд нягтална.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Migrate To Checks Package]]
- [[Dart Run Static Analysis]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-generate-test-mocks\SKILL.md`
