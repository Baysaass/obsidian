---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/swarm_pane)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Swarm Live Pane Visualization

## Гол санаа
`/swarm` сессийн үед Swarm UI-ийн Overview самбар нь самбар (board) болон гишүүдийн жагсаалтаас (roster) автоматаар бүтэцлэгддэг тул тусдаа narrator агент ажиллуулах шаардлагагүй байдаг. **Swarm Live Pane Visualization** (`swarm_pane`) нь coordinator-т эхний ажилчдыг нэмэхийн өмнө ачаалж, төлөвлөгөөний `plan.json` файл болон харагдахуйц UI өөрчлөлтийн screenshot тэмдэглэгээний дүрмийг тогтоох заавар юм. Энэ хоёр энгийн бүтцийг дагаснаар хэрэглэгч swarm-ийн зорилго, үр дүнд суурилсан ажлын бүлгүүд болон харааны өөрчлөлтийн цаг хугацааны хэлхээсийг (timeline) ойлгомжтой харах боломжтой болдог.

## Дэлгэрэнгүй

### 1. Narrator-гүйгээр ажиллах зарчим
- Swarm UI-ийн шинэ Overview нь `narrator`-ийг орлодог тул **хэрэглэгч нэрээр нь тусгайлан хүсээгүй бол `narrator` нэмэхгүй**.
- `swarm_pane` зөвхөн идэвхтэй `/swarm` сессийн `coordinator`-т зориулагдсан (бусад нөхцөлд ачаалахгүй).

### 2. Төлөвлөгөөний файл (`plan.json`) бичих стандарт
Ажилчдыг нэмсний дараа `<appData>/brain/<your conversation id>/.system_generated/swarm/plan.json` замд бичнэ:
```json
{
  "goal": {"title": "Fix Hub split pane layouts", "line": "Audit, fix, then verify in both themes."},
  "tasks": {"auditor": "Audit split panes across states", "fixer": "Put split panes in one card"},
  "threads": [
    {"id": "t-split", "title": "Split pane cards", "goal": "Panes share one card with clean headers.", "tasks": ["auditor", "fixer"]}
  ]
}
```
- `goal.title`: 4–8 үгтэй байх; `goal.line`: хамгийн ихдээ 12 үгтэй байх.
- `tasks`: ажилчин бүрийн (`roster name`) хариуцах хэсгийг цөөн үгээр нэрлэнэ.
- `threads`: 1–6 бүлэг байна; **агентаар биш, гаргах үр дүнгээр (outcome) бүлэглэх** ба ажилчин бүр аль нэг thread-д харьяалагдана.
- Шинэчлэх дүрэм: Зөвхөн шинэ ажилчин нэмэх, ажил шилжүүлэх, эсвэл зорилго өөрчлөгдөх үед л файлыг дахин бичнэ. **Төлөв (status), гацалт (blockers), асуултыг (asks) энд хэзээ ч бичихгүй** (тэдгээр нь board-оос шууд уншигдана).

### 3. Timeline-д зориулсан Screenshot протокол
Хэрэглэгч харагдахуйц өөрчлөлт (UI, layout, visuals) хүссэн үед screenshot авдаг ажилчны brief-д дараах мөрийг постынхоо тусдаа мөрөнд бичихийг зааварчилна:
```text
Screenshot: <absolute path> | what changed, at most 10 words
```
- **Хадгалах байршил:** Зураг заавал тухайн ажилчны өөрийн `<appData>/brain/<conversation id>/` хавтсанд хадгалагдах ёстой (өөр замын зургийг UI харуулахгүй).
- **Нэгдмэл байдал:** Ижил дэлгэц, хэмжээ, theme-ээр бүтэн цонхны (full window) зураг авна; танасан (crop) эсвэл diff зураг оруулахгүй.
- **Алгасах нөхцөл:** Backend, дэд бүтэц (infra), өгөгдөл (data), эсвэл баримт бичгийн (docs) ажилд screenshot шаардахгүй.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** `/swarm` горимд coordinator ажил эхлүүлж эхний ажилчдаа brief өгч нэмэхээс өмнө ачаална.
- **Практик зөвлөмж:** `threads`-ийг техникийн дүрээр бус бүтээгдэхүүний үр дүнгээр (жишээ нь `"Split pane cards"`) хуваах нь хэрэглэгчид явцыг хурдан ойлгуулдаг; UI бус даалгавар дээр screenshot дүрэм өгч илүү зардал гаргахгүй байх нь чухал.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Swarm Progress Monitoring]]
- [[Swarm Activity Narration]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\swarm_pane\SKILL.md`
