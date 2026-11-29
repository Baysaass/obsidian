---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-fix-runtime-errors)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Fix Runtime Errors

## Гол санаа
**Dart Fix Runtime Errors** нь `get_runtime_errors` болон `lsp` хэрэгслээр идэвхтэй stack trace-ийг авч алдаатай мөрийг олох, засах, `hot_reload`-аар баталгаажуулах, мөн Dart-ийн **sound type system** ба **null safety**-д тулгуурлан статик шинжилгээний (static analysis) алдааг системтэйгээр шийдвэрлэх аргачлал юм. Алдааг ажиллуулах үед (runtime) гарахыг хүлээлгүй `strict-casts: true`, `dart analyze`, `dart fix` ашиглан хөрвүүлэлтийн шатанд илрүүлж, `Exception` ба `Error`-ийг ялган боловсруулснаар програмын найдвартай ажиллагааг хангадаг.

## Дэлгэрэнгүй

### 1. Төрлийн систем ба Soundness (Type System & Soundness)
- **Method Overrides:** Буцаах төрөл нь covariant, параметрийн төрөл нь contravariant байх зарчмыг баримтална. Дэд класс дотор параметрийн төрлийг нарийсгах зайлшгүй шаардлагатай бол заавал `covariant` түлхүүр үгээр тодорхойлно.
- **Generics & Collections:** Ерөнхий төрөлтэй коллекцуудад (`List<T>`, `Map<K, V>`) тодорхой төрөл онооно (`final list = <int>[];`). `List<dynamic>`-ийг `List<Cat>` гэх мэт тодорхой төрөлтэй жагсаалтад оноохыг хориглоно.
- **Downcasting ба `strict-casts`:** `dynamic`-аас далд (implicit) downcast хийхээс зайлсхийж, шаардлагатай үед runtime төрлийг нь шалгасан тодорхой хувиргалт (`as List<Cat>`) хийнэ. `analysis_options.yaml` файлын `analyzer: language:` хэсэгт `strict-casts: true` тохируулснаар далд downcast алдааг compile үед барина.

### 2. Null Safety ба Алдааны боловсруулалт
- **Null Safety тэмдэглэгээ:** Null байж болох төрөлд `?`, null биш гэдгийг батлахад `!`, заавал дамжуулах нэрлэсэн параметрт `required` ашиглана.
- **`late` түлхүүр үг:** Dart-ийн урсгалын шинжилгээ (control flow analysis) баталгаажуулж чадахгүй ч ашиглахаас өмнө заавал утга оноогдох нь тодорхой instance эсвэл top-level хувьсагчид `late` хэрэглэнэ.
- **Wildcards (Dart 3.7+):** Ашиглагдахгүй локал хувьсагч эсвэл параметрийн анхааруулгаас сэргийлж `_` wildcard ашиглана.
- **`Exception` vs `Error`:** Сэргээгдэх боломжтой алдаа (`Exception` дэд төрөл)-г л `catch` хийнэ. `Error` болон түүний дэд төрлүүд (`TypeError`, `ArgumentError`) нь програмын логикийн алдааг илэрхийлдэг тул барьж авахын оронд кодыг засна (`avoid_catching_errors` linter дүрмээр хянана). Алдааг анхны stack trace-тэй нь цааш дамжуулахдаа `catch` дотор `rethrow` ашиглана.

### 3. Статик шинжилгээний алдаа засах дараалал (Workflow)
```bash
# 1. Статик шинжилгээг бүх info түвшинг алдаа гэж үзэн ажиллуулах
dart analyze . --fatal-infos

# 2. Автомат засваруудыг урьдчилан харах ба хэрэгжүүлэх
dart fix --dry-run
dart fix --apply

# 4. Зассаны дараа баталгаажуулах (Feedback Loop)
dart analyze .
dart test
```
**3. Үлдсэн алдааг төрлөөр нь гараар засах дүрэм:**
- **Null Safety алдаа** (*"Property cannot be accessed on a nullable receiver"*): Уг хувьсагч үнэхээр null байж болох бол `?.` эсвэл `??` fallback ашиглах; хэрэв өөр газарт заавал утга оноогдох нь баталгаатай бол `late` болгох.
- **Type Mismatch алдаа** (*"The argument type 'List<dynamic>' can't be assigned..."*): Анх үүсгэсэн цэгийг мөшгөж `[]`-ийн оронд `<int>[]` гэх мэт төрлийг нь ил бичих.
- **Invalid Override алдаа** (*"The parameter type doesn't match..."*): Супер классын параметрийн төрлийг дагаж өргөсгөх, эсвэл зориудаар нарийсгах бол `covariant` нэмэх.
- **`dart test` дээр `TypeError` гарвал:** Буруу `as T` хувиргалт хийсэн эсвэл утга оноогоогүй `late` хувьсагчид хандсан тул runtime цэгийг нь олж засна.

### 4. Түгээмэл алдаа ба Зассан жишээнүүд
```dart
// 1. Dynamic List засах
void printInts(List<int> a) => print(a);
void main() {
  final list = <int>[]; // [] биш тодорхой төрөлтэй үүсгэнэ
  list.add(1);
  printInts(list);
}

// 2. Method Override (Contravariance -> covariant)
class Animal {
  void chase(Animal a) {}
}
class Cat extends Animal {
  @override
  void chase(covariant Mouse a) {}
}

// 3. Null Safety ба late
class Thermometer {
  late String temperature; // Ашиглахаас өмнө read() дуудагдах нь баталгаатай
  void read() {
    temperature = '20C';
  }
}
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Ажиллаж буй Flutter/Dart апп дээр `get_runtime_errors` болон `lsp` ашиглан runtime алдаа болон stack trace илрүүлэх, эсвэл `dart analyze` дээр гарсан type mismatch, null safety, override алдаануудыг засаж `hot_reload` / `dart test`-ээр баталгаажуулах үед хэрэглэнэ.
- **Шилдэг дадал:** Шинэ төсөл бүрийн `analysis_options.yaml` дотор `strict-casts: true` болон `avoid_catching_errors` дүрмийг идэвхжүүлж хэвших нь runtime `TypeError`-оос урьдчилан сэргийлдэг.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Add Unit Test]]
- [[Dart Collect Coverage]]
- [[Dart Build CLI App]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-fix-runtime-errors\SKILL.md`
