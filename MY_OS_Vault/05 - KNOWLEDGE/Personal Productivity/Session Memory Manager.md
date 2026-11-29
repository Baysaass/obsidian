---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/session-memory-manager)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/productivity
---

# Session Memory Manager

## Гол санаа
`session-memory-manager` нь AI агентын сессийн санах ойг (session memory lifecycle) бүхэлд нь удирдах хянагч бөгөөд сессийн эхэнд төслийн контекстийг хэмнэлттэй ачаалах, ажиллагааны явцад архитектурын зураглал (`CONTEXT_MAP.md`) болон сургамжийн граф (`LEARNING_GRAPH.md`)-ийг шинэчлэх, сессийн төгсгөлд хэт авсаархан YAML checkpoint үүсгэн дараагийн сесс эсвэл өөр загвар руу (handoff) шилжүүлэх үүрэгтэй. Ингэснээр урт хугацааны хөгжүүлэлтийн явцад контекст цонх дүүрэх, токен үрэх болон агентын хий үзэгдэл (hallucination) үүсэхээс сэргийлдэг.

## Дэлгэрэнгүй

### Оркестраци ба Хамтран ажиллах ур чадварууд
- **Дээд удирдлага (Upstream)**: `brainstorming` болон `zero-to-prod-orchestrator` (Phase 1–8 Master Lifecycle)-ийн дор төслийн тогтвортой санах ойг хариуцна.
- **Хамтрагч ур чадварууд**: `prd-architect` (PRD/ERD хадгалах), `living-codebase-ast-graph` (AST графыг `CONTEXT_MAP.md`-тэй синхрончлох), `agentic-memory-architect` (урт хугацааны санах ой), `multi-agent-orchestration` (Swarm Fan-Out үеийн контекст зүсэлт), `anti-slop` (<300 токен хатуу хязгаар).

### Хатуу дүрэм ба NFR гэрээ (Hard Guardrails & NFR)
- **Checkpoint токены тааз**: `CHECKPOINT.md` доторх блок **≤ 300 токен** (эсвэл 1,500 тэмдэгт) байх ёстой. Бүтэн ярианы түүх эсвэл урт код хуулж тавихыг хориглоно.
- **Контекст зураглалд түүхий код оруулахгүй**: `CONTEXT_MAP.md` нь зөвхөн файлын харьцангуй зам (relative file path) болон 1 өгүүлбэр архитектурын үүргийг хадгална (>30 мөр код оруулах хориотой).
- **Заавал байх Handoff зангуу**: YAML checkpoint бүр `project`, `goal`, `status`, `last_completed`, `next_tasks`, `key_files` талбаруудыг заавал агуулна.
- **NFR гэрээ**: Сесс эхлэх үеийн контекст уншилт (Ingestion Budget) **< 1,500 токен**, checkpoint үүсгэх хугацаа **< 500 ms**, Swarm Fan-Out контекст зүсэлт дуудалт бүрд **< 250 токен** байна.

### 3 Үе шаттай амьдралын мөчлөг (Lifecycle)
1. **Session Start (Ingestion)**: Шинэ сесс эхлэх эсвэл `"start session"` / `"load context"` үед шууд идэвхжинэ.
   - Root эсвэл `.docs/` дотроос `CONTEXT_MAP.md`, `LEARNING_GRAPH.md`, `PRD.md`, `BLUEPRINT.md`/`ARCHITECTURE.md`, `CHECKPOINT.md` болон tech stack файлуудыг (`package.json`, `go.mod`) хайж уншина.
   - Техникийн стек, ачаалсан файлууд болон ойрын зорилгыг илүү үггүйгээр (zero-fluff) баталгаажуулсны дараа үндсэн хүсэлтийг гүйцэтгэнэ.
2. **Active Session (Run)**:
   - **`CONTEXT_MAP.md` шинэчлэх**: Архитектур, хамаарлын граф болон төлөвийн байршлыг шахаж хадгална; засвар хийхээс өмнө BM25/`grep_search` ашиглана; шинэ том компонент/route үүсгэмэгц шууд нэмнэ.
   - **`LEARNING_GRAPH.md` шинэчлэх**: Хэрэглэгч кодын хэв маяг засах, сонголт хэлэх эсвэл төвөгтэй алдаа зассаны дараа `User Stylistic Preferences`, `Hard-Learned Lessons`, `Architectural Decisions` ангилалд биетээр бичнэ. Төсөл дамнасан шийдлийг `<appDataDir>/knowledge` руу хадгална.
3. **Session End (Handoff)**:
   - **Өдөөгч (Triggers)**: Мессеж > 30, контекст цонх > 70% дүүрсэн, томоохон milestone дууссан, эсвэл `"save checkpoint"` / `"handoff"` гэх үед.
   - **Хадгалах шатлал**: 1) `CHECKPOINT.md` (root), 2) `.agents/CHECKPOINT.md`, 3) Clipboard эсвэл Supabase notes.

### Стандарт Checkpoint болон Subagent зүсэлтийн загвар
```yaml
# CHECKPOINT — [Project Name] — [Date]
project: "[Name]"
goal: "[One-line goal]"
status: "[e.g., 60% — backend API done]"
stack: "[Tech Stack]"
last_completed:
  - "[Most recent task]"
next_tasks:
  - "[Immediate next task]"
blockers: "[Blockers or 'none']"
key_files:
  - "[path/to/critical.ts]"
env_needed: "[List of vars]"
notes: "[Critical context]"
```
Өөр загвар руу (Gemini, Claude, GPT) шилжихдээ `RESUME CONTEXT` загвараар `Goal`, `Current Status`, `Tech Stack`, `Completed`, `Next Tasks`, `Critical Files to Read First`, `Known Constraints`, `Do NOT` хэсгүүдийг дамжуулна. Мөн TypeScript дээр `serializeCompactCheckpoint()` функц нь UTF-8 байтыг `3.8`-д хувааж токеныг тооцон `maxTokenBudget = 200` дотор багтааж, `buildSubagentContextSlice()` функц нь тухайн домэйнд (`frontend`, `backend`, `database`, `security`, `ai`) хамаарах дээд тал нь 8 файлын мэдээллийг шүүж subagent-д дамжуулдаг.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Олон ээлж (turn) үргэлжилсэн нарийн төвөгтэй кодчилол, олон агент оролцсон Swarm Fan-Out ажиллагаа, эсвэл контекст цонх 70%-иас хэтэрч шинэ чат/өөр LLM руу ажил шилжүүлэх шаардлагатай үед заавал ашиглана.
- **Хэрэглээний зөвлөмж**: Статик заавар ба схемийг prompt-ийн эхэнд бэхлэн KV-cache ашиглалтыг нэмэгдүүлж (`kv-cache-prefix-optimizer`), хэрэглэгчийн өгсөн залруулга бүрийг "санаж авлаа" гэж амлахын оронд `LEARNING_GRAPH.md` файлд шууд бичиж үлдээнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Personal Productivity]]
- [[Context Window Engineer]]
- [[KV-Cache Prefix Optimizer]]
- [[Multi-Agent Orchestration]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\session-memory-manager\SKILL.md`
