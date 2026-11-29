---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-implement-json-serialization)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Implement JSON Serialization

## Гол санаа
Энгийн өгөгдлийн бүтэцтэй Flutter аппликейшнд code generation ашиглахгүйгээр `dart:convert` сангийн `jsonEncode` болон `jsonDecode` функцээр JSON-ийг гар аргаар төрлийн аюулгүй байдлыг (`type safety`) ханган задлах боломжтой. Model класс дотор `fromJson` factory конструктор болон `toJson` метод бичиж, том хэмжээний JSON задлалтыг `compute()` ашиглан background isolate руу шилжүүлснээр UI-ийн гацалтаас (`jank`) сэргийлдэг.

## Дэлгэрэнгүй

### 1. Үндсэн дүрмүүд (`Core Guidelines`)
- **`dart:convert` импортлох:** Стандарт `jsonEncode` болон `jsonDecode` ашиглана.
- **Төрлийн аюулгүй байдлыг хангах:** `jsonDecode()` нь `dynamic` буцаадаг тул заавал `Map<String, dynamic>` (объект) эсвэл `List<dynamic>` (массив) руу cast хийнэ.
- **Задлах логикийг Model дотор хадгалах:** JSON түлхүүртэй таарах `final` талбаруудтай энгийн класс үүсгэж, `factory Model.fromJson(Map<String, dynamic> json)` болон `Map<String, dynamic> toJson()` бичнэ.
- **Background Parsing (`compute()`):** Задлах хугацаа `> 16ms` болох том JSON баримт дээр UI гацаахгүйн тулд `compute()` функцээр тусдаа isolate дээр боловсруулна (`compute` нь top-level буюу статик функц шаарддаг).
- **Алдааг Exception-ээр шидэх:** HTTP хүсэлтийн төлөв `200 OK` эсвэл `201 Created` биш үед `null` буцаахгүй, заавал `Exception` шиднэ.

### 2. Model болон Сүлжээний задлалтын ажлын урсгал
1. **Model хэрэгжүүлэх:** `final` талбаруудтай класс үүсгэж, `fromJson` (Dart pattern matching `switch (json)` ашиглан түлхүүр ба төрлийг шалгаж, таарахгүй бол `FormatException` шидэх) болон `toJson` бичээд unit test-ээр шалгана.
2. **Хүсэлт илгээж задлах:**
   - `http` багцаар хүсэлт явуулж `response.statusCode == 200` (POST бол `201`) эсэхийг шалгана.
   - **Жижиг өгөгдөл (жишээ нь ганц объект):** Үндсэн thread дээр синхрон хэлбэрээр `jsonDecode(response.body) as Map<String, dynamic>` хийнэ.
   - **Том өгөгдөл (жишээ нь олон мянган объектын массив):** `compute(parseFunction, response.body)` дуудаж background isolate дээр задална.

### 3. Жишиг код (`fromJson` Pattern Matching ба `compute`)
```dart
import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;

class User {
  final int id;
  final String name;
  final String email;

  const User({required this.id, required this.name, required this.email});

  factory User.fromJson(Map<String, dynamic> json) {
    return switch (json) {
      {'id': int id, 'name': String name, 'email': String email} =>
        User(id: id, name: name, email: email),
      _ => throw const FormatException('Failed to load User.'),
    };
  }

  Map<String, dynamic> toJson() => {'id': id, 'name': name, 'email': email};
}

// compute()-д зориулсан top-level функц
List<User> parseUsers(String responseBody) {
  final parsed = (jsonDecode(responseBody) as List<dynamic>)
      .cast<Map<String, dynamic>>();
  return parsed.map<User>((json) => User.fromJson(json)).toList();
}

Future<List<User>> fetchUsers(http.Client client) async {
  final response = await client.get(
    Uri.parse('https://api.example.com/users'),
    headers: {'Accept': 'application/json'},
  );
  if (response.statusCode == 200) {
    return compute(parseUsers, response.body);
  }
  throw Exception('Failed to load users');
}
```

## Практикт хэрэглэх нь
- **Цөөн талбартай, энгийн model классын үед:** `build_runner`/`json_serializable` нэмэх шаардлагагүйгээр `dart:convert` болон `switch` pattern matching ашиглан хурдан, цэвэрхэн `fromJson`/`toJson` бичих.
- **Том жагсаалт эсвэл хүнд API хариу татах үед:** 16ms frame хугацаанаас хэтрүүлэхгүйн тулд top-level parsing функц үүсгэж `compute()` ашиглах.
- **Олон арван эсвэл гүнзгий nested загвартай том төсөлд:** `freezed` + `json_serializable` руу шилжих нь гар алдаанаас илүү сайн хамгаална.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Apply Architecture Best Practices]]
- [[Flutter Dart Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-implement-json-serialization\SKILL.md`
