---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/mcp-server-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# MCP v1.x Server Architecture

## Гол санаа
**MCP v1.x Server Architecture** нь **Model Context Protocol (MCP v1.x)** стандартын дагуу AI агент болон ботуудад зориулсан үйлдвэрлэлийн түвшний tools, resources, болон prompt templates-ийг аюулгүй, өндөр хурдтайгаар бүтээх архитектурын стандарт юм. Энэ нь TypeScript дээр `@modelcontextprotocol/sdk` (`McpServer` + `zod`), Python дээр `FastMCP` (`Pydantic`) ашиглахыг заавал болгож, OAuth 2.1 баталгаажуулалт, хатуу схем шалгалт, Row-Level Security (RLS), Idempotency болон Stdio / Streamable HTTP (SSE) тээвэрлэлтийг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. Албан ёсны SDK стандарт
- **TypeScript:** `@modelcontextprotocol/sdk` (`McpServer` өндөр түвшний абстракци + `zod` схем шалгалт, `SSEServerTransport` / Streamable HTTP).
- **Python:** `FastMCP` (FastAPI төстэй бүтэц, `Pydantic` модель, `Context`, `stdio` болон streamable HTTP дэмжлэг).

### 2. Үйлдвэрлэлийн жишээ загварууд (Canonical Patterns)
**TypeScript (`McpServer` + `SSEServerTransport`):**
```typescript
import { McpServer, ResourceTemplate } from '@modelcontextprotocol/sdk/server/mcp.js';
import { SSEServerTransport } from '@modelcontextprotocol/sdk/server/sse.js';
import express from 'express';
import { z } from 'zod';

const server = new McpServer({
  name: 'enterprise-analytics-mcp',
  version: '1.0.0',
});

server.tool(
  'calculate_metrics',
  'Calculates business analytics metrics across timeframes',
  {
    metricName: z.enum(['arr', 'churn', 'cac', 'ltv']).describe('The metric to compute'),
    quarter: z.string().regex(/^Q[1-4]-202[0-9]$/).describe('Target quarter, e.g., Q1-2026'),
  },
  async ({ metricName, quarter }) => {
    const mockData = { arr: '$2.4M', churn: '1.2%', cac: '$450', ltv: '$9,200' };
    return {
      content: [{ type: 'text', text: JSON.stringify({ metric: metricName, quarter, value: mockData[metricName] }) }],
    };
  }
);

server.resource(
  'system_health',
  new ResourceTemplate('system://health/{service}', { list: undefined }),
  async (uri, { service }) => ({
    contents: [{
      uri: uri.href,
      text: JSON.stringify({ service, status: 'HEALTHY', latencyMs: 14, timestamp: new Date().toISOString() }),
    }],
  })
);
```

**Python (`FastMCP` + `Pydantic`):**
```python
from fastmcp import FastMCP, Context
from pydantic import BaseModel, Field
from typing import Literal

mcp = FastMCP("enterprise-vault-mcp", dependencies=["pydantic"])

class QueryParams(BaseModel):
    account_id: str = Field(..., description="UUID of customer account")
    status_filter: Literal["active", "suspended", "all"] = Field("active", description="Status filter")

@mcp.tool(name="fetch_account_summary", description="Retrieves account telemetry and balance")
async def fetch_account_summary(params: QueryParams, ctx: Context) -> str:
    ctx.info(f"Auditing request for account: {params.account_id}")
    return str({"account_id": params.account_id, "balance_usd": 125430.50, "tier": "enterprise", "status": params.status_filter})

@mcp.resource("config://app-settings")
def get_app_settings() -> str:
    return '{"environment": "production", "rate_limit_rpm": 600, "region": "ap-southeast-1"}'

if __name__ == "__main__":
    mcp.run(transport="stdio")
```

### 3. Аюулгүй байдал ба үйл ажиллагааны 5 хамгаалалт (Guardrails)
1. **OAuth 2.1 & Bearer Authentication:** Session token-ийг тээвэрлэлтийн холболттой уяж, tool ажиллуулахаас өмнө эрхийг (claims) баталгаажуулах.
2. **Schema Strictness:** Төрөлгүй (untyped) оролт хориглоно; бүх аргумент тодорхой төрөл, хязгаар, тайлбартай (`zod` / `Pydantic`) байж LLM-ийн дуудалтын нарийвчлалыг хангана.
3. **Row-Level Security (RLS):** Tenant болон хэрэглэгчийн контекстийг өгөгдлийн сангийн давхарга хүртэл дамжуулах.
4. **Circuit Breakers & Rate Limits:** Нэг эргэлтэд (turn) дараалсан tool дуудалтыг хязгаарлаж төгсгөлгүй давталтаас (infinite loops) сэргийлэх.
5. **Idempotency:** Өгөгдөл өөрчилдөг буюу устгадаг бүх tool заавал `idempotency_key` аргумент шаардана.

### 4. Агент клиент талаас хэрэглэх ба зэрэгцээ гүйцэтгэл
- **Агент клиентын 4 дүрэм:**
  1. Боломжгүй гэж таамаглахаас өмнө `list_resources` эсвэл `mcp_config.json`-оос динамик tool илрүүлэлт хийх.
  2. SQL бичихээс өмнө заавал `list_tables` эсвэл `get_schema` дуудах (хүснэгт таахгүй).
  3. Домен дамнасан урсгал холбох (GitHub MCP → код хайх → тест/засвар → PR үүсгэх).
  4. Гаднын сервер рүү хязгааргүй хурдан давталт хийхгүй байх.
- **Massive Parallel Execution & Fallback:** Олон tool зэрэг дуудагдахад (`Promise.all`, `asyncio.gather`) дарааллаар саатуулахгүй боловсруулна. Загварын квот эсвэл хүртээмжийн алдаа гарахад `Gemini 4` → `Gemini 3.8 Flash`, `Claude Opus 5.5` → `Claude Opus 4.6` руу тасалдалгүй шилжинэ.
- **NFR ба Anti-Slop шаардлага:** API Gateway P99 latency `< 85ms`, OpenAPI 3.1 / TypeSpec схемийн нийцэл, RFC 9457 Problem Details алдааны формат, `kv-cache-prefix-optimizer` болон `node scripts/check-anti-slop.js --strict` шалгалт.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** AI агентуудад зориулж tools, resources, prompt templates нээж өгөх MCP сервер бүтээх, backend API/DB/файлын системийг аюулгүй MCP tool болгон холбох, эсвэл санхүүгийн/үйлдвэрлэлийн эмзэг өгөгдөлтэй stateful (resource subscription, log tailing) сервер аудит хийхэд.
- **Анхаарах зүйлс:** Сервер бүр эхнээсээ хатуу Zod/Pydantic схемтэй, төлөв өөрчлөх үйлдэл бүр `idempotency_key`-тэй, багц query-үүд зэрэгцээ гүйцэтгэлтэй (`Promise.all` / `asyncio.gather`) байх ёстой.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[MCP App Development (Interactive Tool UI)]]
- [[MCP Client Sampling & Multi-Model Critic]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\mcp-server-architect\SKILL.md`
