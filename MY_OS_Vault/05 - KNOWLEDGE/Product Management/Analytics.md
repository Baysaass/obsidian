---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/analytics)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Analytics

## Гол санаа
Analytics нь бүтээгдэхүүн болон маркетингийн шийдвэр гаргалтад шууд хэрэг болох үнэн зөв хэмжилтийг (GA4, GTM, Mixpanel, PostHog, Amplitude, Segment) төлөвлөх, нэрлэх, хэрэгжүүлэх болон аудит хийх арга зүй юм. Хэмжилтийн гол зарчим нь зүгээр л их өгөгдөл цуглуулах биш, шийдвэрт чиглэсэн цэвэр өгөгдөл бүрдүүлэх, мөн ижил хаагдсан хугацааны цонхоор (matching closed observation windows) тооцоолол хийхэд оршдог. Тогтсон Event нэршил, UTM дүрэм, өгөгдлийн шалгалтгүйгээр тайлан болон хөрвүүлэлтийн хувь амархан гаждаг.

## Дэлгэрэнгүй

### 1. Хэмжилтийн 7 үндсэн зарчим (Core Principles)
1. **Track for Decisions, Not Data**: Event бүр тодорхой шийдвэр гаргахад чиглэнэ; хиймэл тоон үзүүлэлтээс (vanity metrics) зайлсхийнэ.
2. **Start with the Questions**: Юу мэдэх хэрэгтэй вэ, ямар үйлдэл хийх вэ гэдгээс ухарч төлөвлөнө.
3. **Name Things Consistently**: Нэршлийн тогтсон стандарт гаргаж баримтжуулна.
4. **Maintain Data Quality**: Хэрэгжилтийг шалгаж, цэвэр өгөгдлийг их өгөгдлөөс илүүд үзнэ.
5. **Compute, Don't Eyeball**: Нийлбэр, хувь, зөрүүг нүдээр багцаалах бус мөр бүрийн өгөгдлөөс скрипт эсвэл хүснэгтээр бодож, гол тоо бүрийг өөр бие даасан аргаар давхар тулгана. Сегментийн дүгнэлтэд хөрш бүлгийн нийлбэр биш, тухайн сегментийн өөрийн тоог ашиглана.
6. **Match Observation Windows**: Хувь болон үр ашгийн метрик нь ижил хаагдсан ажиглалтын цонхтой хүртвэр, хуваарийг хуваана (бүтэн сарын зарцуулалтыг хагас дутуу хугацааны үр дүнд хэзээ ч бүү хуваа). Цонх нь дуусаагүй cohort-ийг амжилтгүй гэж тоолохгүй, `pending` гэж тусгаарлана.
7. **Recommend Against the Stated Goal**: Шинжилгээ бүр тавьсан зорилгод (нээлт, орлого, зорилтот бүлэг) үндэслэсэн тодорхой зөвлөмжөөр төгсөнө.

### 2. Tracking Plan ба Event нэршлийн стандарт
- **Бүтэц**: `Event Name | Category | Properties | Trigger | Notes`
- **Object-Action формат**: Жижиг үсэг ба доогуур зураас (`snake_case`), хоосон зай ба тусгай тэмдэгтгүй: `signup_completed`, `cta_hero_clicked`, `form_submitted`, `article_read`, `checkout_payment_completed`.
- Нэмэлт мэдээллийг event нэрэнд бус **Properties** дотор дамжуулна (`page_title`, `user_id`, `plan_type`, `source`, `medium`, `product_id`, `price`). GA4-ийн стандарт event (`sign_up`, `purchase`, `view_search_results`) ашиглах бол дотоод нэрийг тодорхой map хийнэ.
- **Google Tag Manager (GTM)**: *Tags* (гүйцэтгэх код), *Triggers* (хэзээ ажиллах), *Variables* (динамик утга) болон `dataLayer.push({...})` загварыг ашиглана.

### 3. UTM параметрийн стратеги ба Түншийн загвар
- **Дүрэм**: Бүх утгыг жижиг үсгээр (`linkedin`, `LinkedIn` гэж салгахгүй), үг хооронд зураас (`-`), нэг эх сурвалжид ганц бичлэг (`linkedin`), **PII (имэйл, утас, нэр, user ID) огт оруулахгүй**, эцсийн URL-ийг заавал шалгана.

| Түншийн төрөл | `utm_source` | `utm_medium` | `utm_campaign` | `utm_content` |
| :--- | :--- | :--- | :--- | :--- |
| Newsletter | `{partner}` | `newsletter` | `{partner}-{publication}-{yyyy}-{mm}` | `{placement}-{yyyy-mm-dd}` |
| Creator | `{platform}` | `creator` | `{creator}` | `{post-date}` эсвэл video ID |
| Podcast | `{podcast}` | `podcast` | `{podcast}-{yyyy}-{mm}` | `{spot}-{yyyy-mm-dd}` |
| Affiliate | `{partner}` | `affiliate` | `{partner}-affiliate` | байршил (placement) |
| Community | `{community}` | `community` | `{community}-{program}` | суваг эсвэл пост |

- **GA4 Custom Channel Group**: GA4-ийн үндсэн бүлэглэл нь `newsletter`, `creator`, `podcast`, `community` medium-уудыг *Unassigned* руу оруулдаг тул тусгай сувгийн бүлэг үүсгэнэ. Мөн `chatgpt.com`, `perplexity.ai` зэрэг AI туслахуудын referrer-т зориулан **"AI assistants"** суваг нэмнэ (энэ нь доод хязгаар бөгөөд үлдсэн нь direct/branded search-ээр ирдэг).

### 4. Баталгаажуулалт ба Нууцлал (Validation & Privacy)
- **Шалгах хэрэгсэл**: GA4 DebugView, GTM Preview Mode, Tag Assistant, dataLayer Inspector.
- **Шалгах хуудас**: Зөв trigger дээр ажиллаж байгаа эсэх, давхар event (`Duplicate events`) үүсээгүй эсэх, cross-browser/mobile дээр ажиллах эсэх, PII алдагдаагүй эсэх.
- **Нууцлал**: EU/UK/CA орчинд Consent Mode ашиглаж зөвшөөрөл хүлээх, IP нууцлах, зөвхөн хэрэгцээтэй өгөгдөл цуглуулах, хэрэглэгчийн өгөгдөл устгах боломжийг хангах.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шинэ tracking plan боловсруулах, GA4/GTM/Mixpanel/PostHog тохируулах, UTM систем цэгцлэх, эсвэл тооцоолсон хөрвүүлэлтийн хувь, зардал/үр дүнгийн метрик зөв бодогдсон эсэхийг аудит хийх үед.
- **Хэрэгжүүлэх дараалал**: Эхлээд шийдвэр гаргахад шаардлагатай асуултуудаа тодорхойлж, `Object-Action` нэршилтэй Tracking Plan хүснэгт гаргана. Дараа нь GTM dataLayer болон GA4 стандарт/тусгай event, UTM бүтэц, AI assistants сувгийг тохируулж, DebugView болон Preview Mode-оор давхардал, PII алдагдалгүйг баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[AI Search Optimization (AI SEO & LLM Citations)]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\analytics\SKILL.md`
