---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/flutter-dart-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Dart Expert

## Гол санаа
**Flutter 3.27+** болон **Dart 3.7+** нь iOS, Android, Web (WebAssembly), macOS, Windows, Linux платформд зориулсан өндөр бүтээмжтэй олон платформ апп хөгжүүлэх орчин юм. Энэхүү мэдлэг нь `Impeller` rendering engine, `Riverpod 3` code generation, `go_router` declarative navigation, `Material 3` дасан зохицох загварчлал, `freezed` өгөгдлийн класс болон `Isolate.run()` ашиглан production түвшний 60/120fps аппликейшн бүтээх цогц стандартыг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. Dart 3.7 ба Flutter 3.27-ийн шинэ боломжууд
- **Dart 3.7:**
  - **Static Metaprogramming (Macros):** `build_runner`-гүйгээр compile-time үед JSON serialization, data class, ORM model үүсгэх боломж.
  - **Pattern Matching & Sealed Classes:** Exhaustive `switch` илэрхийллээр алдаа ба төлөвийг бүрэн шалгана.
  - **Extension Types (Stable) & Enhanced Enums:** Runtime зардалгүй төрлийн хамгаалалт болон талбар/методтой enum-үүд.
- **Flutter 3.27:**
  - **Impeller (Default Engine):** iOS, Android, десктоп дээр shader compilation jank-ийг арилгадаг анхдагч техник хурдасгуур.
  - **Material 3 Complete & Platform Views v2:** Гар утас/таблет/десктопт зориулсан бүрэн M3 компонент болон native view (map, WebView) сайжруулсан суулгалт.
  - **WebAssembly (Stable) & Dart Backend:** Flutter Web-ийг Wasm руу хөрвүүлж native-д ойр хурд авах, мөн `dart_frog`/`shelf`-ээр Dart backend бичих.

### 2. Үндсэн стек ба Архитектурын загварууд
```bash
# Бүх платформтой шинэ төсөл ба үндсэн сангууд
flutter create --platforms=android,ios,web,macos,windows,linux my_app
flutter pub add flutter_riverpod riverpod_annotation go_router freezed_annotation json_annotation
flutter pub add dev:riverpod_generator dev:build_runner dev:freezed dev:json_serializable
```

| Бүрэлдэхүүн | Стандарт шийдэл | Түлхүүр хэрэгжүүлэлт |
| :--- | :--- | :--- |
| **Theming** | `Material 3` (`useMaterial3: true`) | `ColorScheme.fromSeed(seedColor: ..., brightness: ...)` + `Typography.material2021()` + `VisualDensity.adaptivePlatformDensity`. |
| **State Management** | `Riverpod 3` (`@riverpod`) | `AsyncNotifier` (`_$UserNotifier`), `AsyncValue.guard(...)` ашиглан асинхрон алдааг аюулгүй барих; энгийн бус төлөвт `setState` ашиглахгүй. |
| **Navigation** | `go_router` | `redirect` хамгаалалт болон `ShellRoute`-аар tab navigation удирдах; хуучин `Navigator.push` ашиглахгүй. |
| **Data & Serialization** | `freezed` + `json_serializable` | Immutable `@freezed` класс ба `fromJson` үүсгэх (мөн Dart macros). |
| **Native Interop** | `MethodChannel` / `EventChannel` / FFI | Kotlin/Swift native API-тай `MethodChannel`-аар холбогдох. |
| **Background & Error Handling** | `Isolate.run()` + `sealed class Result<T>` | `Ok<T>` / `Err<T>` битүү төрлөөр (`sealed class`) алдааг загварчилж, хүнд тооцооллыг isolate руу шилжүүлэх. |

### 3. Хатуу хамгаалалтын дүрмүүд (`Hard Guardrails`) болон Зайлсхийх алдаанууд
- **UI Isolate дээр хүнд parsing хийхгүй:** `> 50 KB` JSON задлах, зураг боловсруулах, криптограф хэш хийхийг `Isolate.run(...)` руу гаргаж Impeller-ийн `< 8ms` frame төсвийг хадгална.
- **Нөөц чөлөөлөлт:** Бүх `TextEditingController`, `AnimationController`, `FocusNode`, `StreamSubscription`-ийг `State.dispose()` эсвэл `ref.onDispose(...)` дотор заавал устгана.
- **`await`-ийн дараа `context.mounted` шалгах:** Асинхрон завсарлагааны дараа `BuildContext` ашиглахын өмнө `if (!context.mounted) return;` шалгалт хийнэ.
- **Залхуу жагсаалт:** Динамик жагсаалтад `ListView(children: ...)` биш `ListView.builder` эсвэл `SliverList.builder` ашиглана.
- **Мөнгөн дүнг бүхэл тоогоор (`Integer Minor Units`) хадгалах:** Үнэ, үлдэгдлийг `double` биш `int priceCents` хэлбэрээр хадгална.
- **Дэлгүүрийн хууль эрх зүйн шаардлага:** App Store 5.1.1(v) болон Google Play Data Safety-ийн дагуу апп доторх бүртгэл устгах урсгал, `/delete-account`, `/privacy`, `/terms` хуудсуудыг заавал оруулна.

### 4. Тест ба Гүйцэтгэлийн хяналт
- `ProviderContainer(overrides: [...])` ашиглан Riverpod notifier-ийн unit test бичих.
- `ProviderScope` дотор `testWidgets` ашиглан widget test, `integration_test/app_test.dart`-аар E2E урсгал шалгах.
- `const` конструктор, `RepaintBoundary`, `cached_network_image` болон DevTools profiling ашиглан 60/120fps гүйцэтгэлийг баталгаажуулах.

## Практикт хэрэглэх нь
- **Шинэ олон платформ Flutter апп эхлүүлэх үед:** `Riverpod 3 + go_router + freezed + Material 3` суурь бүтцийг шууд тохируулж эхлэх.
- **Апп гацах буюу frame drop илрэх үед:** Том JSON болон CPU ачааллыг `Isolate.run()` руу шилжүүлж, `const` болон `ListView.builder` ашигласан эсэхийг шалгах.
- **Store-д гаргахаас өмнө:** Dispose хийгдээгүй controller, `context.mounted` шалгалт, мөнгөн дүнгийн `int` төрөл болон privacy/account-deletion шаардлагуудыг аудит хийх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Apply Architecture Best Practices]]
- [[Flutter Build Responsive Layout]]
- [[Flutter Fix Layout Issues]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\flutter-dart-expert\SKILL.md`
