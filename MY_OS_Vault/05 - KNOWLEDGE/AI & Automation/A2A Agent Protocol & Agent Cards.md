---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/a2a-agent-protocol-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# A2A Agent Protocol & Agent Cards

## Гол санаа
**Agent-to-Agent (A2A) Protocol** нь өөр өөр фреймворк (LangGraph, Pydantic AI, Google ADK, OpenAI Agents SDK, Mastra) дээр бүтээгдсэн бие даасан AI агентууд дотоод санах ойгоо хуваалцахгүйгээр харилцан ажиллах (interoperability) нээлттэй стандарт юм. **MCP** нь агентыг детерминистик хэрэгсэлтэй холбодог (*Agent-to-Tool*) бол **A2A** нь агентуудыг `/.well-known/agent.json` **Agent Card**-аар танин мэдэж, олон ээлжийн даалгавар (`tasks/send`, `tasks/sendSubscribe`), төрөлжсөн **Artifacts** болон M2M төсөв тооцоог гүйцэтгэдэг (*Agent-to-Agent*).

## Дэлгэрэнгүй

### A2A vs MCP Архитектурын ялгаа

| Хэмжүүр | Model Context Protocol (MCP v1.x) | Agent-to-Agent Protocol (A2A) |
|---|---|---|
| **Үндсэн харилцаа** | Agent $\leftrightarrow$ Deterministic Tool / Resource | Client Agent $\leftrightarrow$ Remote Autonomous Agent |
| **Discovery механизм** | `tools/list`, `resources/list`, `prompts/list` | `GET /.well-known/agent.json` (Agent Card) |
| **Гүйцэтгэлийн цикл** | Синхрон RPC дуудалт (`tools/call`) | State-тэй Task цикл (`submitted` $\rightarrow$ `working` $\rightarrow$ `input-required` $\rightarrow$ `completed`) |
| **Төлөв ба сэтгэлгээ** | Stateless функц гүйцэтгэл | Дотоод reasoning, memory ба олон алхамт төлөвлөлт |

### Заавал мөрдөх хамгаалалтын дүрэм (Hard Guardrails)
1. **Баталгаажсан Agent Card нийтлэх**: Алсын A2A агент бүр `/.well-known/agent.json` хаяг дээр `capabilities`, `authentication.schemes`, мөн төрөлжсөн `skills` (`inputModes`/`outputModes`)-ийг тодорхойлсон каноник Agent Card ил гаргана.
2. **Task State Machine шилжилтийг мөрдөх**: A2A даалгаврын төлөв зөвхөн `submitted` $\rightarrow$ `working` $\rightarrow$ `input-required` | `completed` | `failed` | `canceled` дарааллаар шилжих ба төгсгөлийн төлөвийг (terminal state) хэзээ ч өөрчлөхгүй.
3. **Баталгаажуулалт ба гарын үсэг**: `tasks/send` болон `tasks/sendSubscribe` endpoint бүрд `Bearer` OAuth2/JWT эсвэл `MutualTLS` шаардах ба гарах push-notification webhook-ийг `HMAC-SHA256`-аар гарын үсэг зурна.
4. **Итгэлгүй payload ариутгах**: Гадны агентаас ирэх бүх `message.parts` болон `artifacts`-ийг итгэлгүй оролт гэж үзэж `.strict()` Zod схемээр шалган `prompt-injection-firewall`-аар шүүнэ.
5. **Хэвтээ ба босоо ялгаа**: Зорилгод суурилсан олон ээлжийн агент төлөөлөлд A2A (`tasks/send`), харин детерминистик stateless багаж дуудахад MCP (`tools/call`) ашиглана.
6. **M2M Төсөв ба Hop хязгаар**: Агентууд төгсгөлгүй бие бие рүүгээ шидэх (ping-pong loop) эрсдэлээс сэргийлж `maxDelegationDepth <= 4` болон токен/зардлын төсвийг A2A task header-т хавсаргана.

### Стандарт `/.well-known/agent.json` бүтэц (TypeScript)
```typescript
// src/a2a/agent-card.ts
export interface A2AAgentSkill {
  id: string;
  name: string;
  description: string;
  tags: string[];
  inputModes: ('text/plain' | 'application/json')[];
  outputModes: ('text/plain' | 'application/json')[];
}

export interface A2AAgentCard {
  name: string;
  description: string;
  url: string;
  version: string;
  capabilities: {
    streaming: boolean;
    pushNotifications: boolean;
    stateTransitionHistory: boolean;
  };
  authentication: {
    schemes: ('Bearer' | 'OAuth2' | 'MutualTLS')[];
  };
  skills: A2AAgentSkill[];
}
```

### Гүйцэтгэл ба чанарын шаардлага (Invariants & CLI)
- Удаан үргэлжлэх даалгавар SSE streaming (`tasks/sendSubscribe`) эсвэл гарын үсэгтэй webhook push notification дэмжинэ.
- API Gateway P99 хоцрогдол `< 85ms`, OpenAPI 3.1 / TypeSpec схемтэй бүрэн нийцэх, алдааны хариуд RFC 9457 Problem Details болон `Idempotency-Key` хэрэгжүүлнэ.
- CLI команд: `vibes skill exec a2a-agent-protocol-expert <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Автономит агент үйлчилгээг HTTP JSON-RPC + SSE-ээр гадаад түнш агентуудад нээх, `/.well-known/agent.json`-аар чадвар (capability) динамикаар илрүүлэх, эсвэл дотоод санах ой хуваалцдаггүй байгууллага хоорондын олон агентын урсгал зохион байгуулах үед.
- **Хэрэгжүүлэх зарчим**: Хэвтээ (A2A) төлөөлөл ба босоо (MCP) хэрэгслийн гүйцэтгэлийг хатуу тусгаарлаж, `maxDelegationDepth <= 4` болон Zod + prompt-injection шалгалтыг заавал давхар суулгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\a2a-agent-protocol-expert\SKILL.md`
