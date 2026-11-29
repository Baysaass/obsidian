---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-build-cli-app)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Build CLI App

## Гол санаа
**Dart Build CLI App** нь Dart дээр командын мөрийн програм (CLI) бүтээх архитектурын стандарт, процессын амьдралын мөчлөг, оролт гаралтын урсгал (stream routing), AOT хөрвүүлэлт болон тестлэлтийн шилдэг туршлагуудыг нэгтгэдэг. Шууд `exit(N)` дуудахын оронд `exitCode` тохируулах эсвэл `CommandRunner<int>`-аас статус буцаах, мөн `bin/` файлыг зөвхөн нимгэн эхлүүлэгч (thin entrypoint) болгож үндсэн логикийг `lib/src/` дотор байрлуулах нь дебаг хийх, coverage цуглуулах, хурдан нэгж тест бичихэд шийдвэрлэх ач холбогдолтой.

## Дэлгэрэнгүй

### 1. Процессын амьдралын мөчлөг ба Exit Codes
- **`exit(N)` ашиглахгүй байх:** `dart:io`-ийн `exit(int code)` нь C++ runtime-ийн `Platform::Exit(code)`-ийг шууд дуудаж, Dart стек болон `finally` блокуудыг буулгалгүй (unwind хийлгүй) процессыг тасалдаг. Үүний улмаас:
  - `--pause-isolates-on-exit` дээр debugger тасардаг.
  - `package:coverage` RPC асуулга хийж амжихгүй тул **0% coverage** гардаг.
  - `stdout`/`stderr` буфер дахь бичигдэж дуусаагүй өгөгдөл хаягддаг (buffer truncation).
  - Түр файл устгах, lock хаах зэрэг `finally` цэвэрлэгээ алгасагддаг (resource leaks).
- **Зөв дүрэм:** `exitCode = code` гэж оноох эсвэл `CommandRunner<int>`-аас бүхэл тоон код буцааж асинхрон `main()`-ийг жам ёсоор нь дуусгана. Боловсруулаагүй алдаа гарвал `exit()` дуудахын оронд алдаа/exception шидэж (throw) runtime-ийг зөв буулгана.

**Стандарт POSIX exit кодууд (`package:io/io.dart` -> `ExitCode`):**

| Код | POSIX Нэр | `ExitCode` тогтмол | Утга |
| :--- | :--- | :--- | :--- |
| `0` | `EX_OK` | `ExitCode.success.code` | Амжилттай |
| `64` | `EX_USAGE` | `ExitCode.usage.code` | Командын мөрийн буруу ашиглалт |
| `65` | `EX_DATAERR` | `ExitCode.data.code` | Өгөгдлийн форматын алдаа |
| `70` | `EX_SOFTWARE` | `ExitCode.software.code` | Дотоод програмын алдаа (crash) |
| `78` | `EX_CONFIG` | `ExitCode.config.code` | Тохиргооны алдаа |

### 2. Thin Entrypoint Pattern (`bin/` vs `lib/src/`)
`bin/` доторх файлыг `package:` URI-аар шууд импортлох боломжгүй байдаг тул `bin/*.dart`-ийг зөвхөн нимгэн эхлүүлэгч болгож, бүх команд, парсер, бизнес логикийг `lib/src/` руу шилжүүлнэ. Ингэснээр ОС-ийн дэд процесс үүсгэлгүй санах ой дотор `< 2ms` хугацаанд нэгж тест ажиллуулах боломжтой болно.

```dart
// bin/my_cli.dart — Thin entrypoint trampoline
import 'dart:io';
import 'package:my_cli/src/cli.dart';

Future<void> main(List<String> args) async {
  exitCode = await runCli(args);
}
```

### 3. Урсгал, Алдааны гаралт ба Терминал (Streams & Formatting)
- **Өгөгдөл ба Оношилгоо:** Үр дүн болон машинд уншигдах өгөгдлийг (`--json`, `--machine`) зөвхөн `stdout` руу, харин анхааруулга, алдаа, дебаг логийг зөвхөн `stderr` руу бичнэ.
- **Error Usage Rule:** Аргумент задлах эсвэл заавал шаардлагатай сонголт дутахад (`FormatException`, `UsageException`, `ArgumentError`) алдааны мэдэгдэл болон usage зааврыг **хоёуланг нь `stderr` рүү** бичиж, `64` (`ExitCode.usage.code`) буцаана. `stdout` нь зөвхөн `--help` эсвэл `-h` үед usage хэвлэнэ.
- **No `print()` in Error Handlers:** `print()` нь `stdout` руу бичдэг тул алдаанд `stderr.writeln()`, энгийн гаралтдаа `avoid_print` дүрмийн дагуу `stdout.writeln()` ашиглана.
- **ANSI ба `NO_COLOR` шалгалт:**
```dart
bool get useAnsi =>
    stdout.hasTerminal &&
    stdout.supportsAnsiEscapes &&
    !Platform.environment.containsKey('NO_COLOR');
```

### 4. Төслийн тохиргоо, Аргумент ба Async Stack Trace
- **Төсөл үүсгэх:** `dart create -t console <package_name>` командаар үүсгэж, `pubspec.yaml`-ийн `executables:` хэсэгт командын нэрийг `bin/` файлтай холбоно (`dart run <command>` болон `dart install`-д хэрэгтэй).
- **Хувилбарын нэг эх үүсвэр:** `pubspec.yaml`-аас хувилбарыг автоматаар үүсгэхийн тулд `package:build_version` ашиглана (`--version`-ийг гараар хатуу бичихгүй). Түр кэшийг зөвхөн `.dart_tool/<package_name>/` хавтсанд хадгална.
- **Аргумент задлах (`package:args` 2.5+):** Энгийн скриптэд `ArgParser`, олон командтай бол `CommandRunner<int>` ба `Command<int>` ашиглана. Гарын авлагын type cast хийхгүйн тулд `results.flag('name')`, `results.option('name')`, `results.multiOption('name')` зэрэг type-safe хандалт (эсвэл том төсөлд `package:build_cli`) хэрэглэнэ.
- **Stack Trace:** Dart VM нь `await` цэгүүдээр async stack frame-ийг төрөлхөөсөө хадгалдаг тул Zone-д суурилсан хүнд `Chain.capture()` ашиглахгүй; оронд нь `package:stack_trace`-ийн `Trace.from(st).terse` статик функцийг ашиглана.

### 5. Subprocess Spawning, Сигнал ба Тестлэлт
- **AOT орчинд дэд процесс дуудах:** `dart install` эсвэл `dart compile exe`-ээр хөрвүүлсэн AOT бинар дотор `Platform.resolvedExecutable` нь `dart` SDK биш, харин уг програмын өөрийнх нь бинарыг заадаг тул өөрийгөө давтан дуудах алдаа гаргадаг. Иймд заавал `package:cli_util`-ийн `cli_util.dartExecutable` эсвэл `cli_util.sdkPath` ашиглана.
- **Сигнал ба Терминал цэвэрлэлт:** Windows дээр `ProcessSignal.sigterm.watch()` нь `UnsupportedError` шиддэг тул `if (!Platform.isWindows)` хамгаалалт тавина. `stdin.echoMode`/`lineMode` өөрчлөх бол эхлээд `stdin.hasTerminal` шалгаад `SIGINT` болон `finally` дотор буцааж сэргээнэ. Нуусан курсорыг (`\x1B[?25l`) заавал `\x1B[?25h`-аар буцаана. `HttpServer`/`ServerSocket`-ийг `close(force: true)`-ээр хаана.
- **2 давхар тест:**
  1. *Unit Tests (`< 5ms`):* `lib/src/`-ийг импортолж санах ойд тестлэнэ.
  2. *Integration Tests:* `package:test_process` (`TestProcess.start`, `shouldExit(0)`) ба `package:test_descriptor` ашиглан бодит дэд процесс, I/O урсгал болон exit кодыг шалгана.

### 6. Орчин үеийн хөрвүүлэлт ба Түгээлт (Dart 3.12+)
- **Түр ажиллуулах (JIT):** `dart run <package>@<version> [args]`
- **Глобал суулгалт (Native AOT):** `dart install <package>` (`~/.dart/install/bin/` дотор бинар суулгана; `dart pub global activate`-ийг орлоно)
- **Локал хөгжүүлэлт:** `dart run <command>` эсвэл `dart run bin/cli.dart`
- **Dynamic library / Code asset багцлах:** `dart build cli` (`build/cli/_/bundle/` дотор үүсгэнэ)
- **Бие даасан бинар хөрвүүлэх:** `dart compile exe bin/cli.dart -o <output_path>`

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Dart дээр CLI хэрэгсэл, хөгжүүлэгчийн туслах команд, скрипт бичих, `package:args` (`ArgParser` / `CommandRunner`) тохируулах, `pubspec.yaml` дээр `executables:` зарлах, Dart дэд процесс дуудах эсвэл native бинар болгон түгээх үед ашиглана. (Flutter UI, веб апп, эсвэл бие даасан HTTP серверт зориулагдаагүй).
- **Шалгах хуудас (Audit Checklist):**
  1. `pubspec.yaml` дээр `executables:` зарласан байх.
  2. `bin/*.dart` нимгэн, үндсэн логик `lib/src/` дотор байх.
  3. Шууд `exit(N)` дуудахгүй, `exitCode = N` эсвэл бүхэл тоо буцаах.
  4. Алдаа ба parse-ийн usage мэдэгдлийг `stderr` руу гаргах.
  5. `results.flag()` / `option()` / `multiOption()` ашиглах.
  6. ANSI код гаргахаас өмнө `useAnsi` шалгах.
  7. Дэд хэрэгсэл дуудахдаа `cli_util.dartExecutable` ашиглах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Add Unit Test]]
- [[Dart Collect Coverage]]
- [[Dart Fix Runtime Errors]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-build-cli-app\SKILL.md`
