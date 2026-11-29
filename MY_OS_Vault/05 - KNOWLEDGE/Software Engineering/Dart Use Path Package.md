---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-use-path-package)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Use Path Package

## Гол санаа
Файлын замыг (file path) энгийн тэмдэгт мөр (raw `String`) гэж үзэн `.split('/')`, `'$dir/$file'`, `.endsWith('.ext')`, `.replaceAll('\\', '/')` зэргээр боловсруулах нь Windows (`\`) болон POSIX (`/` — macOS, Linux) орчинд нуугдмал алдаа үүсгэдэг. `package:path` (болон `package:file` ашигласан үед `fileSystem.path`) нь үйлдлийн систем бүрийн ялгааг зөв зохицуулж, сегмент салгах, нэгтгэх, URI хөрвүүлэх, өргөтгөл ялгах үйлдлүүдийг cross-platform баталгаатай гүйцэтгэнэ.

## Дэлгэрэнгүй

### 1. Суурь зарчим ба хязгаарлалтууд
- **Замыг тэмдэгт мөрөөр боловсруулахгүй**: Замын бүтцийг шалгахдаа эхлээд `p.split(path)` ашиглан сегментэд хувааж, нэгтгэхдээ `p.join(...)` ашиглана.
- **Хязгаарын нэгтгэл vs Олон сегмент (POSIX greppability)**:
  - Cross-platform (Windows + POSIX) санд бүх сегментийг салгаж өгнө: `p.join(dir, 'sub', 'file.json')`.
  - Зөвхөн POSIX (Linux/macOS) чиглэсэн эсвэл динамик суурь дээр тогтмол дэд зам залгах үед 5-6 тусдаа аргумент өгөх нь `dart format`-аар олон мөр сунгаж, код хайлтаар (grep) `.local/share/app/bin` гэж хайх боломжийг эвддэг тул **2 аргументтай хязгаарын нэгтгэл** (`p.join(home, '.local/share/app/bin/config.json')`) хийнэ.
- **`p.normalize` vs `p.canonicalize`**: `p.normalize(path)` нь зөвхөн `.` болон `..` сегментийг лексик байдлаар цэвэрлэнэ. Symlink, харьцангуй зам, case-insensitive файлын систем дээр бодит ижил файлыг тааруулах бол `p.canonicalize(path)` хэрэглэнэ.
- **Байршлын заагч (`:line-col`) ба URI хөрвүүлэлт**: `<path>:<line>-<col>` мөрийг шууд `p.normalize` эсвэл `Uri.parse`-д өгөхөөс өмнө `RegExp(r'^(.*?):(\d+(?:-\d+)?)$')`-ээр салгана (эс бөгөөс Windows дээр `C:` нь URI scheme, `:line` нь port гэж андуурагдана). Зам ба `Uri` хооронд хөрвүүлэхдээ заавал `p.toUri(path)` ба `p.fromUri(uri)` ашиглана.

### 2. Зөв идиом ба String anti-pattern харьцуулалт
| Зорилго | Зөв (`package:path`) | Буруу (Anti-pattern) | Шалтгаан |
| :--- | :--- | :--- | :--- |
| **Зам нэгтгэх** | `p.join(dir, file)` | `'$dir/$file'` | Windows дээр `/` хийнэ, `$dir` төгсгөлд `/` байвал `//` үүснэ. |
| **Сегмент шалгах** | `p.split(path).contains('foo')` | `path.contains('foo/')` | Windows `\` дээр ажиллахгүй, `barfoo/` дээр хуурамч таарал өгнө. |
| **Угтвар шалгах** | `if (p.split(path) case ['foo', ...])` эсвэл `p.isWithin('foo', path)` | `path.startsWith('foo/')` эсвэл `p.split(path).first == 'foo'` | Хоосон жагсаалт дээр `.first` нь `StateError` шиднэ; `./foo/bar` мэтэд `p.isWithin` аюулгүй. |
| **Өргөтгөл шалгах** | `p.extension(path) == '.wasm'` | `path.endsWith('.wasm')` | `foo.wasm/` гэх мэт хавтсыг андуурч таарна. |
| **Өргөтгөл салгах** | `p.withoutExtension(path)`, `p.extension(path, 2)` | `path.lastIndexOf('.')` + `substring` | `.gitignore` шиг dotfile болон `.js.map` нийлмэл өргөтгөл дээр эвдэрнэ. |
| **POSIX/URL хөрвүүлэх** | `p.posix.joinAll(p.split(path))` / `p.url.joinAll(...)` | `path.replaceAll(r'\', '/')` | Root drive болон OS контекстийг буруу холино. |
| **URI хөрвүүлэх** | `p.toUri(path)` ба `p.fromUri(uri)` | `Uri.parse(path)` ба `uri.path` | Windows drive (`C:`) эвдэрнэ, `%20` кодчилол алдана. |

### 3. Native замыг POSIX, Git болон URL руу хөрвүүлэх
Git репозиторий, `.gitignore`, `.gitattributes`, symlink болон веб asset key нь Windows дээр ч гэсэн заавал POSIX `/` тусгаарлагч шаардана (`.` эсвэл `\` орвол Git түүнийг escape тэмдэгт гэж үздэг). Эхлээд `p.relative(filePath, from: root)` авч root угтварыг (`/` эсвэл `C:\`) цэвэрлээд `p.split` болон Dart 3 list pattern matching ашиглана:

```dart
import 'package:path/path.dart' as p;

String computeWebAssetKey(String filePath, String projectRoot) {
  final relative = p.relative(filePath, from: projectRoot);
  final segments = p.split(relative);
  return switch (segments) {
    ['assets', ...] => p.posix.joinAll(segments),
    _ => p.posix.joinAll(['assets', ...segments]),
  };
}
```

### 4. Mock хийх боломжтой FileSystem (`package:file` ба глобал `p.*`)
`MemoryFileSystem` (`package:file`) ашигладаг код дээр глобал `p.*` функц дуудаж болохгүй — учир нь глобал `p.*` нь тестийг ажиллуулж буй host OS-д уягддаг (жишээ нь Linux runner дээр `FileSystemStyle.windows` тестийг эвдэнэ). Үргэлж тухайн файлын системийн контекстийг (`dir.fileSystem.path`) хэрэглэнэ:

```dart
final pathContext = dir.fileSystem.path;
final names = dir
    .listSync()
    .whereType<Directory>()
    .map((d) => pathContext.basename(d.path))
    .toList();
```

### 5. Нийлмэл өргөтгөл (Compound Extensions) ба Stem ялгах
`p.extension('main.dart.wasm', 2)` нь сүүлийн хоёр цэгээр таслан `'.dart.wasm'` буцаадаг. Тиймээс жинхэнэ нийлмэл өргөтгөл (жишээ нь `.js.map`) мөн эсэхийг шалгасны дараа үндсэн өргөтгөл эсвэл 2 түвшний өргөтгөлийг сонгоно:

```dart
String insertContentHash(String filename, String hash) {
  final compoundExt = p.extension(filename, 2);
  final ext = compoundExt.endsWith('.map')
      ? compoundExt
      : p.extension(filename);
  final stem = filename.substring(0, filename.length - ext.length);
  return '$stem.$hash$ext';
}
```

### 6. Код шалгах Checklist
- `'$dir/$file'` бичлэгийг `p.join(dir, file)` болгох.
- `.contains('dir/')`, `.startsWith('dir/')`-г `p.split(path)` list pattern (`case ['dir', ...final rest]`) эсвэл `p.isWithin`-ээр солих.
- `.replaceAll(r'\', '/')`-г `p.posix.joinAll(p.split(path))` болгох.
- `.endsWith('.ext')`-г `p.extension(path) == '.ext'` болгох.
- `package:file` ашигласан газарт глобал `p.*`-ийн оронд `fileSystem.path` ашиглах.

## Практикт хэрэглэх нь
- Dart/Flutter CLI багаж, build скрипт, код генератор, эсвэл файлын системтэй харьцдаг сан бичих ба рефактор хийх үед.
- Windows болон Linux/macOS аль алин дээр ажиллах код дахь raw string зам боловсруулалтыг засах үед.
- HTTP сүлжээний URI routing эсвэл өгөгдлийн сангийн query string боловсруулалтад биш, зөвхөн файл/хавтсын зам дээр ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Use Pattern Matching]]
- [[Dart Use Doc Examples]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-use-path-package\SKILL.md`
