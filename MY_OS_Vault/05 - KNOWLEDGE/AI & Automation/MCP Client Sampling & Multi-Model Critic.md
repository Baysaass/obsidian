---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/mcp-sampling-critic)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# MCP Client Sampling & Multi-Model Critic

## Гол санаа
**MCP Client Sampling & Multi-Model Critic** нь Model Context Protocol (MCP v1.x)-ийн `sampling/createMessage` механизмыг ашиглан автономит агентуудын кодын өөрчлөлт болон өгөгдлийн сангийн үйлдлүүдэд рекурсив чанарын хяналт (**Critic-in-the-Loop**) тогтоох протокол юм. Стандарт системд tool дуудагдах үед шууд биелдэг бол энэ архитектурт тусгай **Critic** хөдөлгүүр гүйцэтгэлийг түр зогсоож, эхлээд статик AST шүүлтүүрээр шалгаад, дараа нь хост LLM эсвэл бие даасан өөр загвараас дүгнэлт авч зөвхөн `APPROVED` үнэлгээтэй үед диск рүү бичихийг зөвшөөрдөг. Ингэснээр хүний гар оролцоогүйгээр `// TODO` орлуулагч, хоосон алдаа дарагч (silent catch) болон SQL injection зэрэг аюулгүй байдлын цоорхойг автоматаар хаадаг.

## Дэлгэрэнгүй

### 1. Critic-in-the-Loop протоколын архитектур
```text
PROPOSED CODE DRAFT
        │
        ▼
┌───────────────────────────┐
│ STATIC REGEX & AST FILTER │  Шуурхай дүрмийн скан (P1-P7 Anti-Slop, silent catches)
└─────────────┬─────────────┘
              │
  ┌───────────┴───────────┐
  ▼                       ▼
FAIL (Score < 85)     PASS (Score >= 85)
  │                       │
Зөвлөмжийн хамт      ┌────▼────────────────────────┐
шууд буцаана         │ MCP SAMPLING REQUEST        │  sampling/createMessage
                     │ to Host LLM (Independent)   │
                     └────────────┬────────────────┘
                                  │
                                  ▼
                        FINAL CRITIC VERDICT
                     (APPROVED -> Write to disk)
```

### 2. MCP Sampling хүсэлтийн бүтэц (TypeScript)
`sampling/createMessage` хүсэлт нь зөвхөн чанд JSON гэрээ (`verdict`, `score`, `rationale`) буцаахыг шаардах ёстой:

```typescript
export interface SamplingMessagePayload {
  messages: Array<{
    role: 'user' | 'assistant';
    content: { type: 'text'; text: string };
  }>;
  systemPrompt: string;
  maxTokens: number;
  modelPreferences?: {
    hints?: Array<{ name: string }>;
    costPriority?: number;
    speedPriority?: number;
    intelligencePriority?: number;
  };
}

export function buildCriticSamplingPayload(
  targetFile: string,
  proposedCode: string,
  staticFindings: Array<{ ruleName: string; message: string }>
): SamplingMessagePayload {
  const findingsSummary = staticFindings.length > 0
    ? staticFindings.map(f => `- ${f.ruleName}: ${f.message}`).join('\n')
    : 'None detected by initial AST filter.';

  return {
    systemPrompt: `You are the Sovereign Anti-Slop Critic (2026 Edition).
Perform a strict code audit against:
1. Zero placeholder stubs (// TODO, // ...rest of code).
2. Zero silent error suppression (empty catch blocks).
3. 5-state interactive UI contract (hover, focus-visible, active, disabled).
4. SQL injection prevention (parameterized queries only).
Output JSON: { "verdict": "APPROVED" | "REJECTED", "score": 0-100, "rationale": "..." }`,
    maxTokens: 2048,
    modelPreferences: {
      intelligencePriority: 1.0,
      costPriority: 0.2
    },
    messages: [
      {
        role: 'user',
        content: {
          type: 'text',
          text: `Target: ${targetFile}\nPreliminary AST Warnings:\n${findingsSummary}\n\nCode to Audit:\n\`\`\`typescript\n${proposedCode}\n\`\`\``
        }
      }
    ]
  };
}
```

### 3. Хатуу хамгаалалтын дүрэм ба шаардлагууд (Hard Guardrails & NFRs)
- **Recursive Critic Approval Gate:** Файлын системд бичих, DB DDL/DML өөрчлөх, shell команд ажиллуулах зэрэг өндөр эрсдэлтэй tool-үүд гүйцэтгэхээс өмнө заавал `sampling/createMessage` аудитаас `APPROVED` хариу авсан байх ёстой.
- **Static Anti-Slop AST Pre-Filter:** Thinking token хэмнэхийн тулд модель руу sampling хийхээс өмнө AST шүүлтүүрээр (хоосон catch блок, placeholder, параметржүүлээгүй SQL) эхлээд шүүж, **Score < 85** бол шууд буцаана.
- **Model Diversity Invariant:** Баталгаажуулалтын гажуудлаас (confirmation bias) сэргийлж Critic загвар нь код үүсгэгч (generator) агентаас өөр загварын бүлэг эсвэл тусдаа үнэлгээний prompt instance байх ёстой.
- **Structured JSON Contract:** Critic хариу нь markdown илүү үггүйгээр `{ "verdict": "APPROVED" | "REJECTED", "score": number, "rationale": string }` бүтэцтэй байна.
- **Гүйцэтгэлийн зорилтот үзүүлэлт (NFRs):**
  - Critic sampling-ийн хоцролт (round-trip latency): $\le 1,200\text{ms}$.
  - Буруу зөвшөөрөл (False Approvals): Anti-Slop зөрчил эсвэл raw SQL injection-д **0** зөвшөөрөл.
  - Токены оновчлол ба fallback: Статик заавар болон схемийг prompt prefix-д түгжиж (`kv-cache-prefix-optimizer`), Fan-Out үед `<250` токентой `CONTEXT_MAP.md` хэсгийг дамжуулна; `Gemini 4` → `Gemini 3.8 Flash`, `Claude Opus 5.5` → `Claude Opus 4.6` fallback замтай байна.
  - Баталгаажуулах CLI/MCP: `vibes skill exec mcp-sampling-critic <audit|eval|verify|generate|blueprint>`, `node scripts/check-anti-slop.js --strict`, болон MCP tool-үүд (`vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:**
  - Файлын систем өөрчилдөг эсвэл өгөгдлийн сангийн migration ажиллуулдаг автономит агентын давталт (loop) зохион бүтээх үед.
  - Хөгжүүлэгч агентын (implementer) нооргийг бие даасан аудитор шалгадаг `CRITIC_VALIDATOR` swarm бүтэц хэрэгжүүлэх үед.
  - Pull Request үүсгэхээс өмнө `// TODO`, чимээгүй алдаа залгилт, SQL injection эрсдэлийг хүний гараар дарах шаардлагагүйгээр автоматаар шүүх үед.
- **Хэрэгжүүлэх зөвлөмж:** Эхлээд үнэгүй бөгөөд хурдан статик AST/Regex шүүлтүүрийг ажиллуулж, зөвхөн босго давсан кодыг өндөр оюун ухааны тэргүүлэх чиглэлтэй (`intelligencePriority: 1.0`) Critic sampling руу илгээ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[MCP v1.x Server Architecture]]
- [[MCP App Development (Interactive Tool UI)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\mcp-sampling-critic\SKILL.md`
