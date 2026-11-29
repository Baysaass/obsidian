---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/durable-agent-execution-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Durable Agent Execution Expert

## Гол санаа
Энгийн HTTP хүсэлтүүд нь LLM цикл 5 минут үргэлжлэх, rate-limit мөргөх, эсвэл хүний зөвшөөрлийг (HITL) 48 цаг хүлээх үед тасардаг. **Durable Execution Engines** (**Temporal.io**, **Restate**, **Cloudflare Workflows**, **LangGraph Checkpointer**) нь LLM-ийн дуудлага болон tool-ийн үр дүн бүрийг **execution journal**-д бичиж хадгалснаар worker container 10 алхмын 9 дээр унасан ч давхар токен төлөлгүй, гадаад үйлдлийг дахин гүйцэтгэлгүйгээр шууд 9-р алхмаас сэргээн үргэлжлүүлдэг. Энэ нь олон цаг, өдрөөр ажилладаг, гэмтэлд тэсвэртэй (crash-resilient) AI агентуудын үйлдвэрлэлийн суурь архитектур юм.

## Дэлгэрэнгүй

### 1. Durable Execution Engine сонголтын матриц

| Хөдөлгүүр (Engine) | Ажиллах загвар (Runtime Model) | Төлөв хадгалах сан (State Storage) | Хамгийн тохиромжтой хэрэглээ |
| :--- | :--- | :--- | :--- |
| **Temporal.io** | Long-polling workers (Node/Go/Python/Rust) | Postgres / Cassandra | Нарийн төвөгтэй enterprise saga, олон өдрийн агент цикл |
| **Restate** | Push/RPC Durable Invocations (TS/Rust/Go) | Суурилагдсан RocksDB / Raft log | Бага хоцрогдолтой microservice, durable idempotency & virtual objects |
| **Cloudflare Workflows** | Serverless Edge (`WorkflowEntrypoint`) | Cloudflare Durable Storage | Дэд бүтэцгүй edge агент, `step.do()` & `step.sleep()` |
| **LangGraph Checkpointer** | Graph State Snapshots | Postgres (`PostgresSaver`) | Харилцан ярианы time-travel, state branching, thread сэргээлт |

### 2. Хатуу хязгаарлалтууд (Hard Guardrails & Invariants)
- **Детерминист бус үйлдлийг Journaled Step-д боох**: Workflow orchestrator-ийн их бие дотор LLM API, `fetch()`, `Date.now()`, `Math.random()`, `crypto.randomUUID()` зэргийг хэзээ ч шууд дуудахгүй; заавал `step.do()`, Restate `ctx.run()`, эсвэл Temporal Activity дотор бооно.
- **Алхмын Idempotency Key**: Гадаад өгөгдөл өөрчлөх tool дуудлага бүрд `${workflowId}:${stepName}` утгыг `Idempotency-Key` header болгон дамжуулж, retry хийхэд давхар цэнэглэлт/бичилт үүсэхээс хамгаална.
- **Zero-Compute HITL дохиолол**: Хүний зөвшөөрөл хүлээхдээ `setInterval` эсвэл polling хийхгүй; `step.waitForEvent(..., { timeout: '72 hours' })`, Restate `ctx.awakeable()`, эсвэл Temporal Signals (`PAUSE`, `RESUME`, `INJECT_CORRECTION`, `ABORT`) + `condition()` ашиглан серверийн нөөц барихгүйгээр түр зогсооно.
- **Журналын хэмжээний хязгаар (`< 512 KB`)**: Том PDF, дэлгэцийн зураг, эсвэл embedding-ийг S3/R2-д хадгалж, workflow journal дотор зөвхөн URI + SHA-256 digest дамжуулна.
- **Алдааны ангилал ба Retry**: Түр зуурын `429`/`503` LLM алдаанд exponential backoff тохируулж, схем баталгаажуулалт (`400`) болон эрхийн (`401`/`403`) алдааг дахин оролдохгүй (`ApplicationFailure.nonRetryable`) болгоно.
- **Төсөв ба давталтын Circuit Breaker**: Хязгааргүй агент циклээс сэргийлж durable state дотор `maxSteps` (`maxIterations`) болон `maxBudgetMicrosUsd` таазыг шалгана (`recordDurableStepCost`).

### 3. Хэрэгжүүлэлтийн үндсэн загварууд
- **Cloudflare Workflows (`step.do` & `step.waitForEvent`)**: Төлөвлөлт (`generate-research-plan`) болон нийлэгжүүлэлтийг (`synthesize-findings`) exponential retry-тай `step.do()` алхамд бичиж, `requireHumanSignoff` үед `step.waitForEvent` ашиглан 72 цагийн timeout-тай хүлээнэ.
- **Temporal.io AI Agent Saga**: Операторын дохиогоор (`handleSignal`) агентыг түр зогсоох, заавар нэмж оруулах (`INJECT_CORRECTION`), эсвэл зогсоох (`ABORT`) боломжтой урт хугацааны давталт.
- **Restate Virtual Object + Awakeable**: Жишээ нь төлбөрийн эрсдэлийн оноо (`score-fraud-risk`) $\ge 50$ бол `ctx.awakeable()` үүсгэж хүний криптограф зөвшөөрлийг хүлээсний дараа `execute-ledger-transfer` гүйцэтгэнэ.
- **Idempotent Step Checkpoint Executor**: `StepJournalStore` ашиглан `getStepOutput(workflowId, stepKey)` нь өмнө нь хадгалагдсан бол кэшээс буцааж, үгүй бол гүйцэтгээд хадгална (`runDurableStep`).

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Олон минут, цаг, өдрөөр үргэлжилдэг код бичих, судалгаа хийх, эсвэл FinTech тулгалтын агент бүтээх; Human-in-the-Loop (HITL) баталгаажуулалтын шат оруулах; worker дахин асах үед давхар LLM токен зарцуулахаас сэргийлэх үед.
- **Шалгах жагсаалт**:
  1. Workflow код дотор шууд `Date.now()` эсвэл `fetch()` бичигдсэн эсэхийг шалгаж бүгдийг `step.do()` / Activity руу шилжүүлнэ.
  2. HITL хүлээлт бүр дээр хугацаа дуусах (`timeout`) нөөц хувилбар тохируулна.
  3. Том хоёртын өгөгдлийг (binary artifacts) R2/S3 руу гаргаж, журналд `< 512 KB` хязгаарыг мөрдөнө.
  4. Алхам бүрд `maxSteps` болон `maxBudgetMicrosUsd` таслуур холбоно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[05 - KNOWLEDGE/Software Engineering/Domain Driven Design Expert]]
- [[05 - KNOWLEDGE/Software Engineering/Double Entry Ledger Fintech Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\durable-agent-execution-expert\SKILL.md`
