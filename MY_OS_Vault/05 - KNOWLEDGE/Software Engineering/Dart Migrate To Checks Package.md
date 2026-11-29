---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-migrate-to-checks-package)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Migrate To Checks Package

## Гол санаа
Хуучин `package:matcher` (`package:test/test.dart`-аас автоматаар экспортлогддог `expect` болон `expectLater`) дээр суурилсан Dart тестүүдийг орчин үеийн, статик төрлийн аюулгүй байдалтай (type-safe), IDE autocomplete сайтай `package:checks` сан руу шилжүүлэх стандарт аргачлал юм. Энэ шилжилт нь compile-time алдаа илрүүлэлтийг сайжруулж, тест унах үеийн оношилгооны мессежийг илүү нарийвчилсан, уншигдахуйц болгодог.

## Дэлгэрэнгүй

### 1. Бэлтгэл болон шилжилтийн ажлын дараалал
1. **Хамаарал нэмэх:** `dart pub add dev:checks` (хэрэв `pubspec.yaml`-д `package:matcher` шууд бичигдсэн бол хасна).
2. **Тархсан байдлыг илрүүлэх (Discovery):**
   ```bash
   grep -rn "expect(" test/
   grep -rn "expectLater(" test/
   grep -rn "expect(.*, \[" test/
   grep -rn "expect(.*, {" test/
   grep -rn "matches(" test/
   grep -rn "having(" test/
   ```
3. **Импорт солих:** `import 'package:test/test.dart';`-ийг доорхоор солино (хэсэгчлэн шилжүүлэх бол түр хугацаанд `import 'package:test/expect.dart';` үлдээж болно):
   ```dart
   import 'package:test/scaffolding.dart';
   import 'package:checks/checks.dart';
   ```
4. **Шалгалт баталгаажуулалт:** Бүрэн шилжүүлсний дараа `test/expect.dart`-ийг авч хаян `dart analyze` (ялангуяа `unawaited_futures` болон `.isA<Type>()` төрлүүдийг хянах) болон `dart test` ажиллуулна.

### 2. Гол синтаксийн ялгаа ба 10 анхаарах урхи (Pitfalls)
1. **Collection тэнцүү байдал (`equals` vs `deepEquals`):** `.equals()` нь Dart-ийн `operator ==` (collection дээр reference identity) шалгадаг тул List, Map, Set дээр заавал `.deepEquals(expected)` хэрэглэнэ.
2. **`reason` $\rightarrow$ `because`:** `check(because: 'Explanation', actual).expectation()` байдлаар `actual`-ийн өмнө дамжуулна.
3. **RegExp тааруулах:** `.matchesPattern(pattern)` нь `String`-ийг энгийн текст гэж үздэг тул regex шалгахад заавал `RegExp(...)` объект өгнө.
4. **Property задлах (`having` $\rightarrow$ `.has`):** `check(actual).isA<Person>().has((p) => p.name, 'name').startsWith('A')`.
5. **Sync ба Async `.throws<E>()` ялгаа:**
   - **Sync (`Subject<T Function()>`):** `Subject<E>` буцаадаг тул callback авдаггүй; шууд cascade (`..`) хийнэ.
   - **Async (`Subject<Future<T>>`):** `Future<void>` буцаадаг тул **заавал** inspection callback авч `await` хийнэ:
     `await check(future()).throws<ArgumentError>((it) => it..has((e) => e.message, 'message').equals('...'));`
6. **RegExp тэнцүү байдал:** Тусдаа `RegExp` обьектууд `==`-ээр тэнцдэггүй тул `.isA<RegExp>()` дээр `.has((r) => r.pattern, 'pattern').equals(...)` байдлаар шалгана.
7. **Nullable boolean (`bool?`):** `.isTrue()` / `.isFalse()` зөвхөн non-nullable `Subject<bool>` дээр ажиллана. `bool?` үед `.isNotNull().isTrue()` эсвэл `.equals(true)` ашиглана.
8. **Map түлхүүр шалгах:** `Subject<Map>` дээр `.contains()` байхгүй; `.containsKey(key)` ашиглана.
9. **Extension type:** `check<int>(QrEciValue.iso8859_1).equals(3)` байдлаар generic төрлийг `check<T>` дээр тодорхой заана.
10. **Dynamic JSON/Map утга:** `dynamic` утгыг `.deepEquals(json['data']['items'] as List)` гэж статик төрөл рүү cast хийнэ.

### 3. Matcher-ээс Checks рүү хөрвүүлэх хүснэгт
| Legacy Matcher | Package Checks | Тэмдэглэл |
| :--- | :--- | :--- |
| `expect(actual, equals(expected))` | `check(actual).equals(expected)` | Collection бол `.deepEquals` |
| `isA<T>()` | `check(actual).isA<T>()` | Шууд гинжилж болно |
| `same(expected)` | `check(actual).identicalTo(expected)` | Ижил instance эсэх |
| `anyElement` / `everyElement` | `.any(cb)` / `.every(cb)` | Iterable дээр |
| `hasLength(n)` | `check(actual).length.equals(n)` | String, Map, Iterable |
| `isNot(matcher)` | `check(actual).not(cb)` | |
| `contains(el)` / `contains(key)` | `.contains(el)` / `.containsKey(key)` | Map дээр `containsKey` |
| `completion(m)` / `throwsA(m)` | `await check(f).completes(cb)` / `throws<T>()` | Заавал `await` |
| `emits(v)` / `emitsInOrder` | `await check(q).emits(cb)` / `.inOrder([...])` | `StreamQueue` дээр |
| `isPositive` / `isNegative` / `isNonNegative` | `.isGreaterThan(0)` / `.isLessThan(0)` / `.isGreaterOrEqual(0)` | Шууд харьцуулалт |
| `inClosedOpenRange(min, max)` | `check(v)..isGreaterOrEqual(min)..isLessThan(max)` | Cascade (`..`) ашиглана |

### 4. Custom Expectation бичих (`package:checks/context.dart`)
Хуучин `Matcher` дэд классыг `Subject<T>` дээрх `extension` болгон бичнэ:
- `context.expect(() => ['...'], (actual) => ... ? null : Rejection(which: [...]))` — энгийн шалгалт.
- `has((p) => p.address, 'address')` эсвэл `context.nest('...', (actual) => Extracted.value(...) / Extracted.rejection(...))` — дэд шинж чанар задлах.
- `context.expectAsync` / `context.nestAsync` — асинхрон custom шалгалт.

## Практикт хэрэглэх нь
- Хуучин Dart тестүүдийг "modernize test assertions", "migrate tests to checks" хийх эсвэл `package:checks` ашиглан илүү тодорхой type-safe assertion нэвтрүүлэх үед хэрэглэнэ.
- Олон тест файлтай төсөлд `package:test/expect.dart`-аар түр хослуулан файл бүрээр үе шаттай шилжүүлж, төгсгөлд нь `expect.dart` импортыг устган компилятороор үлдэгдлийг шүүх нь хамгийн эрсдэлгүй зам юм.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Generate Test Mocks]]
- [[Dart Run Static Analysis]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-migrate-to-checks-package\SKILL.md`
