---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/proactive-background-watcher)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/productivity
---

# Proactive Background Watcher

## Гол санаа
Стандарт LLM чат сессүүд нь хэрэглэгч дараагийн хүсэлт илгээх хүртэл идэвхгүй хүлээдэг реактив (reactive) бүтэцтэй байдаг. **Proactive Background Watcher (Sentinel Daemon Protocol)** нь орчны уугуул `schedule` хэрэгслийг (нэг удаагийн таймер болон давтагдах cron хуваарь) ашиглан урт хугацааны build, өгөгдлийн сангийн миграци, серверийн лог, эсвэл эрүүл мэндийн endpoint-ийг CPU үрэлгүйгээр бие даан хянах чадварыг олгодог. Ажил дуусах эсвэл SLO гажуудал илрэх мөчид систем автоматаар сэрж (reactive wakeup), хүний оролцоогүйгээр оношлох, мэдэгдэх, засварлах арга хэмжээг авдаг.

## Дэлгэрэнгүй

### 1. Хяналтын горим сонгох матриц (Proactive Watcher Mode Selection Matrix)

| Горим (Watcher Mode) | `schedule` параметр | Цуцлах нөхцөл (Cancellation Trigger) | Тохиромжтой хэрэглээ |
| :--- | :--- | :--- | :--- |
| **Task Completion Watchdog** | `DurationSeconds: 180` + `TimerCondition: "<taskId>"` | Арын даалгавар дууссан тэр мөчид эрт цуцлагдана | Урт хугацааны DB миграци, Docker build, E2E тест багц |
| **Bounded Canary Poll** | `CronExpression: "*/5 * * * *"` + `MaxIterations: 6` | 30 минутын дараа (6 шалгалт) автоматаар зогсоно | Deploy хийсний дараах canary алдааны хувийг ажиглах |
| **Standing Sentinel Daemon** | `CronExpression: "*/15 * * * *"` + `IsDaemon: true` | `manage_task` ашиглан шууд устгах хүртэл сесс хооронд үргэлжилнэ | SSL, queue depth эсвэл API SLO-ийн тасралтгүй хяналт |

### 2. Хатуу хамгаалалтын инвариант ба NFR шаардлагууд
1. **Never Sleep in Shell Invariant**: Shell дотор саатуулах `sleep` команд (жишээ нь `sleep 30` эсвэл `Start-Sleep -Seconds 30`) ХЭЗЭЭ Ч ашиглахгүй. Бүх хүлээлтийг зөвхөн `schedule` хэрэгсэл эсвэл non-blocking webhook-оор зохицуулна.
2. **Bounded Iteration / TTL Cap**: Давтагдах cron хуваарь бүр тодорхой `MaxIterations` хязгаар эсвэл зогсоох нөхцөлтэй байна (`IsDaemon: true` болгож `CHECKPOINT.md` дээр бүртгэснээс бусад тохиолдолд).
3. **Reactive Wakeup & Anti-Polling Invariant**: `manage_task` болон логийг тасралтгүй давталтаар (tight loop) бүү шалга. Хуваарь үүсгэсний дараа тухайн turn-ийг шууд дуусгаж, таймер эсвэл даалгаврын дохио ирэхэд reactive wakeup-аар сэргэхийг зөвшөөр.
4. **Jittered Scheduling & Rate Limit Backoff**: Гуравдагч талын API эсвэл health endpoint шалгахдаа thundering herd болон өөртөө DoS үүсгэхгүйн тулд санамсаргүй jitter болон exponential backoff ашиглана.
5. **Гүйцэтгэлийн NFR**:
   - **Zero Blocking CPU Cycles**: Хүлээлтийн үед CPU зарцуулалт тэг (strictly event-driven / timer-driven).
   - **Wake-up Dispatch Latency**: Сэрээх дохио ирснээс хойш $< 500\text{ ms}$ хугацаанд хариу үйлдэл эхлэх.
   - **Task Garbage Collection**: Дууссан нэг удаагийн хуваарь болон зогсоосон daemon-уудыг `manage_task` (`Action: "kill"`) командаар 100% цэвэрлэх.
   - **KV-Cache Prefix Preservation**: Давталт хооронд prompt cache ашиглалтыг дээд зэрэгт байлгахын тулд cron `Prompt` текстийг байт бүрээр нь ижил (byte-identical) хадгалах.

### 3. Хэрэгсэл дуудах бүтэц ба детерминистик SLO шалгагч

**Pattern A: Нэг удаагийн асинхрон даалгавар хянагч**
```json
{
  "DurationSeconds": 180,
  "Prompt": "Audit background migration task-42. Verify exit code and schema integrity.",
  "TimerCondition": "task-42"
}
```

**Pattern B: Давтагдах Canary эрүүл мэндийн хянагч**
```json
{
  "CronExpression": "*/10 * * * *",
  "MaxIterations": 6,
  "IsDaemon": true,
  "Prompt": "Poll /api/health and report error budget violations > 0.5% in HEALTH_LOG.md"
}
```

**Детерминистик SLO Probe (`src/sentinel/slo-health-probe.ts`)**: Cron-оор сэрэх үед зөвхөн SLO босго зөрчигдсөн үед л тэгээс ялгаатай код буцаах TypeScript шалгагч скрипт ажиллуулж, `AbortSignal.timeout` ашиглан `latencyMs`, `statusCode`, `errorRatePct` үзүүлэлтүүдийг үнэлнэ.

### 4. Интеграци ба CLI/MCP удирдлага
- **Уялдах ур чадварууд**: `zero-to-prod-orchestrator`, `session-memory-manager`, `cron-scheduler-expert`, `parallel-tool-orchestrator`, `self-healing-cloud-orchestrator`, `logging-error-tracking-expert`, `ci-cd-devops-architect`, `cloud-hosting-expert`.
- **CLI / MCP**: `vibes skill exec proactive-background-watcher <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Docker build, CI/CD pipeline, урт хугацааны өгөгдлийн сангийн миграци, эсвэл E2E тест гүйцэтгэлийг ард нь үлдээж дуусахыг нь хянах үед.
  - Шинэ хувилбар deploy хийсний дараах эхний 30–60 минутад canary орчны `/api/health` болон алдааны хувийг тогтмол давтамжтай шалгах үед.
  - SSL сертификат, дарааллын гүн (queue depth) болон API SLO-г тасралтгүй хянах үед.
- **Хэрэгжүүлэх дүрэм**: Хүлээлт хэрэгтэй бол shell `sleep` бичихгүйгээр `schedule` дуудаад ээлжээ дуусга; ажил дууссаны дараа үлдэгдэл schedule-ийг `manage_task`-аар цэвэрлэхээ бүү март.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Personal Productivity]]
- [[Cron Scheduler]]
- [[Self-Healing Cloud Orchestrator]]
- [[Session Memory Manager]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\proactive-background-watcher\SKILL.md`
