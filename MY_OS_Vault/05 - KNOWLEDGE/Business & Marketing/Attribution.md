---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/attribution)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Attribution

## Гол санаа
Маркетингийн attribution нь "ямар суваг, үйлдэл бодит хөрвүүлэлт (conversion) болон орлогыг бий болгосон бэ?" гэдэг хамгийн ээдрээтэй асуултад хариулах аргачлал юм. Күүки устах, хэрэглэгч олон төхөөрөмж дамжих болон платформууд өөрсдөдөө илүү үр дүн тооцох (over-claiming) хандлагатай байдаг тул attribution нь туйлын үнэн биш, харин шийдвэр гаргалтад чиглэл өгдөг загварчлал юм. Энэхүү хүрээ нь нэг талаас зөрүүтэй тайлангуудыг нэгтгэн тайлбарлах **Interpretation (Pillar A)**, нөгөө талаас өөрийн систем болон гуравдагч талын домэйн (Stripe Checkout, Calendly г.м) дээрх хэрэглэгчийн замналыг бүрэн холбох **First-Party Tracking (Pillar B)** хоёрыг системтэйгээр заадаг.

## Дэлгэрэнгүй

### 1. Хил хязгаар ба суурь зарчим
- **Хил хязгаар**: Ерөнхий event tracking/UTM тохиргоо нь `analytics`, зар сурталчилгааны pixel/CAPI нь `conversion-tracking`, CRM орлогын шатлал нь `revops`, AI хайлтын харагдац нь `ai-seo` хүрээнд хамаарна. Attribution нь touchpoint-уудыг хөрвүүлэлт болон орлоготой хэрхэн холбохыг хариуцна.
- **Үндсэн гурван үнэн**:
  1. Attribution бол чиглүүлэгч дохио (directional), туйлын үнэн биш.
  2. Загвар бүр тодорхой үзэл бодлыг илэрхийлдэг (First-touch ба Last-touch нь эсрэг чиглэлд алдаа гаргадаг).
  3. **Attribution gap** бол хэвийн үзэгдэл: бүх платформын мэдээлсэн хөрвүүлэлтийн нийлбэр бодит тооноос үргэлж их байдаг тул бодит хөрвүүлэлтийг (CRM/backend) нэг эх сурвалжаас давхцуулалгүй тоолж, платформын оноог тусад нь тайлбарлана.

### 2. Attribution загварууд (Attribution Models)
| Загвар | Оноо хуваарилах дүрэм | Тохиромжтой үе | Сул тал / Хэрхэн төөрөгдүүлдэг вэ |
| :--- | :--- | :--- | :--- |
| **First-touch** | Эхний танилцсан сувагт 100% | Top-of-funnel / demand-gen үнэлгээ; богино мөчлөг | Борлуулалт хаасан сувгийг орхигдуулна |
| **Last-touch** | Хөрвүүлэлтийн өмнөх сүүлийн сувагт 100% | Шууд хариу үйлдэл (direct-response), хурдан e-comm | Branded search болон direct-д хэт их оноо өгч, эрэлт үүсгэгчийг үгүйсгэнэ |
| **Last non-direct** | "Direct"-ийг алгасаж сүүлийн сувагт 100% | Direct бохирдлыг багасгах хялбар арга | Ганц цэгийн загвар хэвээр тул сохор цэгийг зүгээр л шилжүүлнэ |
| **Linear** | Бүх алхамд тэнцүү хуваана | Бүх алхам чухал урт замнал | Энгийн зочлолыг demo хүсэлттэй адил үнэлж, давтамж өндөр сувгийг дөвийлгөнө |
| **Time-decay** | Хөрвүүлэлтэд ойртох тусам их оноо | Хугацааны ойр байдал чухал урт мөчлөг | Эхэн шатны сувгуудыг дутуу үнэлнэ |
| **Position-based (U-shaped)** | Эхний 40%, сүүлийн 40%, дунд 20% | Эхлэл ба хаалт тодорхой B2B | 40/40/20 хуваарилалт дур зоргын шинжтэй |
| **Data-driven (Shapley)** | Ахиу хувь нэмрийг алгоритмаар тооцоолно | Өндөр хөрвүүлэлттэй том дансууд | Black box; их хэмжээний өгөгдөл (~200 conversions ба ~2,000 ad interactions / 30 хоног) шаардана; offline/dark touch харж чадахгүй |

> **Дүрэм**: Урт мөчлөгтэй борлуулалтад хэзээ ч ганц загвар дангаар тайлагнахгүй; **First-touch ба Last-touch**-ийг зэрэгцүүлэн харуулж хоорондох зөрүүнээс нь ойлголт гаргана. (Тэмдэглэл: Google Ads болон GA4 нь 2023 оноос first-click, linear, time-decay, position-based сонголтуудыг UI-аас хасаж зөвхөн Data-driven ба Last-click үлдээсэн тул эдгээрийг өөрийн warehouse/CRM дээр тооцоолно).

### 3. Хэмжилтийн гурван парадигм (Measurement Paradigms)
| Парадигм | Тодорхойлолт | Хариулах асуулт | Шаардлага ба Эрсдэл |
| :--- | :--- | :--- | :--- |
| **MTA** (Multi-Touch Attribution) | Хэрэглэгчийн түвшний алхмуудыг холбож загвар ажиллуулах | Хөрвүүлэлт хийсэн замналд ямар цэгүүд оролцсон бэ? | Cookie алдагдал ба нууцлалын хязгаарлалт хайлт/direct-ийг өсгөж, impression сувгийг дардаг |
| **MMM** (Marketing Mix Modeling) | Зардал ба үр дүнгийн хамаарлыг регрессээр тооцох | Суваг бүрийн нийт хувь нэмэр (offline/brand ороод) хэд вэ? | 2–3 жилийн долоо хоног тутмын өгөгдөл, зардлын бодит хэлбэлзэл шаардана; удаан хариу үйлдэлтэй |
| **Incrementality** (Geo holdout, PSA, ghost ads) | Хяналттай туршилт: харуулсан ба хаасан бүлгийг харьцуулах | Энэ суваг байгаагүй бол олохгүй байсан бодит өсөлт (lift) хэд вэ? | **Алтан стандарт**, гэхдээ нэг дор цөөн зүйлийг л турших боломжтой |

### 4. Зөрүүтэй эх сурвалжуудыг нэгтгэх (Triangulation) ба Сохор цэгүүд
- **Эх сурвалжуудын гажуудал**: Ad platforms (Google/Meta/LinkedIn) нь view-through + өөрийн цонхоор давхар тоолж өөрийгөө өсгөнө; GA нь last non-direct-д хазайж cookie-гүй хэрэглэгчийг Direct рүү хийнэ; CRM нь хүний оруулга болон lead-source дарж бичих алдаатай; Self-reported survey нь хамгийн тод санагдсан (memorable) цэгийг л нэрлэдэг.
- **Тэнцвэржүүлэх 6 алхам**:
  1. Бодит хөрвүүлэлтийн нийт тоог тогтоох **нэг эх сурвалж** (CRM эсвэл backend) сонгох.
  2. Платформуудын тоог хэзээ ч хооронд нь нэмэхгүй байх (Google + Meta = 2 хөрвүүлэлт биш, 1 хөрвүүлэлтийн 2 нэхэмжлэгч).
  3. Тооны яг таарлыг бус **чиг хандлагын давхцлыг** унших.
  4. Платформууд маргалдвал **Self-reported attribution** ("How did you first hear about us?" — pick-list + free text)-аар шүүж, өндөр дүнтэй үед **Incrementality**-аар баталгаажуулах.
  5. Зөрүүг (gap) урьдчилан төсөвлөх ба платформ-vs-GA зөрүүг энгийн үржүүлэгч болгож ашиглахгүй байх.
  6. Баталгаажсан holdout эсвэл судалгаанд тулгуурлан тайланд **channel-level override** дүрэм нэмэх.
- **4 том сохор цэг**: **Direct** (алдагдсан referrer, dark social), **Branded search** (өөр газраас мэдэж хайсан хэрэглэгч — non-branded-аас заавал салга), **Dark social** (DM, Slack, подкаст — зөвхөн self-reported-оор баригдана), **AI traffic** (AI туслахаас ирээд branded search эсвэл direct болж харагддаг).

### 5. First-Party Attribution & Гуравдагч талын домэйн холбох (Pillar B)
- **Identity Graph**: Зочин аноним `distinct_id` болон `$initial_referrer`, `$initial_utm_*` авна -> хөрвүүлэлтийн үед `identify()` дуудаж имэйл/UUID-тай нэгтгэнэ.
- **Гуравдагч талын домэйн (Calendly, SavvyCal, Stripe Checkout) холбох**:
  1. Холбоос дарах үед link decorator нь аноним `distinct_id`-г URL metadata хэлбэрээр дамжуулна (`?metadata[ph_distinct_id]=<id>`).
  2. Гуравдагч талын систем уг metadata-г **webhook**-ээр буцаана.
  3. Webhook handler нь `$identify` (`distinct_id`: имэйл, `$anon_distinct_id`: аноним ID) болон хөрвүүлэлтийн event-ийг бүртгэнэ.
- **Хамгаалалт (Guardrails)**:
  - **Anonymity guard (fail-closed)**: Зөвхөн аноним ID-г URL-аар дамжуул; `@` агуулсан PII болон `identify()` хийгдсэний дараах ID-г хэзээ ч бүү дамжуул (`distinct_id === device_id` шалга).
  - **Redirect цэвэрлэгээ**: `accounts.google.com`, `checkout.stripe.com`, өөрийн subdomain болон `localhost`-ийг referrer-ээс хас.
  - **Cross-subdomain**: Маркетингийн сайт болон апп нь нэг төсөл, cross-subdomain cookie хуваалцах ёстой.
  - **CRM Last Mile**: Зөвхөн analytics-д үлдээхгүйгээр CRM-ийн account түвшинд `source`, `confidence`, `basis` болон Paid-vs-Organic тэмдэглэгээг бичнэ.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: "Google 50, Meta 40, CRM 35 гэж байна, алинд нь итгэх вэ?", "Подкаст эсвэл dark social-ийн нөлөөг яаж хэмжих вэ?", "Төсвөө аль сувагт хуваарилах вэ?" эсвэл Stripe/Calendly дээрх хөрвүүлэлтийг анхны сувагтай нь холбох шаардлагатай үед ашиглана.
- **Бизнесийн төрлөөр сонгох**:
  - **B2B SaaS (урт мөчлөг)**: CRM-ийг үнэний эх сурвалж болгож, First-touch + Position-based-ийг зэрэгцүүлэн, demo/signup дээр self-reported асуулт тавьж, pipeline/revenue-аар хэмжинэ.
  - **Ecommerce / DTC (богино мөчлөг)**: Платформын ROAS-д шууд итгэлгүйгээр post-purchase судалгаа авч, зардал өсөхөд MMM болон geo-holdout incrementality туршилтаар баталгаажуулна.
- **Гаралтын бүтэц**: Тайланг заавал `The question` -> `Source of truth` -> `What each source says (de-duped)` -> `Model comparison` -> `Confidence & gaps` -> `Recommendation` бүтэцтэй **Attribution Readout** хэлбэрээр бэлтгэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[Analytics]]
- [[Conversion Tracking]]
- [[RevOps]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\attribution\SKILL.md`
