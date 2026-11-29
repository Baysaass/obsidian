---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-images)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Images

## Гол санаа
Зургийн SEO оновчлол нь зөвхөн `alt` текст бичихээр хязгаарлагдахгүй бөгөөд Core Web Vitals (LCP, CLS), серверийн бодит дамжуулж буй формат (`served_format`), хариу үйлдэлтэй хэмжээ (`srcset`/`sizes`), болон Google Images ба визуал хайлтын (Lens, AI Mode, Circle to Search) танигдах байдлыг цогцоор нь хамардаг. Ялангуяа URL-ийн өргөтгөл (`.jpg`) нь бодит илгээгдэж буй форматыг (WebP/AVIF) илэрхийлэх албагүй тул HTTP хариуны magic bytes-ээр шалгах шаардлагатай. Түүнчлэн хиймэл оюунаар үүсгэсэн бүтээгдэхүүний зурагт Google Merchant Center-ийн шаардлагын дагуу IPTC `DigitalSourceType` мета өгөгдөл оруулах нь бодлогын чухал шаардлага болсон.

## Дэлгэрэнгүй

### 1. Хуудас дээрх үндсэн шалгуурууд (On-Page Checks)
- **Alt Text**: Чимэглэлийн зураг (`role="presentation"`) биш бүх `<img>` элементэд байх ёстой. Урт нь 10–125 тэмдэгт, түлхүүр үг чихэлгүй (keyword stuffing) бодит агуулгыг дүрсэлсэн байна.
- **Файлын нэр**: Жижиг үсэг, зураасаар тусгаарласан түлхүүр үгтэй нэр (`blue-running-shoes.webp`; `IMG_1234.jpg` биш).
- **Файлын хэмжээний босго**:
| Зургийн ангилал | Зорилт (Target) | Анхааруулга (Warning) | Ноцтой (Critical) |
|---|---|---|---|
| Thumbnails | `< 50KB` | `> 100KB` | `> 200KB` |
| Content images | `< 100KB` | `> 200KB` | `> 500KB` |
| Hero/banner images | `< 200KB` | `> 300KB` | `> 700KB` |

### 2. Формат, `<picture>` загвар ба Бодит дамжуулалт
- **Дэмжлэг ба хэрэглээ**: WebP (~96.8–97%+, үндсэн сонголт), AVIF (~92–95.4%, хамгийн сайн шахалт), JPEG/PNG (fallback), SVG (лого, дүрс). JPEG XL (`jxl`) нь Chrome 145-д flag-ийн ард байгаа тул одоогоор продакшнд ашиглахад тохиромжгүй.
- **URL өргөтгөлөөр бүү дүгнэ**: CDN болон WordPress плагинууд `.jpg` URL-аас `Vary: Accept` толгойгоор WebP/AVIF дамжуулдаг. Тиймээс `parse_html.py --url <url> --probe-images --json` ашиглан `served_format`, `served_bytes`, `negotiated`, `probe_error` талбараар шалгана.
```html
<picture>
  <source srcset="image.avif" type="image/avif">
  <source srcset="image.webp" type="image/webp">
  <img src="image.jpg" alt="Descriptive alt text" width="800" height="600" loading="lazy" decoding="async">
</picture>
```

### 3. Гүйцэтгэл: Lazy Loading, LCP & CLS
- **Responsive**: Дэлгэцийн хэмжээнд тохируулан `srcset` (`400w`, `800w`, `1200w`) ба `sizes` өгөх.
- **Lazy Loading (`lazy_method`)**: Зөвхөн дэлгэцийн доорх (below-fold) зурагт `loading="lazy"` ашиглана (`native`, `perfmatters`, `ewww`, `js-generic`, `none` ангиллаар танина).
- **LCP хамгаалалт**: Дэлгэцийн дээд хэсгийн Hero/LCP зурагт ХЭЗЭЭ Ч `loading="lazy"` тавьж болохгүй; харин `fetchpriority="high"` нэмнэ. LCP бус зурагт `decoding="async"` өгнө.
- **CLS сэргийлэлт**: Бүх `<img>` дээр `width` ба `height` аттрибут (эсвэл CSS `aspect-ratio`) заавал бичнэ.

### 4. Файл хөрвүүлэлт ба Мета өгөгдөл (CLI ба AI шошго)
```bash
# WebP ба AVIF хөрвүүлэлт
cwebp -q 82 -metadata all input.jpg -o output.webp
ffmpeg -i input.jpg -c:v libaom-av1 -crf 30 -still-picture 1 output.avif

# IPTC/XMP мета өгөгдөл оруулах (WebP нь XMP дэмждэг, exiftool автоматаар хөрвүүлнэ)
exiftool -IPTC:By-line="Brand Name" -IPTC:CopyrightNotice="Copyright 2026 Brand Name" \
  -XMP:Title="Description" -XMP:Rights="Copyright 2026 Brand Name" image.jpg
```
- **Google Merchant Center-ийн AI зургийн шаардлага**: Хиймэл оюунаар үүсгэсэн бүтээгдэхүүний зурагт IPTC `DigitalSourceType` заавал шаардлагатай (эрэмбийн хүчин зүйл биш боловч дутуу бол Merchant feed цуцлагдах эрсдэлтэй):
  - `trainedAlgorithmicMedia` (бүрэн AI зураг), `compositeSynthetic` (бодит + AI), `algorithmicMedia`, `compositeWithTrainedAlgorithmicMedia` (AI inpainting/outpainting), `digitalCapture`.
  - Шалгах ба суулгах: `iptc_ai_label.py audit ./images/ --json` болон `iptc_ai_label.py inject ./ai-hero.webp --source-type trainedAlgorithmicMedia`. (Мөн SynthID, C2PA нь илрүүлэлтийн шинэ дохионууд юм.)
- **Licensable badge**: `ImageObject` schema (`license` + `acquireLicensePage`) эсвэл IPTC Licensor URL оруулснаар авна.

### 5. Google Images эрэмбэд нөлөөлөх хүчин зүйлс
| Хүчин зүйл | Нөлөө | Тохируулах газар |
|---|---|---|
| Alt text | **CRITICAL** (эрэмбэ) | HTML `<img alt="">` |
| Filename | **HIGH** (эрэмбэ) | Файлын нэр |
| Page context | **HIGH** (эрэмбэ) | Хүрээлж буй HTML текст |
| File size / speed | **MEDIUM** (CWV-ээр дамжин) | Шахалт ба формат |
| IPTC Creator / Copyright | **LOW** (зөвхөн харагдах байдал) | Файлын мета өгөгдөл |
| EXIF camera data & IPTC Keywords | **NONE** | Google үл тоомсорлодог |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Вэбсайтын хурд (LCP/CLS) унах, Google Images-аас урсгал татах, e-commerce сайтын олон зургийг WebP/AVIF руу шилжүүлэх эсвэл AI-аар үүсгэсэн зургийг Google Merchant Center-т нийцүүлэх үед.
- **6 шатлалт оновчлолын дараалал**:
  1. `exiftool` болон `parse_html.py --probe-images`-аар одоогийн мета өгөгдөл, бодит `served_format`-ийг шалгах.
  2. IPTC/XMP (зохиогч, эрх, AI зураг бол `DigitalSourceType`) бичих.
  3. `cwebp -q 82 -metadata all`-аар WebP болгох, шаардлагатай бол AVIF бэлдэх.
  4. `400w`, `800w`, `1200w` хэмжээтэй хувилбарууд үүсгэх.
  5. Хөрвүүлсний дараа `exiftool image.webp`-ээр мета өгөгдөл хадгалагдсаныг баталгаажуулах.
  6. HTML-д `<picture>`, `width`/`height`, зөв `loading="lazy"` (LCP-д биш) болон `fetchpriority="high"` тохируулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Image Gen]]
- [[SEO Hreflang]]
- [[SEO Local]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-images\SKILL.md`
