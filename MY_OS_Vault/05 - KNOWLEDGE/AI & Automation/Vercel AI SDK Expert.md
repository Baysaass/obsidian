---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/vercel-ai-sdk-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Vercel AI SDK Expert

## Гол санаа
Энэхүү ур чадвар нь **Vercel AI SDK (Core & UI)** ашиглан React 19 болон Next.js 16 дээр production түвшний AI аппликейшн хөгжүүлэх цогц архитектурыг тодорхойлдог. Энэ нь олон төрлийн LLM нийлүүлэгчдийг (`@ai-sdk/anthropic`, `@ai-sdk/openai`, `@ai-sdk/google`) нэгдсэн интерфэйсээр холбож, текст болон бүтэцлэгдсэн өгөгдлийг stream хийх (`streamText`, `streamObject`), олон алхамт tool calling (`maxSteps`) ажиллуулах, мөн клиент талд `useChat`/`useCompletion` болон Generative UI үзүүлэх боломжийг олгодог. Ингэснээр Frontend & UI Swarm дотор AI-ийн хүнд логикийг хүртээмжтэй, хурдан вэб интерфэйс рүү найдвартай хөрвүүлдэг.

## Дэлгэрэнгүй

### 1. Архитектур: Core (Server) ба UI (Client)
Vercel AI SDK нь сервер ба клиентийн давхаргыг HTTP SSE / Data Stream Protocol-оор холбодог:
- **Client Layer**: `useChat`, `useCompletion`, Generative UI React компонентууд (optimistic updates, stream reader, tool invocation төлөв).
- **Server Route / Action**: `streamText(...)` болон `streamObject(...)` ашиглан LLM-тэй харьцаж, `.toDataStreamResponse()` эсвэл `createDataStreamResponse`-ээр хариу дамжуулна.

### 2. Гол чадамж ба Хэрэгжүүлэлтийн дүрэм
- **Provider Abstraction**: `Claude Sonnet 5.5 / Fable 5.1`, `Gemini 4 Argon / Pro`, `OpenAI GPT-5.6 Sol`, `Grok 4.7`, Ollama хооронд кодын бүтцийг эвдэлгүй шилжинэ.
- **Multi-Step Tool Calling (`maxSteps`)**: Next.js 16 Route Handler дээр `streamText` нь `zod` схемээр тодорхойлогдсон `tool()`-уудыг `maxSteps: 10` хүртэл давталттай дуудаж, `onStepFinish` hook-оор алхам бүрийн `finishReason` болон token зарцуулалтыг хянана.
- **Structured Data Streaming**: Zod схем ашиглан `generateObject` эсвэл `streamObject`-оор type-safe бүтэцлэгдсэн JSON өгөгдлийг клиент рүү шууд дамжуулна.
- **Prompt Cache Control Pinning**: Том статик систем prompt болон олон алхамт tool давталт дээр `providerOptions.anthropic.cacheControl: { type: 'ephemeral' }` тохируулж KV-cache ашиглалтыг нэмэгдүүлснээр TTFT-ийг 90% хүртэл хурдасгана.
- **Availability Fallback Discipline**: `gemini-4-argon` / `gemini-4-pro` загвар алдаа өгвөл `gemini-3.8-flash` руу, `claude-opus-5.5` алдаа өгвөл `claude-opus-4.6` руу систем уналтгүй шилжих ёстой.
- **Stream Cancellation**: Клиент холболтоо тасалсан үед upstream token үүсгэлтийг зогсоох ёстой.

### 3. Next.js 16 Route Handler загвар
```typescript
// app/api/chat/route.ts
import { anthropic } from '@ai-sdk/anthropic';
import { streamText, tool } from 'ai';
import { z } from 'zod';

export const maxDuration = 60;

export async function POST(req: Request) {
  const { messages } = await req.json();
  const result = streamText({
    model: anthropic('claude-sonnet-5.5-20261022'),
    messages,
    maxSteps: 10,
    providerOptions: {
      anthropic: { cacheControl: { type: 'ephemeral' } },
    },
    tools: {
      calculateMetrics: tool({
        description: 'Computes analytical metrics from raw time series data',
        parameters: z.object({
          datasetId: z.string().min(1),
          metricType: z.enum(['p95_latency', 'error_rate', 'throughput']),
        }),
        execute: async ({ datasetId, metricType }) => ({ datasetId, metricType }),
      }),
    },
  });
  return result.toDataStreamResponse();
}
```

### 4. Sovereign Гүйцэтгэл, Токен хэмнэлт ба NFR гэрээ
| Хэмжүүр | Стандарт шаардлага |
| :--- | :--- |
| **Model Cascade** | `Gemini 4 (Carbon/Hydrogen/Neon/Argon/Pro)`, `Grok 4.7 High Fast`, `Claude Sonnet/Opus 5.5`, `GPT-5.6 Sol` |
| **Fallback** | `Gemini 4 -> Gemini 3.8 Flash`; `Claude Opus 5.5 -> Claude Opus 4.6` |
| **KV-Cache** | Статик заавар, схемийг эхэнд бэхлэх (`kv-cache-prefix-optimizer`), Swarm Fan-Out үед `<250` token зүсмэл |
| **NFR Гэрээ** | P99 API Gateway Latency < 85ms, OpenAPI 3.1 / TypeSpec parity, RFC 9457 Problem Details, Idempotency-Key |
| **CLI / MCP** | `vibes skill exec vercel-ai-sdk-expert <audit|eval|verify|generate|blueprint>` / `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate` |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: React 19 / Next.js 16 дээр харилцан ярианы чат, streaming completion, Generative UI, эсвэл Zod схемтэй бүтэцлэгдсэн өгөгдөл гарган авах AI функц хөгжүүлэх үед ашиглана.
- **Хэрэгжүүлэх дараалал**:
  1. Route Handler дээр `maxDuration` тохируулж, `streamText` + `zod` tool-ууд болон `maxSteps` ашиглан олон алхамт логикийг бич.
  2. Статик `system` prompt дээр `cacheControl: { type: 'ephemeral' }` идэвхжүүлж хоцрогдол болон зардлыг бууруул.
  3. Клиент талд `useChat` / `useCompletion` ашиглан өгөгдлийг бодит хугацаанд урсгаж, холболт тасрахад урсгалыг цуцалдаг байхаар тохируул.
  4. Шалгалтыг `node scripts/check-anti-slop.js --strict`-ээр баталгаажуул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Vector DB RAG Expert]]
- [[Voice AI Realtime Agent]]
- [[Senior Frontend]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\vercel-ai-sdk-expert\SKILL.md`
