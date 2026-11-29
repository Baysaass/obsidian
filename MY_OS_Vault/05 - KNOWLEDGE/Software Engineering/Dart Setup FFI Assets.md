---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-setup-ffi-assets)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Setup FFI Assets

## Гол санаа
Dart-ийн **Native Assets** системийг ашиглан C/C++ эх кодыг эсвэл бэлэн бинар санг `hook/build.dart` болон `hook/link.dart` скриптүүдээр дамжуулан **Code Assets** хэлбэрээр автоматаар хөрвүүлж багцлах аргачлал юм. Энэ нь гар аргаар compiler toolchain удирдах, платформын зам хатуу бичих (hardcoding) шаардлагыг халж, `dart run`, `dart test`, `dart build`, `flutter run` үед динамик/статик санг шууд холбох, мөн `record_use` ашиглан ашиглагдаагүй native тэмдэгтүүдийг (symbols) tree-shaking хийж файлын хэмжээг багасгах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Үндсэн хязгаарлалт ба багцууд
- **Hook байршил:** Багцын үндсэн хавтас дотор зөвхөн `hook/build.dart` (хөрвүүлэх/цуглуулах) болон `hook/link.dart` (холбох/tree-shaking) байрлана.
- **Платформоос үл хамаарах зам:** Абсолют зам болон түүхий shell `gcc`/`clang`/`msvc` дуудахыг хориглоно; үргэлж `Platform.script.resolve()` эсвэл `Uri` ашиглана.
- **Зохиогчийн эрх:** Гар аргаар бичсэн болон үүсгэгдсэн бүх файлд лицензийн толгой (header) хадгална.

| Багц (`pub.dev`) | Үүрэг | Гол API |
| :--- | :--- | :--- |
| `package:hooks` | Build болон link мөчлөгийн удирдлага | `build(args, cb)`, `link(args, cb)` |
| `package:native_toolchain_c` | Хост C хөрвүүлэгч (MSVC, Clang, GCC) илрүүлэх ба ажиллуулах | `CLibrary`, `CBuilder`, `LinkerOptions.treeshake` |
| `package:code_assets` | Динамик ачааллын мета өгөгдөл загварчлах | `CodeAsset`, `DynamicLoadingBundled` |
| `package:record_use` / `ffigen` | Ашиглагдсан Dart метод $\rightarrow$ C тэмдэгт холбох | `lib/src/third_party/*.record_use_mapping.g.dart` |

```bash
dart pub add code_assets hooks native_toolchain_c record_use dev:ffigen
```

### 2. Интеграцийн 2 аргачлал
| Үзүүлэлт | Арга 1: Локал хөрвүүлэлт + Tree-Shaking (Зөвлөмж) | Арга 2: Бэлэн бинар татах (Precompiled Downloads) |
| :--- | :--- | :--- |
| **Хэрэглээ** | C/C++ эх код багцад багтсан, хамгийн бага хэмжээ хүсэх үед | Том сан хөрвүүлэх удаан эсвэл хэрэглэгчид C compiler суулгах шаардлагагүй үед |
| **Хөрвүүлэгч** | macOS (Xcode CLT), Linux (`build-essential`), Windows (MSVC C++) шаардлагатай | Хөгжүүлэгчийн машинд C compiler шаардлагагүй |
| **Хэмжээ оновчлол** | Ашиглаагүй C тэмдэгтүүдийг `hook/link.dart`-аар бүрэн цэвэрлэнэ | Стандарт бэлэн бинар шууд багцлагдана |
| **Offline горим** | Бүрэн offline ажиллана | Сүлжээ шаардана; `user_defines` (`local_build: true`)-аар fallback хийнэ |

### 3. Арга 1: Локал хөрвүүлэлт ба Tree-Shaking
1. `lib/src/c_library.dart` дотор төвлөрсөн `CLibrary` тодорхойлно (`name`, `assetName`, `sources`).
2. `hook/build.dart`: `input.config.buildCodeAssets` шалгаад `cLibrary.build(...)` дуудна (Windows дээр DLL экспорт хийхийн тулд `defines: {'SQLITE_API': '__declspec(dllexport)'}` өгнө).
3. `hook/link.dart`: FFIgen-ээр үүсгэсэн `recordUseMapping`-ийг ашиглан зөвхөн дуудагдсан тэмдэгтүүдийг үлдээнэ:
```dart
await link(arguments, (input, output) async {
  await cLibrary.link(
    input: input,
    output: output,
    linkerOptions: LinkerOptions.treeshake(
      symbolsToKeep: input.recordedUses?.calls.keys.cast<Method>().map(
        (e) => recordUseMapping[e.name]!,
      ),
    ),
  );
});
```

### 4. Арга 2: Бэлэн бинар татах ба аюулгүй байдал
- `HttpClient`-ээр татсан `.dylib` / `.so` / `.dll` файлыг заавал урьдчилан тодорхойлсон MD5 эсвэл SHA-256 hash хүснэгттэй тулгаж бүрэн бүтэн байдлыг баталгаажуулаад `output.assets.code.add(CodeAsset(...))` бүртгэнэ.
- Offline хөгжүүлэлтэд зориулж `pubspec.yaml`-д `hooks: user_defines: <pkg>: local_build: true` унших `CBuilder.library(...)` fallback заавал оруулна.

### 5. Шалгах хяналтын жагсаалт (Verification)
1. **Локал тест:** `dart test` амжилттай давж `.dart_tool/resources/` дотор `.dylib` / `.so` / `.dll` үүссэнийг шалгах.
2. **Tree-shaking шалгах:** `dart build cli bin/main.dart` хийгээд экспортлогдсон тэмдэгтүүдийг шалгах (macOS: `nm -gU`, Linux: `nm -D`, Windows: `dumpbin /EXPORTS`). Хэрэв Dart код ямар ч native функц дуудаагүй бол link hook `Skipping linking as no symbols are to be kept.` гэж хэвлээд бинар үүсгэхгүй.
3. **Offline шалгах:** `local_build: true` тохируулж сүлжээгүй орчинд `dart test` ажиллуулан сүлжээний хүсэлтгүйгээр локал хөрвүүлж байгааг баталгаажуулах.

## Практикт хэрэглэх нь
- Dart эсвэл Flutter төсөлд C/C++ сан (жишээ нь SQLite, криптограф эсвэл гүйцэтгэлийн чухал модулиуд) FFI-аар холбож, `build.dart` / `link.dart` hook үүсгэх үед хэрэглэнэ.
- Ашиглаагүй функцүүдээс болж аппын хэмжээ томрохоос сэргийлэх бол Арга 1 (`LinkerOptions.treeshake` + `record_use`), харин C toolchain суулгаагүй багуудад түгээх бол Арга 2 (hash-аар баталгаажсан таталт + `local_build` fallback)-ыг сонгоно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Resolve Package Conflicts]]
- [[Dart Run Static Analysis]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-setup-ffi-assets\SKILL.md`
