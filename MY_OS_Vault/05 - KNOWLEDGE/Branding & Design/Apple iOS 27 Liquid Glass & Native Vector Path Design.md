---
type: knowledge
created: 2026-11-28
source: "Apple iOS 27 Liquid Glass translucent navigation bar design tokens (SwiftUI & Flutter) and Figma REST API to native vector Path conversion architecture"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Apple iOS 27 Liquid Glass & Native Vector Path Design

## Гол санаа
**Apple iOS 27 Liquid Glass** дизайны хэв маяг нь гүнзгийрүүлсэн frosted blur суурь (`.ultraThinMaterial` / `BackdropFilter`), дээрээс доош ууссан гэрэлтсэн тунгалаг гялбаа (translucent sheen), болон `1px` specular convex rim хүрээг хослуулан хөвөгч шилэн навигацийн самбар үүсгэдэг. Мөн Figma REST API-аас UI дүрсүүдийн SVG path өгөгдлийг шууд татаж **100% Native `Path`** (SwiftUI `Path` болон Flutter `CustomPainter`/`Path`) болгон хөрвүүлснээр гуравдагч талын SVG сангийн хамааралгүйгээр бүх нягтралд төгс харагдах zero-bitmap систем бий болдог.

## Дэлгэрэнгүй

### 1. Liquid Glass Дизайн Токен ба Архитектур
Хөвөгч шилэн навигацийн самбар нь дараах 4 давхар оптик бүтэцтэй:

| Давхарга | SwiftUI Токен | Flutter Токен | Зорилго |
|---|---|---|---|
| **1. Суурь материал (Frosted Base)** | `Capsule(style: .continuous).fill(.ultraThinMaterial)` | `ClipRRect` (`height / 2`) + `BackdropFilter(ImageFilter.blur(sigmaX: 25.0, sigmaY: 25.0))` | Арын агуулгыг зөөлөн сарниулах акрил шилэн суурь |
| **2. Тунгалаг гялбаа (Translucent Sheen)** | `LinearGradient` (`top` $\rightarrow$ `bottom`):<br>`white` `0.85` $\rightarrow$ `0.40` $\rightarrow$ `0.15` | `LinearGradient` (`topCenter` $\rightarrow$ `bottomCenter`):<br>`white` `0.85` $\rightarrow$ `0.40` $\rightarrow$ `0.15` | Дээрээс туссан гэрлийн тусгал, гүний мэдрэмж |
| **3. 1px Specular Rim (Гүдгэр хүрээ)** | `strokeBorder` (`lineWidth: 1.0`, `topLeading` $\rightarrow$ `bottomTrailing`):<br>`white 0.95` $\rightarrow$ `white 0.50` $\rightarrow$ `black 0.08` | `Border.all(color: Colors.white.withOpacity(0.9), width: 1.0)` | Шилний ирмэгийн гэрлийн хугарлыг тодруулах |
| **4. Давхар сүүдэр (Elevation)** | `radius: 24, y: 12` (`black 0.10`) +<br>`radius: 6, y: 2` (`black 0.04`) | `blurRadius: 24, offset: (0, 10)` (`black 0.10`) | Дэлгэцээс хөндийрсөн хөвөгч мэдрэмж |

Нэмэлт хөдөлгөөнт болон туслах примитивүүд:
- **Active Pill Indicator**: Идэвхтэй табын хооронд шилжих шилэн капсул (`AppleGlassActivePillIndicator` / SwiftUI `matchedGeometryEffect`).
- **Floating Action Orb**: Үндсэн капсулын баруун талд тусдаа байрлах дугуй шилэн товч (`AppleGlassCircleButton` / `trailingOrb`, стандарт өндөр `62.0`).

---

### 2. SwiftUI Хэрэгжүүлэлт (`AppleGlassNavBar`)

```swift
import SwiftUI

public struct AppleGlassNavBar<Content: View>: View {
    public let content: Content
    
    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }
    
    public var body: some View {
        content
            .padding(.horizontal, 8)
            .padding(.vertical, 6)
            .background(
                ZStack {
                    // 1. Ultra Thin Frosted Glass Material
                    Capsule(style: .continuous)
                        .fill(.ultraThinMaterial)
                    
                    // 2. Liquid Glass Translucent Sheen
                    Capsule(style: .continuous)
                        .fill(
                            LinearGradient(
                                colors: [
                                    Color.white.opacity(0.85),
                                    Color.white.opacity(0.40),
                                    Color.white.opacity(0.15)
                                ],
                                startPoint: .top,
                                endPoint: .bottom
                            )
                        )
                    
                    // 3. 1px Specular Convex Rim Highlight
                    Capsule(style: .continuous)
                        .strokeBorder(
                            LinearGradient(
                                colors: [
                                    Color.white.opacity(0.95),
                                    Color.white.opacity(0.50),
                                    Color.black.opacity(0.08)
                                ],
                                startPoint: .topLeading,
                                endPoint: .bottomTrailing
                            ),
                            lineWidth: 1.0
                        )
                }
            )
            .shadow(color: Color.black.opacity(0.10), radius: 24, x: 0, y: 12)
            .shadow(color: Color.black.opacity(0.04), radius: 6, x: 0, y: 2)
    }
}
```

---

### 3. Flutter Хэрэгжүүлэлт (`AppleGlassNavBar` + Trailing Orb)

```dart
import 'dart:ui';
import 'package:flutter/material.dart';

class AppleGlassNavBar extends StatelessWidget {
  final List<Widget> items;
  final Widget? trailingOrb;
  final double height;

  const AppleGlassNavBar({
    Key? key,
    required this.items,
    this.trailingOrb,
    this.height = 62.0,
  }) : super(key: key);

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 12),
      child: Row(
        mainAxisSize: MainAxisSize.max,
        children: [
          // Left Dock Capsule
          Expanded(
            child: ClipRRect(
              borderRadius: BorderRadius.circular(height / 2),
              child: BackdropFilter(
                filter: ImageFilter.blur(sigmaX: 25.0, sigmaY: 25.0),
                child: Container(
                  height: height,
                  padding: const EdgeInsets.all(4),
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(height / 2),
                    gradient: LinearGradient(
                      begin: Alignment.topCenter,
                      end: Alignment.bottomCenter,
                      colors: [
                        Colors.white.withOpacity(0.85),
                        Colors.white.withOpacity(0.40),
                        Colors.white.withOpacity(0.15),
                      ],
                    ),
                    border: Border.all(
                      color: Colors.white.withOpacity(0.9),
                      width: 1.0,
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withOpacity(0.10),
                        blurRadius: 24,
                        offset: const Offset(0, 10),
                      ),
                    ],
                  ),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                    children: items,
                  ),
                ),
              ),
            ),
          ),

          if (trailingOrb != null) ...[
            const SizedBox(width: 12),
            // Right Action Orb
            ClipOval(
              child: BackdropFilter(
                filter: ImageFilter.blur(sigmaX: 25.0, sigmaY: 25.0),
                child: Container(
                  width: height,
                  height: height,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    gradient: LinearGradient(
                      begin: Alignment.topCenter,
                      end: Alignment.bottomCenter,
                      colors: [
                        Colors.white.withOpacity(0.85),
                        Colors.white.withOpacity(0.40),
                      ],
                    ),
                    border: Border.all(
                      color: Colors.white.withOpacity(0.9),
                      width: 1.0,
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withOpacity(0.10),
                        blurRadius: 20,
                        offset: const Offset(0, 8),
                      ),
                    ],
                  ),
                  child: trailingOrb,
                ),
              ),
            ),
          ],
        ],
      ),
    );
  }
}
```

---

### 4. Figma REST API $\rightarrow$ Zero-Bitmap Native Vector Path Хөрвүүлэлт
Дизайны систем дэх интерфэйс дүрсүүдийг (жишээ нь Rounded Regular Flaticon Uicons багц) гуравдагч талын SVG сан (`flutter_svg`, `SVGView` г.м) ашиглалгүйгээр цэвэр код болгон хөрвүүлэх зарчим:

1. **Direct Vector Extraction**: Figma REST API ашиглан зорилтот node-оос SVG path өгөгдлийг татаж авна.
2. **Code Generation**: Татсан SVG командыг (`M`, `L`, `C`, `Q`, `Z`) шууд SwiftUI `Path` болон Flutter `CustomPainter`/`Path` функц болгон хөрвүүлнэ.
3. **Давуу тал**: Компиляцийн алдаа ба сангийн хувилбарын зөрчил үүсэхгүй, bundle хэмжээ бага, мөн Retina болон Super Retina XDR дэлгэц дээр чанарын алдагдалгүй масштаблана.

**Жишиг 36 Вектор Icon-ий Ангилал (`IconName` Enum):**

| Ангилал | Вектор Icon нэрс |
| :--- | :--- |
| **Navigation & Bottom Bar** | `.home`, `.heart`, `.user`, `.paperPlane`, `.bell`, `.calendar`, `.clock`, `.addressBook` |
| **Commerce & Inventory** | `.box`, `.package`, `.shoppingBag`, `.ticket`, `.gift` |
| **Reports & Analytics** | `.document`, `.chartHistogram`, `.chartPie`, `.magicWand` |
| **Actions & Controls** | `.plus`, `.add`, `.search`, `.filter`, `.settings`, `.refresh`, `.edit`, `.trash` |
| **Feedback & Arrows** | `.star`, `.comment`, `.check`, `.cross`, `.crossSmall`, `.shieldCheck`, `.mapMarker` |
| **Chevrons & Direction** | `.angleLeft`, `.angleRight`, `.angleDown`, `.angleUp` |

**SwiftUI дээр дуудах стандарт загвар:**
```swift
FigmaVectorIcon(.home, size: 22)
    .foregroundStyle(Color.black)

FigmaVectorIcon(.calendar, size: 20)
    .foregroundStyle(Color.black.opacity(0.5))
```

## Практикт хэрэглэх нь
- **iOS болон Cross-Platform Flutter апп**: Орчин үеийн iOS 27 хэв маягийн хөвөгч навигацийн самбар болон Action Orb угсрахдаа дээрх opacity болон `1px` specular rim токеныг шууд ашиглана.
- **Дизайн системийн icon pipeline**: Апп доторх үндсэн 30–40 UI icon-ийг raster зураг эсвэл гадны SVG parser-аар уншихын оронд Figma REST API-аас нэг удаа Native `Path` болгон хөрвүүлж ашиглавал performance ба build тогтвортой байдал эрс сайжирна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[UX Sitemap, Information Architecture & User Journey Mapping]]
- [[Jakob Nielsen 10 Usability Heuristics Evaluation Framework]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\3dfb179b-298b-42ae-85fe-b5d0a8da552d\ios27_liquid_glass_and_figma_icons.md`
