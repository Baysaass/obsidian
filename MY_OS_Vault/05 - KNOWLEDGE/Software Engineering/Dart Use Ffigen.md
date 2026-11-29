---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-use-ffigen)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Use Ffigen

## Гол санаа
Dart дээр C, Objective-C, Swift зэрэг native сангуудтай холбогдох FFI (Foreign Function Interface) binding-үүдийг гараар бичих нь ABI зөрөх, struct буруу зураглагдах, tree-shaking алдагдах зэрэг ноцтой эрсдэлтэй. Тиймээс native header (`.h`) файлууд байгаа тохиолдолд `package:ffigen` (`FfiGenerator`) ашиглан binding-үүдийг програмчлалын аргаар автоматаар үүсгэх ёстой. Энэ нь кодын найдвартай байдал, native assets-ийн symbol tree-shaking болон лицензийн цэвэр бүтцийг стандартчилдаг.

## Дэлгэрэнгүй

### 1. Заавал мөрдөх хязгаарлалтууд (Constraints)
- **Гараар FFI binding бичихгүй**: `.h` header файл байгаа бол `DynamicLibrary.lookup`, `@Native` external функц эсвэл түүхий struct классыг гараар бичихгүй, заавал `FfiGenerator` ашиглана.
- **Генератор скриптийн байрлал**: Package root дотор `tool/ffigen.dart` файлд байрлана.
- **Header файлын байрлал**: Гуравдагч талын (third-party) header бол `third_party/` хавтсанд (эсвэл package root-ийн `src/` дотор) байрлуулна.
- **Нарийвчилсан шүүлтүүр (Targeted Inclusion)**: Бүтэн санг бүхлээр нь импортлохоос зайлсхийж, `Functions.includeSet` эсвэл `include` closure ашиглан зөвхөн шаардлагатай функц, төрлүүдийг эерэг шүүлтүүрээр сонгоно.
- **Гаралтын байрлал ба өргөтгөл**: Гуравдагч талын сантай холбогдох үүссэн файлууд заавал `lib/src/third_party/` дотор байх ба үндсэн binding файл нь `.g.dart` өргөтгөлтэй байна (жишээ нь `sqlite3.g.dart`).
- **Preamble ба лиценз**: `Output.preamble` хэсэгт гарал үүслийн анхааруулга (`// AUTO-GENERATED FILE - DO NOT MODIFY.`), гуравдагч талын сангийн лиценз, copyright мэдээллийг заавал оруулна.
- **Record Usage & Tree Shaking**: Native hooks/assets ашигладаг бол `Functions` дээр `recordUse: (_) => true`, харин `Output` дээр `recordUseMapping` (жишээ нь `lib/src/third_party/sqlite3.record_use_mapping.g.dart`) заана.

### 2. `package:ffigen/ffigen.dart` үндсэн бүтэц
- **`FfiGenerator`**: Бүх тохиргоог нэгтгэж `generate()` ажиллуулна (`headers`, `enums`, `functions`, `globals`, `integers`, `macros`, `structs`, `typedefs`, `unions`, `unnamedEnums`, `objectiveC`, `output`). Анхдагчаар төрлүүд `excludeAll` байдаг тул шаардлагатайг нь сонгож нээнэ.
- **`Headers`**: Clang парсерийн оролтууд (`entryPoints`, `include` транзитив шүүлтүүр, `compilerOptions`, `ignoreSourceErrors`).
- **`Functions`**: Ил гаргах функцүүд (`include`, thread блоклохгүй буюу Dart руу буцаж дуудахгүй функцэд `isLeaf`, tree shaking-д зориулсан `recordUse`).
- **`Output`**: Гаралтын файл (`dartFile`, `recordUseMapping`, `preamble`, автоматаар форматлах `format: true`).

### 3. Алхамчилсан ажлын урсгал (Workflow)
1. **Хамаарал нэмэх**: `dart pub add dev:ffigen`
2. **Зам тодорхойлох**: Ажиллаж буй хавтаснаас үл хамааруулахын тулд `Platform.script.resolve('../')` ашиглан замыг динамикаар тооцоолно.
3. **`tool/ffigen.dart` бичих**:

```dart
import 'dart:io';
import 'package:ffigen/ffigen.dart';

void main() {
  final packageRoot = Platform.script.resolve('../');
  final entryHeader = packageRoot.resolve('third_party/sqlite/sqlite3.h');
  final bindingsOutput = packageRoot.resolve('lib/src/third_party/sqlite3.g.dart');
  final treeShakeMapping =
      packageRoot.resolve('lib/src/third_party/sqlite3.record_use_mapping.g.dart');

  FfiGenerator(
    headers: Headers(entryPoints: [entryHeader]),
    functions: Functions(
      include: (decl) => {'sqlite3_libversion'}.contains(decl.originalName),
      recordUse: (_) => true,
    ),
    output: Output(
      dartFile: bindingsOutput,
      recordUseMapping: treeShakeMapping,
      format: true,
      preamble: '''
// AUTO-GENERATED FILE - DO NOT MODIFY.
// Generated via ffigen.
// To regenerate: dart run tool/ffigen.dart

// ignore_for_file: type=lint, unused_import, unused_element, deprecated_member_use_from_same_package, experimental_member_use
''',
    ),
  ).generate();
}
```

4. **Генератор ажиллуулах**:
```bash
dart run tool/ffigen.dart
```
5. **Статик шинжилгээ ба баталгаажуулалт**:
```bash
dart analyze
```
- Хэрэв style/lint анхааруулга гарвал package-ийн ерөнхий дүрмийг өөрчлөлгүйгээр `preamble` доторх `ignore_for_file:` жагсаалтад нэмнэ (`camel_case_types`, `non_constant_identifier_names` гэх мэт).
- Хэрэв жинхэнэ компайлер эсвэл analyzer алдаа гарвал `.g.dart` файлыг гараар засахгүйгээр хэрэглэгчид мэдээлж, `github.com/dart-lang/native` дээр issue нээхийг зөвлөнө.

## Практикт хэрэглэх нь
- C, C++, Objective-C, эсвэл Swift сангуудад зориулж шинэ Dart FFI binding бичих эсвэл шинэ функц нэмэх үед.
- Гараар бичсэн `DynamicLibrary.open` / `lookup` бүхий хуучин `dart:ffi` кодыг орчин үеийн `package:ffigen` ба native assets (tree-shaking) бүтэц рүү шилжүүлэх үед.
- Ажил дуусгахын өмнө заавал `dart run tool/ffigen.dart` дахин ажиллуулж stale binding үлдээгээгүй гэдгийг `dart analyze`-аар шалгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Use Doc Examples]]
- [[Dart Use Path Package]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-use-ffigen\SKILL.md`
