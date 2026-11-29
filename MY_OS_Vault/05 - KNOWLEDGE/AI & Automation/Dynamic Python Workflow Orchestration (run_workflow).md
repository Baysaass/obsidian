---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/run-workflow)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Dynamic Python Workflow Orchestration (run_workflow)

## Гол санаа
`run_workflow` нь олон агентийг Python кодоор удирдаж `agent`, `parallel`, `pipeline`, `phase` примитивүүдээр зохион байгуулах динамик ажлын урсгалын хэрэгсэл юм. Энэ нь олон файл, модуль эсвэл шалгалтын өнцөг рүү зэрэгцээ (fan-out) ажил тараагаад үр дүнг нэгтгэх, эсвэл дараалсан шаталсан урсгал ажиллуулах үед гар аргаар олон subagent дуудахын оронд цэвэр, давтагдахуйц оркестраци хийх боломж олгодог.

## Дэлгэрэнгүй

### 1. Дуудах журам ба скриптийн орчин
- **Дуудах хэлбэр**: `Script` (inline) эсвэл `ScriptPath` (жишээ нь scratch хавтсанд хадгалсан `.py` файлын абсолют зам) параметрүүдийн яг нэгийг нь өгч, UI-д харагдах `Description` тодорхойлно. Оролтын өгөгдлийг `Args` JSON объектоор дамжуулж скрипт дотор `args` dict-ээр уншина (`workflow.json` байвал схемээр шалгана).
- **Асинхрон ба синхрон горим**: Анхдагчаар background-д ажиллаж дуусах үед мэдэгдэнэ; хурдан `call_tool` fan-out скрипт дээр `WaitMsBeforeAsync` (10000 мс хүртэл) өгч нэг эргэлт дотор хариу авч болно.
- **Python орчин (Python 3.8+)**: Тусдаа `python3` процесст ажиллана. Top-level `await` болон `async def` дэмжинэ. `CONVERSATION_ID`, `STEP_INDEX`, `WORKSPACES` (анхдагч нь `WORKSPACES[0]`), `Cwd` хувьсагчуудтай. Суулгасан library workflow-уудыг импортлож болох ч локал модулиуд импортлогдохгүй. `log()` нь `Logs:` хэсэгт, `print()`/`stderr`/сүүлийн илэрхийллийн `repr` нь `Output:` хэсэгт буцна.

### 2. Гол примитивүүд ба параметрүүд
| Примитив | Үүрэг ба зан төлөв |
| :--- | :--- |
| `log(*args)` | Workflow-ийн гаралт болон UI-д мөр нэмнэ. |
| `phase(name)` | Нэрлэсэн үе шат эхлүүлж, дараагийн лог ба агентуудыг бүлэглэнэ. |
| `agent(prompt=None, schema=None, role=None, type_name="self", workspace="inherit", model=None)` | Агент тодорхойлно. `await agent(prompt, schema)` нь нэг удаа ажиллуулж хариу буцаана; `a = agent(...)` дараа нь `await a(prompt, schema)` нь харилцан яриаг хадгална. |
| `parallel(items, fn)` | Элемент бүрд `fn(item)`-ийг зэрэгцээ ажиллуулж дарааллаар нь үр дүн буцаана. Нэг нь унавал бусад нь цуцлагдана. |
| `pipeline(items, fn)` | Элемент бүрд `fn(item)`-ийг дараалан нэг нэгээр нь хүлээж ажиллуулна. |
| `trajectory(...)` | `run_workflow` эхлэхээс өмнөх алхмуудыг шүүнэ (`last`, `types`, `tools`, `min_index`, `max_index`). |

- **`schema` (заавал)**: JSON schema (`{"type": "string"}` гэх мэт). Агент `finish` tool-ээр үр дүнгээ буцааж схемээр шалгуулна; `finish` дуудахгүй дуусвал workflow унана.
- **`workspace`**: `"inherit"` (одоогийн), `"branch"` (зэрэгцээ код засварт тусдаа clone), `"share"` (repository хуваалцсан workspace).
- **`model`**: `"inherit"`, `"flash_lite"`, `"flash"`, `"pro"` (хөнгөн, олон fan-out ажилд бага tier ашиглана).

### 3. Анхаарах зан төлөв ба каноник жишээ
- Workflow агентууд нь subagent биш main agent бөгөөд скриптийг болон бие биеэ харахгүй тул бүх контекстийг `prompt` дотор бүрэн өгнө.
- `trajectory()` зөвхөн `run_workflow` эхлэхээс өмнөх алхмуудыг буцаана; санах ойгоос чөлөөлөгдсөн алхам `status == "CLEARED"`, `output == None` байдаг тул шаардлагатай бол `transcript.jsonl` / `transcript_full.jsonl`-аас уншина.

```python
phase("Discover")
files = await agent(
    "List the Go files under pkg/foo that call Bar(). Paths only.",
    schema={"type": "array", "items": {"type": "string"}},
)

phase("Review")
reviews = await parallel(files, lambda f: agent(
    f"Review {f} for misuse of Bar(). Reply in 3 bullets or 'OK'.",
    schema={"type": "string"},
    role=f"Review {f}",
))
for r in reviews:
    log(r)
```

## Практикт хэрэглэх нь
- Даалгавар олон бие даасан хэсэгт (файл, модуль, алдаа, ревью өнцөг) хуваагдаж fan-out + aggregate хийх шаардлагатай үед.
- Нэг үе шатны гаралт дараагийн үе шатны оролт болдог шаталсан pipeline бүтээх үед.
- Хэрэглэгч динамик workflow бичих эсвэл ажиллуулахыг хүссэн үед (харин ганц даалгаварт энгийн subagent, хуучин workflow файл шилжүүлэхэд `migrate-workflows` ашиглана).

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Multi-Agent Orchestration]]
- [[Parallel Tool Orchestrator]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\run-workflow\SKILL.md`
