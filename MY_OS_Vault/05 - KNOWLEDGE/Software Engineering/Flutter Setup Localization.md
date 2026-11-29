---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-setup-localization)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Setup Localization

## Гол санаа
Flutter аппликэйшнд олон хэлний орчуулга ба бүс нутгийн тохируулгыг (`internationalization` - i18n, `localization` - l10n) стандартчилахын тулд `flutter_localizations`, `intl` багцууд болон `.arb` (`App Resource Bundle`) файлуудыг ашигладаг. `pubspec.yaml` дотор код үүсгэлтийг идэвхжүүлж (`generate: true`), `l10n.yaml` файлаар тохируулснаар Dart хөрвүүлэгч нь вижет модноос төрлийн аюулгүй (`type-safe`) хандах боломжтой `AppLocalizations` классыг автоматаар үүсгэдэг. Энэ нь гараар текстийн түлхүүр хайх алдаанаас сэргийлж, олон тоо ба нөхцөлт өгүүлбэрийг алдаагүй удирдах суурь болно.

## Дэлгэрэнгүй

### 1. Үндсэн бүтэц ба тохиргооны алхам (`Setup Workflow`)
1. **Сангууд нэмэх**:
```bash
flutter pub add flutter_localizations --sdk=flutter
flutter pub add intl:any
```
2. **`pubspec.yaml` дээр код үүсгэлтийг идэвхжүүлэх**:
```yaml
dependencies:
  flutter:
    sdk: flutter
  flutter_localizations:
    sdk: flutter
  intl: any

flutter:
  generate: true
```
3. **Төслийн үндсэн хавтсанд `l10n.yaml` үүсгэх**:
```yaml
arb-dir: lib/l10n
template-arb-file: app_en.arb
output-localization-file: app_localizations.dart
synthetic-package: true
use-escaping: true
```
4. **`MaterialApp` / `CupertinoApp` дээр төлөөлөгчид (`delegates`) ба хэлнүүдийг бүртгэх**:
```dart
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_gen/gen_l10n/app_localizations.dart'; // synthetic-package: false бол замыг тохируулна

return MaterialApp(
  localizationsDelegates: const [
    AppLocalizations.delegate,
    GlobalMaterialLocalizations.delegate,
    GlobalWidgetsLocalizations.delegate,
    GlobalCupertinoLocalizations.delegate,
  ],
  supportedLocales: const [
    Locale('en'),
    Locale('es'),
  ],
  home: const MyHomePage(),
);
```

### 2. `.arb` файл ба Код үүсгэх урсгал
- Загвар файл (`lib/l10n/app_en.arb`) дотор үндсэн текст болон `@<key>` тайлбарын мета өгөгдлийг бичиж, бусад хэлний файлуудад (`app_es.arb` гэх мэт) ижил түлхүүрээр орчуулгыг оруулна.
- `flutter pub get` командыг ажиллуулж `AppLocalizations` классыг шинэчилнэ; терминал дээрх ARB синтаксийн алдаа (таслал дутуу, placeholder зөрсөн гэх мэт)-г засаад дахин ажиллуулна.
- Вижет дотор `AppLocalizations.of(context)!.helloWorld` эсвэл `final l10n = AppLocalizations.of(context)!;` хэлбэрээр ашиглана (тухайн вижет нь заавал `MaterialApp`-ийн дэд элемент байх ёстой).

### 3. Дэвшилтэт форматлалт (`Advanced Formatting`)

| Механизм | ARB синтакс ба Мета өгөгдөл | Тайлбар |
| :--- | :--- | :--- |
| **Placeholders** | `"hello": "Hello {userName}"`, `@hello.placeholders.userName` (`type: "String"`, `example: "Bob"`) | Динамик утга дамжуулах параметр; Dart функц болж үүснэ (`l10n.hello(userName)`). |
| **Plurals** | `"{count, plural, =0{no wombats} =1{1 wombat} other{{count} wombats}}"` (`type: "num"`, `format: "compact"`) | Тоо ширхгээс хамаарсан өгүүлбэрийн хувиргал; `other` тохиолдол заавал байх ёстой. |
| **Selects** | `"{gender, select, male{he} female{she} other{they}}"` (`type: "String"`) | Хүйс эсвэл төрлөөс хамааран үг сонгох нөхцөлт формат. |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Шинэ Flutter төсөлд анхнаасаа олон хэлний дэмжлэг (`i18n`/`l10n`) суулгах, эсвэл хатуу кодлогдсон текстүүдийг төрлийн аюулгүй орчуулгын систем рүү шилжүүлэх үед.
- **Хэрэгжүүлэх зөвлөмж:**
  - Шинэ текст нэмэх бүрдээ эхлээд үндсэн `template-arb-file` (`app_en.arb`) дотор `@key` тайлбартай нь хамт оруулж, дараа нь бусад бүх хэлний `.arb` файлд зэрэг нэмэх.
  - Тоо хэмжээтэй мессеж бичихдээ код дотор `if/else` бичихийн оронд `.arb` дотор `plural` болон `other` тохиолдлыг ашиглах.
  - `AppLocalizations.of(context)` нь `MaterialApp` үүссэн контекст дотор ажилладаг тул үндсэн `MaterialApp`-ийн яг өөрийнх нь `build` дотор биш, түүний хүүхэд вижетүүдэд дуудах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Setup Declarative Routing]]
- [[Flutter Apply Architecture Best Practices]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-setup-localization\SKILL.md`
