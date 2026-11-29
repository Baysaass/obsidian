---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/pydantic-ai-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Pydantic AI Expert

## Гол санаа
**Pydantic AI** нь Pydantic-ийг бүтээгчдийн хөгжүүлсэн, үйлдвэрлэлийн түвшний **type-safe Python AI agent** бүтээх фрэймворк юм. Төрөл тодорхойгүй, эмзэг текст задлах (prompt-and-parse) аргуудаас ялгаатай нь статик төрлийн шалгалт (`Agent[DepsType, ReturnType]`), **Dependency Injection** (`RunContext[Deps]`), Pydantic v2 схемээр баталгаажсан tool параметрүүд болон модель үйлчилгээ үзүүлэгч хооронд хялбар шилжих боломжийг олгодог. Ингэснээр өгөгдлийн сан, API болон олон агентын урсгалтай ажиллах үед компиляцийн/IDE түвшний аюулгүй байдал ба баталгаатай **structured output** хангагддаг.

## Дэлгэрэнгүй

### 1. Архитектурын бүтэц
- **`Agent[DepsType, ReturnType]`:** Хамаарлын төрөл (`DatabaseDeps` гэх мэт) болон буцаах Pydantic `BaseModel` төрлийг (`result_type`) хатуу тодорхойлно.
- **`RunContext[Deps]`:** Глобал хувьсагч ашиглалгүйгээр `asyncpg.Pool`, HTTP клиент, эсвэл `tenant_id`-г `@agent.tool` болон динамик `@agent.system_prompt` функцүүд рүү аюулгүй дамжуулна.
- **`result.data`:** Загварын гаралтыг автоматаар Pydantic v2 загвараар шалгаж, баталгаажсан объект болгон буцаана.

### 2. Гол хэрэгжүүлэх загварууд (Core Implementation Patterns)

#### Type-Safe Dependency Injection ба Tool Validation
```python
from dataclasses import dataclass
from pydantic import BaseModel, Field
from pydantic_ai import Agent, RunContext

@dataclass
class DatabaseDeps:
    pool: asyncpg.Pool
    tenant_id: str

class UserAnomalyReport(BaseModel):
    user_id: str
    risk_score: float = Field(ge=0.0, le=1.0)
    anomalous_events: list[str]
    action_recommended: str

security_agent = Agent[DatabaseDeps, UserAnomalyReport](
    model='google-gla:gemini-4-argon',
    result_type=UserAnomalyReport,
    system_prompt="You are an automated SecOps auditor."
)

@security_agent.system_prompt
async def add_tenant_context(ctx: RunContext[DatabaseDeps]) -> str:
    return f"Active Tenant ID: {ctx.deps.tenant_id}"
```

#### Model-Agnostic Switching ба Availability Fallback
- Орчноос хамааран үүлэн API (`AnthropicModel`, `GoogleModel`) болон локал хөгжүүлэлтийн **Ollama** (`OllamaModel('qwen2.5-coder:7b')`) хооронд хялбар шилжинэ.
- **Availability Fallback Invariant:** `Gemini 4` загварууд ажиллахгүй үед `agent.override(model='google-gla:gemini-3.8-flash')`, харин `Claude Opus 5.5` үед `claude-opus-4.6` руу алдаагүй шилжинэ.

#### Streaming, Multi-Agent Delegation ба Observability
- **Streaming Validation (`run_stream`):** `async with agent.run_stream(...) as response:` ба `response.stream_structured()` ашиглан токен ирэх явцад хэсэгчилсэн Pydantic загварыг бодит цагт баталгаажуулна.
- **Олон агентын дамжуулалт:** Үндсэн оркестратор агентын `@director_agent.tool` дотроос дэд агентыг `await verifier_agent.run(claim, deps=ctx.deps)` хэлбэрээр дуудан контекстыг тусгаарлана.
- **OpenTelemetry Observability:** `logfire.configure(...)` болон `logfire.instrument_pydantic_ai()` ашиглан токен зарцуулалт, tool-ийн хоцрогдол болон trace-ийг автоматаар бүртгэнэ.

#### Self-Healing Validation (`ModelRetry`) ба `UsageLimits`
`@agent.result_validator` дотор домайны дүрэм зөрчигдвөл (`DROP TABLE`, `TRUNCATE`, эсвэл `CONCURRENTLY`-гүй `CREATE INDEX` гэх мэт) `raise ModelRetry("...")` шидэж загварт өөрийгөө засах боломж олгоно:

```python
from pydantic_ai import ModelRetry
from pydantic_ai.usage import UsageLimits

@migration_agent.result_validator
async def validate_non_destructive_ddl(ctx: RunContext[None], plan: SQLMigrationPlan) -> SQLMigrationPlan:
    if "DROP TABLE" in plan.ddl_statement.upper():
        raise ModelRetry("Destructive DDL is forbidden.")
    return plan

limits = UsageLimits(request_limit=4, total_tokens_limit=6000)
result = await migration_agent.run(spec, usage_limits=limits)
```

#### Offline Deterministic Unit Testing (`TestModel`)
Бодит LLM дуудалгүйгээр CI дээр tool дуудалт болон схемийн задлалтыг шалгахдаа `TestModel` эсвэл `FunctionModel` ашиглана:
```python
from pydantic_ai.models.test import TestModel

with security_agent.override(model=TestModel(call_tools=['query_audit_logs'])):
    result = await security_agent.run("Audit user 456", deps=mock_deps)
    assert result.data is not None
```

### 3. Заавал мөрдөх дүрмүүд (Hard Guardrails)
1. **Хатуу ерөнхий төрөлжүүлэлт:** `Agent[DepsType, ReturnType]` болон `RunContext[DepsType]`-ийг заавал параметрчилж `pyright` / `mypy`-ээр шалгуулна.
2. **Tool дотор глобал төлөв хориглох:** Өгөгдлийн сангийн pool, HTTP клиент, tenant мэдээллийг зөвхөн `ctx.deps`-ээр дамжуулна.
3. **Токен ба хүсэлтийн хязгаар:** Үйлдвэрлэлийн дуудалт бүрт `UsageLimits(request_limit=..., total_tokens_limit=...)` тавина.
4. **Сэргээгдэх алдааг `ModelRetry`-ээр засах:** Схемийн болон семантик дүрэм зөрчигдөхөд `retries` хязгаартайгаар `ModelRetry` ашиглана.
5. **Оффлайн тест:** CI дээр `agent.override(model=TestModel(...))` ашиглаж баталгаажуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Python дээр хатуу төрлийн аюулгүй байдал, өгөгдлийн сан/API хамаарлын шахалт (dependency injection), баталгаатай JSON/Pydantic бүтэцлэгдсэн гаралт, олон агентын handoff болон CI түвшний детерминист тест шаардсан AI агент систем хөгжүүлэхэд ашиглана.
- **Хэрэгжүүлэх арга:** FastAPI болон async SQLAlchemy 2.0 (`python-programming-expert`, `database-orm-expert`), MCP серверүүд (`mcp-server-architect`), мөн токен оновчлолын `kv-cache-prefix-optimizer`-тай хослуулан үйлдвэрлэлийн бэкэндэд нэвтрүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Python Programming Expert]]
- [[Structured Output Contracts]]
- [[Multi-Agent Orchestration]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\pydantic-ai-expert\SKILL.md`
