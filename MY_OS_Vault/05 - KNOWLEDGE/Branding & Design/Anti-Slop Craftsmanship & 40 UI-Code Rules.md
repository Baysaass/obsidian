---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/anti-slop)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Anti-Slop Craftsmanship & 40 UI-Code Rules

## Гол санаа
**Sovereign Anti-Slop Directive** нь AI агентуудын гаргадаг хэвшмэл, чанаргүй код, хуурамч өгөгдөл, хиймэл дизайн болон хоосон placeholder-ийг тэглэх хатуу стандарт юм. Энэ нь ямар нэг тогтсон өнгө эсвэл фонт тулгах "загварын гарын авлага" биш, харин ерөнхий AI хэв маягийг шүүж цэвэрлэх **шүүлтүүр (filter)** бөгөөд **Liveliness Toolkit**-тэй хосолсноор бүтээгдэхүүнийг хуурай загваргүй, амьд бөгөөд зорилготой болгодог. Бүх үүсгэсэн код, UI, текст болон баримт бичиг нь 3 шатлалт 40 дүрэм, Liveliness хэмжүүр болон Delivery Gate тайлангаар баталгаажих ёстой.

## Дэлгэрэнгүй

### 1. Ажиллах хоёр горим (Two Usage Modes)
- **Mode 1: DURING (Бодит цагийн урьдчилан сэргийлэлт)**: Шинэ функц, UI, код бичих явцад 40 дүрмийг шууд мөрдөж, эцэст нь **Mandatory Delivery Gate** тайлан гаргана.
- **Mode 2: AFTER (Барилгын дараах аудит ба засвар)**: Бэлэн төслийг файлуудад шууд хүрэлгүйгээр шалгаж, `anti-slop/audit-001-YYYY-MM-DD.md` тайлан үүсгэнэ. Олдвор бүрийг дүрмийн ID (`R-XX`), файл/мөр, зэрэглэлээр (`HIGH` = Hard Gate, `MEDIUM` = Purpose-Gate, `LOW` = Quality Lock) дугаарлаж, зөвхөн хүний зөвшөөрсөн дугааруудыг л засварлана.
- Горимын дараалал: Эхлээд хэрэглэгчийн заавар (`during`/`after`), дараа нь `%APPDATA%\antislop\settings.json` (Windows) эсвэл `~/.config/antislop/settings.json` (macOS/Linux), эсвэл анхдагч горим.

### 2. Гурван шатлалт дүрмийн систем (3-Tier Rule Matrix)

| Шатлал | Зориулалт ба мөрдөлт | Гол дүрмүүд (Rule IDs) |
| :--- | :--- | :--- |
| **Tier 1: Hard Gate** | Хатуу хориг ба заавал биелүүлэх шаардлага (зөрчвөл шууд FAIL). | `R-02` Em dash (`—`) хориг; `R-03` 320px-4K хариу үйлдэлтэй reflow, 44x44px товч, `100dvh`; `R-17` Хуурамч тоо баримт хориг; `R-18` Хуурамч сэтгэгдэл хориг; `R-23` Шударга placeholder (`[LOGO]`); `R-24` Бодит навигаци; `R-25` WCAG 2.2 AA тодосгол (энгийн текст ≥ 4.5:1, том текст ≥ 3:1); `R-26` Бүрэн ажиллагаатай интерактив элемент; `R-27` 3 заавал UI төлөв (Empty, Loading skeleton, Error + retry); `R-28` Бүтээгдэхүүний бодит FAQ; `R-32` Гарын удирдлага ба `focus-visible`; `R-33` Скриптээр файл нөхөх хориг; `R-34` Бүх theme (Light/Dark) бүрэн ажиллах; `R-35` Дарж шалгасан нотолгоо; `R-36` Хуурамч гэрчилгээ/гүйцэтгэлийн мэдэгдэл хориг; `R-37` `DESIGN.md` чиглэл эсвэл Draft (1/1/1); `R-38` Бодит өгөгдөл эсвэл `[REAL DATA]` тэмдэглэгээ; `R-39` Семантик HTML (`<button>`, `<a href>`), `cursor: pointer`, `prefers-reduced-motion`; `R-40` CLS (`width`/`height` эсвэл `aspect-ratio`), LCP (`fetchpriority="high"`, `loading="lazy"`-гүй), INP (render-blocking скриптгүй). |
| **Tier 2: Purpose-Gate** | Зөвхөн баримтжуулсан зорилго, тунгийн хязгаартайгаар зөвшөөрнө. | `R-01` Цэнхэр-нил ягаан градиент хориг, ганц accent өнгө; `R-04` Sparkle/bot дүрс хориг; `R-06` Типографийн зорилго; `R-07` Цэгтэй/blueprint дэвсгэр хориг; `R-08` Зайчлалын хэмнэл; `R-09` Хэвшмэл загваргүй layout; `R-10` Glassmorphism хязгаар (хуудсанд 1-2, ж.нь Floating Island Header); `R-11` Булангийн радиус (6-8px input/button, 12-16px card, `rounded-full` зөвхөн avatar/chip); `R-12` Бодит сүүдэр + 1px хүрээ; `R-13` Focus glow хязгаар (1-2 элемент); `R-14` Зорилготой хөдөлгөөн (150-250ms, мөнхийн loop хориг); `R-15` Тодорхой үйлдлийн CTA; `R-16` Buzzword (*unlock, elevate, seamless, delve*) хориг; `R-19` Физик изометрик машин анатоми (хоосон хайрцаг сум биш); `R-20` Чимэглэлийн шугам/сум (`→`) хориг; `R-21` Бодит демо; `R-22` Dark mode үндэслэл; `R-29` Хиймэл "AI Powered" капсул хориг; `R-30` Илүүц eyebrow хориг; `R-31` Тайлбар дахь `// ====` тусгаарлагч хориг. |
| **Tier 3: Quality Locks** | Ур чадвар ба найдвартай байдлын стандарт. | `C-1` Intentionality (шийдэл бүр үндэслэлтэй); `C-2` Functional Completeness (дутуу stub байхгүй); `C-3` Content-Driven Composition; `C-4` Resilience (3 төлөв, бүх theme, 320px-4K, keyboard); `C-5` Evidence Over Claims. |

### 3. Liveliness Toolkit: 3 Dials & 5 Visual Levers
Хоосон "sterile default" руу унахгүйн тулд бүх дизайн нь **1-3 шатлалтай 3 хэмжигдэхүүн** болон **Design Read** мөрийг эхэнд нь зарлана:
- **ENERGY** (1 Calm: Linear/GOV.UK | 2 Balanced: Stripe/Vercel | 3 Bold: Awwwards)
- **RHYTHM** (1 Uniform grid | 2 Intentional breaks | 3 Asymmetric editorial)
- **MOTION** (1 Hover 100ms | 2 Scroll-reveal, `scale-[0.98]` 150-250ms | 3 Parallax/spring)
- **5 Visual Levers**: (1) Дэлгэц бүрд ганц гол цэг (One Focal Point), (2) Хэмжээ/өнгөний шатлал (Hierarchical Contrast), (3) Бүтэц болсон хоосон зай (Whitespace as Structure), (4) Ганц зориуд accent, (5) Таних тэмдэг (Identity Motif).
- **6 Proven Design Archetypes**: Archetype A (Linear/Raycast/Vercel), B (Stripe/Ramp/Mercury), C (Apple HIG/Notion/Arc), D (Datadog/Cloudflare), E (Cosmic Evidence: NiubiGEO/Perplexity/Cursor), F (Spacious Enterprise: Monday.com/Asana).

### 4. Автомат шалгалт ба Delivery Gate
- Код болон UI-г хүлээлгэн өгөхийн өмнө 4 блок бүхий **Sovereign Anti-Slop Delivery Gate Report** (Archetype/Dials, Дүрмийн биелэлт, Click-Through нотолгоо R-35, Эцсийн шийдвэр) бэлтгэнэ.
- Автомат багажууд:

```bash
node "scripts/check-anti-slop.js" --summary
node "scripts/check-anti-slop.js" --strict
python "scripts/contrast-check.py" "#FFFFFF" "#0F172A"
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шинэ UI компонент, вэб хуудас, дизайн систем, маркетингийн эх бичвэр, кодын тайлбар бичих бүрд (`DURING` горим), эсвэл бэлэн төслийн PR/релиз өмнө чанарын аудит хийх үед (`AFTER` горим) заавал хэрэглэнэ.
- **Хэрэглээний зөвлөмж**:
  - Дизайн эхлэхийн өмнө `Reading this as: <page kind> for <audience>, in a <visual language> style, dial <ENERGY/RHYTHM/MOTION>` гэсэн Design Read мөрийг зарлаж, чиглэл тодорхойгүй бол `ENERGY 1 / RHYTHM 1 / MOTION 1` барих.
  - Хэрэв бодит тоо, гэрчилгээ эсвэл лого байхгүй бол зохиохын оронд `[REAL METRIC]`, `[LOGO]` тэмдэглэгээ ашиглах эсвэл тухайн хэсгийг огт оруулахгүй байх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Angular Expert]]
- [[Google Antigravity Platform Guide & Sitemap]]
- [[WCAG 2.2 Accessibility]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\anti-slop\SKILL.md`
