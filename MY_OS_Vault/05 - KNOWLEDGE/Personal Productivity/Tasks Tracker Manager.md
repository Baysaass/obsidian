---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/tasks-tracker-manager)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/productivity
---

# Tasks Tracker Manager

## Гол санаа
Tasks Tracker Manager нь Practical Insurance дижитал төслийн Kanban Tasks Tracker дээрх даалгавруудыг MCP (Model Context Protocol) сервер болон файлын синхрончлолоор дамжуулан автоматжуулж удирдах зориулалттай систем юм. Энэ нь багийн гишүүдийн даалгавар үүсгэх, төлөв шинэчлэх, дэд даалгавар (subtask) тэмдэглэх үйлдлийг нэгдсэн JSON өгөгдлийн сан болон frontend дэлгэцтэй шууд уялдуулдаг. Ингэснээр төслийн явцыг гар ажиллагаа багатай, цэгцтэй, бодит цагийн байдлаар хянах боломж бүрдэнэ.

## Дэлгэрэнгүй

### Өгөгдлийн сан ба MCP Серверийн Бүтэц
- **Өгөгдлийн сан**: `e:\hobby\05_Work\Practical digital\tasks_tracker\tasks.json`
- **Frontend Sync файл**: `e:\hobby\05_Work\Practical digital\tasks_tracker\js\tasks-data.js`
- **MCP Сервер**: `e:\hobby\05_Work\Practical digital\tasks_tracker\mcp-server\index.js`
- **MCP Server Name**: `tasks-tracker` (Бүртгэгдсэн тохиргоо: `~/.gemini/config/mcp_config.json`)

### MCP Tools ба Тэдгээрийн Боломжууд
| Tool нэр | Үүрэг | Гол параметрүүд / Үйлдэл |
| :--- | :--- | :--- |
| `tasks_create_task` | Шинэ даалгавар үүсгэх | `title`, `description`, `priority`, `category`, `assignee`, `status`, `subtasks` (`string[]`), `files` (`string[]`) |
| `tasks_list_tasks` | Даалгавруудыг харах | Шүүлтүүрээр эсвэл бүх даалгаврыг жагсаах |
| `tasks_update_task` | Даалгавар шинэчлэх | Одоо байгаа даалгаврын мэдээллийг засах |
| `tasks_add_subtask` | Дэд даалгавар нэмэх | Тодорхой даалгаварт шинэ дэд даалгавар холбох |
| `tasks_toggle_subtask` | Дэд даалгаврын төлөв солих | `done: true` (хийсэн) эсвэл `done: false` (дутуу) болгох |
| `tasks_delete_task` | Даалгавар устгах | Сонгосон даалгаврыг системээс устгах |

### Даалгаврын Атрибутуудын Зөвшөөрөгдөх Утгууд (`tasks_create_task`)
- **`priority`**: `Urgent` | `High` | `Medium` | `Low`
- **`status`**: `not-started` | `in-progress` | `done`
- **`category`**: `UX - Agent` | `UX - Merchant` | `Төлбөр тооцоо` | `Бүтээгдэхүүн` | `Шинэ боломж` | `Интеграц / ERP` | `Бүтээгдэхүүн тохиргоо`
- **`assignee`**: `Өсөхбаяр` | `Энх-Оргил` | `Бат-Оргил` | `Отгончимэг` | `Цэнд` | `Алтайбаатар`

## Практикт хэрэглэх нь
- Practical Insurance дижитал төслийн Kanban самбар дээр шинэ ажил бүртгэх, хариуцагч болон ач холбогдол (`priority`) оноох үед `tasks_create_task` дуудна.
- Ажлын явцыг шалгах, аль даалгавар ямар төлөвт (`not-started`, `in-progress`, `done`) байгааг шүүж харахдаа `tasks_list_tasks` ашиглана.
- Том даалгаврыг жижиг алхмуудад хувааж хянах бол `tasks_add_subtask`, гүйцэтгэсэн алхмыг хаах бол `tasks_toggle_subtask` ашиглан `tasks.json` болон `tasks-data.js` хоорондын төлөвийг синхрон байлгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Personal Productivity]]
- [[MCP Server Architect]]
- [[Tasks & Kanban Workflow]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\tasks-tracker-manager\SKILL.md`
