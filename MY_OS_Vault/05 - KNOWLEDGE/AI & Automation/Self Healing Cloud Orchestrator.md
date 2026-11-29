---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/self-healing-cloud-orchestrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Self Healing Cloud Orchestrator

## Гол санаа
`self-healing-cloud-orchestrator` нь код бичих үе шат болон үүлэн орчны ашиглалтын (CloudOps) хоорондох зайг холбож, продакшн болон staging орчны телеметрийг тасралтгүй хянан алдааг автоматаар засварлах (Code-to-Cloud Auto Remediation) систем юм. Системд саатал, OOM, Null Pointer эсвэл unhandled rejection гарах үед уг агент нь Sentry, Datadog, Axiom, Vercel, CloudWatch-аас stack trace-ийг татаж, AST-ээр яг аль файлын хэддүгээр мөрөнд алдаа гарсныг тодорхойлон, тусгаарлагдсан салбар дээр hotfix бичиж локал тестээр 100% баталгаажуулсны дараа автоматаар байршуулдаг. Хязгаарлагдмал оролдлого ($N \le 3$) ба шуурхай canary rollback хамгаалалт нь автомат засвар системд шинэ эвдрэл үүсгэх эрсдэлийг хаадаг.

## Дэлгэрэнгүй

### 1. Хяналтын горим ба идэвхжүүлэх нөхцөл (Trigger Conditions)
- Phase 8 буюу deploy хийсний дараа байнгын background daemon эсвэл webhook хүлээн авагч хэлбэрээр ажиллана (`proactive-background-watcher`-тай хамтран).
- HTTP `5xx` хариу эсвэл баригдаагүй алдааны (uncaught exception) хувь `> 1%` болон огцом өсөх үед.
- Health-check ноцтой уналт эсвэл контейнер оркестратороос санах ойн алдагдал (memory leak), `crash-loop backoff` мэдэгдсэн үед.

### 2. Хатуу хамгаалалтын дүрэм ба NFR (Hard Guardrails & Invariants)
1. **Тусгаарлагдсан Hotfix салбар (Isolated Branch)**: Автомат засвар хэзээ ч `main` эсвэл продакшн салбар руу шууд commit хийхгүй; зөвхөн `hotfix/auto-*` салбар эсвэл түр worktree дээр хийнэ.
2. **Түлхэлтийн өмнөх локал регрессийн тест (Pre-Push Gate)**: Hotfix push хийхийн өмнө `npm test`, Vitest, эсвэл Playwright тестүүд локал орчинд 100% амжилттай давсан байх ёстой; унавал шууд зогсоно.
3. **Хязгаарлагдмал давталт ба автомат Rollback**: Нэг ослын засварын оролдлого $N \le 3$ удаагаар хязгаарлагдана. 3 дахь оролдлого бүтэлгүйтвэл эцэс төгсгөлгүй давтахын оронд өмнөх баталгаатай commit SHA руу шууд canary rollback хийнэ.
4. **Аудит ба мэдээллийн сангийн хамгаалалт**: Бүх үйлдлийг криптограф баталгаажсан incident ID, root-cause trace, diff хураангуй хамт `INCIDENTS.md` болон телеметрид бүртгэнэ. Продакшн DB схем дээр автоматаар migration хийхийг хатуу хориглоно (Human-in-the-Loop заавал шаардана).
5. **NFR зорилтууд**: MTTR `< 120 seconds`, хуурамч эерэг deploy `0%`, canary rollback хоцрогдол `< 30 seconds`.

### 3. Автомат засварын протокол (Core Operating Protocol)

```text
Telemetry Alert (Sentry / Datadog)
       │
       ▼
1. Triage & Deduplication ──► Stack Trace & Commit SHA ялгах
       │
       ▼
2. AST Symbol Mapping ─────► Эх код доторх яг файл, мөрийг олох
       │
       ▼
3. Autonomous Patching ────► Null-Safe / Error Boundary засвар бичих
       │
       ▼
4. Test Verification ──────► Vitest / Playwright ажиллуулах (autonomous-tdd-debugger)
       │
       ├─► PASS ──► `hotfix/auto-*` branch push хийх & CI/CD deploy эхлүүлэх
       └─► FAIL ──► Дахин оролдох (Макс 3 удаа) эсвэл Canary Rollback хийх
```

### 4. Програмчлалын гол логик ба Token хэмнэлт
- `extractApplicationFrame(stackTrace)` функцээр `node_modules` болон `internal/` мөрүүдийг шүүж хаяснаар (runtime/vendor frames stripping) LLM-д дамжуулах контекстыг цэвэрлэж, KV-cache prefix хадгална.
- Олдсон файл, мөр дээр засвар хийсний дараа `git checkout -b hotfix/auto-<id>` үүсгэж, `npm test` (timeout 60s) ажиллуулна. Амжилттай бол `fix(auto-heal): ...` мессежээр commit хийж push хийнэ; унавал `git checkout main` болон `git branch -D` хийж буцаана.

### 5. Хамтран ажиллах ур чадварууд
- **Лог ба телеметри**: `logging-error-tracking-expert` (Pino, Winston, Sentry), `data-telemetry-expert` (OpenTelemetry).
- **Тест ба CI/CD**: `autonomous-tdd-debugger`, `property-mutation-testing-expert`, `ci-cd-devops-architect`, `cloud-hosting-expert`, `kubernetes-gitops-platform-expert`.
- **Загварын шатлал**: `Gemini 4 Carbon/Neon/Hydrogen/Argon` (fallback `Gemini 3.8 Flash`), `Claude Sonnet 5.5 High`, `Grok 4.7 High Fast`; шалгалт `vibes skill exec self-healing-cloud-orchestrator <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- Системийг продакшнд гаргасны дараа (Phase 8) шөнийн цагаар эсвэл ачаалалтай үед гардаг гэнэтийн `TypeError` / null-pointer алдааг MTTR < 2 минутад автоматаар засах урсгал угсрахад ашиглана.
- Stack trace шинжлэх агентыг кодлохдоо `node_modules` болон системийн дотоод фреймүүдийг заавал шүүж хаях, мөн `main` салбар руу шууд бичихгүй зөвхөн тестээр баталгаажсан `hotfix/auto-*` салбар ашиглах дүрмийг хэрэгжүүлнэ.
- Мэдээллийн сангийн схем эсвэл миграцитай холбоотой алдааг автомат засвараас тусгаарлаж хүний баталгаажуулалт руу шилжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Autonomous TDD Debugger]]
- [[Proactive Background Watcher]]
- [[Logging Error Tracking Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\self-healing-cloud-orchestrator\SKILL.md`
