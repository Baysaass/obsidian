---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/rea-ci-tests-audit)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# REA CI & Test Suite Auditing

## Гол санаа
REA-ийн CI болон тестийн багцыг шалгах (audit) ажил нь аль шалгалтууд жинхэнэ регрессийг илрүүлж чадаж байгааг, мөн аль илүүдэл зардлыг хамгаалалтын чадвараа алдахгүйгээр хасаж болохыг нотолгоонд суурилан тогтооход чиглэнэ. Хуурамч ногоон (suspicious green) тестүүд эсвэл зөвхөн статикаар дуурайсан (mock) өгөгдөлд найдан жинхэнэ хөдөлгүүрийн хамралтаар баталгаа гаргах нь системийн чанарыг хуурмаг болгодог. Аудитын үр дүн нь баталгаажсан засвар, нотолгоотой зөвлөмж, эсвэл цааш өөрчлөхгүйгээр зогсоох тодорхой шийдвэр байж болно.

## Дэлгэрэнгүй

### Үндсэн хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Pin Baseline Revision & Isolated Worktree**: CI аудит эхлүүлэхийн өмнө яг тэр git commit SHA, toolchain хувилбар, командын аргументуудыг тэмдэглэж авна; өөр даалгаврын ажлын хавтсыг хэзээ ч өөрчлөхгүй (тусдаа worktree ашиглана). Аудитын тэмдэглэл ба түүхий үр дүнг git-д бүртгэлтэй модноос гадна `/tmp` хавтсанд хадгална.
2. **Perturbation Proof for Suspicious Green Tests**: Сэжигтэйгээр байнга амжилттай гардаг тестийн gate нь бодит регрессийг барьж чадаж байгаа эсэхийг тусгаарласан хуулбар дээр зорилтот зан төлөвийг зориудаар эвдэн (perturbation) шалгаж, хүлээгдэж буй шалтгаанаар унаж байгааг батална (туршилтын дараа өөрчлөлтийг буцаана).
3. **Separate Fake-Producer Mocks from Real-Engine Coverage**: Зөвхөн статик mock fixture дээр үндэслэн `Ghidra`, `LLDB`, эсвэл `browser` provider-ийг шалгасан гэж мэдэгдэхийг хориглоно; заагийн mock (boundary mock) болон бодит хөдөлгүүрийн (real-engine) урсгалыг тусад нь бүртгэнэ.
4. **Zero Blanket Retries or Timeout Inflation**: Тогтворгүй (flaky) тест эсвэл эвдэрсэн assertion-ийг нуухын тулд нөхцөлгүй давталт (retry loop) нэмэх, хэмжилтгүйгээр timeout өсгөх, эсвэл унаж буй тестийг устгахыг хатуу хориглоно.
5. **Verify Required Discovery & Negative Paths**: Шаардлагатай тестийн файл эсвэл тайлангийн артефакт алга болсон тохиолдолд тестийн discovery чанга дуугаар алдаа зааж унадаг байх ёстой бөгөөд эвдэрхий оролт (malformed input) татгалзах fixture-үүдийг хадгална.
6. **Compare Equivalent Completed Workloads**: CI хурдассан гэж зөвхөн ижил хэмжээний гүйцэтгэсэн тестийн хамралтыг харьцуулж, setup, build, execution цагийг тусад нь ялгаж хэмжсэн үед л мэдэгдэнэ.

### Чанарын хязгаарууд (NFRs)
- **Flakiness түвшин**: CI матрицын гүйлтүүдэд хуурамч/тогтворгүй уналтын хувь $\le 0.01\%$.
- **Регресс илрүүлэлт**: Pull request merge хийхээс өмнө зориудаар эвдсэн зан төлөвийн регрессийг илрүүлэх хувь $100\%$.
- **Орон нутгийн аудитын зардал**: Шаардлагагүй бүтэн дахин build хийхгүйгээр локал аудит илрүүлэлтийн нэмэлт хугацаа $< 60\text{ seconds}$.

### Аудитын хоёр үндсэн шат
1. **Гүйцэтгэсэн суурь төлөвийг тогтоох (Establish the executed baseline)**:
   - Workflow trigger, өөрчлөгдсөн замын сонголт, job-уудын хамаарал, reusable actions, package scripts, test discovery, artifact producers болон report gates-ийг бодитоор ажиллах команд хүртэл нь мөрдөнө.
   - Import graph-д харагддаггүй скрипт, үүсгэсэн өгөгдөл, runtime бүртгэл, subprocess заагийг орхихгүй.
   - Эерэг ба сөрөг сонголтын замыг шалгана: шаардлагатай тест тохиргоо бүрд нэг удаа олдох ёстой, дутуу тест эсвэл дутуу тайлан хэзээ ч ногоон гарах ёсгүй.
2. **Алдаа эсвэл хамгаалалтыг нотлох (Prove the failure or protection)**:
   - **Drift**: Fixture-үүдийг одоогийн admission шаардлага, протоколын хариу, гэрээ (contract), багажийн хувилбар болон жинхэнэ public entrypoint-той харьцуулна.
   - **Suspicious green test**: Тусгаарласан хуулбар дээр зан төлөвийг өөрчилж, mock-оо зүгээр давтсан, орхигдсон код import хийсэн эсвэл subprocess алдааг нуусан эсэхийг батална.
   - **Pruning / shared setup**: Илүү хурдан болгох нэрээр malformed input, cancellation, cleanup failure, permissions, capacity, concurrency тохиолдлуудыг хасах нь сайжруулалт биш.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: CI pipeline удааширсан, зарим тест сэжигтэйгээр үргэлж давж байгаа, provider-ийн жинхэнэ хамралт эргэлзээтэй үед, эсвэл тестийн багцыг цэгцэлж хурдасгахын өмнө.
- **Хэрэгжүүлэх зөвлөмж**:
  - Эхлээд `AGENTS.md`, `docs/testing.md`, `CONTRIBUTING.md` дахь одоогийн команд ба toolchain-ийг шалга (хуучин санамжаар ажиллахгүй).
  - Баримт бичгийн засвар бүрийн дараа бүтэн suite-ийг дахин build хийж ажиллуулахаас зайлсхий; зөвхөн өргөн CI оношилгоонд бүтэн suite-ийг нөөцөл.
  - Mock ба real-engine lane-ийг тусдаа тайлагнаж, илрүүлсэн сул талыг анхны producer болон хэрэглэгч давхарга дээр нь засна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[REA Provider & Analysis Performance Optimization]]
- [[REA Investigation Tool & Evidence Contract Design]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\rea-ci-tests-audit\SKILL.md`
