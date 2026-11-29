---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/thinking-budget-orchestrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Thinking Budget Orchestrator

## Гол санаа
Thinking Budget Orchestrator нь late-2026 frontier загваруудад (Grok 4.7, Composer 2.5, Gemini 4 Argon/Pro, GPT-5.6 Sol, Claude 5.5, Muse Wonder) Extended Thinking буюу сэтгэлгээний токены төсвийг даалгаврын бүтцийн дохионд үндэслэн динамикаар хуваарилах систем юм. Энэ нь AST blast radius, аюулгүй байдлын хязгаар, олон агентын бүтцийг шинжилж, бүх даалгаварт ижил статик лимит тавихын оронд `speed` (1K)-ээс `exhaustive` (64K) хүртэлх дөрвөн түвшний төсвийн профилийг олгодог. Ингэснээр чухал биш эргэлтүүд дээр зардлыг $\ge 50\%$ хэмнэж, критикал бодлогуудын сэтгэлгээний гүнийг хамгаална.

## Дэлгэрэнгүй

### Архитектурын урсгал ба Төсвийн Профилууд
```text
TASK INGESTION
      │
      ▼
┌───────────────────────────┐
│ HEURISTIC COMPLEXITY AST  │  Дохио: blast radius, түлхүүр үгс, хамаарал
└─────────────┬─────────────┘
              │
  ┌───────────┼───────────┬───────────┐
  ▼           ▼           ▼           ▼
SPEED     BALANCED      DEEP      EXHAUSTIVE
(1,024)    (8,192)    (32,768)     (65,536)
```

| Профайл | Токены төсөв | Зорилтот ачаалал | Загварын зураглал (Model Mapping) |
| :--- | :--- | :--- | :--- |
| **`speed`** | `1,024` tokens | AST шалгалт, баримт бичиг харах, үсгийн алдаа, ганц unit тест | Grok 4.7 High Fast / Composer 2.5 Fast |
| **`balanced`** | `8,192` tokens | Стандарт fullstack функц, компонент угсралт, API контракт, CRUD | Gemini 4 Argon Medium / GPT-5.6 Sol Medium / Claude Opus 5.5 Medium |
| **`deep`** | `32,768` tokens | Олон домэйны рефактор, аюулгүй байдлын аудит, generative UI | Claude Sonnet 5.5 High / Claude Fable 5.1 High / Muse Wonder High |
| **`exhaustive`** | `65,536` tokens | Криптограф баталгаа, SMT инвариант, distributed race-condition аудит | Claude Sonnet 5.5 High / Gemini 4 Pro Deep Think |

### Хатуу инвариант ба Ашиглалтын дүрэм (Hard Guardrails & NFR)
1. **Heuristic-Driven Envelope**: Төсөв хуваарилалт нь AST blast radius ба домэйны мэдрэг байдалд суурилах ба үнэлгээний хоцролт $< 10\text{ ms}$ дотор дуусна. Ялгаатай даалгаварт жигд статик токен хуваарилахыг хориглоно.
2. **Mission-Critical Thinking Floor**: FinTech төлбөрийн state machine, криптографик шалгалт, SMT инвариант баталгаа, red-teaming зэрэг эрсдэлтэй даалгаварт сэтгэлгээг хэзээ ч унтраахгүй (`thinkingBudget: 0` хориотой) бөгөөд доод тал нь $\ge 32,768$ токен (`deep` эсвэл `exhaustive`) барина.
3. **Leaf Worker Budget Pruning**: Swarm дотор файл унших, lint хийх, форматлах зэрэг энгийн ажил хийдэг leaf worker-уудыг `speed` (`1,024`) эсвэл `balanced` (`8,192`) түвшинд хязгаарлана.
4. **Prompt Cache Prefix Invariant**: `thinkingBudget`, `budget_tokens`, `reasoning_effort` тохиргоог үндсэн system prompt-ийг өөрчлөхгүйгээр provider runtime options-оор дамжуулж, KV-cache prefix хүчингүй болохоос сэргийлнэ.
5. **Availability Fallback**: Gemini 4 (Carbon/Hydrogen/Neon/Argon/Pro) боломжгүй үед `Gemini 3.8 Flash`, Claude Opus 5.5 үед `Claude Opus 4.6` руу автоматаар шилжүүлнэ.
6. **FinOps Зорилт**: Чухал бус эргэлтүүдэд $\ge 50\%$ зардлын хэмнэлт гаргана.

## Практикт хэрэглэх нь
- `thinking: { type: "enabled", budget_tokens: N }` эсвэл `thinkingBudget: N` тохиргоотой LLM агент болон prompt chain загварчлах үед.
- Олон агентын swarm ажиллуулах үед root critic агентад гүн сэтгэлгээ (`deep`/`exhaustive`), харин leaf worker-уудад хөнгөн төсөв (`speed`/`balanced`) оноох үед.
- KV-cache-ийг эвдэлгүйгээр хүсэлтийн тохиргоогоор токены зардал болон хариуны хурдыг удирдах, эсвэл `vibes skill exec thinking-budget-orchestrator <audit|eval|verify|generate|blueprint>` болон `vibes_optimize_budget` ашиглан аудит хийх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Test Time Compute Optimizer]]
- [[Adaptive Model Cascade]]
- [[KV-Cache Prefix Optimizer]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\thinking-budget-orchestrator\SKILL.md`
