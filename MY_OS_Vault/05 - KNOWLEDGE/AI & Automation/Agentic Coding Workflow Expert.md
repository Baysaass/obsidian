---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/agentic-coding-workflow-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Agentic Coding Workflow Expert

## Гол санаа
**Agentic Coding Workflow Expert** нь AI-д суурилсан бие даасан код бичих, олон агентын сүрэг (*multi-agent code swarms*) зохион байгуулах, өөрөө засагдах CI/CD (*self-healing CI/CD*) болон автомат PR хяналтын үйлдвэрлэлийн стандарт хүрээ юм. Код үүсгэлтийг санамсаргүй текст гаргалт бус **Plan → Implement → Verify → Refine** давталт, AST мэдлэгийн граф, тусгаарлагдсан git worktree болон хүний хяналтын хаалга (*Human-in-the-Loop gates*)-аар удирдсанаар өндөр найдвартай, техникийн өргүй код үйлдвэрлэнэ.

## Дэлгэрэнгүй

### 1. Үндсэн 8 Бүрэлдэхүүн хэсэг ба Загварууд

| Бүрэлдэхүүн | Гол механизм ба Аргачлал |
| :--- | :--- |
| **1. Agentic Code Generation** | Single-file vs Multi-file (API гэрээ уялдуулах); Context-aware completion (codebase knowledge graph асуух); **Plan → Implement → Verify → Refine** давталт |
| **2. Multi-Agent Code Swarms** | **Fan-out**: Frontend, Backend, Test, Review агентууд зэрэг ажиллах; **Shared Workspace**: зэрэгцээ хөгжүүлэлтэд зориулсан `git worktree`; **Director Agent**: зөрчил арилгах, нэгтгэх (жишээ нь CrewAI sequential `Architect → Implementer → QA Guardian` + Pydantic structured output) |
| **3. Spec-to-Code Pipeline (TDD)** | PRD-ээс эхлээд acceptance criteria гаргах → эхэлж unit/integration тест үүсгэх → тестийг давах код бичих → coverage шалгах |
| **4. Self-Healing CI/CD** | CI лог/stack trace шинжлэх → root-cause тогтоох → patch үүсгэх → заавал тусдаа `auto-fix-<timestamp>` branch дээр commit хийж PR нээх (`main` рүү шууд push хийхгүй) |
| **5. Agentic Code Review** | Impact analysis (модуль хоорондын нөлөө), Security (CVE, SQLi, dependency audit), Performance (bundle max KB, nested loop / Big-O), Style (strict types) |
| **6. Codebase Knowledge Graph** | `tree-sitter` ашиглан AST задлах → call graph, import tree, type hierarchy үүсгэх → RAG-д зориулж embed хийх → зөвхөн өөрчлөгдсөн файл дээр incremental шинэчлэх |
| **7. Code Agent Memory** | Төслийн дүрэм, архитектурын шийдвэр, өмнөх алдаанаас суралцах (*correction learning*), `session-memory-manager`-аар сесс хоорондын ой санамж хадгалах |
| **8. Human-in-the-Loop Gates** | Confidence threshold (өндөр бол auto-apply, бага бол зөвшөөрөл авах), эрсдэлтэй diff preview, эвдэх өөрчлөлтийн баталгаажуулалт, гацсан үед хүн рүү шилжүүлэх (*escalation*) |

### 2. Хатуу хязгаарлалт ба Инвариантууд (Hard Guardrails)
1. **Isolated Branch & Git Worktree**: Агентууд өөрчлөлтийг зөвхөн тусгай feature branch эсвэл тусгаарлагдсан `git worktree` дотор хийнэ; `main`/production branch рүү шууд бичихийг хориглоно.
2. **Pre-Commit Anti-Slop & Syntax Gate**: Commit эсвэл diff санал болгохоос өмнө заавал синтакс болон `node scripts/check-anti-slop.js --strict` шалгалтаар оруулна (`TODO`, `...rest of code` зэрэг placeholder хориотой).
3. **Bounded Self-Healing Loop**: CI/CD болон тест засварын давталт дээд тал нь **2 оролдлого (`maxRetries <= 2`)**-оор хязгаарлагдана; хязгааргүй токен шатаах рекурсив давталт хориотой.
4. **High-Impact Human Escalation**: Өгөгдлийн сангийн багана/хүснэгт устгах (`DROP TABLE`, `DROP COLUMN`), нууц түлхүүр (*credential*) өөрчлөх, эсвэл breaking API гэрээний өөрчлөлт заавал зогсож хүний баталгаажуулалт авна.

### 3. NFR, Модель ба Tooling
- **Инвариантууд**: AST өөрчлөлтийн нөлөөллийн радиус `<= 1` модуль, git worktree цэвэрлэгээ `100%`, автомат self-heal амжилтын хувь `>= 90%`.
- **Availability Fallback**: `Gemini 4` → `Gemini 3.8 Flash`; `Claude Opus 5.5` → `Claude Opus 4.6`.
- **CLI / MCP**: `vibes skill exec agentic-coding-workflow-expert <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Олон модулийг хамарсан шинэ функц хөгжүүлэхдээ Frontend, Backend, Test, Review агентуудыг зэрэгцээ (*fan-out/fan-in*) ажиллуулах үед.
- PRD-ээс шууд TDD тест болон баталгаажсан код гаргадаг Spec-to-Code дамжуулах хоолой барих үед.
- GitHub Actions/CI дээр гарсан алдааг лог шинжилгээгээр оношилж, автоматаар fix branch дээр PR үүсгэдэг өөрөө эдгэрэх CI систем нэвтрүүлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Multi-Agent Orchestration]]
- [[Autonomous TDD Debugger]]
- [[Living Codebase AST Graph]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\agentic-coding-workflow-expert\SKILL.md`
