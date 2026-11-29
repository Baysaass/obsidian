---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/signup)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# Signup

## Гол санаа
Signup Flow CRO нь бүртгэл болон туршилтын эрх (free trial) эхлүүлэх урсгалын үрэлт (friction)-ийг бууруулж, форм бөглөлтийн гүйцэтгэлийг (completion rate) өсгөхийн зэрэгцээ хэрэглэгчийг амжилттай идэвхжүүлэлт (activation)-д бэлтгэх оновчлолын арга зүй юм. Хэрэглэгчээс бүртгэлийн үед шаардах талбар бүр хөрвүүлэлтийг (conversion) бууруулдаг тул зайлшгүй шаардлагагүй мэдээллийг хойшлуулж (progressive profiling), бүртгэлийн өмнө үнэ цэнийг харуулах, тодорхойгүй байдлыг арилгах нь гол зарчим болно. Мөн бүртгэлийн дараах баталгаажуулалт, алдааны мэдэгдэл, гар утасны хэрэглээ болон борлуулалтын чиглүүлэлт (enrichment & routing)-ийг салгаж зохион байгуулах нь хэрэглэгч алдагдах (drop-off) эрсдэлээс сэргийлдэг.

## Дэлгэрэнгүй

### 1. Үндсэн 4 зарчим (Core Principles)
1. **Minimize Required Fields (Шаардлагатай талбарыг цөөлөх):** Бүтээгдэхүүнийг ашиглаж эхлэхэд зайлшгүй шаардлагатай эсэхийг шалгаж, боломжтойг нь *progressive profiling* хэлбэрээр дараа нь авах эсвэл өөр өгөгдлөөс таамаглаж (infer) дүүргэх.
   - **Essential (Зайлшгүй):** Email (эсвэл утас), Password
   - **Often needed (Түгээмэл хэрэгтэй):** Name
   - **Usually deferrable (Хойшлуулж болох):** Company, Role, Team size, Phone, Address
2. **Show Value Before Asking for Commitment:** Бүртгүүлэхийг шаардахын өмнө бүтээгдэхүүний үнэ цэнийг харуулах, туршиж үзэх боломж олгох (*value first, signup second*).
3. **Reduce Perceived Effort:** Олон шатлалт үед явцын мөр (progress indicator) харуулах, холбоотой талбаруудыг бүлэглэх, ухаалаг анхдагч утга (smart defaults) болон урьдчилан бөглөх (pre-fill) ашиглах.
4. **Remove Uncertainty:** "Takes 30 seconds" гэх мэт хүлээлтийг тодорхой болгох, бүртгэлийн дараа юу болохыг харуулах, гэнэтийн нэмэлт алхам гаргахгүй байх.

### 2. Талбар бүрийн оновчлол (Field-by-Field Optimization)
| Талбар | Гол шаардлага ба шилдэг туршлага |
| :--- | :--- |
| **Email Field** | Ганц талбар (давхар баталгаажуулах талбаргүй), inline форматын шалгалт, нийтлэг алдаа шалгах (`gmial.com` → `gmail.com`), тодорхой алдааны мэдэгдэл. |
| **Password Field** | Нууц үг харах toggle (eye icon), шаардлагыг алдаа гарсны дараа биш урьдчилан харуулж бодит цагт шинэчлэх, **paste** хийхийг зөвшөөрөх, хатуу дүрмийн оронд strength meter эсвэл passwordless (magic link) сонголт ашиглах. |
| **Name Field** | Нэг `"Full name"` эсвэл `First/Last` салгахыг тестлэх; зөвхөн шууд хувьчлалд (personalization) ашиглах бол шаардах, эсвэл optional болгох. |
| **Social Auth / SSO** | Бүртгэлийн дээд хэсэгт тод байрлуулах (B2C: Google, Apple, Facebook; B2B: Google, Microsoft, SSO); имэйл формоос харааны хувьд тод ялгах. |
| **Phone Number** | SMS баталгаажуулалт эсвэл борлуулалтын дуудлага зайлшгүй биш бол хойшлуулах; шаардлагатай бол шалтгааныг тайлбарлаж, улсын код болон бичих явцын форматлалттай байх. |
| **Company / Role** | Боломжтой бол хойшлуулах эсвэл имэйл домайнаас автоматаар таамаглах; role/use case асуултыг onboarding руу шилжүүлэх эсвэл ганц асуултаар хязгаарлах. |

### 3. Single-Step vs. Multi-Step болон Progressive Commitment
- **Single-Step тохиромжтой үе:** 3 ба түүнээс цөөн талбартай, энгийн B2C бүтээгдэхүүн, өндөр зорилготой (high-intent: зар сурталчилгаа, waitlist) хэрэглэгчид.
- **Multi-Step тохиромжтой үе:** 3–4-өөс олон талбар шаардлагатай, сегментчилэл хэрэгтэй нарийн төвөгтэй B2B бүтээгдэхүүн.
- **Progressive commitment pattern:**
  1. Зөвхөн Email (хамгийн бага саад)
  2. Password + Name
  3. Тохиргооны асуултууд (optional)
- **Multi-Step дүрэм:** Явцын заагч харуулах, хялбар асуултаар эхэлж хүнд асуултыг сүүлд тавих, буцах (back navigation) болон refresh хийхэд өгөгдөл хадгалах.

### 4. Итгэлцэл, алдаа засал, гар утас ба бүртгэлийн дараах урсгал
- **Итгэлцэл ба Microcopy:** Бодит бол `"No credit card required"`, `"Free forever"` эсвэл `"14-day free trial"` гэж бичих; нууцлалын баталгаа, testimonial, аюулгүй байдлын тэмдэг байрлуулах. Label-ийг байнга харагдуулж (placeholder-ийг зөвхөн жишээнд ашиглах), inline validation хийж, алдаа гарахад формыг цэвэрлэхгүйгээр асуудалтай талбар руу focus шилжүүлэх (`"Email already registered"` + сэргээх холбоос).
- **Mobile Signup Optimization:** `44px+` хэмжээтэй touch target, зөв keyboard төрөл (`email`, `tel`), autofill, нэг баганатай (single column) бүтэц, sticky CTA товч.
- **Post-Submit & Verification:** Имэйл баталгаажуулалт шаардлагатай бол заавар, дахин илгээх (resend), spam шалгах сануулга, буруу имэйлийг засах сонголт өгөх; баталгаажуулалтыг зайлшгүй шаардлагатай үе хүртэл хойшлуулах эсвэл magic link ашиглах.
- **Enrichment & Sales-Assisted Routing:** Компанийн мэдээлэл баяжуулалт (enrichment) удаашрах эсвэл тодорхойгүй тохироо гарах нь бүртгэлийг татгалзах шалтгаан болох ёсгүй; бүртгэл үүсгэх урсгалыг enrichment-ээс тусад нь байлгах.

### 5. Хэмжүүр ба Түгээмэл урсгалын загвар (Metrics & Flow Patterns)
- **Гол хэмжүүрүүд:** Form start rate (`landed → started`), Form completion rate (`started → submitted`), Field-level drop-off, Time to complete, Error rate by field, Mobile vs. Desktop completion, Social auth vs. Email ratio.
- **Түгээмэл загварууд:**
  - *B2B SaaS Trial:* `Email + Password (or Google auth)` → `Name + Company (optional: role)` → `Onboarding`
  - *B2C App:* `Google/Apple auth OR Email` → `Product experience` → `Profile completion later`
  - *Waitlist / Early Access:* `Email only` → `Optional role/use case` → `Waitlist confirmation`
  - *E-commerce Account:* `Guest checkout default` → `Post-purchase optional account` эсвэл `1-click Social auth`

## Практикт хэрэглэх нь
- Хэрэглэгч бүртгэл (signup), trial эхлүүлэх урсгал, аль талбар эсвэл алхмыг хасах, кредит карт шаардах эсэх, SSO нэвтрүүлэх, эсвэл бүртгэлийн өмнөх drop-off-ийг бууруулах талаар зөвлөгөө хүссэн үед ашиглана.
- Эхлээд `.agents/product-marketing.md` байгаа эсэхийг шалгаж, урсгалын төрөл (Free trial, Freemium, Paid, Waitlist; B2B vs B2C), одоогийн алхам/талбар/completion rate болон бизнесийн хязгаарлалтыг тодорхойлно.
- Аудитын үр дүнг **Issue / Impact / Fix / Priority (High/Medium/Low)** бүтцээр гаргаж, өөрчлөлтийг **Quick wins**, **High-impact changes**, **Test hypotheses (A/B test)** байдлаар эрэмбэлнэ.
- Бүртгэл хийгдсэний дараах туршлагыг оновчлох бол `onboarding`, бүртгэл үүсгэдэггүй lead form бол `cro`, туршилт төлөвлөх бол `ab-testing` мэдлэгтэй уялдуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[05 - KNOWLEDGE/Business & Marketing/Onboarding|Onboarding]]
- [[05 - KNOWLEDGE/Business & Marketing/CRO|CRO]]
- [[05 - KNOWLEDGE/Business & Marketing/AB Testing|AB Testing]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\signup\SKILL.md`
