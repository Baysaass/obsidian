---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/parallel-tool-orchestrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Parallel Tool Orchestrator

## Гол санаа
Орчин үеийн frontier AI загварууд нэг эргэлт (turn) дотор олон tool дуудлагыг зэрэг үүсгэх чадвартай боловч тэдгээрийг дарааллаар (sequential) гүйцэтгэх нь сүлжээний илүү эргэлт үүсгэж хоцролтыг (latency) эрс нэмэгдүүлдэг. **Parallel Tool Orchestrator** нь MCP batching (`vibes_batch`), алдааг тусгаарлах `Promise.allSettled()`, хамаарлын DAG шинжилгээ болон read-only / mutating үйлдлийн тусгаарлалт ашиглан олон tool дуудлагыг аюулгүйгээр зэрэг гүйцэтгэж, агентлаг урсгалын хоцролтыг $\ge 60\%$ бууруулах архитектур юм.

## Дэлгэрэнгүй

### 1. Зэрэгцээ Batching архитектур
```text
MODEL EMITS MULTIPLE TOOL CALLS
              │
              ▼
┌───────────────────────────────┐
│ MCP BATCH DISPATCHER          │  vibes_batch wrapper
└─────────────┬─────────────────┘
              │
    ┌─────────┼─────────┐
    ▼         ▼         ▼
  TOOL 1    TOOL 2    TOOL 3     Executed simultaneously
  (AST)     (Mem)     (SQL)      via Promise.allSettled()
    │         │         │
    └─────────┼─────────┘
              ▼
┌───────────────────────────────┐
│ AGGREGATED BATCH RESULT       │  Амжилттай үр дүн ба тусгаарлагдсан алдаанууд
└───────────────────────────────┘
```

### 2. Хатуу хамгаалалтын дүрэм (Hard Guardrails)
1. **Isolated Fault-Domain (`Promise.allSettled`)**: Бие даасан зэрэгцээ дуудлагуудыг заавал `Promise.allSettled()` эсвэл тусгаарлагдсан worker pool-оор гүйцэтгэнэ. Нэг алдаа гарахад бусад зэрэгцээ хүсэлтийг унагадаг `Promise.all()`-ийг хэзээ ч ашиглахгүй.
2. **Read-Only / Side-Effect Concurrency Split**: Зөвхөн idempotent, гаж нөлөөгүй (side-effect-free) унших/хайх багажууд (AST хайлт, санах ой шалгах, SQL уншилт) л зэрэгцээ ажиллах эрхтэй. Файл бичих, өгөгдлийн сан шинэчлэх, төлбөр татах зэрэг төлөв өөрчлөх (mutating) үйлдлүүд race condition-оос сэргийлэхийн тулд дарааллаар эсвэл two-phase locking-ээр ажиллана.
3. **Throttled Concurrency Ceiling & Timeout**: Нэг эргэлтэд зэрэг ажиллах дээд хязгаар $C_{\max} \le 5$ дуудлага, глобал эргэлтийн хугацааны хязгаар $\le 15{,}000\text{ ms}$ байна (холболт шавхагдах болон API rate limit-ээс сэргийлнэ).
4. **DAG Dependency Validation**: Хэрэв $B$ багажийн оролт $A$ багажийн гаралт дээр тулгуурладаг ($A \to B$) бол сохроор зэрэг илгээхийн оронд топологи дарааллаар үе шат болгон салгана.

### 3. NFR зорилтууд ба TypeScript хэрэгжүүлэлт
- **Хоцролтын бууралт**: Олон tool дуудлагатай эргэлт дээр дараалсан гүйцэтгэлтэй харьцуулахад $\ge 60\%$ хурдасна.
- **Тогтвортой байдал**: $0$ unhandled rejection буюу гацсан background процесс, $100\%$ partial failure recovery (амжилттай үр дүнг хадгалж, алдааг RFC 9457 бүтцээр тусгаарлана).

```typescript
export interface ToolCall {
  tool: string;
  arguments: Record<string, any>;
}

export interface BatchResult<T = any> {
  batchSize: number;
  successful: number;
  failed: number;
  results: Array<{
    tool: string;
    success: boolean;
    data?: T;
    error?: string;
  }>;
}

export async function executeParallelBatch(
  calls: ToolCall[],
  executor: (call: ToolCall) => Promise<any>
): Promise<BatchResult> {
  if (!Array.isArray(calls) || calls.length === 0) {
    throw new Error('Batch calls must be a non-empty array.');
  }

  const executed = await Promise.allSettled(
    calls.map(async (c) => {
      const data = await executor(c);
      return { tool: c.tool, success: true, data };
    })
  );

  const results = executed.map((res, i) => {
    if (res.status === 'fulfilled') return res.value;
    return {
      tool: calls[i].tool,
      success: false,
      error: res.reason?.message || 'Execution error'
    };
  });

  const successful = results.filter(r => r.success).length;
  return { batchSize: calls.length, successful, failed: calls.length - successful, results };
}
```

### 4. Загвар шилжилтийн тэсвэрлэлт (Availability Fallback)
- Загвар хоорондын шилжилт хийх үед (`Gemini 4 -> Gemini 3.8 Flash`, `Claude Opus 5.5 -> Claude Opus 4.6`) tool calling схем алдагдахгүй байх нөхцөлийг хангана.
- Шалгалтын команд: `vibes skill exec parallel-tool-orchestrator <audit|eval|verify|generate|blueprint>` болон `node scripts/check-anti-slop.js --strict`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - AI агент нэг алхамд AST тэмдэгт, санах ой, SQL схем зэрэг олон шалгалтын багажийг зэрэг дуудах загвар зохиох үед.
  - Fan-Out / Fan-In олон дэд агенттай swarm топологи ажиллуулах үед.
  - Олон шатлалт ажлын урсгалын хоцролтыг багасгаж, хэсэгчилсэн алдаа гарсан ч үндсэн гогцоог унагалгүй үргэлжлүүлэх шаардлагатай үед.
- **Хэрэгжүүлэх зарчим**: Унших төрлийн бие даасан дуудлагуудыг үргэлж `executeParallelBatch` болон `vibes_batch`-аар багцалж, харин өгөгдөл өөрчилдөг болон хамааралтай дуудлагуудыг DAG шатаар цувуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Multi-Agent Orchestration]]
- [[MCP Server Architecture]]
- [[Event-Driven & Async Queues]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\parallel-tool-orchestrator\SKILL.md`
