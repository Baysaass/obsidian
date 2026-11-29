---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/legacy-code-translator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Legacy Code Translator

## Гол санаа
**Legacy Code Translator** аргачлал нь бизнесийн чухал, том хэмжээний хуучин кодын сангууд (PHP 5/7, Python 2, jQuery, React Class Components, AngularJS)-ийг үйл ажиллагааг зогсоохгүйгээр (**zero downtime**) орчин үеийн 2026 оны стек (Next.js 16, TypeScript 5.8+, Bun, Rust, Go) руу эрсдэлгүй шилжүүлэх системтэй инженерчлэл юм. Энэ нь **Strangler Fig** хэв маяг, **Golden Master Characterization Tests**, болон **Shadow Execution Harnesses** дээр суурилж, хуучин системийн бүх далд зан төлөвийг 100% ижил байдлаар баталгаажуулсны дараа л урсгалыг шилжүүлдэг.

## Дэлгэрэнгүй

### 1. Шилжилтийн Стратегийн Матриц (Modernization Strategy Matrix)

| Хуучин эх сурвалж (Legacy) | Зорилтот 2026 стек | Strangler Seam / Proxy | Хадгалах ёстой нарийн захын тохиолдол |
| :--- | :--- | :--- | :--- |
| **PHP 5/7 Spaghetti / Хуучин MVC** | **TypeScript (Hono / Next.js) эсвэл Go** | Reverse Proxy замаар салгаж чиглүүлэх (`/api/v2/*` → шинэ) | Төлбөр тооцоон дахь PHP-ийн float/string далд хөрвүүлэлт ба `round()` half-up үйлдэл |
| **Python 2 / Төрөлгүй Monolith** | **Python 3.13+ (FastAPI + Pydantic v2) эсвэл Rust** | Message Queue хэрэглэгчийн shadow fork | Бүхэл тоон хуваалт (`/` ба `//` ялгаа) ба цагийн бүсгүй (timezone-naive) timestamp |
| **jQuery / React 15 Class Components** | **React 19 RSC + Tailwind v4** | Micro-Frontend Island эсвэл хуудас түвшний шилжилт | URL query параметрийн төлөв ба гарын (keyboard) tab-order дараалал |

### 2. Хатуу Хамгаалалтын Дүрмүүд (Hard Guardrails)
- **Non-Destructive Side-by-Side Invariant**: Хуучин файлыг хэзээ ч газар дээр нь дарж бичих буюу эрт устгахгүй (`order-calc.legacy.php` → `order-calc.service.ts`). Эх хувилбарыг харьцуулалт ба буцаалтын (rollback) үнэн эх сурвалж болгон зэрэгцүүлэн хадгална.
- **Golden Master Characterization Gate**: Ямар ч функцийг шилжүүлэхээс өмнө бодит ертөнцийн **хамгийн багадаа 50** оролт/гаралтын жишээ (`GoldenFixture`) цуглуулж, 100% таарч буйг шалгана.
- **Shadow Execution Canary Parity**: Бодит урсгал дээр хуучин ба шинэ функцийг зэрэг ажиллуулж (`executeWithShadowTesting`), **$\ge 1,000$ удаагийн shadow гүйцэтгэл дээр 0 зөрүү** гарсны дараа л үндсэн урсгалыг шилжүүлнэ (харьцуулалтын саатал $\le 15\text{ms}$ байх NFR).
- **Token Slicing Boundary ($\le 400$ мөр/ээлж)**: Том монолит файлыг AST функцийн хилээр хувааж, орчуулгын ээлж бүрт 400 мөрөөс хэтрүүлэхгүй байснаар `// TODO` эсвэл дутуу тайралт (`truncation slop`) гарахаас сэргийлнэ.
- **Archetype Re-Authoring (Stardust Pattern)**: 500+ хуучин template-ийг нэг бүрчлэн хуулахын оронд төрлөөр нь ангилан (Catalog, Detail, Dashboard, Form) эхлээд **архетип загварыг** React 19 / TypeScript дээр цэврээр дахин бүтээж, функциональ болон dual-probe (пиксель + бүтцийн үүрэг) шалгалт давсны дараа адилхан хуудсууд руу variant хэлбэрээр түгээнэ.

### 3. Гол Инженерийн Загварууд (TypeScript)
- **Shadow Testing Harness (`executeWithShadowTesting`)**: Хуучин (`legacyFn`) ба шинэ (`modernFn`) функцийг `Promise.all`-аар зэрэг дуудаж, `JSON.stringify` үр дүн болон `latencyDeltaMs`-ийг бүртгэж, ямар ч тохиолдолд хэрэглэгчид зөвхөн баталгаатай `legacy.res`-ийг буцаана.
- **Strangler Fig Canary Proxy (`resolveStranglerTargetOrigin`)**: Tenant-ийн hash bucket (`% 100`)-аар `modernRolloutPercent`-д тулгуурлан хуучин эсвэл шинэ origin руу урсгалыг аажмаар чиглүүлнэ.
- **Idempotent Dual-Write Adapter (`executeDualWriteMutation`)**: Эхлээд анхдагч хуучин өгөгдлийн санд бичиж, дараа нь шинэ санд алдааг барих хамгаалалттайгаар зэрэг бичнэ.

### 4. Продакшн Баталгаажуулалтын Шалгах Хуудас
- [ ] **Golden Master**: Код бичихээс өмнө 50+ бодит оролт/гаралтын fixture бичигдсэн.
- [ ] **Side-by-Side**: Хуучин файлууд хэвээр хадгалагдаж, шинэ модуль зэрэгцэн баригдсан.
- [ ] **Token Slicing**: Бүх орчуулга $\le 400$ мөрөөр хуваагдаж, ямар ч `// TODO` үлдээгүй.
- [ ] **Shadow Parity Gate**: 1,000+ shadow гүйцэтгэлд 0 зөрүү батлагдсан.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Хуучирсан PHP, Python 2, jQuery, эсвэл хуучин React/AngularJS системийг үйл ажиллагааг тасалдуулахгүйгээр орчин үеийн TypeScript, Next.js, Go, Rust стек рүү шилжүүлэх үед ашиглана.
- **Хэрэгжүүлэх дараалал:** Эхлээд AST шинжилгээгээр модулийн хамаарлыг тодорхойлж, 50+ Golden Master fixture бичнэ. Дараа нь хуучин файлыг устгалгүйгээр 400 мөрөөс хэтрэхгүй хэсгээр зэрэгцээ орчуулан, Shadow Harness болон Strangler Canary Proxy-оор 1,000+ бодит урсгал дээр 0 зөрүү баталгаажуулсны дараа л traffic cutover хийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Living Codebase AST Graph]]
- [[Autonomous TDD & Regression Testing]]
- [[Clean Code & Scalability]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\legacy-code-translator\SKILL.md`
