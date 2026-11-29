---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/structured-output-contracts)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Structured Output Contracts

## Гол санаа
**Structured Output Contracts** гэдэг нь LLM загваруудаас чөлөөт текст эсвэл Markdown (```` ```json ... ``` ````) задлах эмзэг аргаас татгалзаж, **Grammar-Constrained Decoding** (токены сэмплер түвшинд AST схем мөрдүүлэх) болон хатуу **JSON Schema** гэрээ ашиглан 100% төрөлжсөн (typed) гаралт баталгаажуулах үйлдвэрлэлийн стандарт юм. Энэ нь олон агентын (Swarm) төлөвлөгөө, санах ойн шилжүүлэг, MCP нөөц (`vibes://schemas/*`), мөн backend API болон өгөгдлийн сангийн мутаци хооронд JSON тасрах эсвэл хуурамч талбар (hallucinated properties) орохоос бүрэн хамгаална.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Grammar-Constrained Decoding**: Бүтэцлэгдсэн өгөгдөл шаарддаг LLM дуудалт бүр уугуул схем хязгаарлалт (`response_format: { type: "json_schema", strict: true }`, Gemini `responseSchema`, эсвэл Vercel AI SDK `generateObject({ schema })`) заавал зарлана. Regex-оор Markdown backtick хуулахыг хориглоно.
2. **Хаалттай схем (`additionalProperties: false`)**: Бүх гаралтын JSON Schema нь загвараас зохиосон илүү талбарыг хаахын тулд `additionalProperties: false` тохиргоотой байна.
3. **Хатуу Nullability ба `required` массив**: Strict горимд тодорхойлогдсон бүх талбарыг `required` массивт заавал оруулна. Сонголттой (optional) талбарыг `type: ['string', 'null']` мэт union nullability хэлбэрээр зарлана.
4. **Fail-Fast баталгаажуулалтын хаалт**: Гадаад загвар эсвэл дэд агентаас ирсэн бүх JSON өгөгдлийг өгөгдлийн сан болон төлбөрийн давхаргад дамжуулахаас өмнө Zod (`schema.parse()`) эсвэл Pydantic (`model_validate()`) ашиглан шууд шалгана.

### 2. Архитектурын урсгал ба NFR гэрээ
```text
PROMPT + SCHEMA CONTRACT
           │
           ▼
┌─────────────────────────────────┐
│ GRAMMAR-CONSTRAINED DECODING    │  Token sampler дээр AST схем мөрдүүлнэ
└─────────────────┬───────────────┘
                  │
                  ▼
        VALIDATED TYPED JSON
  (Parsing алдаагүй, 100% typed)
```

- **Шалгалтын хурд (Validation Overhead)**: Runtime JSON Schema / Zod баталгаажуулалт payload бүрд $< 5\text{ ms}$ дотор гүйцэтгэгдэнэ.
- **Алдааны түвшин (Parse Error Rate)**: Үйлдвэрлэлийн урсгалд JSON parse exception тэг (0) байх ёстой.
- **API гэрээ**: P99 API Gateway Latency < 85ms, OpenAPI 3.1 / TypeSpec-тэй нийцтэй, алдааны хариу нь RFC 9457 Problem Details болон `Idempotency-Key` шаардлагыг хангана.

### 3. Олон нийлүүлэгчийн нэгдсэн хэв маяг (Multi-Provider Pattern)
Провайдер бүрийн уугуул бүтэцлэгдсэн гаралтын механизмыг нэг функцээр стандартчилна:

```typescript
export function applyStructuredContract(schema: object, provider: 'openai' | 'gemini' | 'claude') {
  if (provider === 'openai') {
    return {
      response_format: {
        type: 'json_schema',
        json_schema: { name: (schema as any).title || 'StructuredOutput', strict: true, schema }
      }
    };
  }
  if (provider === 'gemini') {
    return { generationConfig: { responseMimeType: 'application/json', responseSchema: schema } };
  }
  // Claude: tool_choice-аар заавал бүтэцлэгдсэн tool дуудуулна
  return {
    tools: [{ name: 'submit_structured_output', description: 'Submit data matching schema', input_schema: schema }],
    tool_choice: { type: 'tool', name: 'submit_structured_output' }
  };
}
```

### 4. Жишиг гэрээ (`SWARM_PLAN_SCHEMA`)
- `$schema`: `http://json-schema.org/draft-07/schema#`, `additionalProperties: false`
- Заавал байх талбарууд: `topology` (`fan-out-fan-in` | `pipeline-saga` | `critic-validator`), `reasoningProfile` (`speed` | `balanced` | `deep` | `exhaustive`), `subagents` (`minItems: 1`, дотор нь `id`, `name`, `role`, `skills`), `totalWorkers` (`minimum: 1`).

## Практикт хэрэглэх нь
- AI агентын гаралтыг backend API, CI систем, эсвэл өгөгдлийн сангийн бичилтэд шууд хэрэглэх үед заавал ашигла.
- MCP Tool болон MCP Resource (`vibes://schemas/*`)-ийн параметрийн хил хязгаарыг хоёрдмол утгагүй тодорхойлохдоо `additionalProperties: false` ба `required` инвариантыг мөрд.
- OpenAI, Gemini, Claude хооронд сэлгэн ажилладаг LLM gateway бичихдээ `applyStructuredContract` загвараар схемээ нэг цэгээс түгээ.
- Олон агентын системд JSON тасрах, талбар дутах, эсвэл буруу төрөл ирэхээс сэргийлж гаралт бүр дээр Zod/Pydantic fail-fast хаалт тавь.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[05 - KNOWLEDGE/Software Engineering/State Management Expert]]
- [[05 - KNOWLEDGE/Software Engineering/Supabase Security Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\structured-output-contracts\SKILL.md`
