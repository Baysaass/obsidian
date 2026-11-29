---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/dart-resolve-package-conflicts)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dart Resolve Package Conflicts

## Гол санаа
Dart нь бүх төсөл болон түүний дам хамаарлуудын (transitive dependencies) хэмжээнд нэг багцын ганцхан хувилбар сонгох хатуу дүрмийг (single-version rule) мөрддөг тул `pub get` амжилтгүй болох эсвэл "version lock" үүсэх эрсдэлтэй. Энэхүү мэдлэг нь `dart pub outdated`-аар аудит хийх, `--tighten`-ээр хувилбарын хязгаарыг цэгцлэх, мөн зөрчил болон эргүүлэн татагдсан (retracted) багцыг `pubspec.lock`-ийг бүхэлд нь устгалгүйгээр мэс заслын аргаар (surgical removal) засах аргачлалыг тодорхойлдог.

## Дэлгэрэнгүй

### 1. Үндсэн ойлголт ба `dart pub outdated`-ийн баганууд
`pubspec.yaml` нь уян хатан хувилбарын хязгаар (version constraints) тодорхойлдог бол `pubspec.lock` нь давтагдах боломжтой build хийхийн тулд яг шийдэгдсэн хувилбаруудыг хадгалдаг.

| Багана (`dart pub outdated`) | Утга |
| :--- | :--- |
| **Current** | `pubspec.lock` дотор одоо бүртгэгдсэн байгаа хувилбар |
| **Upgradable** | `pubspec.yaml`-ийн одоогийн хязгаар дотор зөвшөөрөгдөх хамгийн сүүлийн хувилбар (`dart pub upgrade` үүн рүү шинэчилнэ) |
| **Resolvable** | Төслийн бусад бүх хамааралтай нийцүүлэн шийдэж болох хамгийн сүүлийн хувилбар |
| **Latest** | Нийтлэгдсэн хамгийн сүүлийн хувилбар (prerelease орохгүй) |

### 2. Хувилбарын хязгаарын дүрэм (Version Constraints)
- **Caret синтакс:** `pubspec.yaml`-д `^1.2.3` хэлбэрийн caret синтакс хэрэглэснээр breaking change-гүй (дараагийн major хувилбараас бага) шинэчлэлтүүдийг `pub` чөлөөтэй сонгоно.
- **Dev Dependencies нягтруулах:** `dev_dependencies`-ийн доод хязгаарыг (lower bound) одоо ашиглаж буй хувилбараар чангатгаснаар хуучин, үл нийцэх dev tool сонгогдохоос сэргийлж шийдвэрлэлтийг хөнгөвчилнө.
- **CI/CD баталгаажуулалт:** Локал орчинд шалгасан яг ижил хувилбарыг production дээр баталгаажуулахын тулд CI дээр `dart pub get --enforce-lockfile` ажиллуулна.

### 3. Аудит болон шинэчлэлтийн ажлын урсгал
- **Аудит:** `dart pub outdated` ажиллуулж Upgradable болон Resolvable баганууд, мөн retracted/discontinued багцуудыг шалгана.
- **Upgradable шинэчлэлт:**
  ```bash
  dart pub upgrade
  dart pub upgrade --tighten
  ```
  (`--tighten` нь `pubspec.yaml` доторх доод хязгаарыг шинээр шийдэгдсэн хувилбарт тааруулан автоматаар шинэчилнэ, жишээ нь `^0.13.0` $\rightarrow$ `^0.13.5`).
- **Resolvable (Major) шинэчлэлт:** `pubspec.yaml` доторх хязгаарыг Resolvable хувилбарт нийцүүлэн гараар өөрчлөөд `dart pub upgrade` ажиллуулж, дараа нь `dart analyze` болон `dart test`-ээр breaking API өөрчлөлтийг шалгана.

### 4. Хувилбарын зөрчлийг мэс заслын аргаар засах (Surgical Lockfile Removal)
> [!CAUTION]
> **`pubspec.lock` файлыг бүхэлд нь ХЭЗЭЭ Ч бүү устга.** Бүтнээр нь устгаад `dart pub get` хийх нь бүх хамаарлын мод даяар хяналтгүй шинэчлэлт (uncontrolled upgrades) үүсгэдэг.

1. `pubspec.lock` файлыг нээж, зөвхөн зөрчилтэй эсвэл retracted болсон багцын YAML блокыг олно.
2. Бусад бүх багцыг хөндөлгүйгээр **зөвхөн тэр багцын** блокыг устгана.
3. `dart pub get` ажиллуулж зөвхөн тухайн багцын нийцтэй, хүчинтэй хувилбарыг татна.
4. `dart pub deps` ажиллуулж хамаарлын граф зөв шийдэгдсэнийг баталгаажуулна (хэрэв амжилтгүй бол түгжээ үүсгэж буй дам хамаарлыг олж `pubspec.yaml` дахь хязгаарыг шинэчилнэ).

## Практикт хэрэглэх нь
- `dart pub get` эсвэл `flutter pub get` хувилбарын үл нийцлээс болж унах, эсвэл `pub.dev` дээр retracted болсон хувилбар `pubspec.lock`-д түгжигдсэн үед шууд хэрэглэнэ.
- Тогтмол засвар үйлчилгээний үед `dart pub outdated` $\rightarrow$ `dart pub upgrade --tighten` $\rightarrow$ `dart analyze` $\rightarrow$ `dart test` дарааллаар хамаарлуудыг эрүүл байлгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Dart Run Static Analysis]]
- [[Dart Setup FFI Assets]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\dart-resolve-package-conflicts\SKILL.md`
