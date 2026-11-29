---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/churn-prevention)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Churn Prevention

## Гол санаа
Churn Prevention нь SaaS бүтээгдэхүүний захиалагчдын цуцлалтыг бууруулах системтэй арга зүй бөгөөд **Voluntary churn** (хэрэглэгч өөрөө цуцлах — нийт churn-ий 50–70%) болон **Involuntary churn** (төлбөр амжилтгүй болох — 30–50%, гэхдээ засахад хамгийн хялбар) гэсэн хоёр тусдаа сувгийг зэрэг оновчилдог. Үр дүнтэй хамгаалалт нь цуцлах шалтгаанд тохирсон динамик санал (save offer), төлбөр унахаас сэргийлэх dunning стек болон эрт илрүүлэлтийн Health Score загвараас бүрдэнэ.

## Дэлгэрэнгүй

### 1. Voluntary Churn: Цуцлалтын урсгал (Cancel Flow Design)
Дараалал: `Trigger → Survey → Dynamic Offer → Confirmation → Post-Cancel`
- **Exit Survey зарчим**: "Why are you leaving?" биш "Help us improve" өнгө аястай, 1 асуулт, 5–8 сонголттой (нэмэлт чөлөөт тексттэй), хамгийн түгээмэл шалтгааныг эхэнд нь байрлуулна.
- **Шалтгаанд тохирсон санал (Offer-to-Reason Mapping)**:

| Цуцлах шалтгаан | Үндсэн санал (Primary Offer) | Нөөц санал (Fallback Offer) |
|---|---|---|
| Too expensive | Хөнгөлөлт (2–3 сар 20–30%; 50%+ өгөхгүй) | Доод багц руу буулгах ("right-size") |
| Not using it enough | Түр зогсоох (Pause 1–3 сар; 60–80% эргэн идэвхждэг) | Үнэгүй onboarding уулзалт |
| Missing feature | Roadmap танилцуулга + хугацаа | Түр орлуулах заавар (workaround) |
| Switching to competitor | Өрсөлдөгчийн харьцуулалт + хөнгөлөлт | Санал хүсэлтийн уулзалт |
| Technical issues | Шууд дэмжлэг рүү шилжүүлэх (escalate) | Кредит + тэргүүлэх засвар |
| Temporary / seasonal | Захиалга түр зогсоох (Pause) | Түр зуур багц буулгах |
| Business closed | Санал харуулахгүй (хүндэтгэж үдэх) | — |

- **UI зарчим**: "Continue cancelling" товчийг ил тод байлгах (dark pattern ашиглахгүй — FTC Click-to-Cancel зэрэг зохицуулалттай нийцэх), хувь биш бодит хэмнэх долларын дүнг харуулах, 1 үндсэн + 1 нөөц санал л үзүүлэх, гар утсанд ээлтэй байх.

### 2. Урьдчилан сэргийлэх ба Health Score загвар
Эрт анхааруулах дохионууд: Data export эхлүүлэх (Critical, хэдхэн хоногийн өмнө), Billing хуудас руу олон орох (High), Нэвтрэлт >50% буурах (2–4 долоо хоногийн өмнө), Гол функц ашиглалт зогсох, Багийн суудал хасах, Дэмжлэгийн тикет огцом өсөөд зогсох, Хувийн NPS үнэлгээ 0–6 (detractor).
- **Health Score (0–100)**: Бүх бүрэлдэхүүн хэсгийг жинлэхээсээ өмнө ижил 0–100 (өндөр нь эрүүл) масштаб руу хөрвүүлнэ. Жишээ загвар:
  `Health Score = Login(0.30) + Feature usage(0.25) + Support sentiment(0.15) + Billing health(0.15) + Engagement(0.15)`
- **Дутуу эсвэл хуучирсан дохио**: Автоматаар 0 эсвэл эрүүл гэж тооцохгүй ("unavailable"). Хэрэв хэсэгчилсэн оноог бодлогоор зөвшөөрвөл `sum(weight × observed score) / sum(observed weights)` томьёогоор бодож, хамрах хувийг (coverage) хамт мэдээлнэ; босго хүрээгүй бол `"insufficient data"` буцаана.
- **Төлөв ба арга хэмжээ**: `80–100 Healthy` (Upsell), `60–79 Needs attention` (Check-in), `40–59 At risk` (Campaign), `0–39 Critical` (Хувийн холбоо).

### 3. Involuntary Churn: Төлбөр сэргээх (Payment Recovery / Dunning)
Урсгал: `Pre-dunning → Smart retry → Dunning emails → Grace period → Hard cancel`
- **Pre-dunning**: Картын хугацаа дуусахаас 30, 15, 7 хоногийн өмнө анхааруулах; нөөц карт нэмүүлэх; Visa/Mastercard Card Updater ашиглах (hard decline-ийг 30–50% бууруулна); жилийн төлбөрөөс 3–5 хоногийн өмнө мэдэгдэх.
- **Smart Retry**:
  - *Soft decline* (үлдэгдэл хүрэлцэхгүй, timeout): 7–10 хоногт 3–5 удаа давтах (24ц → 3 хоног → 5 хоног → 7 хоног; анх амжилттай төлсөн өдөр тааруулах).
  - *Hard decline* (карт хаагдсан/хулгайлагдсан): Давтахгүй — шууд шинэ карт хүснэ.
  - *3DS / SCA*: Хэрэглэгчийг төлбөр баталгаажуулалт руу илгээнэ.
- **Dunning Email дараалал**: Day 0 (эелдэг мэдэгдэл) → Day 3 (сануулга) → Day 7 (анхааруулга — 3 хоногийн дараа зогсоно) → Day 10 (сүүлийн боломж). Энгийн текст (plain text) дизайнтай имэйлээс илүү үр дүнтэй; нэвтрэх шаардлагагүй шууд карт шинэчлэх линк өгнө.

### 4. Хэмжүүр ба Бенчмарк
| Хэмжүүр | Зорилтот түвшин |
|---|---|
| Monthly churn rate | <5% (B2C), <2% (B2B) |
| Cancel flow save rate | 25–35% |
| Offer acceptance rate | 15–25% |
| Pause reactivation rate | 60–80% |
| Dunning recovery rate | 50–60% (Сайн түвшин: 60%+, Soft decline 70%+) |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Захиалгат SaaS бүтээгдэхүүний цуцлалтын урсгал шинээр бүтээх, одоо байгаа cancel flow-ийн save rate-ийг A/B тестээр (PostHog feature flags + funnel) сайжруулах, эсвэл Stripe/Chargebee/Paddle дээр dunning болон төлбөр сэргээх бодлого тохируулах үед ашиглана.
- **Зайлсхийх алдаанууд**: Бүх шалтгаанд ижил хөнгөлөлт өгөх, 50%-иас дээш хөнгөлөлтөөр "цуцалж хямдрал авдаг" зуршил суулгах, 3 сараас урт pause өгөх, буруутгасан өнгө аяс ашиглах, мөн save болсон хэрэглэгчийн 30+ хоногийн дараах LTV-г хянахгүй орхих.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[SaaS Billing]]
- [[A/B Testing]]
- [[Customer Onboarding]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\churn-prevention\SKILL.md`
