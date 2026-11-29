---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (flutter/flutter-build-responsive-layout)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Flutter Build Responsive Layout

## Гол санаа
Flutter аппликейшн нь утас, таблет, десктоп, эвхэгддэг дэлгэц болон хэмжээ нь өөрчлөгддөг цонхонд (`resizable windows`, `multi-window`, `picture-in-picture`) жигд харагдахын тулд төхөөрөмжийн төрөл эсвэл чиглэлээр биш, тухайн цонх ба эцэг widget-ийн олгож буй боломжит зайд (`available space`) тулгуурлан дасан зохицох ёстой. `LayoutBuilder`, `MediaQuery.sizeOf(context)`, болон `Expanded`/`Flexible` зэргийг зөв хослуулснаар хэт суналт, давхцалгүй уян хатан (`adaptive/responsive`) UI бүтээж чадна.

## Дэлгэрэнгүй

### 1. Орон зай хэмжих үндсэн дүрэм (`Space Measurement Guidelines`)
- **`MediaQuery.sizeOf(context)` ашиглах:** Бүтэн аппын цонхны хэмжээг авахад хэрэглэнэ.
- **`LayoutBuilder` ашиглах:** Эцэг widget-ийн хуваарилсан `constraints.maxWidth` дээр үндэслэн ямар widget tree буцаахаа шийднэ.
- **Хориглох зүйлс:**
  - Widget tree-ийн дээд хэсэгт `MediaQuery.orientationOf` эсвэл `OrientationBuilder` ашиглан layout солихгүй (дэлгэцийн эргэлт нь цонхны бодит зайг илэрхийлдэггүй).
  - "Phone" vs "Tablet" гэх мэтээр техник хангамжийн төрөл шалгахгүй; бүх шийдвэрийг зөвхөн боломжит цонхны зайд суурилна.

### 2. Widget-ийн хэмжээ ба хязгаарлалт (`Sizing and Constraints`)
Flutter-ийн үндсэн дүрэм: **"Constraints go down. Sizes go up. Parent sets position."**

| Механизм | Зориулалт ба хэрэглээ |
| :--- | :--- |
| **`Expanded`** | `Row`, `Column`, `Flex` дотор хүүхэд widget-ийг үлдсэн бүх зайг дүүргэхийг шаардана (`Flexible(fit: FlexFit.tight, flex: 1.0)`-тай ижил). |
| **`Flexible`** | Хүүхэд widget-ийг тодорхой хязгаар хүртэл өөрийн хэмжээгээр өсөж/агших боломж олгоно; `flex` утгаар зэргэлдээ widget-үүдийн зай эзлэх харьцааг тогтооно. |
| **`ConstrainedBox` / `Container`** | Том дэлгэц дээр `ListView`, `GridView`, текст блок, форм зэргийг дэлгэцийн өргөнөөр хэт сунахаас сэргийлж `BoxConstraints(maxWidth: ...)` тавина. |
| **`ListView.builder` / `GridView.builder`** | Тоо нь мэдэгдэхгүй эсвэл олон элементтэй жагсаалтыг үргэлж залхуу ачааллаар (`lazy rendering`) зурна. |

### 3. Төхөөрөмж ба оролтын зан төлөв (`Device & Input Behaviors`)
- **Дэлгэцийн чиглэлийг түгжихгүй байх:** Orientation lock хийх нь эвхэгддэг (`foldable`) төхөөрөмж дээр хар хүрээтэй `letterboxing` алдаа үүсгэдэг; Android large format стандартууд portrait болон landscape аль алиныг шаарддаг.
- **Түгжих зайлшгүй шаардлагатай үед:** `MediaQuery` нь compatibility mode дээр том цонхны хэмжээг зөв авч чаддаггүй тул `Display API` ашиглан физик дэлгэцийн хэмжээг авна.
- **Олон төрлийн оролт дэмжих:** Хулгана, trackpad, гарын товчлол (`keyboard shortcuts`), хүрэлтийн хэмжээ (`touch targets`) болон keyboard navigation-ийг бүрэн дэмжинэ.

### 4. Adaptive Layout ба Том дэлгэцийн оновчлол
1. **Adaptive Layout (`LayoutBuilder`) бүтээх:**
   - Зорилтот widget-ийг `LayoutBuilder`-оор ороож `constraints.maxWidth`-ийг шалгана.
   - Breakpoint тодорхойлно (жишээ нь `largeScreenMinWidth = 600.0`).
   - `maxWidth > 600` үед том дэлгэцийн бүтэц (`Row`: хажуугийн navigation sidebar + `VerticalDivider` + `Expanded` контент), `<= 600` үед жижиг дэлгэцийн бүтэц буцаана.
2. **Том дэлгэц дээр хэт суналтаас сэргийлэх:**
   - Жагсаалтыг `GridView.builder` + `SliverGridDelegateWithMaxCrossAxisExtent` болгон цонхны өргөнөөс хамааран баганын тоог автоматаар тохируулна.
   - Форм эсвэл текст блокыг `Center` дотор `ConstrainedBox(constraints: const BoxConstraints(maxWidth: 800.0), child: ...)` байдлаар голлуулж хязгаарлана.

## Практикт хэрэглэх нь
- **Гар утаснаас гадна таблет, веб, десктоп зорилтот UI хийх үед:** `600.0` гэх мэт width breakpoint ашиглан navigation rail/sidebar болон single-column загвар хооронд шилжүүлэх.
- **Урт текст эсвэл форм том дэлгэц дээр эв хавгүй сунах үед:** `Center` + `ConstrainedBox(maxWidth: ...)` ашиглан уншигдахуйц өргөнийг хадгалах.
- **Цонхны хэмжээг чирж өөрчлөх (`desktop/web resize`) үед:** Breakpoint шилжилт болон overflow байгаа эсэхийг цонхыг татаж шалгах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Flutter Fix Layout Issues]]
- [[Flutter Dart Expert]]
- [[Flutter Apply Architecture Best Practices]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\flutter\skills\flutter-build-responsive-layout\SKILL.md`
