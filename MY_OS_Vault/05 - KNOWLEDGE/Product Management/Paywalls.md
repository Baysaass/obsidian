---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/paywalls)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Paywalls

## Гол санаа
Апп доторх төлбөрийн хана (**Paywall**) болон **Upgrade Screen** нь үнэгүй хэрэглэгчдийг төлбөртэй хэрэглэгч болгох эсвэл дээд багц руу ахиулах шийдвэр гаргах цэг юм. Үр дүнтэй paywall нь хэрэглэгчийг эхлээд бүтээгдэхүүний бодит үнэ цэнийг ("aha moment") мэдэрсний дараа, дарамт шахалтгүй (anti-dark-pattern) бөгөөд хамгийн бага үйлдлээр төлбөр хийх урсгалаар хөтөлдөг. Буруу цагт эсвэл хэт олон давтамжтай гардаг paywall нь итгэлийг эвдэж conversion болон retention-ийг унагадаг тул өгөгдөлд суурилсан timing, хувилбарын бүтэц болон A/B тестээр тасралтгүй оновчлох шаардлагатай.

## Дэлгэрэнгүй

### 1. Анхны үнэлгээ (Initial Assessment)
Зөвлөмж эсвэл дизайн гаргахын өмнө дараах 3 зүйлийг тодорхойлно (хэрэв `.agents/product-marketing.md` байвал эхэлж уншина):
1. **Upgrade Context**: Freemium $\to$ Paid, Trial $\to$ Paid, Tier upgrade, Feature upsell, эсвэл Usage limit?
2. **Product Model**: Юу үнэгүй, юу paywall-ийн цаана байгаа, одоогийн хөрвүүлэлтийн хувь (conversion rate)?
3. **User Journey**: Хэрэглэгч хаана яваа, ямар үнэ цэнэ мэдэрсэн, яг юу хийхийг оролдож байгаа вэ?

### 2. Дөрвөн үндсэн зарчим (Core Principles)
1. **Value Before Ask**: Хэрэглэгч бодит үнэ цэнийг мэдэрсний дараа буюу "aha moment"-ийн ард төлбөр санал болгоно; onboarding-ийн дунд хэт эрт асуухгүй.
2. **Show, Don't Just Tell**: Төлбөртэй боломжийг урьдчилан харуулах (preview), before/after жишээгээр үр дүнг бодитоор мэдрүүлнэ.
3. **Friction-Free Path**: Шилжих шийдвэр гаргасан үед үнийн мэдээлэл хайх шаардлагагүй, контекст дотроо, аль болох цөөн алхмаар төлбөр рүү ордог байна.
4. **Respect the No**: Хэрэглэгчийг хавчихгүй, үнэгүй хувилбараар үргэлжлүүлэх гарах гарцыг ("Not now" / "Continue with Free") тодорхой үлдээж итгэлийг хадгална.

### 3. Paywall Trigger-ийн төрлүүд ба бүтэц

| Trigger / Төрөл | Хэзээ гарах вэ | Гол агуулга ба бүтэц |
| :--- | :--- | :--- |
| **Feature Gate** | Төлбөртэй функц дээр дарахад | Яагаад төлбөртэй болох, юу хийдгийг preview-ээр харуулж `[Upgrade to Pro]` ба `[Maybe Later]` сонголт өгнө. |
| **Usage Limit** | Үнэгүй хязгаар дүүрэхэд (жишээ нь 3/3 төсөл) | 100% progress bar, Free vs Pro харьцуулалт, `[Upgrade to Pro]` эсвэл `[Delete a project]` сонголт өгнө. |
| **Trial Expiration** | Туршилтын хугацаа дуусахаас 7, 3, 1 өдрийн өмнө | Хэрэглэгчийн бүтээсэн үр дүн ("Created X projects"), юу алдах эрсдэл, `[Continue with Pro]` / `[Remind me later]` / `[Downgrade]`. |
| **Time-Based Prompt** | Үнэгүй ашиглаад $X$ хоносны дараа | Ашиглаагүй байгаа төлбөртэй функцүүдийг онцолсон, хаахад хялбар зөөлөн сануулга. |

**Paywall дэлгэцийн 7 бүрэлдэхүүн хэсэг**:
1. **Headline** ("Unlock [Feature] to [Benefit]")
2. **Value Demonstration** (Preview / "With Pro you could...")
3. **Feature Comparison** (Гол ялгаа, одоогийн багцыг тэмдэглэсэн)
4. **Pricing** (Энгийн, жилийн болон сарын сонголт)
5. **Social Proof** (Хэрэглэгчийн эшлэл, "X teams use this")
6. **CTA** ("Start Getting [Benefit]")
7. **Escape Hatch** (Харагдахуйц "Not now" / буцах товч)

### 4. Давтамж ба Цаг хугацаа (Timing & Frequency)
- **Хэзээ харуулах**: Үнэ цэнэ мэдэрсний дараа, бухимдал үүсэхээс өмнө; бодит хязгаарт тулсан үед.
- **Хэзээ харуулахгүй байх**: Onboarding-ийн эхэнд хэт эрт, чухал урсгалын (flow) дундуур, эсвэл хаасны дараа ойр ойрхон.
- **Давтамжийн дүрэм**: Сесс бүрт хязгаарлаж, хаасны дараа хэдэн **цаг биш хэдэн өдрийн** cool-down тавина.

### 5. Хэмжүүр ба Эсрэг загварууд (Metrics & Anti-Patterns)
- **Хянах хэмжүүрүүд**: Paywall impression rate, Click-through to upgrade, Completion rate, Revenue per user, Churn rate post-upgrade.
- **Dark Patterns (зайлсхийх)**: Хаах товчийг нуух, багцын сонголтыг төөрөгдүүлэх, гэмшүүлсэн өнгө аяс (guilt-trip copy), бодит бус хуурамч тоолуур (fake countdown).
- **Conversion Killers**: Үнэ цэнэ өгөөгүй байж мөнгө нэхэх, хэт ойрхон цонх гаргах, төвөгтэй төлбөрийн алхам.

### 6. Мобайл Subscription Апп-ын онцлог (`mobile-subscription-paywalls.md`)
Хэрэглэгчийн iOS/Android апп-д ихэвчлэн **onboarding $\to$ personalized result $\to$ paywall** дарааллаар, эхний өдөр **жилийн багц (yearly plan)**-ыг тэргүүнд тавьж ("$0.58/week, billed $29.99 yearly") борлуулдаг.
- **Unit Economics томьёо**:
  $$\text{Revenue per download} = \text{Trial start rate} \times \text{Trial-to-paid rate} \times \text{Yearly price} \times (1 - \text{Store fee})$$
- **App Store Review шаардлага**: Үнэ, төлбөрийн давтамж, trial хугацаа, "auto-renews until cancelled", Terms/Privacy холбоос, Restore Purchases, харагдахуйц хаах товч, мөн trial дуусахын өмнөх сануулга заавал байна.
- **Abandon Offer**: Paywall хаах үед хямдралтай санал зөвхөн **нэг удаа** харуулж болно (хуурамч тоолуургүй).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: SaaS эсвэл мобайл апп доторх upgrade screen, upsell modal, feature gate, usage-limit анхааруулга, trial-expired дэлгэц зохиомжлох, эсвэл free $\to$ paid хөрвүүлэлтийг өсгөх A/B тест төлөвлөх үед. (Нийтийн үнийн хуудас бол `cro`, үнэ тогтоолт бол `pricing`, цуцлах урсгал бол `churn-prevention` ашиглана.)
- **Хэрэглээний зөвлөмж**: Төлбөрийн ханаас цааш жинхэнэ төлбөр авах ба webhook боловсруулах хэсгийг [[Payment Gateway Expert]]-тэй уялдуулж, хэрэглэгчийн гүйлгээ ба баримтыг [[PDF Document Generation Expert]]-ээр баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Payment Gateway Expert]]
- [[CRO]]
- [[Onboarding]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\paywalls\SKILL.md`
