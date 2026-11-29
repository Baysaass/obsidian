---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/automation)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Automation

## Гол санаа
Төлөвлөсөн автоматжуулалт (Scheduled Automation) гэдэг нь cron хуваарийн дагуу арын горимд ажиллаж, гүйцэтгэл бүрд цоо шинэ агентын харилцан яриа (`agentapi new-conversation`) эхлүүлдэг `"builtin": "schedule"` төрлийн sidecar тохиргоо юм. Энэ нь UI sidecar, байнгын daemon эсвэл ээлжийн доторх timer-аас эрс ялгаатай бөгөөд зөвхөн давтагдах cron даалгаварт зориулагдсан. Хэрэглэгчээс шат дараалан хуваарь, цаг, даалгаврын агуулгыг тодруулж, `sidecar.json` файлыг аюулгүй зөвшөөрлийн хязгаарлалттай (`agent_permissions`) үүсгэн, туршилтын гүйцэтгэлээр бодит зөвшөөрлийг баталгаажуулах нь найдвартай автоматжуулалтын гол зарчим юм.

## Дэлгэрэнгүй

### 1. 5 ээлжийн харилцан үйлчлэлийн урсгал (5-Turn Creation Flow)
1. **Turn 1 — Cadence**: `ask_question` ашиглан давтамжийг асуух (`Hourly`, `Daily`, `Weekly`, эсвэл `Custom cron schedule`). Хэрэв хэрэглэгч эхний хүсэлтдээ аль хэдийн дурдсан бол алгасна.
2. **Turn 2 — Time / Day**: Сонгосон давтамжид үндэслэн яг цаг болон өдрийг (`ask_question`) баталгаажуулах (`Daily` -> цаг; `Weekly` -> гариг ба цаг; `Hourly` -> `0 * * * *`; `Custom` -> cron илэрхийлэл).
3. **Turn 3 — Task Prompt**: Даалгавар юу хийх ёстойг энгийн текстээр (open-ended тул `ask_question` ашиглахгүй) асууж, бие даасан (self-contained) prompt болгон боловсруулах.
4. **Turn 4 — Write `sidecar.json`**: `<configDir>/sidecars/<sidecar-id>/sidecar.json` файлыг бичих (`<sidecar-id>` нь `kebab-case`, ж.нь `daily-pr-check`).
5. **Turn 5 — Optional Test Run**: Хэрэглэгч зөвшөөрвөл одоогийн харилцан ярианд даалгаврыг 1 удаа туршиж ажиллуулан шаардлагатай бодит зөвшөөрлүүдийг (`agent_permissions`) нарийн тодорхойлж шинэчилнэ.

### 2. Cron хуваарь ба Цагийн бүсийн дүрэм
- **Формат**: 5 талбарт cron илэрхийллийн өмнө заавал IANA цагийн бүс (`CRON_TZ=<IANA zone>`) бичнэ (`PST`, `+02:00` гэх мэт товчлол/offset хэрэглэхгүй).
  - Өдөр бүр 09:00: `CRON_TZ=America/New_York 0 9 * * *`
  - Ажлын өдрүүдэд 09:00: `CRON_TZ=America/New_York 0 9 * * 1-5`
  - Цаг тутам: `CRON_TZ=America/New_York 0 * * * *`
- **Бие даасан Prompt (Self-contained prompt)**: Гүйцэтгэл бүр өмнөх санах ойгүй шинэ харилцан яриа эхлүүлдэг тул өгөгдлийн эх сурвалж, хийх үйлдэл болон хүссэн гаралтын форматыг бүрэн тодорхой бичнэ.

### 3. `sidecar.json` бүтэц ба хатуу шаардлагууд
```json
{
  "builtin": "schedule",
  "args": [
    "CRON_TZ=America/New_York 0 9 * * *",
    "agentapi",
    "new-conversation",
    "--",
    "Check open pull requests in the repository and summarize any with failing CI checks or pending review comments."
  ],
  "restart_policy": "always",
  "display_name": "Daily PR Status Check",
  "description": "Every day at 9:00 AM (America/New_York), checks open pull requests and summarizes failing checks or review comments.",
  "agent_permissions": {
    "access_grants": [
      "command(gh pr list)",
      "command(gh pr view)"
    ]
  }
}
```
- **Түлхүүр үгсийн дүрэм**: Зөвхөн `snake_case` талбарууд (`restart_policy`, `display_name`, `agent_permissions`, `access_grants`, `workspace_uris`) ашиглана. `"builtin": "schedule"` үед `"restart_policy": "always"` байна.
- **`args` бүтэц**: `args[0]` нь заавал `CRON_TZ=<zone> <cron>` мөр байна; prompt-ийн өмнө заавал `"--"` тусгаарлагч тавина; локал скрипт бол үнэмлэхүй зам (absolute path) ашиглах ба түр зуурын (ephemeral) workspace дотор `sidecar.json` эсвэл скрипт хадгалахгүй.
- **Зөвшөөрлийн хамгаалалт (Least Privilege)**:
  - Зөвхөн орчинд бодитой байгаа, туршилтаар баталгаажсан эрхийг бичнэ: `command(<binary_and_subcommand>)`, `read_file(<absolute_path>)`, `write_file(<absolute_path>)`, `mcp(<server_name>/<tool_name>)`, `read_url(<domain>)`.
  - `command(*)`, `read_file(*)`, `read_file(/)`, `write_file(*)`, `mcp(*)`, `read_url(*)` зэрэг өргөн wildcard-ийг хатуу хориглоно.
- **Идэвхжүүлэх хязгаарлалт**: Агент `user_config.json`-д `"enabled": true` болгох эсвэл sidecar-ийг өөрөө асаах ёсгүй; хэрэглэгчийг `[Open Automations Dashboard](sidecar://dashboard)` руу чиглүүлж, **`<display_name>`**-ээр нь олж идэвхжүүлэхийг сануулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Хэрэглэгч "өглөө бүр имэйлийг минь хураангуйл", "даваа гариг бүр ажлын жагсаалт явуул", `/automation` команд гэх мэт тогтмол давтамжтай даалгавар үүсгэх үед ашиглана.
- **Хэзээ ашиглахгүй вэ**: Нэг удаагийн таймер эсвэл ярианы дундах хүлээлтэд (`schedule` tool ашиглана), эсвэл тасралтгүй ажиллах daemon/UI sidecar үүсгэхэд ашиглахгүй.
- **Найдвартай байдлын зөвлөмж**: Автоматжуулалт ажиллах үед зөвшөөрөгдөөгүй бүх команд автоматаар татгалзагддаг тул үүсгэсний дараа заавал **туршилтын гүйцэтгэл (test run)** санал болгож, яг шаардлагатай `access_grants`-ийг баталгаажуулан бичих нь практикт хамгийн үр дүнтэй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Cron Scheduler Expert]]
- [[Proactive Background Watcher]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\automation\SKILL.md`
