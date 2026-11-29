---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-apply-architecture-best-practices)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Flutter Apply Architecture Best Practices

## Гол санаа
Flutter програмыг урт хугацаанд өргөтгөхөд хялбар, засвар үйлчилгээ сайтай болгохын тулд үүргийн хатуу зааглалт (`Separation of Concerns`) бүхий давхаргат архитектур (`UI`, `Logic`, `Data`) ашиглах нь чухал. Энэхүү аргачлал нь UI дүрслэлийг бизнес логик болон өгөгдөл татах үйлдлээс бүрэн тусгаарлаж, `MVVM` (`Model-View-ViewModel`) болон `Repository` загваруудыг хослуулснаар кодын уншигдах байдал, тестлэгдэх чанар, багийн хамтын ажиллагааг эрс сайжруулдаг.

## Дэлгэрэнгүй

### 1. Архитектурын давхаргууд (`Architectural Layers`)

| Давхарга | Үндсэн загвар / Бүрдэл | Үүрэг хариуцлага |
| :--- | :--- | :--- |
| **UI Layer (Presentation)** | `MVVM` (`Views`, `ViewModels`) | `Views` нь зөвхөн UI-д хамаарах жижиг үйлдэл (animation, layout, энгийн routing) гүйцэтгэж, өгөгдлийг `ViewModel`-оос авна. `ViewModel` нь `ChangeNotifier` (эсвэл `Listenable`) өргөтгөж, өөрчлөгддөггүй (`immutable`) төлөвийн snapshot гарган, конструктор дотроо `Repository`-г inject хийнэ. |
| **Data Layer** | `Repository` pattern (`Services`, `Repositories`) | `Services` нь HTTP client, локал сан, platform plugin зэрэг гадаад API-г ороосон stateless класс бөгөөд түүхий API model эсвэл `Result` буцаана. `Repositories` нь `Service`-үүдийг ашиглаж түүхий загварыг цэвэр `Domain Model` болгон хувиргах, caching, offline synchronization, retry логик болон single source of truth-ийг хариуцна. |
| **Logic Layer (Domain - Optional)** | `Use Cases` (Interactors) | `ViewModel`-ийг хүндрүүлж буй эсвэл олон `ViewModel` хооронд дахин ашиглагдах нарийн бизнес логиктой үед л `ViewModel` болон `Repository`-ийн хооронд тусгай `Use Case` давхарга нэмнэ. Энгийн CRUD дээр алгасна. |

### 2. Төслийн хавтасны бүтэц (`Hybrid Project Structure`)
UI хэсгийг боломжоор (`by feature`), харин `Data` болон `Domain` хэсгийг төрлөөр нь (`by type`) бүлэглэнэ:

```text
lib/
├── data/
│   ├── models/         # API models
│   ├── repositories/   # Repository implementations
│   └── services/       # API clients, local storage wrappers
├── domain/
│   ├── models/         # Clean domain models
│   └── use_cases/      # Optional business logic classes
└── ui/
    ├── core/           # Shared widgets, themes, typography
    └── features/
        └── [feature_name]/
            ├── view_models/
            └── views/
```

### 3. Шинэ боломж хөгжүүлэх дараалал (`Feature Workflow`)
1. **Domain Models тодорхойлох:** `freezed` эсвэл `built_value` ашиглан `immutable` өгөгдлийн класс үүсгэнэ.
2. **Services хэрэгжүүлэх:** Гадаад API-тай харилцах `Service` классыг бичих буюу шинэчилнэ.
3. **Repositories хэрэгжүүлэх:** `Service`-ийг ашиглаж `Domain Model` буцаадаг `Repository` үүсгэнэ.
4. **Нөхцөлт Domain давхарга:** Олон repository дамжсан эсвэл нарийн өгөгдөл хувиргалттай бол `Use Case` үүсгэнэ; энгийн CRUD бол шууд 5-р алхам руу орно.
5. **ViewModel бичих:** `ChangeNotifier` өргөтгөсөн `ViewModel` үүсгэж, `Repository`/`Use Case`-ийг inject хийнэ, `immutable` төлөв ба команд функцүүд гаргана.
6. **View бичих:** `ListenableBuilder` эсвэл `AnimatedBuilder` ашиглан `ViewModel`-ийн өөрчлөлтийг сонсох UI widget бичнэ.
7. **Dependency Injection:** `Service`, `Repository`, `ViewModel`-ийг DI сав (`provider` эсвэл `get_it`) дотор бүртгэнэ.
8. **Баталгаажуулалт:** `ViewModel` болон `Repository`-ийн unit test ажиллуулж, алдаа гарвал засварлаад дахин шалгана.

### 4. Жишиг код (`Repository` + `ViewModel` + `View`)
```dart
class UserRepository {
  UserRepository({required ApiClient apiClient}) : _apiClient = apiClient;
  final ApiClient _apiClient;
  User? _cachedUser;

  Future<User> getUser(String id) async {
    if (_cachedUser != null) return _cachedUser!;
    final apiModel = await _apiClient.fetchUser(id);
    _cachedUser = User(id: apiModel.id, name: apiModel.fullName);
    return _cachedUser!;
  }
}

class ProfileViewModel extends ChangeNotifier {
  ProfileViewModel({required UserRepository userRepository})
      : _userRepository = userRepository;
  final UserRepository _userRepository;
  User? _user;
  User? get user => _user;
  bool _isLoading = false;
  bool get isLoading => _isLoading;

  Future<void> loadProfile(String id) async {
    _isLoading = true;
    notifyListeners();
    try {
      _user = await _userRepository.getUser(id);
    } finally {
      _isLoading = false;
      notifyListeners();
    }
  }
}
```

`View` дотор `ListenableBuilder(listenable: viewModel, builder: ...)` ашиглан зөвхөн `viewModel.isLoading`, `viewModel.user` зэрэг бэлэн төлөвийг дүрсэлнэ.

## Практикт хэрэглэх нь
- **Шинэ Flutter төсөл эхлүүлэх үед:** Анхнаасаа `data / domain / ui` бүтцийг тавьж, UI widget дотор шууд HTTP хүсэлт илгээхээс зайлсхийх.
- **Хуучин кодыг өргөтгөх (Refactoring) үед:** Нэг widget дотор холилдсон API дуудлага, state удирдлага болон UI-г `Service -> Repository -> ViewModel -> View` дарааллаар салгаж тестлэгдэх боломжийг нэмэгдүүлэх.
- **Олон дэлгэц дундаа логик хуваалцах үед:** Давхардсан логикийг `ViewModel`-д хуулахын оронд `domain/use_cases/` руу шилжүүлэх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Flutter Dart Expert]]
- [[Flutter Implement JSON Serialization]]
- [[Flutter Build Responsive Layout]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-apply-architecture-best-practices\SKILL.md`
