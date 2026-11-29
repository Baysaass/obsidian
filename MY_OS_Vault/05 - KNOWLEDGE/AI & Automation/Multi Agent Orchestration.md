---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/multi-agent-orchestration)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Multi Agent Orchestration

## Гол санаа
`Multi Agent Orchestration` нь олон төрөлжсөн AI агентууд хамтран ажиллах, бие биеэ шалгах, төлөв хадгалсан (stateful) цогц ажлын урсгал бүхий production түвшний олон агентын системийг зохион бүтээх арга зүй юм. Хязгааргүй бие даасан давталтын (unbounded autonomous loops) оронд тодорхой **Workflow загварууд**, төлөвт граф хөдөлгүүр (LangGraph, OpenAI Agents SDK, Google ADK, Mastra.ai) болон хүний оролцооны цэгийг (HITL) ашигласнаар найдвартай байдал, урьдчилан таамаглагдах чадварыг хангадаг.

## Дэлгэрэнгүй

### Anthropic 2026 үндсэн 5 агентын загвар (Core Agentic Design Patterns)

1. **Prompt Chaining**: `[Input] -> [LLM Step 1] -> [Gate/Validator] -> [LLM Step 2] -> [Output]` — дараалсан алхам бүрийн хооронд шалгах хаалгатай урсгал.
2. **Routing**: `[Input] -> [Classifier/Router]` оролтыг ангилаад тохирох `[Specialist Agent A / B / C]` руу чиглүүлэх.
3. **Parallelization (Sectioning & Voting)**: Бие даасан даалгавруудыг олон subagent дээр зэрэг гүйцэтгэж `[Aggregator / Synthesizer]` дээр нэгтгэх.
4. **Orchestrator-Workers (Dynamic Decomposition)**: Төв `[Orchestrator]` даалгаврыг динамикаар задалж, тус бүрд нь жижиг фокус контекст өгсөн `[Worker]`-ууд руу хуваарилаад үр дүнг нэгтгэх.
5. **Evaluator-Optimizer Loop (Zero-Tolerance Quality Gate)**: `[Generator Agent]` гаралт үүсгэж, `[Evaluator / Auditor]` шаардлага хангахгүй бол буцааж засуулах эргэх холбоотой чанарын давталт.

### Дотоод Swarm топологи ба гадаад Framework-уудтай холбох нь
- **Fan-Out / Fan-In**: LangGraph-ийн зэрэгцээ node ба reducer функцүүд, эсвэл Google ADK sub-agent массивуудаар хэрэгжинэ.
- **Pipeline Saga**: OpenAI Agents SDK-ийн дараалсан handoff эсвэл Mastra.ai-ийн дараалсан гинжээр (sequential chains) хэрэгжинэ.
- **Critic-Validator Loop**: LangGraph-ийн нөхцөлт ирмэгээр (conditional edges) үүсгэгч node руу буцаан чиглүүлэх замаар хэрэгжинэ.

### Агентын Framework харьцуулалт (2026)

| Framework | Хэл | Хамгийн тохиромжтой хэрэглээ | Гол ялгарах давуу тал |
|---|---|---|---|
| **LangGraph (v0.3+)** | Python / TypeScript | Нарийн төлөвт урсгал ба графууд | Граф суурьтай, persistent checkpointers, time-travel debugging |
| **OpenAI Agents SDK** | Python | GPT-5.6 Sol / o4 цувралын native агентууд | Бэлэн agent handoffs, tracing, tripwire guardrails |
| **Google ADK** | Python | Gemini-д суурилсан swarm | Native Vertex AI, multi-agent streaming, search grounding |
| **Mastra.ai** | TypeScript | TS-төвтэй вэб апп ба microservices | Суурилуулсан memory, evals, RAG, native MCP дэмжлэг |
| **CrewAI** | Python | Дүрд тоглосон бизнесийн баг ба урсгал | Event-driven Flows, шаталсан удирдлага, олон шатлалт санах ой |

### Хамгаалалтын дүрэм ба Инвариантууд (Guardrails & Sovereign Invariants)
- **Хязгаарлагдмал дахин оролдлого (`retries <= 2`)**: Subagent-ийн алдааны давталт дараалан 2 удаагаас хэтрэхгүй. Сэргэхгүй бол graceful degradation хийх, өөр мэргэшсэн skill рүү шилжүүлэх, эсвэл хүний хяналт руу илгээнэ.
- **Тусгаарлагдсан контекст зүсэлт (Isolated Task Context Slicing)**: Subagent-д бүтэн ярианы түүхийг хэзээ ч дамжуулахгүй; зөвхөн шаардлагатай гэрээний хэсгийг (`CONTEXT_MAP.md` slice `< 250` токен) өгнө.
- **HITL Checkpoints**: Код ажиллуулах, өгөгдлийн сангийн миграци хийх, санхүүгийн гүйлгээ зэрэг өндөр эрсдэлтэй үйлдэлд заавал хүний зөвшөөрөл хүлээх түр зогсолт тавина.
- **NFR ба Anti-Slop шалгуур**: Swarm нэгдэлтийн хувь (convergence rate) $\ge 98\%$, хязгааргүй рекурсив цикл тэг байх, MCP (`vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`) болон `node scripts/check-anti-slop.js --strict`-ээр шалгах.

## Практикт хэрэглэх нь
- Олон алхамт, олон домайн дамнасан нарийн даалгаврыг бие даан гүйцэтгэх систем зохион бүтээхэд.
- Олон төрөлжсөн агент харилцан шүүмжлэх, зөвшилцөх, үр дүнгээ давхар баталгаажуулах (Critic-Validator) бүтэц хийхэд.
- LangGraph, OpenAI Agents SDK, Google ADK эсвэл Mastra.ai ашиглан төлөв хадгалдаг, HITL хяналттай агентын урсгал угсрахад.
- Python, TypeScript болон олон платформ дамжсан агентын архитектурыг харьцуулан сонгох үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[MCP Server Architect]]
- [[Agentic Memory Architect]]
- [[Human-in-the-Loop Guardrails]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\multi-agent-orchestration\SKILL.md`
