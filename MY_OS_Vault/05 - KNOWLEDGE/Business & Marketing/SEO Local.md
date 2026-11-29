---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-local)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Local

## Гол санаа
Local SEO нь орон нутгийн бизнесүүдийг Google-ийн Local Pack (газрын зургийн илэрц), орон нутгийн органик хайлт болон AI хайлтын системүүдэд (ChatGPT, AI Overviews) дээгүүр гаргахад чиглэсэн вэбсайт ба дижитал ул мөрийн аудит юм. Whitespark 2026-ийн судалгаагаар Local Pack жингийн 32% нь Google Business Profile (GBP) дохио, ~20% нь үнэлгээнээс (reviews) хамаардаг бол байршлын ойр байдал (proximity) нь эрэмбийн өөрчлөлтийн 55.2%-ийг тайлбарладаг. Энэхүү ур чадвар нь API-аар газрын зургийн платформ шинжилдэг `seo-maps`-аас ялгаатай нь вэбсайтын HTML, NAP тууштай байдал, локал schema болон байршил/үйлчилгээний хуудасны бүтцийг гүнзгий шалгадаг.

## Дэлгэрэнгүй

### 1. Суурь статистик ба Бизнесийн төрөл (2026)
- **Үндсэн тоо баримт**: Нийт Google хайлтын 46% нь орон нутгийн мэдээлэл хайдаг; гар утасны "near me" хайлтын 76% нь 24 цагийн дотор биет зочлолт болдог. Орон нутгийн зөвлөмж авахад ChatGPT/AI ашиглалт 45% (хөрвөлтийн хувь 15.9% vs Google organic 1.76%) хүрсэн.
- **Бизнесийн 3 төрөл**:
  - **Brick-and-Mortar**: Биет хаяг, газрын зургийн embed, `LocalBusiness` доторх `streetAddress` (бүрэн NAP + map шалгалт).
  - **Service Area Business (SAB)**: Ил биет хаяггүй, зөвхөн үйлчлэх бүс (`areaServed`) заадаг (embedded map ба биет хаягийн давхцалыг алгасна).
  - **Hybrid**: Биет оффис/үзүүлэнгийн танхим болон үйлчлэх бүсийн аль аль нь бий.
- **Салбарын ангилал (Industry Verticals)**: Restaurant, Healthcare (HIPAA анхаарах), Legal, Home Services, Real Estate, Automotive тус бүрд тохирсон schema болон лавлах руу чиглүүлнэ.

### 2. Аудитын 6 хэмжигдэхүүн ба Жин (Analysis Dimensions)
1. **GBP Signals (25%)**:
   - **Primary category** нь Local Pack-ийн #1 эерэг (оноо: 193) ба буруу бол #1 сөрөг (оноо: 176) хүчин зүйл. Нэмэлтээр оновчтой нь 4 secondary category.
   - Фото/видео нь чиглэл авах хүсэлтийг 45% нэмэгдүүлдэг; ажиллах цаг харагдах байдал (#5 хүчин зүйл).
   - **2025–2026 өөрчлөлт**: Google нь Q&A API-г 2025-11-03-нд зогсоож, нийтийн Q&A-г хумиж байгаа тул түгээмэл асуултыг вэбсайт болон тайлбартаа оруулна. Google Verified нь 2025 оны 10-р сард Guaranteed/Screened-ийг орлосон. GBP холбоосыг вэбсайтын хамгийн хүчтэй хуудас руу бүү холбо (Diversity Update эрсдэл).
2. **Reviews & Reputation (20%)**:
   - Нийт тооноос илүү **review velocity** (тогтмол шинэ үнэлгээ авах хурд; 18 хоног тасрахад эрэмбэ унасан кейс бий) чухал. Босго: дор хаяж 10 үнэлгээ; хэрэглэгчдийн 74% нь сүүлийн 3 сарын үнэлгээг хардаг; 88% нь эзэмшигч хариу өгсөн бизнесийг сонгодог.
   - **Review gating хориотой**: Сэтгэл ханамжаар урьдчилан шүүж үнэлгээ авахыг Google болон FTC (зөрчил тутамд \$53,088 торгууль) хатуу хориглодог.
3. **Local On-Page SEO (20%)**:
   - Үйлчилгээ тус бүрд зориулсан **dedicated service pages** нь орон нутгийн органик (#1) ба AI харагдацын (#2) хамгийн чухал хүчин зүйл.
   - Олон салбартай хуудасны шалгуур: >60–70% өвөрмөц агуулга, **Swap test** (хотын нэр солиход утга нь хэвээр үлдвэл doorway page эрсдэлтэй; 30+ хуудсанд WARNING, 50+ хуудсанд HARD STOP). URL бүтэц: `domain.com/locations/city-name/` (subdomain-аас илүү link equity төвлөрүүлдэг).
   - Title ба H1-д хот+үйлчилгээ, footer-т NAP, click-to-call (`tel:`), 3 click дотор хүрэх hub-and-spoke дотоод холбоос.
4. **NAP Consistency & Citations (15%)**:
   - HTML, JSON-LD болон GBP хоорондын Нэр, Хаяг, Утасны (NAP) зөрүүг илрүүлэх.
   - **AI хайлтын ач холбогдол**: AI харагдацын шилдэг 5 хүчин зүйлийн 3 нь citation-тай холбоотой. ChatGPT нь GBP-д шууд ханддаггүй, харин **Bing Places** (ChatGPT, Copilot, Alexa-г тэжээдэг), Yelp, TripAdvisor, BBB, Reddit-ээс мэдээлэл авдаг. Нэмж Apple Maps болон дата агрегаторуудад (Data Axle, Foursquare, Neustar/TransUnion) бүртгүүлэх.
5. **Local Schema Markup (10%)**:
   - Шууд эрэмбийн хүчин зүйл биш ч CTR-ийг 43% өсгөж, AI-д өгөгдлийг уншуулна.
   - Заавал ба зөвлөмжит талбар: `name`, `address` (PostalAddress), `geo` (хамгийн багадаа 5 орны нарийвчлал), `openingHoursSpecification`, `telephone`, `priceRange`, `aggregateRating`.
   - Нарийн дэд төрөл (subtype) сонгох: `LegalService` (`Attorney` биш), `AutoDealer` (`VehicleListing` биш), `Restaurant`, `MedicalClinic`/`Dentist`. Олон салбар бол өвөрмөц `@id` болон `branchOf` ашиглана.
6. **Local Link & Authority Signals (10%)**:
   - Орон нутгийн органик эрэмбийн ~26% эзэлнэ. **"Best of" жагсаалтад багтах нь AI харагдацын #1 хүчин зүйл**. Брэндийн дурдалт (brand mentions) нь уламжлалт backlink-ээс 3 дахин хүчтэй хамааралтай (Ahrefs: 0.664 vs 0.218). Chamber of Commerce, BBB, орон нутгийн хэвлэлээс сард 5–10 чанартай холбоос зорино.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Орон нутгийн үйлчилгээ, эмнэлэг, ресторан, хуулийн фирм, олон салбартай бизнесийн вэбсайтыг аудит хийх, Google Local Pack болон ChatGPT/AI зөвлөмжид илүү их харагдах стратеги боловсруулах үед.
- **Шуурхай алхмууд (Quick Wins)**:
  1. Bing Places болон Apple Maps-ийг баталгаажуулж шинэчлэх.
  2. Хуудас, Schema, GBP хоорондын NAP зөрүүг арилгах.
  3. Салбарын зөв subtype-тай `LocalBusiness` JSON-LD болон 5+ оронтой `geo` координат нэмэх.
  4. Үйлчилгээ бүрд тусдаа хуудас, хотын нэртэй Title/H1, `tel:` холбоос хийж, 2–3 долоо хоногоос удаан завсарлахгүй тогтмол үнэлгээ цуглуулах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SEO Maps]]
- [[SEO Hreflang]]
- [[SEO Images]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-local\SKILL.md`
