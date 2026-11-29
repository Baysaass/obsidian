---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/migrate-agent-settings)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Migrate Agent Settings

## Гол санаа
**Migrate Agent Settings** нь Claude Code, Codex, Cursor, Gemini CLI зэрэг бусад AI код бичих агентууд дээрх хэрэглэгчийн MCP серверүүд, skill-үүд, slash командууд, subagent-үүд болон зааварчилгааны файлуудыг (instructions) нэгтгэн Antigravity-ийн цор ганц plugin (`~/.gemini/config/plugins/<plugin-name>/`) болгон шилжүүлэх аргачлал юм. Ингэснээр импортыг бусад тохиргоонд нөлөөлөхгүйгээр бүрэн буцаах, унтраах эсвэл устгах боломжтой бөгөөд анхны эх файлуудыг хэзээ ч өөрчилдөггүй.

## Дэлгэрэнгүй

### 1. Шилжүүлгийн 4 үе шаттай процесс
1. **Step 1: Discover (Илрүүлэх)** — Бусад агентуудын тохиргооны замыг шалгаж, байгаа зүйлсийг бүртгэнэ (байхгүй эх үүсвэрийг алгасна).
2. **Step 2: Confirm (Баталгаажуулах)** — Хэрэглэгчид эх үүсвэр бүрээр нь тоо болон нэрсийг харуулж зөвшөөрөл авна. **Хэрэглэгч Step 2 дээр баталгаажуулахаас өмнө ямар ч файл бичиж болохгүй.**
3. **Step 3: Write (Plugin бичих)** — `~/.gemini/config/plugins/<plugin-name>/` хавтаст шаардлагатай файлуудыг үүсгэнэ.
4. **Step 4: Hand back (Хүлээлгэн өгөх)** — Үүссэн JSON файлуудыг дахин уншиж шалгаад, юу шилжүүлсэн, юуг алгассан болон `[<plugin-name>](customization://<plugin-name>)` холбоосыг хэрэглэгчид өгнө.

### 2. Эх үүсвэрүүдийн бүтэц (Discovery Matrix)

| Source | MCP servers | Skills / commands | Subagents | Instructions |
| --- | --- | --- | --- | --- |
| **Claude Code** | `~/.claude.json` (`mcpServers`); `<workspace>/.mcp.json` | `~/.claude/skills/*/SKILL.md`; `~/.claude/commands/*.md` | `~/.claude/agents/*.md` | `~/.claude/CLAUDE.md` |
| **Codex** | `~/.codex/config.toml` `[mcp_servers.<name>]` | `~/.codex/skills/*/SKILL.md`; `~/.codex/prompts/*.md` | — | `~/.codex/AGENTS.md` |
| **Cursor** | `~/.cursor/mcp.json`; `<workspace>/.cursor/mcp.json` | — | — | `<workspace>/.cursor/rules/*.mdc` |
| **Gemini CLI** | `~/.gemini/settings.json` `mcpServers` | `~/.gemini/commands/**/*.toml` | — | `~/.gemini/GEMINI.md` |

### 3. Шууд хөрвүүлэгдэхгүй зүйлс
- Claude Code-ийн `settings.json` доторх `hooks` болон `permissions` (`Bash`, `Edit` гэх мэт tool нэршил болон зөвшөөрлийн синтакс нь өөр).
- `~/.claude/plugins/` доторх Claude Code plugin болон `~/.gemini/extensions/` доторх Gemini CLI extension-ууд (эдгээрийг `plugin import claude`, `plugin import gemini` CLI командаар шилжүүлнэ).
- Cursor-ийн апп мэдээллийн санд хадгалагддаг user rules болон settings.
- Хуучин SSE тээврийн протоколтой MCP серверүүд (`"type": "sse"`, `/sse`-ээр төгссөн URL) — Streamable HTTP байхгүй бол `npx -y mcp-remote <url>` stdio bridge ашиглахыг санал болгоно.

### 4. Зорилтот Plugin файлын стандарт ба дүрэм
- **`plugin.json`**: Зөвхөн `name`, `displayName`, `version`, `description` талбаруудтай байна (бусад талбар чимээгүй хасагдана).
- **`mcp_config.json`**: Сервер бүрт зөвшөөрөгдөх түлхүүрүүд: `command`, `args`, `env`, `cwd`, `url`, `headers`, `disabled`, `variables`. Бүх `cwd` зам нь абсолют (absolute) байх ёстой (`${workspaceFolder}`, `$HOME`, `~`, `${CLAUDE_PLUGIN_ROOT}` зэргийг урьдчилан задлах).
- **`rules/`**: Зааварчилгааны эх үүсвэр бүрт нэг файл (`rules/claude.md`, `rules/codex.md`) үүсгэж, эхэнд нь `trigger: always_on` frontmatter тавина. Cursor-ийн `.mdc` дүрмүүдийг `alwaysApply: true` -> `always_on`, `globs` -> `trigger: glob`, `description` -> `trigger: model_decision`, аль нь ч үгүй бол `trigger: manual` болгож хөрвүүлнэ. Дүрмийн файл бүр 24 KB-аас хэтрэхгүй байна.
- **Нууцлал ба Аюулгүй байдал**: Token, API key, нууц үгийг чатад хэзээ ч хэвлэхгүй; зөвхөн түлхүүрийн нэрээр дурдана. Хэрэв MCP сервер `variables` зарласан бол plugin анхнаасаа **disabled** төлөвтэй үүснэ.

## Практикт хэрэглэх нь
- Хэрэглэгч Claude Code, Codex, Cursor, эсвэл Gemini CLI дээрх өмнөх тохиргоо, MCP сервер, skill болон дүрмүүдээ Antigravity руу импортлох хүсэлтэй үед ашиглана.
- Marketplace-ээс бэлэн plugin суулгах эсвэл цоо шинэ plugin зохиох үед хэрэглэхгүй (үүнд `plugin` skill-ийг ашиглана).
- Workspace-ийн дотоод тохиргоо (`.mcp.json`, `.cursor/rules/`) нь глобал plugin руу орвол бүх workspace-т үйлчлэх тул хэрэглэгчээс заавал лавлаж баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Migrate Workflows]]
- [[MCP Server Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\migrate-agent-settings\SKILL.md`
