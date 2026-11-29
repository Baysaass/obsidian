---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-use-http-package)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Use HTTP Package

## Гол санаа
Flutter аппликэйшнээс REST API руу `GET`, `POST`, `PUT`, `DELETE` хүсэлт илгээж өгөгдөл солилцоход албан ёсны `http` багцыг ашигладаг. Сүлжээний дуудлагыг найдвартай болгохын тулд платформын зөвшөөрлүүдийг зөв тохируулах, HTTP төлөвийн кодыг шалгаж алдаатай үед заавал `Exception` шидэх (`null` буцаахгүй байх), мөн том JSON өгөгдлийг UI гацалтаас (`frame drops` / `jank`) сэргийлж `compute()` ашиглан тусдаа `Isolate` дээр задлах (`background parsing`) шаардлагатай.

## Дэлгэрэнгүй

### 1. Суурилуулалт ба Платформын зөвшөөрөл
- **Багц суулгах ба импортлох**:
  `flutter pub add http` ажиллуулж, код дотор `import 'package:http/http.dart' as http;` хэлбэрээр ашиглана.
- **Android**: `android/app/src/main/AndroidManifest.xml` дотор `<uses-permission android:name="android.permission.INTERNET" />` нэмнэ.
- **macOS**: `macos/Runner/DebugProfile.entitlements` болон `macos/Runner/Release.entitlements` хоёуланд нь `<key>com.apple.security.network.client</key><true/>` нэмнэ.

### 2. Хүсэлт илгээх ба Хариу боловсруулах дүрэм
- **URI**: URL тэмдэгт мөрийг заавал `Uri.parse('your_url')` ашиглан хөрвүүлнэ (`GET` үед query параметрүүдийг URI-д залгах).
- **Headers**: Токен болон форматыг `headers` map-аар дамжуулна (`HttpHeaders.authorizationHeader`, `HttpHeaders.acceptHeader`). `POST`/`PUT` үед `'Content-Type': 'application/json; charset=UTF-8'` тохируулж, биеийг (`body`) `dart:convert`-ийн `jsonEncode()`-аар кодчилно.
- **Status Validation**: `GET`/`PUT`/`DELETE` хүсэлтэд `200 OK`, `POST` хүсэлтэд `201 CREATED`-ийг амжилттайд тооцно.
- **Error Handling**: Амжилтгүй статус кодын үед хэзээ ч `null` буцаахгүй, заавал тодорхой `Exception` шиднэ; эс бөгөөс `FutureBuilder` нь `snapshot.hasError` төлөв рүү оролгүй хязгааргүй ачаалах (`infinite loading`) гацаанд ордог.
- **Deserialization & Background Parsing**: `jsonDecode(response.body)`-оор задалж `Model.fromJson` руу хөрвүүлнэ. Хүнд JSON задлалтыг `package:flutter/foundation.dart`-ийн `compute(parseFn, response.body)` ашиглан тусдаа `Isolate` руу шилжүүлнэ (`parseFn` нь заавал `top-level` функц эсвэл `static` метод байх ёстой, closure болон instance метод isolate дамжиж чадахгүй).

### 3. UI интеграци ба Каноник загвар
`FutureBuilder` ашиглах үед вижет дахин зурагдах (`rebuild`) бүрд сүлжээний хүсэлт давхар дуудагдахаас сэргийлж `Future`-ийг `StatefulWidget`-ийн `initState()` дотор нэг удаа эхлүүлж хадгална:
```dart
List<Photo> parsePhotos(String responseBody) {
  final parsed = (jsonDecode(responseBody) as List<Object?>)
      .cast<Map<String, Object?>>();
  return parsed.map<Photo>(Photo.fromJson).toList();
}

Future<List<Photo>> fetchPhotos() async {
  final response = await http.get(
    Uri.parse('https://jsonplaceholder.typicode.com/photos'),
    headers: {
      HttpHeaders.authorizationHeader: 'Bearer your_token_here',
      HttpHeaders.acceptHeader: 'application/json',
    },
  );
  if (response.statusCode == 200) {
    return compute(parsePhotos, response.body);
  }
  throw Exception('Failed to load photos. Status: ${response.statusCode}');
}
```
`FutureBuilder` дотор `snapshot.hasData`, `snapshot.hasError`, мөн анхдагчаар `CircularProgressIndicator()`-ийг бүрэн зохицуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Flutter аппаас REST API руу энгийн болон дунд хэмжээний HTTP хүсэлт (`GET`, `POST`, `PUT`, `DELETE`) илгээх, хариуг Dart модель руу хөрвүүлж UI дээр харуулах үед.
- **Хэрэгжүүлэх зөвлөмж:**
  - `build()` метод дотор шууд `fetchPhotos()` дуудахгүй, заавал `initState()` дотор `late Future<T>` хувьсагчид оноох.
  - Том жагсаалт эсвэл нарийн бүтэцтэй JSON хүлээн авахдаа UI thread гацаахгүйн тулд `compute()` + `top-level` parse функц ашиглах.
  - Release хувилбар бэлдэхээс өмнө Android `AndroidManifest.xml` болон macOS `Release.entitlements` дээр сүлжээний зөвшөөрөл орсон эсэхийг шалгах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Implement JSON Serialization]]
- [[Flutter Apply Architecture Best Practices]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-use-http-package\SKILL.md`
