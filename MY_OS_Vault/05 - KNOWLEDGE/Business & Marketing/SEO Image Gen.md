---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-image-gen)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Image Gen

## Гол санаа
`seo-image-gen` нь Open Graph (OG) сошиал урьдчилсан зураг, блогийн нүүр зураг (hero image), schema `ImageObject` зураг, бүтээгдэхүүний гэрэл зураг, инфографик зэрэг SEO-д зориулсан визуал контентыг `nanobanana-mcp` болон Gemini загвараар бүтээх автоматжуулсан дамжуулах хоолой (pipeline) юм. Энэ нь зураг бүрийн зориулалтаас хамааран оновчтой харьцаа (aspect ratio), нягтрал, домайн горим (domain mode)-ыг урьдчилан тохируулж, үүсгэсний дараа WebP хөрвүүлэлт, файлын нэршил, `alt` текст болон бүтэцлэгдсэн өгөгдлийн шаардлагыг хангуулдаг. Зураг үүсгэх үйлдлийг интерактив `SKILL.md` гүйцэтгэх бол `/seo audit` үед зөвхөн аудит, төлөвлөгөө гаргадаг тусдаа агент (`agents/seo-image-gen.md`) ашиглагдана.

## Дэлгэрэнгүй

### 1. Архитектур ба Урьдчилсан нөхцөл
- **Суурь**: `banana-claude` (Claude Banana Creative Director pipeline) өргөтгөл болон `nanobanana` MCP сервер дээр ажиллана (`./extensions/banana/install.sh`).
- **Хэрэгслийн шалгалт**: Эхлэхээс өмнө `gemini_generate_image` болон `set_aspect_ratio` MCP хэрэгсэл холбогдсон эсэхийг шалгана.
- **Бүтэц**:
  - `SKILL.md`: `/seo image-gen` командаар шууд зураг үүсгэх интерактив горим.
  - `agents/seo-image-gen.md`: Сайтын аудит хийхэд одоогийн OG/сошиал зургуудыг үнэлж төлөвлөгөө гаргадаг (автоматаар зураг үүсгэдэггүй) аудит агент.

### 2. Командууд ба SEO зургийн тохиргооны хүснэгт
| Хэрэглээ (Use Case) | Команд | Aspect Ratio | Нягтрал (Resolution) | Domain Mode | Тайлбар |
|---|---|---|---|---|---|
| **OG/Social Preview** | `/seo image-gen og <desc>` | `16:9` | `1K` | Product эсвэл UI/Web | Цэвэр, текст багтахад ээлтэй (1200x630 мэдрэмж) |
| **Blog Hero** | `/seo image-gen hero <desc>` | `16:9` | `2K` | Cinema эсвэл Editorial | Өргөн дэлгэцийн, сүрлэг editorial чанар |
| **Schema Image** | `/seo image-gen product/custom` | `4:3` | `1K` | Product | `ImageObject` schema-д тохирсон цэвэр зураг |
| **Social Square** | — | `1:1` | `1K` | UI/Web | Платформд оновчилсон дөрвөлжин |
| **Product Photo** | `/seo image-gen product <desc>` | `4:3` | `2K` | Product | Цагаан дэвсгэр, студийн гэрэлтүүлэг |
| **Infographic** | `/seo image-gen infographic <desc>` | `2:3` | `4K` | Infographic | Өгөгдөл ихтэй босоо бүтэц |
| **Favicon/Icon** | — | `1:1` | `512` | Logo | Энгийн, хэмжээ өөрчлөхөд танигдахуйц |
| **Pinterest Pin** | — | `2:3` | `2K` | Editorial | Өндөр босоо карт |
| **Batch / Custom** | `custom` / `batch <desc> [N]` | Сонголтоор | Сонголтоор | Full pipeline | Анхдагч утгаар 3 хувилбар үүсгэнэ |

### 3. Зураг үүсгэх 6 алхамт дамжуулах хоолой (Generation Pipeline)
1. **Use case тодорхойлох**: Команд болон контекстоос төрлийг сонгох.
2. **SEO анхдагч утга оноох**: Дээрх хүснэгтийн харьцаа, нягтрал, домайн горимыг авах (хэрэв брэндийн preset байвал `presets.py list`-ээр шалгах).
3. **Aspect ratio тохируулах**: `set_aspect_ratio` MCP хэрэгслийг дуудах.
4. **Reasoning Brief боловсруулах**: 6 бүрэлдэхүүн хэсгийн систем (`prompt-engineering.md`) ашиглан домайны жинг (Subject 30%, Style 25%, Context 15% г.м) тохируулж, камер яг юу харж байгааг тодорхой, бодит дүрслэлээр бичих.
5. **Зураг үүсгэх**: `gemini_generate_image` MCP хэрэгслээр дуудах.
6. **SEO шалгах хуудас мөрдөх**: Доорх пост-боловсруулалтыг хийх.

### 4. Модель чиглүүлэлт ба Зардлын хяналт (Model Routing & Cost)
- **OG / сошиал зураг**: `NANOBANANA_MODEL` @ `1K` (хурдан, зардал хэмнэлттэй).
- **Hero / бүтээгдэхүүн**: `NANOBANANA_MODEL` @ `2K` (илүү нарийвчлал).
- **Тексттэй инфографик**: `NANOBANANA_MODEL` @ `2K`, `thinking: high` (текст бичилт сайн).
- **Түргэн ноорог**: `NANOBANANA_MODEL` @ `512`.
- **Зардлын ил тод байдал**: Үүсгэхээс өмнө (ялангуяа `batch` үед) тооцоолсон зардлыг харуулж, үүсгэлт бүрийг `cost_tracker.py log` командын тусламжтай бүртгэнэ. Үнэ нь `~/.banana/pricing.json` файлд хадгалагдана.

### 5. Зураг үүсгэсний дараах SEO шалгах хуудас (Post-Generation Checklist)
1. **Alt text**: Зургийн агуулгыг тодорхой нэрлэсэн тайлбар бичих.
2. **File naming**: `keyword-description-widthxheight.webp` форматаар нэрлэх.
3. **WebP хөрвүүлэлт**: `magick output.png -quality 85 output.webp` командаар хөрвүүлэх.
4. **Файлын хэмжээ**: Hero зураг <200KB, thumbnail <100KB байлгах.
5. **Schema & OG мета таг**:
```json
{
  "@type": "ImageObject",
  "url": "https://example.com/images/keyword-description.webp",
  "width": 1200,
  "height": 630,
  "caption": "Descriptive caption with target keyword"
}
```
```html
<meta property="og:image" content="https://example.com/images/og-image.webp" />
<meta property="og:image:width" content="1200" />
<meta property="og:image:height" content="630" />
<meta property="og:image:alt" content="Descriptive alt text" />
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Шинэ блог нийтлэл, буух хуудас (landing page)-д зориулсан `og:image`, hero banner, цагаан дэвсгэртэй бүтээгдэхүүний зураг, эсвэл Pinterest/инфографик зэрэг SEO зорилготой зураг шаардлагатай үед. (SEO-тэй хамааралгүй ерөнхий урлагийн зурагт ашиглахгүй.)
- **Бусад чадвартай уялдах нь**: `seo-images` аудитаар дутуу эсвэл чанаргүй зураг илэрвэл `seo-image-gen`-ээр нөхөж үүсгэх ба дараа нь `seo-schema`-аар `ImageObject` холбоно.
- **Анхаарах зүйлс**: 429 алдаа гарвал 60 секунд хүлээх, `IMAGE_SAFETY` алдаа гарвал промптыг аюулгүй байдлын дагуу дахин найруулах, хиймэл оюунаар бүтээсэн бүтээгдэхүүний зурагт Google Merchant Center-ийн `DigitalSourceType` IPTC шошго оруулахыг мартуузай.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Images]]
- [[SEO Hreflang]]
- [[SEO Local]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\seo-image-gen\SKILL.md`
