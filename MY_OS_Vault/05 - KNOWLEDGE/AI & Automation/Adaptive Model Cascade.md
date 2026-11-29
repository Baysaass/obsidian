---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/adaptive-model-cascade)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Adaptive Model Cascade

## Гол санаа
**Adaptive Model Cascade** нь хэрэглэгчийн хүсэлтийг бодит цагийн нарийн төвөгтэй байдлын үнэлгээнд (*complexity scoring*) тулгуурлан хамгийн тохиромжтой AI загварын түвшин (*model tier*) рүү чиглүүлж, шаардлагатай үед л дээд шатны загвар руу шилжүүлдэг (*escalation*) үйлдвэрлэлийн архитектур юм. Бүх хүсэлтийг хамгийн үнэтэй frontier загвар руу илгээхийн оронд 4 шатлалт каскад болон детерминистик чанарын шалгалт (*Heuristic Quality Gate*) ашигласнаар нийт токен зардлыг **45–70%** (дүрмийн дагуу $\ge 50\%$) бууруулж, хариу өгөх хурдыг эрс сайжруулдаг.

## Дэлгэрэнгүй

### 1. 4-Түвшинт Модель Каскадын Архитектур (4-Tier Model Cascade)
Хүсэлт эхлээд **Complexity Scorer**-оор үнэлэгдэн анхны түвшинд орж, дараа нь **Quality Gate** (<50ms)-ээр шалгагдан тэнцээгүй тохиолдолд дараагийн түвшин рүү шатлан дэвшдэг:

| Түвшин (Tier) | Төлөөлөх загварууд | Зориулалт ба чадавх | Жишиг зардал (/1M tokens) |
| :--- | :--- | :--- | :--- |
| **FAST** | `Composer 2.5 Fast`, `Grok 4.6 High Fast` | Олон файлын хурдан diff, нэг файлын AST scan, энгийн синтаксийн өөрчлөлт | `$0.10` |
| **HIGH_FAST** | `Grok 4.7 High Fast` | Sub-second TTFT, бодит цагийн вэб мэдээлэл баталгаажуулалт, хурдан test-assert давталт | `$0.50` |
| **MEDIUM** | `Gemini 4 Argon Medium`, `GPT-5.6 Sol Medium`, `Claude Opus 5.5 Medium` | 2M+ монолит репозитори унших, хатуу JSON schema гэрээ, тэнцвэртэй CRUD хөгжүүлэлт | `$0.80` – `$1.25` |
| **HIGH** | `Claude Sonnet 5.5 High`, `Claude Fable 5.1 High`, `Muse Wonder High`, `Gemini 4 Pro` | Өргөтгөсөн System-2 сэтгэлгээ (64K хүртэлх reasoning token), формаль баталгаажуулалт, mission-critical архитектур, generative UI | `$3.00` |

### 2. Нарийн төвөгтэй байдлын оноолол (`scoreComplexity`)
Хүсэлтийг илгээхийн өмнө дохионуудаар (*ComplexitySignals*) оноо бодож анхны түвшинг тогтооно:
- `tokenCount > 2000` (`+1`), `tokenCount > 8000` (`+2`)
- `hasCodeGeneration` (`+2`), `requiresReasoning` (`+2`)
- `hasMultiStep` (`+1`), `requiresCreativity` (`+1`), `hasToolCalls` (`+1`)
- `domainSpecificity`: `'technical'` (`+1`), `'mission_critical'` (`+3`)
- `contextSize > 100_000` (`+1`), `contextSize > 500_000` (`+2`)
- **Босго оноо**: `score <= 2` → `FAST`; `<= 5` → `HIGH_FAST`; `<= 8` → `MEDIUM`; `> 8` → `HIGH`.

### 3. Zero-LLM Heuristic Quality Gate (<50ms)
Түвшин хоорондын шат ахиулах шийдвэрийг өөр LLM дуудаж гаргахыг **хатуу хориглоно**. Орон нутгийн детерминистик шалгалтууд (`score >= 0.75` бол тэнцэнэ):
1. **Substance**: Хариу 50 тэмдэгтээс урт, татгалзсан (`"I cannot assist"`) биш байх.
2. **Code integrity**: Код хүссэн үед тэгш тоотой, тэнцвэртэй code fence (```` ``` ````) байх.
3. **Anti-Slop**: `// TODO`, `// FIXME`, `// ...rest of code` зэрэг дутуу тэмдэглэгээгүй байх.
4. **Tier-proportional length**: Хамгийн бага урт — `FAST`: 80, `HIGH_FAST`: 160, `MEDIUM`: 320, `HIGH`: 600 тэмдэгт.

### 4. Хатуу дүрэм ба Fallback матриц (Hard Guardrails & Invariants)
- **Availability Fallback Invariant**: Загвар олддоггүй эсвэл quota хязгаарлагдвал систем уналгүй автоматаар нөөц загвар руу шилжинэ:
  - `Gemini 4 (Carbon/Hydrogen/Neon/Argon/Pro)` → `Gemini 3.8 Flash`
  - `Claude Opus 5.5` → `Claude Opus 4.6`
  - `Grok 4.7` → `Grok 4.6 High Fast`
- **Byte-Identical KV-Cache Prefix**: Бүх түвшин дээрх `systemPrompt` болон tool тодорхойлолтууд эхлэл хэсэгтээ байт-бүрчлэн ижил (*byte-identical*) байх ёстой бөгөөд ингэснээр escalation хийх үед upstream KV prompt cache хадгалагдана.
- **NFR ба CLI/MCP**: Routing шийдвэрийн саатал `< 10ms`; CLI: `vibes skill exec adaptive-model-cascade <audit|eval|verify|generate|blueprint>`; MCP: `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`; Anti-Slop шалгалт: `node scripts/check-anti-slop.js --strict`.

## Практикт хэрэглэх нь
- Сарын LLM токен зардал `$500`-аас давсан үйлдвэрлэлийн системүүдэд нийт ажлын 60–80%-ийг эзэлдэг энгийн даалгавруудыг хямд, хурдан түвшинд шийдэх үед.
- Даалгаврын хүнд хөнгөнөөс хамааран latency болон чанарын шаардлага харилцан адилгүй IDE болон олон агентын урсгал (*agent routing*) барих үед.
- Хурдан эвристик чанарын шүүлтүүрээр өөрийгөө засах (*self-healing escalation loop*) механизм зохиомжлох үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[KV-Cache Prefix Optimizer]]
- [[LLM FinOps Router]]
- [[Context Window Engineer]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\adaptive-model-cascade\SKILL.md`
