---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/gemini-agent-booster)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Gemini Agent Booster

## Гол санаа
**Gemini Agent Booster** нь Gemini 4.x экосистемийн (**Gemini 4 Pro**, **Gemini 4 Argon**, **Gemini 3.8 Flash**, болон **Project Astra**) дэвшилтэт боломжуудыг Antigravity агентад бүрэн ашиглах оновчлолын протокол юм. Энэ нь 2M+–10M+ токен бүхий цул контекст ачаалалт (monolithic context loading), динамик System-2 сэтгэлгээний төсөв (`thinkingConfig.thinkingBudget`), уугуул контекст кэш (`cachedContent`), мөн олон зэрэгцээ tool гүйцэтгэлийг нэгтгэн зардлыг 75–90% бууруулж, хариу үйлдлийн хоцрогдлыг багасгахад чиглэнэ.

## Дэлгэрэнгүй

### 1. Gemini 4.x ба Frontier загваруудын чадамжийн харьцуулалт

| Чадамж (Capability) | Gemini 4 Pro (Flagship) | Gemini 4 Argon (Balanced Frontier) | Gemini 3.8 Flash / Project Astra | Gemini 3.1 Pro (Fallback) |
|---|---|---|---|---|
| **Context Window** | 2,097,152+ токен (10M+ хүртэл Ring Attention) | 2,097,152 токен (2M+) | 1,048,576+ токен (1M+) | 2,000,000 токен |
| **Thinking / Reasoning** | System-2 Deep Thinking (64K хүртэлх төсөв) | Balanced Thinking (16K хүртэлх төсөв) | Flash Thinking (Тохируулгатай төсөв) | Extended Reasoning |
| **Native Context Caching** | `cachedContent` (75–90% хөнгөлөлт) | `cachedContent` (75–90% хөнгөлөлт) | `cachedContent` (75% хөнгөлөлт) | `cachedContent` |
| **Multimodal** | Native Any-to-Any Audio/Video/Text + Screen Grounding | Native Multimodal Context Ingestion | Multimodal Live API (<100ms хоцрогдол) | Native Multimodal |
| **TTFT** | Prefix KV-Cache Pinning ашиглан хэт хурдан | Тэнцвэртэй хурдан (<150ms) | Sub-80ms хэт бага хоцрогдол | Тэнцвэртэй |
| **Үндсэн үүрэг** | Master System Architect & High-Risk Auditor | Whole-Repo Ingestion & Balanced Feature Dev | High-Throughput Subagent Workers | Legacy Baseline |

### 2. Гол оновчлолын механизмууд

1. **Thinking Budget оновчлол (`thinkingConfig.thinkingBudget`)**:
   - Даалгаврын нарийн төвөгтэй байдал (entropy)-аас хамаарч 2,048–65,536 токены хооронд хязгаарлагдмал төсөв онооно:
     - **Quick Fixes (`2k`)**: Linting, boilerplate, жижиг алдаа засах.
     - **Standard Dev (`8k`)**: Энгийн функц хөгжүүлэх, UI токен тохируулах.
     - **Architecture Design (`16k–32k`)**: Тархсан схем, core engine рефактор, formal state machine зохиох.
     - **Extreme Critical Tasks (`64k`)**: Post-quantum криптограф шилжилт, формаль инвариант баталгаажуулалт, zero-day CVE аудит.
   - Дотоод бодлын токен (`<thought>` / reasoning parts)-ийг хэрэглэгчид харагдах гаралтын урсгалаас тусгаарлана.

```typescript
import { GoogleGenAI } from '@google/genai';

const ai = new GoogleGenAI({ apiKey: process.env.GOOGLE_API_KEY });

const response = await ai.models.generateContent({
  model: 'gemini-4-pro',
  contents: [{ role: 'user', parts: [{ text: 'Formally verify lock-free queue concurrency invariant' }] }],
  config: {
    thinkingConfig: {
      thinkingBudget: 32768,
    },
  },
});
```

2. **Native Context Caching (`cachedContent`) ба Prefix KV-Cache**:
   - **32,768 токеноос** давсан prompt, кодын сан, эсвэл API схемийг заавал `cachedContent` болон тодорхой TTL-тэй (`ttl: '3600s'`, тогтмол баримт бичигт 24 цаг) кэшилнэ.
   - Статик заавар болон схемийг prompt-ийн эхэнд тогтмол байрлуулснаар (`kv-cache-prefix-optimizer`) TTFT хоцрогдлыг 90% хүртэл бууруулж, том репозитори дээр кэшийн онолтыг $\ge 85\%$ түвшинд барина.

```typescript
const cache = await ai.caches.create({
  model: 'gemini-4-pro',
  contents: [{ role: 'user', parts: [{ text: fullCodebaseDump }] }],
  ttl: '3600s',
});

const response = await ai.models.generateContent({
  model: 'gemini-4-pro',
  contents: [{ role: 'user', parts: [{ text: 'Locate memory leak in worker thread' }] }],
  cachedContent: cache.name,
});
```

3. **Monolithic Context Loading (SSM/Ring Attention)**:
   - Контекст цонхонд багтах репозиториудад хэсэгчилсэн RAG/grep хайлтын оронд бүтэн файлын мод болон эх кодыг бүхэлд нь ачаалж cross-file хамаарлыг алдагдалгүй шинжилнэ.
   - Өгүүлэмжийн симуляци болон ертөнцийн төлөв (World-State Engine)-ийг кэшилж, зөвхөн шинэ харилцан үйлдлийг дамжуулах замаар зардлыг бууруулна.

4. **Multimodal Live API & Screen Grounding (Project Astra)**:
   - WebSocket-оор хоёр чиглэлтэй аудио/видео урсгал (<150ms interruption handling), 60fps видео шинжилгээ, дэлгэцийн координат дээр суурилсан **Visual UI Auditing** протокол (ажиллуулж буй UI-ийн зураг авах → HIG/WCAG шалгах → зорилтот дизайнтай харьцуулах → CSS/Tailwind токен засах) хэрэгжүүлнэ.

5. **Massively Parallel Tool Execution (Agentic MoE) & Search Grounding**:
   - Нэг эргэлтэд олон файлыг зэрэг унших/засах, 10–20 зэрэгцээ MCP subagent ажиллуулах боломжтой.
   - Шинэ сангийн хувилбар, API өөрчлөлт, CVE шалгахад Google Search Grounding ашиглан баталгаатай эх сурвалж хавсаргана.

### 3. Заавал мөрдөх инвариантууд (Hard Guardrails)

- **Thinking Budget хязгаар**: Reasoning загварууд (`gemini-4-pro`, `gemini-3.8-flash-thinking`) заавал 2,048–65,536 хооронд тодорхой `thinkingBudget` зарлана.
- **Context Cache босго**: 32,768+ токен бүхий контекст заавал `cachedContent` болон тодорхой `ttl` ашиглана.
- **Strict JSON Schema Tool Calling**: Бүх tool тодорхойлолт `parameters` болон шаардлагатай талбаруудтай хатуу JSON схемтэй байна.
- **Seamless Availability Fallback**: `gemini-4-pro` эсвэл `gemini-4-argon` квот/бэлэн байдлын алдаа өгвөл гүйцэтгэлийг тасалдуулахгүйгээр `gemini-3.8-flash` руу автоматаар шилжинэ.

```typescript
export async function executeGeminiWithFallback(prompt: string) {
  const ai = new GoogleGenAI({ apiKey: process.env.GOOGLE_API_KEY });
  try {
    return await ai.models.generateContent({
      model: 'gemini-4-argon',
      contents: [{ role: 'user', parts: [{ text: prompt }] }],
    });
  } catch (error) {
    console.warn('[GeminiBooster] Primary model unavailable. Fallback to gemini-3.8-flash...');
    return await ai.models.generateContent({
      model: 'gemini-3.8-flash',
      contents: [{ role: 'user', parts: [{ text: prompt }] }],
    });
  }
}
```

### 4. CLI ба MCP удирдлага
- **CLI**: `vibes skill exec gemini-agent-booster <audit|eval|verify|generate|blueprint>`
- **MCP Tools**: `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`
- **Anti-Slop шалгалт**: `node scripts/check-anti-slop.js --strict`

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - 1M–2M+ токен шаардсан бүтэн кодын сан, микросервис хоорондын контракт, эсвэл сая мөр бүхий серверийн логийг шинжлэх үед.
  - `thinkingConfig` ашиглан нарийн төвөгтэй архитектур, уралдааны нөхцөл (race condition), эсвэл аюулгүй байдлын аудитын бодлын гүнийг удирдах үед.
  - Том хэмжээний давтагддаг контекстийг `cachedContent`-оор кэшилж токен зардлыг бууруулах үед.
  - Бодит цагийн аудио/видео урсгал, визуал UI аудит, эсвэл Google Search Grounding-тай судалгаа хийх үед.
- **Хэрэгжүүлэх зөвлөмж**: Swarm Fan-Out үед дэд агентууд руу бүтэн харилцан ярианы түүхийг биш, зөвхөн `<250` токены `CONTEXT_MAP.md` хэсгийг дамжуулж токены үр ашгийг хадгална.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[KV-Cache Prefix Optimizer]]
- [[Context Window Engineer]]
- [[Adaptive Model Cascade]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\gemini-agent-booster\SKILL.md`
