---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/local-slm-edge-ai-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Local SLM Edge AI Expert

## Гол санаа
**Local SLM & Edge AI** нь жижиг хэлний загварууд (1B–4B Small Language Models) болон вектор embedding загваруудыг үүлэн API дуудахгүйгээр хэрэглэгчийн хөтөч болон edge орчинд шууд ажиллуулах архитектур юм. **WebGPU**, **Transformers.js v3**, **WebLLM**, болон **ONNX Runtime Web** технологийг ашигласнаар үүлэн API-ийн зардлыг тэглэх, хувийн өгөгдөл гадагш алдагдахаас 100% хамгаалах (zero cloud data leakage), мөн интернэтгүй (offline) орчинд ч хурдан хариу өгөх AI боломжуудыг бүтээдэг.

## Дэлгэрэнгүй

### 1. Гол чадамжууд ба Ажиллах загварууд
1. **Client-Side SLM Execution**: Квантлагдсан 1B–4B загварууд (`Llama 3.2 1B/3B`, `Gemma 2 2B`, `Phi-3.5 Mini`, `Qwen 2.5 1.5B/3B`)-ийг WebGPU-ээр хөтөч дотор ажиллуулна.
2. **In-Browser Embeddings**: `Transformers.js v3` ашиглан `all-MiniLM-L6-v2` эсвэл `bge-small-en-v1.5` загвараар локал вектор үүсгэнэ.
3. **Hybrid Edge-Cloud Fallback**: Хэрэглэгчийн төхөөрөмж WebGPU дэмжихгүй эсвэл VRAM хүрэлцэхгүй үед серверийн API руу автоматаар шилжинэ.
4. **Zero-Latency PII Masking**: Гаднын үүлэн LLM рүү асуулга явуулахаас өмнө нууц мэдээллийг (нууц үг, карт, хувийн дугаар) хэрэглэгчийн төхөөрөмж дээр локалаар нууцална.

### 2. Хэрэгжүүлэлтийн үндсэн загварууд

#### А. Хөтөч доторх Embedding (`@huggingface/transformers`)
```typescript
import { pipeline, env } from '@huggingface/transformers';

env.allowLocalModels = false;
env.useBrowserCache = true;

let embedder: any = null;

export async function getLocalEmbedding(text: string): Promise<number[]> {
  if (!embedder) {
    embedder = await pipeline('feature-extraction', 'Xenova/all-MiniLM-L6-v2', {
      dtype: 'fp32',
      device: 'webgpu',
    });
  }
  const output = await embedder(text, { pooling: 'mean', normalize: true });
  return Array.from(output.data);
}
```

#### Б. Хөтөч доторх Чат Хөдөлгүүр (`@mlc-ai/web-llm`)
```typescript
import * as webllm from '@mlc-ai/web-llm';

export async function createLocalChatEngine(onProgress?: (report: webllm.InitProgressReport) => void) {
  if (!('gpu' in navigator)) {
    throw new Error('WebGPU is not supported in this browser. Fallback to cloud API.');
  }
  const engine = await webllm.CreateMLCEngine('Llama-3.2-1B-Instruct-q4f32_1-MLC', {
    initProgressCallback: onProgress,
  });
  return {
    generateResponse: async (prompt: string): Promise<string> => {
      const reply = await engine.chat.completions.create({
        messages: [{ role: 'user', content: prompt }],
        temperature: 0.2,
      });
      return reply.choices[0]?.message.content || '';
    },
  };
}
```

### 3. Хэрэгжүүлэлтийн шалгах хуудас ба Хатуу дүрмүүд (Guardrails)
- **WebGPU Capability Detection Floor**: Санах ой хуваарилахаас өмнө заавал `'gpu' in navigator` болон adapter чадамжийг шалгаж, дэмжихгүй бол cloud fallback руу шилжүүлнэ.
- **Persistent Model Shard Caching**: Загварын жин (weights) болон ONNX графуудыг **IndexedDB** эсвэл **Cache API**-д хадгалж, таталтын явцын (progress bar) мэдээллийг хэрэглэгчид ил тод харуулна; дахин ороход дахин татахгүй.
- **Local Client PII Scrubbing**: Hybrid горимд үүл рүү хүсэлт илгээхийн өмнө мэдрэмтгий өгөгдлийг заавал локалаар цэвэрлэнэ.
- **Main Thread Non-Blocking**: UI гацаахгүйн тулд инференц, токен стриминг, embedding тооцооллыг **Web Workers** эсвэл WebGPU compute pipeline дотор гүйцэтгэнэ (INP $\le 50\text{ms}$).

### 4. NFR Зорилтууд
- **Local Embedding Latency**: $\le 30\text{ms}$.
- **WebGPU TTFT (Time-to-First-Token)**: $\le 150\text{ms}$.
- **Zero PII Cloud Leakage**: Гадагш гарах өгөгдлийн 100% нь урьдчилан цэвэрлэгдсэн байх.

## Практикт хэрэглэх нь
- Offline ажиллах шаардлагатай PWA апп, хайлтын авто-бөглөлт эсвэл локал семантик хайлт (in-browser RAG) бүтээхэд ашиглана.
- GDPR/нууцлалын өндөр шаардлагатай тул хэрэглэгчийн текст өгөгдлийг сервер рүү илгээлгүй ангилах, товчлох эсвэл PII цэвэрлэх шаардлагатай үед хэрэглэнэ.
- Энгийн богино даалгавруудыг хэрэглэгчийн төхөөрөмж рүү шилжүүлж, үүлэн LLM API-ийн зардлыг бууруулах hybrid архитектурт ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[LLM FinOps Router]]
- [[LLM Observability Expert]]
- [[PWA Offline-First Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\local-slm-edge-ai-expert\SKILL.md`
