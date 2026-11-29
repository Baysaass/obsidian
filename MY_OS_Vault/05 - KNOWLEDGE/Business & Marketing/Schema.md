---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/schema)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Schema

## Гол санаа
Schema markup (structured data) нь хайлтын системүүд болон AI системүүдэд вэб хуудасны агуулгын утга зүйг тодорхой ойлгуулж, боломжит rich results-ийг идэвхжүүлэхийн тулд Schema.org стандартаар JSON-LD бүтэцтэй өгөгдөл оруулах арга юм. Амжилттай хэрэгжүүлэхийн тулд хуудсан дээр бодитоор харагдах агуулгатай яг таарах үнэн зөв мэдээлэл бичих, Google-ийн одоо дэмжиж буй болон зогсоосон төрлүүдийг ялгаж мэдэх, мөн deploy хийхийн өмнө заавал баталгаажуулалт (validation) хийх шаардлагатай.

## Дэлгэрэнгүй

### 1. Үндсэн зарчмууд (Core Principles)
1. **Accuracy First**: Schema нь хуудсан дээр бодитоор буй агуулгыг л тусгана; байхгүй зүйлийг тэмдэглэхгүй, агуулга өөрчлөгдөхөд шинэчилнэ.
2. **Use JSON-LD**: Google-ийн зөвлөдөг формат бөгөөд `<head>` эсвэл `<body>`-ийн төгсгөлд байрлуулж арчлахад хялбар.
3. **Follow Google's Guidelines**: Зөвхөн Google-ийн дэмждэг болон шаардлага хангасан тэмдэглэгээг ашиглаж, спам аргаас зайлсхийнэ.
4. **Validate Everything**: Deploy хийхээс өмнө шалгаж, Search Console дээр алдааг тогтмол хянана.

### 2. Google-ийн дэмжлэгийн шинэчлэлийг эхлээд шалгах (Feature Support)
Schema.org дээр хүчинтэй байх нь Google rich result харуулна гэсэн үг биш. Хуучирсан функцийн төлөө код бичихийг зөвлөдөггүй:
- **`FAQPage`**: Google 2026 оны 5-р сарын 7-нд FAQ rich results-ийг бүрэн зогсоож, 6-р сард баримт бичгийг нь устгасан (төрийн болон эрүүл мэндийн сайтын онцгой нөхцөл ч хүчингүй болсон).
- **`HowTo`**: Google 2023 оны 9-р сард HowTo rich results-ийг зогсоосон.
- **`WebSite` / `SearchAction`**: Sitelinks search box-ийг 2024 оны 11-р сард зогсоосон ч `WebSite` нь сайтын нэрсийг (site names) дэмжсэн хэвээр байна.
- Эдгээр төрлүүд нь харагдах агуулгыг Schema.org-оор тайлбарлахад семантик үүргээ гүйцэтгэж болох ч Rich Results Test дээр илрэхгүй байгааг алдаа гэж үзэхгүй.

### 3. Түгээмэл Schema төрлүүд ба шаардлагатай талбарууд

| Төрөл | Хэрэглээ | Заавал байх шинж чанар (Required) | Нэмэлт зөвлөмж (Recommended) |
| :--- | :--- | :--- | :--- |
| `Organization` | Компанийн нүүр/тухай хуудас | `name`, `url` | `logo`, `sameAs`, `contactPoint` |
| `WebSite` | Нүүр хуудас / сайтын танилцуулга | `name`, `url` | — |
| `Article` / `BlogPosting` | Блог нийтлэл, мэдээ | `headline`, `image`, `datePublished`, `author` | `dateModified`, `publisher`, `description` |
| `Product` | Бүтээгдэхүүний хуудас | `name`, `image`, `offers` (үнэ + бэлэн байдал) | `sku`, `brand`, `aggregateRating`, `review` |
| `SoftwareApplication` | SaaS / апп хуудас | `name`, `offers` | — |
| `FAQPage` | Түгээмэл асуулт хариулт | `mainEntity` (Question/Answer массив) | Зөвхөн семантик тэмдэглэгээ (Google rich result олгохгүй) |
| `HowTo` | Заавар, хичээл | `name`, `step` | Google rich result зогссон |
| `BreadcrumbList` | Breadcrumb-тай бүх хуудас | `itemListElement` (`position`, `name`, `item`) | — |
| `LocalBusiness` | Орон нутгийн бизнес | `name`, `address` | — |
| `Event` | Эвент, вебинар | `name`, `startDate`, `location` | — |

### 4. Олон Schema төрлийг `@graph`-аар нэгтгэх ба Хэрэгжүүлэлт
Нэг хуудсан дээр олон төрлийг нэг JSON-LD блок дотор `@graph` ашиглан холбоно:
```json
{
  "@context": "https://schema.org",
  "@graph": [
    { "@type": "Organization", "name": "...", "url": "..." },
    { "@type": "WebSite", "name": "...", "url": "..." },
    { "@type": "BreadcrumbList", "itemListElement": [] }
  ]
}
```
- **Static Sites**: HTML template эсвэл include/partial дотор шууд JSON-LD оруулна.
- **Dynamic Sites (React, Next.js)**: SEO-д зориулж server-side render хийх компонент үүсгэж JSON-LD рүү serialize хийнэ.
- **CMS / WordPress**: Yoast, Rank Math, Schema Pro плагин эсвэл custom fields ашиглана.

### 5. Шалгалт ба түгээмэл алдаанууд
- **Хэрэгслүүд**: **Google Rich Results Test** (Google-ийн одоо дэмжиж буй онцлогуудад), **Schema.org Validator** (`validator.schema.org`), **Search Console** enhancement reports.
- **Түгээмэл алдаа**: Заавал байх талбар дутах, огноо ISO 8601 форматгүй эсвэл URL бүтэн биш байх, хуудасны харагдах агуулгатай зөрөх.
- **Шалгах хуудас**: Хүссэн Google appearance одоо дэмжигддэг эсвэл өөр семантик хэрэглэгч тодорхой байх → Schema.org Validator болон Rich Results Test тэнцэх → Required алдааг засах → Хуудасны агуулгатай 100% таарах.

## Практикт хэрэглэх нь
- Бүтээгдэхүүн, нийтлэл, байгууллага, breadcrumb зэрэг хуудсуудад JSON-LD schema нэмэх, алдаа засах эсвэл Search Console-ийн анхааруулгыг шийдвэрлэх үед ашиглана.
- Хэрэглэгч FAQPage эсвэл HowTo зэрэг Google-ийн зогсоосон rich result горимыг хүсэхэд дэмжлэгийн бодит байдлыг тайлбарлаж зөв чиглүүлэхэд хэрэглэнэ.
- Next.js, статик сайт, WordPress зэрэг ямар ч tech stack дээр олон төрлийн структуртай өгөгдлийг `@graph`-аар цэвэр нэгтгэн шалгахад мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Audit]]
- [[AI SEO]]
- [[Site Architecture]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\schema\SKILL.md`
