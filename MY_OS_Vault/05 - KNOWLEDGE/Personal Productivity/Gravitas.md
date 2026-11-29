---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (gravitas-native/gravitas)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/productivity
---

# Gravitas

## Гол санаа
`GRAVITAS` нь програм хангамжийн хэрэгжүүлэлт, алдаа засах (debugging), рефакторинг, код хяналт болон шилжилтийн (migration) ажлуудад нарийвчлал ба найдвартай байдлыг бодит нотолгоонд тулгуурлан баталгаажуулдаг, загвараас үл хамаарах (model-agnostic) инженерийн найдвартай байдлын орчин (**Engineering Reliability Runtime**) юм. Үүний хамгийн дээд дүрэм нь: «Юу хийхийг зорьсноо бус, бодитоор юу болсныг тайлагна» бөгөөд хийгдсэн, засагдсан эсвэл шалгагдсан гэх аливаа мэдэгдэл нь тухайн сесс дотор бодитоор ажигласан гаралт дээр үндэслэх ёстой. Хэрэв шалгаагүй бол шалгаагүй гэдгээ шууд илэрхийлж, таамаглалаар баталгаа зохиохгүй байх зарчмыг мөрддөг.

## Дэлгэрэнгүй

### 1. Зургаан үндсэн инвариант (The 6 Invariants)
Машинаар шалгагдах боломжтой хэсгийг runtime нь hook түвшинд албаддаг бол үлдсэн хэсгийг агент өөрөө мөрдөнө:
1. **Өөрчлөхөөс өмнө суурийг баталгаажуулах (Ground before mutating):** Засвар хийхийн өмнө зорилтот файл, түүний тестүүд болон дуудагчдыг (callers) уншина; таамагласан файлын төлөвт тулгуурлан үйлдэл хийхгүй.
2. **Зарласан хүрээнд үлдэх (Stay in declared scope):** `allowed_write_scope`-оос гадуурх бичилтийг хориглоно. Хүрээ буруу байвал тойрч гарах бус гэрээг (contract) шинэчилнэ.
3. **Дуусгал нь нотолгоо шаардана (Completion needs evidence):** Сүүлийн хамааралтай өөрчлөлтийн *дараа* Gravitas-ийн эзэмшлийн баталгаажуулагч (validator) амжилттай давсан үед л шалгуур биелсэнд тооцогдоно. Хуучирсан нотолгоо болон өөрийн үнэлгээ (self-review) тооцогдохгүй.
4. **Амжилтгүй үйлдлийг яг ижлээр бүү давт (Never exact-retry a failure):** Оношилгоо, нөхцөл эсвэл стратегид бодит өөрчлөлт орсны дараа л дахин оролдоно. Runtime нь байт-ижил (byte-identical) давталтыг хаадаг.
5. **Гэрээг хангах (Satisfy the contract):** `contract.json` дахь хүлээн авах шалгуурууд болон шаардлагатай баталгаажуулагчид нь дуусгалыг хянана. Ерөнхий «тест давсан» гэдэг нь хамааралгүй шалгуурыг нөхөхгүй.
6. **Баталгаажуулж чадахгүй зүйлээ хэлэх (Say what you can't verify):** Тодорхойгүй эсвэл шалгах боломжгүй мэдэгдлүүдийг тодорхой тэмдэглэж, зохиомол итгэл төрүүлэхийн оронд итгэлийн түвшинг (confidence) бууруулна.

### 2. Бодлогын бичлэг ба горимууд (Policy Record & Modes)
Олон файл хамарсан эсвэл эрсдэлтэй ажлын өмнө `gravitas decide --signals '{...}'` буюу түүнтэй дүйцэх төлөвлөлтийн бодлогын бичлэгийг (planning-policy record) гаргана:

```json
{
  "planning": "compact",
  "context_depth": "dependency",
  "verification_depth": "impact",
  "delegation": "none",
  "reason_codes": ["multiple-files", "shared-module"]
}
```

- `planning` түвшнүүд: `direct` (энгийн, нэг байршилд), `compact` (хамааралтай өөрчлөлт, дунд зэргийн тодорхойгүй байдал), `deep` (архитектур, аюулгүй байдал, шилжилт, өргөн нөлөөллийн хүрээ / blast radius), `replan` (нотолгоо нь таамаглалыг няцаасан, хүрээ тэлсэн эсвэл давтан алдаа гарсан). Нууц chain-of-thought хадгалахгүй, зөвхөн бичлэгийг хадгална.

| Горим (Mode) | Бичилт (Writes) | Утга (Meaning) |
| :--- | :---: | :--- |
| `answer`, `research`, `plan`, `review`, `security-review` | None | Зөвхөн унших горим. Hook-ууд бичилт болон query бус shell командыг хориглоно (`plan-only` / `review-only` alias-уудыг хүлээн авна). |
| `implement`, `debug` | Scoped | `allowed_write_scope` доторх хэвийн ажил. |
| `migration` | Confirmed | Эвдэх эрсдэлтэй ажил. Хэрэглэгчийн баталгаажуулах цэг (checkpoint) шаардлагатай. |

### 3. Шийдвэрийн бичлэг ба баталгаажуулалтын шатлал (Decision Records & Verification Hierarchy)
Энгийн бус үйлдлийн өмнө `action`, `reason`, `evidence`, `risk`, `allowed_by_contract` талбартай шийдвэрийн бичлэг гаргана. Баталгаажуулалт хийхдээ тайлбар бичвэрээс илүү гүйцэтгэгдэх нотолгоог (executable evidence) дараах эрэмбээр илүүд үзнэ:
1. Нуугдмал детерминист хүлээн авах баталгаажуулагч (Hidden deterministic acceptance validator)
2. Гадаад интеграц / runtime гүйцэтгэл
3. Төслийн тестүүд (Project tests)
4. Хөрвүүлэгч / төрөл шалгагч (Compiler / type checker)
5. Детерминист статик шинжилгээ (Static analysis)
6. Гүйцэтгэгдэх давталтын жишээ (Executable reproducer)
7. Бүтцийн / diff инвариант
8. Бие даасан загварын хяналт (Independent model review)
9. Ижил загварын өөрийн хяналт (Same-model self-review — зөвхөн нэмэлт, хэзээ ч дуусгалын нотолгоо болохгүй)

Баталгаажуулалт бүр яг `VERDICT: PASS` эсвэл `VERDICT: FAIL -- [reason] with failing output` гэж төгсөх ба шатлал нь `targeted -> neighborhood -> regression -> full CI` дарааллаар өснө.

### 4. Хүчин чармайлтын профайл ба төлөөлөл (Effort Profiles & Delegation)
| Профайл (Profile) | Төлөвлөлт (Planning) | Төлөөлөл (Delegation) | Баталгаажуулалт (Verification) |
| :--- | :--- | :--- | :--- |
| `eco` | direct-first | гацаагүй бол үгүй | зөвхөн targeted |
| `balanced` | adaptive (үндсэн) | нөхцөлт | targeted + affected |
| `deep` | deep-first | нөхцөлт шалгагч (verifier) | бүтэн suite + бие даасан шалгалт |

Үндсэн зарчим нь нэг чадварлаг агентаар гүйцэтгэх бөгөөд зөвхөн бодлогын бичлэг шаардсан үед төлөөлүүлнэ: эргэлзээ өндөр read-only хайлтад `investigator`, эрсдэлтэй хэрэгжүүлэлтэд `reviewer`, өргөн хамааралд `impact-auditor`, хатуу аюулгүй байдалд `test-adversary`. Субагентуудад хамгийн бага шаардлагатай контекст болон тодорхой зөвшөөрлийг дамжуулна. Мөн гүн лавлагааны (`references/task-contract.md`, `reasoning.md`, `reconnaissance.md`, `verification.md`, `delegation.md`, `recovery.md`, `model-routing.md`) модулиудыг шаардлагатай үед дуудаж ашиглана.

### 5. Гаралтын стандарт бүтэц (Output Format)
Энгийн бус хариулт бүр гурван хэсэгтэй байна: `## What Changed` (өөрчлөгдсөн файлууд, мөрүүд, зан төлөвийн өөрчлөлт), `## Evidence` (бодит командын гаралт — pass тоо, lint, build үр дүн), `## Why` (гол шийдвэрийн үндэслэл).

## Практикт хэрэглэх нь
- Кодын санд бодит өөрчлөлт оруулдаг бүх инженерийн ажил (шинэ функц бичих, алдаа засах, рефакторинг, код хяналт, шилжилт) дээр суурь горим болгон ашиглана.
- Олон файл эсвэл дундын модульд өөрчлөлт хийхээс өмнө `Policy Record` болон `Decision Record` үүсгэж, өөрчлөлтийн дараа заавал командын бодит гаралтаар `VERDICT: PASS` баталгаажуулсны дараа л дууссанд тооцно.
- Хэрэв зорилтот файл ба тестүүдийг аль хэдийн уншсан, тодорхой хүрээтэй ажил бол илүү зардал гарган `investigator` субагент бүү дууд («Sophistication = knowing when NOT to orchestrate»).

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Personal Productivity]]
- [[Gravitas Highstakes]]
- [[Gravitas Python]]
- [[Gravitas TypeScript]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\gravitas-native\skills\gravitas\SKILL.md`
