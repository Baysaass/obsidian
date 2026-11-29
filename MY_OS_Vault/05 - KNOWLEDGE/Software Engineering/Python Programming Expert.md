---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/python-programming-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Python Programming Expert

## Гол санаа
**Python 3.13 / 3.14+** стандарт нь орчин үеийн өндөр бүтээмжтэй бэкэнд микросервис, AI пайплайн болон асинхрон API хөгжүүлэлтийг шинэ түвшинд гаргасан. Үүнд GIL-гүй чөлөөт олон урсгалт гүйцэтгэл (**free-threaded `python3.13t`**), **Tier-2 JIT** хурдасгуур, **PEP 695/696** төрлийн синтакс, **`asyncio.TaskGroup`** бүтэцлэгдсэн зэрэгцээ ажиллагаа, **FastAPI 0.115+**, **Pydantic v2**, async **SQLAlchemy 2.0**, болон Rust дээр бичигдсэн хурдан **`uv`** багц удирдагч багтана. Эдгээр нь кодын найдвартай байдал, төрлийн аюулгүй байдал болон гүйцэтгэлийг нэг дор хангадаг.

## Дэлгэрэнгүй

### 1. Python хувилбарын матриц
| Хувилбар | Төлөв | Гол шинэчлэлүүд |
| :--- | :--- | :--- |
| **Python 3.14** | Latest Release | PEP 696 төрлийн анхдагч утга (`[TKey, TValue = dict]`), PEP 749 deferred annotation evaluation, Tier-2 JIT оновчлол |
| **Python 3.13** | Stable LTS | Free-threaded build (no-GIL: `python3.13t`, `sys._is_gil_enabled()`), copy-and-patch JIT, сайжруулсан REPL |
| **Python 3.12** | Supported | PEP 695 төрлийн параметр (`class Foo[T]:`), `type` alias түлхүүр үг |
| **Python 3.11** | Security only | `asyncio.TaskGroup`, `ExceptionGroup` (`except*`), `asyncio.timeout` |

### 2. Орчин үеийн багаж хэрэгсэл: `uv` ба `Ruff`
`uv` нь `pip`, `pip-tools`, `virtualenv`, `pyenv`, `poetry`-г орлож 10–100 дахин хурдан ажилладаг:
```bash
uv init my-service --app && cd my-service
uv add fastapi pydantic pydantic-settings "sqlalchemy[asyncio]>=2.0" asyncpg httpx
uv add --group dev ruff mypy
uv add --group test pytest pytest-asyncio coverage
uv lock && uv sync --frozen
uv run pytest -v
```
`pyproject.toml` дээр `ruff` (`E`, `W`, `F`, `I`, `UP`, `B`, `SIM`, `ASYNC`, `RUF`) болон `pytest` (`asyncio_mode = "auto"`) тохиргоог нэгтгэнэ.

### 3. Төрлийн аюулгүй байдал ба Pydantic v2
- **PEP 695/696:** `class CacheStore[TKey, TValue = dict]:` болон `type DatabaseRecord[ID: int | str] = dict[str, ID]` ашиглан илүү цэвэр ерөнхий төрөл бичнэ.
- **Pydantic v2:** `Annotated[int, Field(gt=0)]`, `SecretStr`, `@computed_field`, `ConfigDict` / `model_config` ашиглах ба багц өгөгдлийг өндөр хурдаар шалгахдаа `TypeAdapter(list[UserResponse]).validate_python(data)` ашиглана. Хуучирсан v1 `.dict()`, `.parse_obj()`, `@validator`-ийг хориглоно.

### 4. FastAPI 0.115+, Async SQLAlchemy 2.0 ба RFC 9457
- **Connection Pool & Lifespan:** `create_async_engine(..., pool_size=20, max_overflow=10, pool_recycle=1800)` болон `@asynccontextmanager async def lifespan(app: FastAPI)` дотор хаалтын цэвэрлэгээ (`await engine.dispose()`) хийнэ.
- **Алдааны стандарт (RFC 9457 Problem Details):** Алдааны хариуг `media_type="application/problem+json"` төрлөөр `type`, `title`, `status`, `detail`, `instance` талбартай буцаана.
- **Pessimistic Row Locking & Deadlock Prevention:** Зэрэгцээ үлдэгдэл шилжүүлэг дээр AB-BA deadlock-оос сэргийлэхийн тулд мөрийн ID-г эрэмбэлж (`sorted([sender_id, receiver_id])`), `async with session.begin():` дотор `.order_by(...).with_for_update()` ашиглана.

### 5. Бүтэцлэгдсэн зэрэгцээ ажиллагаа (Structured Concurrency)
Хязгааргүй `asyncio.gather()` эсвэл хуучирсан `asyncio.wait_for`-ийн оронд `asyncio.TaskGroup` ба `asyncio.timeout` ашиглана:
```python
try:
    async with asyncio.TaskGroup() as tg:
        tasks = {s: tg.create_task(fetch_metrics(s, url)) for s, url in endpoints.items()}
except* TimeoutError as eg:
    print(f"Timed out: {eg.exceptions}")
except* httpx.HTTPError as eg:
    print(f"HTTP failure: {eg.exceptions}")
```

### 6. Заавал мөрдөх дүрмүүд (Hard Guardrails)
1. **Зөвхөн Pydantic v2 native API:** `model_validate`, `model_dump`, `TypeAdapter`, `@field_validator`, `ConfigDict` ашиглах.
2. **TaskGroup + timeout:** Алдаа гарсан үед зэрэгцээ даалгаврууд тодорхой цуцлагдах (deterministic cancellation) нөхцөлийг хангах.
3. **`async def` route дотор sync I/O хориглох:** `requests.get()`, `time.sleep()`-ийн оронд `httpx.AsyncClient`, `asyncio.sleep()`, `asyncpg` ашиглах.
4. **Canonical lock ordering:** `SELECT ... FOR UPDATE` (`with_for_update()`) хийхийн өмнө ID-г заавал эрэмбэлэх.
5. **Reproducible `uv.lock`:** `uv sync --frozen` ба `ruff` (`target-version = "py313"`) ашиглах.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Python 3.13/3.14+ дээр өндөр ачаалалтай FastAPI/Litestar API, асинхрон микросервис, AI агент бэкэнд, CPU-хүнд тооцооллыг GIL-гүй олон урсгалаар гүйцэтгэх, эсвэл гүйлгээний аюулгүй PostgreSQL (`asyncpg` + SQLAlchemy 2.0) систем бүтээхэд ашиглана.
- **Синерги ба шалгалт:** Type-safe AI агентад `pydantic-ai-expert`, OpenAPI 3.1/TypeSpec гэрээнд `api-design-expert` болон `autonomous-api-drift-healer`, тест ба чанарын хяналтад `pytest -v` (`autonomous-tdd-debugger`) ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Pydantic AI Expert]]
- [[Database ORM & Migrations]]
- [[API Design Best Practices]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\python-programming-expert\SKILL.md`
