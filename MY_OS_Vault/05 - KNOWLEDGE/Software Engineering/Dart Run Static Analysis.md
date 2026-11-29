---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-run-static-analysis)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Run Static Analysis

## Гол санаа
`analysis_options.yaml` тохиргоо, `dart analyze`, болон `dart fix --apply` хэрэгслүүдийг ашиглан Dart кодын төрлийн алдаа (type-related bugs), runtime эрсдэл, болон хэв маягийн зөрчлүүдийг код ажиллуулахаас өмнө илрүүлж автоматаар засах стандарт процесс юм. Хатуу төрлийн шалгалт (`strict-casts`, `strict-inference`, `strict-raw-types`) нь далд `dynamic` хувиргалтаас үүсэх алдааг эрт таслан зогсоож кодын чанарыг тогтвортой хадгалдаг.

## Дэлгэрэнгүй

### 1. `analysis_options.yaml` тохиргооны бүтэц
- **Суурь дүрэм (`include:`):** `package:lints/recommended.yaml` эсвэл `package:flutter_lints/flutter.yaml` зэрэг стандарт багцыг заавал оруулна.
- **Хатуу төрлийн шалгалт (`analyzer: language:`):** Далд downcast болон dynamic inference-ээс сэргийлэх 3 үндсэн тохиргоог идэвхжүүлнэ:
  - `strict-casts: true`
  - `strict-inference: true`
  - `strict-raw-types: true`
- **Linter дүрэм (`linter: rules:`):** Оруулсан суурь дүрмийг дарж бичих бол map синтакс (`rule_name: true/false`), шинээр жагсаах бол list синтакс (`- rule_name`) ашиглана — нэг блок дотор хоёуланг нь хольж болохгүй.
- **Форматлагч (`formatter:`):** `page_width` (анхдагч 80) болон `trailing_commas` (`automate` эсвэл `preserve`) тохируулна.
- **Analyzer Plugins:** `analyzer: plugins:` дор нэмэх ба тухайн плагиныг `pubspec.yaml`-ийн `dev_dependencies`-д оруулсан байх шаардлагатай.

```yaml
include: package:flutter_lints/recommended.yaml

analyzer:
  exclude:
    - "**/*.g.dart"
    - "lib/generated/**"
  language:
    strict-casts: true
    strict-inference: true
    strict-raw-types: true
  errors:
    todo: ignore
    invalid_assignment: warning
    missing_return: error

linter:
  rules:
    avoid_shadowing_type_parameters: false
    await_only_futures: true
    use_super_parameters: true

formatter:
  page_width: 100
  trailing_commas: preserve
```

### 2. Оношилгоог дарах (Diagnostic Suppression)
Хуурамч эерэг (false positive) эсвэл автоматаар үүсгэгдсэн кодод анхааруулгыг зөв хүрээнд нь дарна:
- **Файлын хэмжээнд хасах:** `analysis_options.yaml` дотор `analyzer: exclude:` (glob паттерн `**/*.g.dart`).
- **Бүтэн файлд дарах:** Файлын эхэнд `// ignore_for_file: unused_local_variable, dead_code` (бүх lint-ийг дарах бол `// ignore_for_file: type=lint`).
- **Мөрөнд дарах:** Алдаатай мөрийн дээр эсвэл төгсгөлд `// ignore: invalid_assignment`.
- **Pubspec дотор дарах:** `# ignore: sort_pub_dependencies`.
- **Plugin оношилгоо:** Плагины нэрээр угтвар хийнэ: `// ignore: some_plugin/some_code`.

### 3. Статик шинжилгээ ба автомат засварын ажлын урсгал
```bash
# 1. Статик шинжилгээ ажиллуулах (info-г алдаа гэж үзэх бол --fatal-infos)
dart analyze
dart analyze --fatal-infos

# 2. Автомат засварыг урьдчилан харах (Dry run)
dart fix --dry-run

# 3. Засвар болон форматлалт хэрэгжүүлэх
dart fix --apply
dart format .

# 4. Баталгаажуулах давталт
dart analyze
```

## Практикт хэрэглэх нь
- Хөгжүүлэлтийн явцад төрлийн алдааг эрт илрүүлэх, том кодын санг Dart 3 зэрэг шинэ хувилбар руу миграци хийх (`dart fix --apply`), болон commit / PR хийхийн өмнө CI чанарын шалгуур хангахад ашиглана.
- Ижил шаардлагатай MCP орчинд `analyze_files`, `dart_fix`, `dart_format` хэрэгслүүдийг дээрх CLI командуудын оронд ашиглаж болно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Resolve Package Conflicts]]
- [[Dart Migrate To Checks Package]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-run-static-analysis\SKILL.md`
