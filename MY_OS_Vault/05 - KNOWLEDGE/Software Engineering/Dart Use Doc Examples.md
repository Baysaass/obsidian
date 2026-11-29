---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-use-doc-examples)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Use Doc Examples

## Гол санаа
Dartdoc баримтжуулалтад олон мөртэй кодын жишээг `///` тайлбар дотор шууд бичихийн оронд бие даасан `.dart` файлд тусгаарлан хадгалж, `{@example}` удирдамжаар (directive) оруулах нь илүү найдвартай арга юм. Ингэснээр жишээ кодыг `dart analyze`-аар шалгаж, lint хийж, бодитоор ажиллуулах боломжтой болдог тул баримтжуулалтын код хуучрах, алдаатай болох эрсдэлийг арилгана. Мөн `#region`, `#endregion`, `#hide` тэмдэглэгээнүүдийг ашиглан зөвхөн уншигчид хэрэгтэй хэсгийг шүүж харуулна.

## Дэлгэрэнгүй

### 1. `{@example}` Directive-ийн бүтэц
`{@example}` нь гадаад файлыг уншиж, үүсгэгдэх баримтжуулалт дотор Markdown code block болгон хөрвүүлнэ.

- **Синтакс**: `{@example <path>[#<region>] [lang=LANGUAGE] [indent=keep|strip]}`
- **`<path>`**: Файлын зам. Эхэндээ `/` тэмдэгттэй бол package-ийн үндсэн хавтаснаас (package root), үгүй бол одоогийн файлын байршлаас харьцангуй (relative) байдлаар тооцоологдоно.
- **`lang`**: Markdown блокын хэл. Файлын өргөтгөлөөс автоматаар танина (жишээ нь `dart`), эсвэл `lang=text` гэх мэтээр шууд зааж болно.
- **`indent`**: Анхдагч утга болох `strip` нь нийтлэг урд талын хоосон зайг (shared leading indentation) автоматаар хасна.

```dart
/// Makes a client service request to the backend.
///
/// {@example /example/client_request.dart}
```

### 2. `#region` ба `#endregion` ашиглан хэсэгчилж авах
Жишээ файл дахь `import`, `void main()`, эсвэл бэлтгэл кодыг алгасаж зөвхөн гол хэсгийг харуулахдаа замын төгсгөлд `#<region>` залгана.

```dart
// /example/client.dart
import 'package:http/http.dart';

void main() {
  // #region request_snippet
  final client = Client();
  client.send();
  // #endregion request_snippet
}
```

Dartdoc дээр дуудах хэлбэр:
```dart
/// Connects the client to the server and sends a request.
///
/// {@example /example/client.dart#request_snippet}
```

### 3. `#hide` ашиглан туслах мөр нуух
Компайлер болон analyzer амжилттай ажиллахад шаардлагатай боловч баримтжуулалт уншигчид илүүц мөрийн төгсгөлд `#hide` нэмснээр тухайн мөрийг гаралт дээр бүрэн хасна:

```dart
final mockServer = startServer(); // #hide
final data = await fetch(mockServer.url);
```
Үр дүнд нь баримтжуулалтад зөвхөн `final data = await fetch(mockServer.url);` мөр л харагдана.

### 4. Тэмдэглэгээ шүүх дүрэм (Marker Filtering Rules)
| Дүрэм | Тайлбар |
| :--- | :--- |
| **Region заавал шаардлагатай** | `#hide`, `#region`, `#endregion` тэмдэглэгээнүүд зөвхөн `#region_name` заасан үед л боловсруулагдаж цэвэрлэгдэнэ. Хэрэв бүтэн файлыг region-гүй оруулбал `// #hide` зэрэг тэмдэглэгээ хэвээр харагдана. |
| **Format-agnostic** | Dartdoc нь тэмдэглэгээтэй мөрүүдийг regex-ээр шүүж хасдаг тул YAML (`# #region`), HTML (`<!-- #region -->`) зэрэг Dart бус файлд ч ижил ажиллана. |

### 5. Байрлал ба замын тооцоолол (Placement & Path Resolution)
`{@example}` нь block-level directive тул `///` тайлбар дотор тусдаа мөрөнд бичигдэнэ. Зам нь хатуу URI reference дүрэм мөрдөнө:
- **Package-root зам (`/`)**: `{@example /test/data/sample.txt}` нь `<package_root>/test/data/sample.txt` руу заана. Гүн хавтас дахь файлд тохиромжтой.
- **Харьцангуй зам (Relative)**: `{@example ../utils/demo.dart}` гэх мэтээр одоогийн файлаас харьцангуй заана. `..` ашиглан дээш шилжиж болох ч dartdoc package root-ээс хэтэрч гарахгүйгээр хязгаарлана.
- **Сүлжээний URL хориотой**: `https://` зэрэг гадаад URI дэмжигдэхгүй; файл заавал локал диск дээр байх ёстой.
- **Тусгаарлагч ба кодчилол**: Windows дээр ч гэсэн заавал урагш налуу зураас (`/`) ашиглах ба хоосон зайг URI дүрмээр `%20` гэж бичиж болно.

### 6. Баталгаажуулалт (Verification)
1. `dart analyze` ажиллуулж нуугдсан setup кодыг оролцуулаад жишээ файл алдаагүй хөрвүүлэгдэж буйг шалгах.
2. `dart doc` ажиллуулж `"Failed to read file"` эсвэл `"missing region"` анхааруулга гарахгүй байгааг баталгаажуулах.

## Практикт хэрэглэх нь
- Package болон library-ийн API баримтжуулалтад олон мөртэй, ажилладаг кодын жишээ (`///` доторх жишээ) оруулах үед inline Markdown код блокын оронд хэрэглэнэ.
- Жишээ код нь тест эсвэл CI дээр `dart analyze`-аар тасралтгүй шалгагддаг байх шаардлагатай үед `example/` эсвэл `test/` хавтаснаас `#region` + `#hide` ашиглан татаж харуулна.
- Зөвхөн Dart файл бус, тохиргооны YAML, HTML, text загвар файлыг баримтжуулалтад иш татах үед `lang=...` параметртэй хамт ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Use Path Package]]
- [[Dart Use Ffigen]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-use-doc-examples\SKILL.md`
