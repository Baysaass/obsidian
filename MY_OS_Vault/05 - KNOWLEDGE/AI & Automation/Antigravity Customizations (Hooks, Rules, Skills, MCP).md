---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/agy-customizations)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Antigravity Customizations (Hooks, Rules, Skills, MCP)

## Гол санаа
**Antigravity Customization System** нь ерөнхий зориулалтын AI агентыг тухайн төслийн кодын сан, дүрэм журам, ажлын урсгалд мэргэшсэн хос программист болгон хувиргах цогц тохиргооны систем юм. Энэ нь **Rules**, **Skills**, **Plugins**, **Hooks**, болон **MCP Servers** гэсэн 5 үндсэн төрлөөр агентын зан төлөвийг удирдаж, **progressive disclosure** ба **deduplication** механизмаар context window-ийг хэт ачаалахаас хамгаалдаг.

## Дэлгэрэнгүй

### 1. Тохиргооны 5 төрөл (Customization Types)

| Төрөл | Тохиргооны файл / хавтас | Хамрах хүрээ (Scope) | Хэрэглэх зорилго |
| :--- | :--- | :--- | :--- |
| **Rules** | `GEMINI.md`, `AGENTS.md` | Contextual / Hierarchical | Кодын хэв маяг, API хязгаарлалт, орон нутгийн дүрэм мөрдүүлэх |
| **Skills** | `skills/<name>/SKILL.md` | On-Demand (Progressive) | Олон шатлалт процедур, runbook, tool ажлын урсгал заах |
| **Plugins** | `plugins/<name>/plugin.json` | Bundle | Холбогдох skill, rule, MCP тохиргоог нэг багц болгох |
| **Hooks** | `hooks.json` | Lifecycle Event | Агентын ажиллагааны тодорхой мөчид shell команд/скрипт ажиллуулах |
| **MCP Servers** | `mcp_config.json` | Tool Integration | Гаднын үйлчилгээ ба тусгай tool нийлүүлэгчтэй холбох |

### 2. Илрүүлэх байршил ба Ачаалах дараалал (Discovery & Precedence)

- **Илрүүлэх 3 түвшин**:
  1. **Workspace Customizations**: Төслийн үндсэн `.agents/` (эсвэл `.agent/`, `_agents/`, `_agent/`) хавтас — VCS-д хадгалж багтайгаа хуваалцахад тохиромжтой.
  2. **Directory & Project Hierarchical**: Агент одоогийн ажиллаж буй хавтаснаас (CWD) repository-ийн үндэс (`.git`) хүртэл өгсөн `GEMINI.md`, `AGENTS.md`, `.agents/rules/*.md`, `.agents/rules.json`, `.agents/skills/*/SKILL.md`, `.agents/skills.json` файлуудыг ачаална.
  3. **Global Configuration**: `~/.gemini/config/` — машин дээрх бүх төсөлд үйлчилнэ.
- **Ачаалах эрэмбэ (Өндөр -> Бага)**:
  1. **Workspace Project** (CWD -> repo root шаталсан хайлт)
  2. **Declared Configurations** (workspace-ийн `skills.json` эсвэл `plugins.json`)
  3. **Global Discovery** (`~/.gemini/config/`)
  4. **Built-in Customizations** (апп-тай дагалдах суурилагдсан skill-үүд, нэрээр нь холбогдоно)
  5. **Global Declared Configurations** (глобал JSON тохиргоо)

### 3. Хэрэгжилтийн зарчим: Progressive Disclosure ба Deduplication
- **Progressive Disclosure**: Context window дүүрэхээс сэргийлж **Skills**-ийн зөвхөн нэр ба тайлбарыг л урьдчилан оруулдаг; бүрэн `SKILL.md` агуулга нь модель эсвэл хэрэглэгч идэвхжүүлсэн үед л ачаалагдана. **Rules** дээр зөвхөн `always_on` дүрмүүд байнга ачаалагдах ба `trigger: model_decision` дүрмүүд мөн шаардлагатай үед л орно.
- **Deduplication**: Бүх тохиргоо (ялангуяа дүрмүүд) бодит файлын замаар нь давхцал арилгагддаг тул нэг харилцан ярианы ээлжинд нэг дүрмийн файл хэзээ ч хоёр удаа ордоггүй.

### 4. Lifecycle Hooks (`hooks.json`) ба JSON Configs (`skills.json`, `plugins.json`)
- **`hooks.json` үйл явдлууд (Events)**:
  - `SessionStart` (хавтгай массив), `PreInvocation`, `PostInvocation`, `Stop` (хавтгай массив).
  - `PreToolUse`, `PostToolUse`: `matcher` regex (`"*"`, `"run_command"`, `"run_command|view_file"`, `"browser_.*"`) болон `hooks` бүлэг ашиглана.
- **Hook гэрээ (stdin / stdout camelCase JSON)**:
  - `stdin`-ээр `conversationId`, `workspacePaths`, `transcriptPath`, `artifactDirectoryPath`, `modelName`, `lastUserInput`, `hookEventName`, `cwd` болон `toolCall` орж ирнэ. Plugin-тэй хамт ирэх command hook нь `PLUGIN_ROOT` ба `PLUGIN_DATA` орчны хувьсагч хүлээн авна.
  - `PreToolUse` `stdout`-аар `decision` (`"allow"`, `"deny"`, `"ask"`, `"force_ask"`), `reason`, `permissionOverrides`, мөн tool-ийн аргументыг дээд түвшинд өөрчлөх `overwrite` буцааж болно.
- **`skills.json` / `plugins.json`**: Стандарт бус хавтас дахь тохиргоог `entries` (`path` нь нэг түвшин гүн скан хийнэ, `include_only`, `exclude`) болон `inherits` ашиглан бүртгэнэ. Замууд нь `/`-ээр эхэлбэл absolute, `~/`-ээр эхэлбэл home-relative, үгүй бол repo root-оос тооцогдоно.

## Практикт хэрэглэх нь
- **Багийн стандартыг төсөлд бэхлэхэд**: Төслийн үндсэнд `.agents/rules/*.md` болон `.agents/skills/<name>/SKILL.md` үүсгээд Git-д хадгал; хуваалцсан хавтас бол `.agents/skills.json`-оор холбо.
- **Аюулгүй байдал ба авто-шалгалт нэмэхэд**: `.agents/hooks.json` дотор `PreToolUse` (жишээ нь аюултай команд блоклох `decision: "deny"`) эсвэл `PostToolUse` (linter/formatter ажиллуулах) тохируул.
- **Context хэмнэхийн тулд**: Тогтмол биш зааварчилгааг `always_on` rule биш харин тодорхой тайлбартай **Skill** болгон хадгал.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[AI LLM Integration Expert]]
- [[MCP Server Architecture]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\agy-customizations\SKILL.md`
