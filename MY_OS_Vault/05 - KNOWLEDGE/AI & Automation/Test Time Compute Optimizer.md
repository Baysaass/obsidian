---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/test-time-compute-optimizer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Test Time Compute Optimizer

## Гол санаа
Test-Time Compute Optimizer нь Gemini 4 Argon/Pro, Claude 5.5 (Sonnet/Opus), GPT-5.6 Sol, Grok 4.7 зэрэг frontier загваруудын inference үеийн сэтгэлгээний тооцооллыг (test-time compute) динамикаар хуваарилах архитектур юм. Энэ нь энгийн даалгавар дээр илүүц токен үрэхгүйгээр нарийн алгоритм, формаль баталгаажуулалт шаардсан бодлого дээр tree-search (MCTS, Beam Search), Process Reward Model (PRM) алхам бүрийн шалгалт болон self-consistency консенсус давталтыг оновчтой ажиллуулдаг. Ингэснээр нийт токены зардлыг $\ge 40\%$ бууруулахын зэрэгцээ хариуны нарийвчлал, найдвартай байдлыг өндөр түвшинд барина.

## Дэлгэрэнгүй

### Хатуу хязгаарлалтууд ба SLA (Hard Guardrails & NFR)
- **Хязгаарлагдмал хайлтын мод (Bounded Search Tree & Ceiling)**: MCTS, Best-of-N, Beam Search зэрэг аргууд нь дээд тал нь $N \le 16$ хувилбар (rollout) ба нэг эргэлтэд $T \le 30\text{ секунд}$ хугацааны хязгаартай байх ёстой.
- **Process Reward Model (PRM) алхмын шалгалт**: Олон алхамт оюун дүгнэлтийг зөвхөн эцсийн үр дүнгээр биш, завсрын шилжилт бүрээр PRM оноож шүүнэ. Салбарын гүн $d > 3$-аас хэтрэхээс өмнө буруу үндэслэлийг таслах ёстой.
- **Энгийн ба хүнд даалгаврын токены хязгаар**: Энгийн даалгавар (regex, string parsing, DTO mapping) $\le 1,024$ reasoning token-оос хэтрэхгүй; харин криптограф эсвэл формаль инвариант баталгаа нь $\ge 16,384$ токен авна.
- **Fallback Circuit Breaker**: Хугацаа эсвэл токены төсөв дуусахад консенсус тогтоогүй бол хамгийн өндөр PRM оноотой хувилбарыг баталгаажсан audit trail-ийн хамт шууд буцаана.
- **Token Efficiency SLA**: Статик жигд төсөвтэй харьцуулахад нийт токены зардлыг $\ge 40\%$ хэмнэнэ.

### Динамик Reasoning Budget Матриц
| Төвөгшлийн түвшин | Зорилтот даалгавар | Gemini 4 Argon / Pro (`thinkingBudget`) | Claude 5.5 (`budget_tokens`) | GPT-5.6 Sol (`reasoning_effort`) | Grok 4.7 (`thinking_mode`) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Tier 1: Deterministic / CRUD** | Энгийн UI, DTO mapping, regex хөрвүүлэлт | `0` эсвэл `1024` | `1024` | `low` | `fast` |
| **Tier 2: Business Logic & APIs** | Олон хүснэгтийн DB гүйлгээ, auth, REST схем | `4096` - `8192` | `4096` - `8192` | `medium` | `fast` |
| **Tier 3: Mission-Critical Hard** | Санхүүгийн state machine, distributed consensus, крипто баталгаа | `16384` - `32768` | `16384` - `32768` | `high` | `system2` |

### Compute Dispatcher болон Candidate Сонголт (TypeScript)
- `resolveComputeBudget(complexity: 'trivial' | 'standard' | 'complex' | 'extreme')` функцээр загвар бүрийн тохиргоог (`geminiThinkingBudget`, `claudeBudgetTokens`, `reasoningEffort`, `grokThinkingMode`) шийднэ.
- Олон хувилбараас оновчтойг нь сонгохдоо `selectOptimalCandidate` функц дараах томьёогоор эрэмбэлнэ:
$$\text{score} = (\text{typecheckPassed} \ ? \ 50 : 0) + (\text{testsPassedCount} \times 10) - \text{cyclomaticComplexity}$$
- **Fallback ба Шалгалт**: Gemini 4 Unavailable үед `Gemini 3.8 Flash`, Claude Opus 5.5 үед `Claude Opus 4.6` руу шилжинэ. CLI/MCP хэрэгслүүд: `vibes skill exec test-time-compute-optimizer <audit|eval|verify|generate|blueprint>`, `vibes_critic_validate`, `vibes_eval_sandbox`, `vibes_verify_invariants`.

## Практикт хэрэглэх нь
- Хүнд алгоритм, формаль баталгаажуулалт (Z3), эсвэл олон алхамт архитектурын шийдвэр гаргах AI систем зохион бүтээхэд.
- Загвар хоорондын `thinkingBudget`, `budget_tokens`, `reasoning_effort` параметрүүдийг даалгаврын хүндрэлтэй уялдуулан тохируулахад.
- MCTS эсвэл Best-of-N хайлтыг PRM болон тестэд суурилсан оноолтоор (sandbox evaluation) шүүж, зардал ба нарийвчлалын тэнцвэрийг олоход.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Thinking Budget Orchestrator]]
- [[Adaptive Model Cascade]]
- [[LLM FinOps Router]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\test-time-compute-optimizer\SKILL.md`
