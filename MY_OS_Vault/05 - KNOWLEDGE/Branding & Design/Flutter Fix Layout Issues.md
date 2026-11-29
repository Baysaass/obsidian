---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-fix-layout-issues)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Flutter Fix Layout Issues

## Гол санаа
Flutter-ийн layout систем нь **"Constraints go down. Sizes go up. Parent sets position."** гэсэн хатуу зарчмаар ажилладаг тул ихэнх дэлгэцийн алдаа нь хязгааргүй (`unbounded`) хэмжээ дамжуулах эсвэл эцгийн олгосон зайнаас халих (`RenderFlex overflow`) үед үүсдэг. Алдааны үндсэн шинж тэмдгийг зөв таньж, дагалдах хоёрдогч алдааг алгасан, `Expanded`, `Flexible`, `SizedBox` эсвэл зөв `ParentDataWidget`-ийг онож хэрэглэснээр layout-ийн гажуудлыг хурдан бөгөөд найдвартай засах боломжтой.

## Дэлгэрэнгүй

### 1. Хязгаарлалтын алдаа оношлох хүснэгт (`Constraint Violation Diagnostics`)

| Алдааны мэдэгдэл (`Error Signature`) | Шалтгаан | Шийдэл |
| :--- | :--- | :--- |
| **`"Vertical viewport was given unbounded height"`** | `ListView`, `GridView` зэрэг гүйлгэдэг widget-ийг өндрийн хязгааргүй `Column` дотор шууд хийхэд хүүхэд widget хязгааргүй өндөр авах гэж оролдсоноос үүснэ. | Scrollable widget-ийг `Expanded` (үлдсэн зайг эзлэх) эсвэл `SizedBox` (тогтмол өндөр өгөх) дотор орооно. |
| **`"An InputDecorator...cannot have an unbounded width"`** | `TextField` эсвэл `TextFormField`-ийг өргөний хязгааргүй `Row` дотор шууд байрлуулахад үүснэ. | `TextField`/`TextFormField`-ийг `Expanded` эсвэл `Flexible` дотор орооно. |
| **`"RenderFlex overflowed"`** | `Row` эсвэл `Column`-ийн хүүхэд нь эцгийн хуваарилсан хэмжээнээс том зай шаардсанаас шар-хар анхааруулах зураас гарна. | Хальж буй хүүхдийг `Expanded` (өгөгдсөн зайд шахаж тааруулах) эсвэл `Flexible` (зайнаас хэтрэхгүй жижиг байх боломж олгох) дотор орооно. |
| **`"Incorrect use of ParentData widget"`** | `Expanded`, `Flexible`, `Positioned` зэрэг `ParentDataWidget` нь шаардлагатай шууд эцэг дотроо биш байх үед үүснэ. | `Expanded`/`Flexible`-ийг `Row`/`Column`/`Flex`-ийн шууд хүүхэд болгох, `Positioned`-ийг `Stack`-ийн шууд хүүхэд болгон зөөнө. |
| **`"RenderBox was not laid out"`** | Дээрх анхдагч хязгаарлалтын алдаанаас үүдэлтэй дагалдах (`cascading`) хоёрдогч алдаа. | Энэ мөрийг алгасаж, stack trace-ийн дээд хэсгээс үндсэн `unbounded` эсвэл `ParentData` алдааг хайна. |

### 2. Системтэй засварлах ажлын урсгал (`Resolution Workflow`)
1. Debug горимд аппыг ажиллуулж, консол дээрх яг алдааны мэдэгдлийг авна.
2. Дагалдах `"RenderBox was not laid out"` алдааг үл тоож, анхдагч алдааг тодорхойлно.
3. Дээрх хүснэгтийн дагуу тохирох `Expanded`, `Flexible`, `SizedBox` эсвэл шууд эцэг бүтцийн засварыг хийнэ.
4. Flutter hot reload ажиллуулж, улаан/саарал алдааны дэлгэц эсвэл шар-хар зураас бүрэн арилсан эсэхийг шалгана.

### 3. Түгээмэл жишээ (`Input -> Resolved`)
```dart
// 1. Column доторх ListView (Unbounded Height засах)
Column(
  children: <Widget>[
    const Text('Header'),
    Expanded(
      child: ListView(
        children: const <Widget>[
          ListTile(title: Text('Item 1')),
          ListTile(title: Text('Item 2')),
        ],
      ),
    ),
  ],
)

// 2. Row доторх TextField болон урт Text (Unbounded Width / Overflow засах)
Row(
  children: [
    const Icon(Icons.search),
    Expanded(child: TextField()),
  ],
)
```

Урт текстийг `Row` дотор мөр шилжүүлэн (`wrap`) багтаахын тулд мөн `Expanded(child: Text(...))` ашиглана.

## Практикт хэрэглэх нь
- **Шар-хар зураас (`RenderFlex overflowed`) гарсан үед:** Нэн түрүүнд overflow болж буй `Row`/`Column` хүүхдийг `Expanded` эсвэл `Flexible`-ээр хязгаарлах.
- **Дэлгэц хоосон эсвэл улаан алдаа зааж `"RenderBox was not laid out"` гэсэн үед:** Логийн хамгийн эхний exception рүү гүйлгэж `Column` доторх `ListView` эсвэл `Row` доторх `TextField` байгаа эсэхийг шалгах.
- **Динамик widget хуваалтын дараа:** `Expanded` нь `Flex`/`Row`/`Column`-ийн, `Positioned` нь `Stack`-ийн шууд хүүхэд хэвээр байгаа эсэхийг баталгаажуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Flutter Build Responsive Layout]]
- [[Flutter Dart Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-fix-layout-issues\SKILL.md`
