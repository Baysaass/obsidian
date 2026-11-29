---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/antigravity_guide)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Google Antigravity Platform Guide & Sitemap

## Гол санаа
**Google Antigravity (AGY)** нь AI-агентыг анхдагч хөдөлгүүрээ болгосон хөгжүүлэлтийн цогц платформ бөгөөд **Antigravity CLI (`agy`)**, **Antigravity IDE**, **Antigravity 2.0 (Electron desktop app)** болон **Antigravity Python SDK** гэсэн дөрвөн үндсэн гадаргуугаар ажилладаг. Энэхүү гарын авлага нь офлайн лавлагаа баримтууд (`references/*.md`) болон албан ёсны `.md` толин хуудсуудын (`https://antigravity.google/llms.txt`) хосолсон ухаалаг хайлтын (Smart Hybrid Retrieval) бүтцийг тодорхойлдог. Платформын боломжууд, зөвшөөрлийн бодлого, тохиргооны зам болон програмчлагдсан агент удирдлагыг зөв ашиглахад энэхүү газрын зураг зайлшгүй хэрэгтэй.

## Дэлгэрэнгүй

### 1. Платформын 4 үндсэн гадаргуу (Surfaces Architecture)

| Гадаргуу | Төрөл ба үүрэг | Гол боломж ба тохиргоо |
| :--- | :--- | :--- |
| **Antigravity CLI (`agy`)** | Терминалд суурилсан хөнгөн TUI интерфэйс | `agy` команд ажиллуулж нээнэ; гарахдаа `Ctrl+D Ctrl+D`, `/exit` эсвэл `/quit`; флаг харах `agy --help`; TUI дотор `/help`; тохиргооны файл `~/.gemini/antigravity-cli/settings.json`. |
| **Antigravity IDE** | VS Code суурьтай бие даасан AI-first IDE | Гурван горим: (A) Passive **Antigravity Tab** (Autocomplete, Supercomplete, Tab to Jump, Tab to Import), (B) Instructive **Inline Command** (`Cmd+I` / `Ctrl+I`), (C) Collaborative **Sidebar Chat**, **Agent Mode**, **Planning Mode**. Inline Code Lenses, Visual Diff Overlays, Diagnostic Auto-Fix болон `<project-root>/.agents/` тохиргоог дэмжинэ. |
| **Antigravity 2.0** | IDE-ээс хамааралгүй Electron десктоп програм | Зүүн цэс: New Conversation, Projects, Scheduled Tasks (cron ба one-time timer), Skills & Customizations, Settings. Chat Canvas нь `/` slash commands, `@` mentions (файл, хавтас, терминал, дүрэм, MCP), чирж тавих медиаг дэмжинэ. HTML Auxiliary Pane нь Subagents, Background Tasks, Artifacts, Files Changed, Terminals харуулна. |
| **Antigravity Python SDK** | Програмчлалаар агент ажиллуулах Python сан | GitHub `google-antigravity/antigravity-sdk-python`, суулгахдаа `pip install google-antigravity` (платформд тохирсон compiled runtime binary агуулна). |

### 2. Antigravity 2.0 Зөвшөөрөл ба Аюулгүй байдлын бодлого
- **Global Settings**: Model Selection (Gemini Flash, Gemini Pro, Gemini Next), **Tool Execution Policy** (`always-proceed`, `request-review`, `strict`, `proceed-in-sandbox`), Terminal Sandbox, **Non-Workspace File Access** (`allow`, `ask`, `deny`), **Internet Access Policy** (`allow`, `ask`, `deny`), Permission Grants, Command Allowlist/Denylist, Browser Allowlist.
- **Project-Level Settings**: Төсөл идэвхтэй үед глобал тохиргоог дарж ажиллах File Access, Internet Access, Sandbox Mode, Auto-Execution Policy болон төслийн хүрээний Permission Grants.

### 3. Antigravity Python SDK-ийн үндсэн загвар
`Agent` анги нь бинар файл илрүүлэх, tool холбох, hook бүртгэх болон бодлогыг `async with` контекстээр удирдана. Анхдагчаар read-only горимд ажилладаг бөгөөд бичих хэрэгсэл (`run_command`, `edit_file`) нээхэд `CapabilitiesConfig()` дамжуулна:

```python
import asyncio
import sys
from google.antigravity import Agent, LocalAgentConfig, CapabilitiesConfig

async def main():
    config = LocalAgentConfig(
        system_instructions="You are an expert assistant for codebase navigation.",
        capabilities=CapabilitiesConfig(),
    )
    async with Agent(config) as agent:
        response = await agent.chat("Write a short python script to list files.")
        async for token in response:
            sys.stdout.write(token)
            sys.stdout.flush()
```
Бодолтын урсгал болон хэрэгслийн дуудалтыг `response.thoughts` ба `response.tool_calls` ашиглан бодит цагт хянаж, `run_interactive_loop(agent)`-аар интерактив чат эхлүүлнэ.

### 4. Smart Hybrid Retrieval ба Албан ёсны Sitemap (`.md` толь)
Бүх баримт бичгийн хуудас нь HTML-ээс хамаагүй бага хэмжээтэй `.md` хувилбартай тул шууд `.md` URL-аас татаж уншина:
- Бүх хуудасны индекс: `https://antigravity.google/llms.txt`
- Үндсэн хуудсууд: `getting-started.md`, `skills.md`, `rules.md`, `hooks.md`, `plugins.md`, `sidecars.md`, `mcp.md`, `ide/browser.md`, `permissions.md`, `sandbox.md`, `changelog.md` (`https://antigravity.google/docs/` дор)
- CLI баримт: `https://antigravity.google/docs/features.md`, `cli/best-practices.md`, `cli/reference.md`
- Тусламж: `https://antigravity.google/support` (`.md` толь байхгүй)

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Antigravity (`agy` CLI, Antigravity IDE, Antigravity 2.0, Python SDK)-ийн тохиргоо, slash команд, зөвшөөрлийн бодлого, skills/rules/hooks/MCP холболт, эсвэл сүүлийн өөрчлөлтийн тэмдэглэл (`changelog.md`) шалгах үед ашиглана.
- **Хэрэглээний зөвлөмж**:
  - Асуулт ямар гадаргууд хамаарахаас хамаарч эхлээд харгалзах офлайн `references/*.md` файлыг уншина.
  - Нарийвчилсан эсвэл хамгийн сүүлийн үеийн мэдээлэл (Vertex AI интеграц, шинэ CLI флаг, release notes) шаардлагатай үед HTML биш, заавал `.md` өргөтгөлтэй албан ёсны URL-аас татаж баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Anti-Slop Craftsmanship & 40 UI-Code Rules]]
- [[API Design Expert]]
- [[Model Context Protocol (MCP)]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\antigravity_guide\SKILL.md`
