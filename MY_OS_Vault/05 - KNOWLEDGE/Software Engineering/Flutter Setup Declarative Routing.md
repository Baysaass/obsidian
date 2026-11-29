---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-setup-declarative-routing)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Setup Declarative Routing

## Гол санаа
Flutter аппликэйшнд URL-д суурилсан тунхаглалын чиглүүлэлт (`declarative routing`), гүн холбоос (`deep linking`), мөн вэб хөтчийн түүхийн дэмжлэгийг (`browser history`) зөв хэрэгжүүлэхийн тулд `MaterialApp.router`-ийг `go_router` багцтай хослуулан тохируулдаг. Энэхүү хандлага нь `GoRouter` маршрутын мод (`route tree`), далд шинж чанаруудыг хадгалах давхар навигаци (`nested navigation`), болон Android/iOS платформын уугуул холбоосуудыг нэгдсэн нэг бүтцээр удирдах боломжийг олгодог. Ингэснээр олон платформ дээр нэгэн жигд, тогтвортой навигацийн урсгал бий болно.

## Дэлгэрэнгүй

### 1. Үндсэн ойлголтууд (`Core Concepts`)
- **`GoRouter`**: Аппликэйшний бүх маршрутын модыг (`route tree`), анхны байршил (`initialLocation`), шилжүүлэлт (`redirect`), болон алдааны дэлгэцийг (`errorBuilder`) тодорхойлох төв тохиргооны объект.
- **`GoRoute`**: Тодорхой URL замыг (`path`) Flutter дэлгэц (`builder`) болон замын параметртэй (`state.pathParameters`) холбох үндсэн маршрут.
- **`ShellRoute` / `StatefulShellRoute`**: Дэд маршрутуудыг байнгын UI бүрхүүлээр (`BottomNavigationBar` / `NavigationBar` гэх мэт) ороох бүтэц. `StatefulShellRoute.indexedStack` нь зэрэгцээ навигацийн салбаруудын (`StatefulShellBranch`) төлөвийг алдалгүй хадгалж, `StatefulNavigationShell.goBranch(...)`-аар шилжүүлдэг.
- **`Path URL Strategy`**: Вэб URL-аас анхдагч `#` тэмдэгтийг устгах (`usePathUrlStrategy()` from `package:flutter_web_plugins/url_strategy.dart`) бөгөөд бүх платформ дээр цэвэр `deep linking` хийхэд зайлшгүй шаардлагатай.

### 2. Эхлүүлэлт ба `GoRouter` тохируулах дараалал
1. Төсөл үүсгээд `go_router` сан нэмэх:
```bash
flutter create <app-name>
cd <app-name>
flutter pub add go_router
```
2. `main()` дотор `usePathUrlStrategy()` дуудаж, `MaterialApp.router(routerConfig: _router)` ашиглан холбох:
```dart
final GoRouter _router = GoRouter(
  initialLocation: '/',
  routes: [
    GoRoute(
      path: '/',
      builder: (context, state) => const HomeScreen(),
      routes: [
        GoRoute(
          path: 'details/:id',
          builder: (context, state) => DetailsScreen(id: state.pathParameters['id']!),
        ),
      ],
    ),
  ],
  errorBuilder: (context, state) => ErrorScreen(error: state.error),
);
```

### 3. Платформын Deep Linking тохиргоо ба шалгалт

| Платформ | Шаардлагатай файл ба тохиргоо | Шалгах команд (`Validation Loop`) |
| :--- | :--- | :--- |
| **Android** | `AndroidManifest.xml` дотор `.MainActivity` дээр `android:autoVerify="true"` бүхий `intent-filter` (`VIEW`, `DEFAULT`, `BROWSABLE`, `http`/`https`) нэмэх; `https://yourdomain.com/.well-known/assetlinks.json` байршуулах (`package_name`, `sha256_cert_fingerprints`) | `adb shell 'am start -a android.intent.action.VIEW -c android.intent.category.BROWSABLE -d "https://yourdomain.com/details/123"' com.yourcompany.yourapp` |
| **iOS** | `Info.plist` дээр `FlutterDeepLinkingEnabled` = `true` (хэрэв `app_links` зэрэг гуравдагч сан ашиглавал `NO` болгоно); `Runner.entitlements` дээр `com.apple.developer.associated-domains` (`applinks:yourdomain.com`); `/.well-known/apple-app-site-association` (`.json` өргөтгөлгүй) | `xcrun simctl openurl booted https://yourdomain.com/details/123` |

### 4. Програмчилсан навигаци (`Programmatic Navigation`)
`go_router`-ийн `BuildContext` өргөтгөлийн аргууд:
- `context.go('/details/123')` — Одоогийн маршрутын стекийг бүхэлд нь шинэ маршрутаар солих (`Declarative`).
- `context.push('/details/123')` — Одоогийн стек дээр шинэ маршрутыг давхарлан нэмэх (`Imperative`).
- `context.goNamed('details', pathParameters: {'id': '123'})` — Нэрлэсэн маршрут болон параметр ашиглан шилжих.
- `context.pop()` — Одоогийн маршрутаас буцах.
- `navigationShell.goBranch(index, initialLocation: index == navigationShell.currentIndex)` — Табын төлөвийг хадгалан салбар хооронд шилжих, идэвхтэй таб дээр дахин дарахад анхны байршил руу буцаах.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Flutter вэб апп хөгжүүлэх, эсвэл мобайл апп дээр `Universal Links` (iOS) болон `App Links` (Android) ашиглан гаднын URL-аар тодорхой дэлгэц рүү шууд үсрэх (`deep linking`) үед.
- **Хэрэгжүүлэх зөвлөмж:**
  - Доод навигацийн цэс (`NavigationBar` / `BottomNavigationBar`) бүхий олон табтай апп дээр таб бүрийн гүйлгэлт болон дэлгэцийн төлөвийг хадгалахын тулд энгийн `ShellRoute`-ийн оронд `StatefulShellRoute.indexedStack` ашиглах.
  - Хэрэв iOS дээр гуравдагч `deep linking` сан (`app_links` г.м.) давхар ашиглах бол зөрчлөөс сэргийлж `Info.plist`-ийн `FlutterDeepLinkingEnabled` утгыг заавал `NO` болгох.
  - Баталгаажуулалтын алхамдаа Android дээр `adb`, iOS симулятор дээр `xcrun simctl openurl` ашиглан бодит холбоосыг заавал турших.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Apply Architecture Best Practices]]
- [[Flutter Setup Localization]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-setup-declarative-routing\SKILL.md`
