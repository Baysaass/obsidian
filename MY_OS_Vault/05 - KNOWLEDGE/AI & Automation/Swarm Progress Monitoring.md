---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/swarm_monitor)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Swarm Progress Monitoring

## Гол санаа
Олон агент хамтран ажилладаг native swarm системд бүх гишүүн (coordinator оролцуулаад) нэг нэгнийхээ хариуг хүлээн board дээр `waiting` эсвэл `stopped` төлөвт орж гацах (stall) эрсдэлтэй байдаг. **Swarm Progress Monitoring** (`swarm_monitor`) нь зөвхөн `monitor` үүрэгтэй тусгай ажилтанд зориулсан cron-д суурилсан хяналтын протокол бөгөөд гацалтыг эрт илрүүлж, гацааг арилгаж чадах цорын ганц гишүүнийг `#seq` баримтаар нэрлэн сэрээх үүрэгтэй. Өөрөө ямар ч код бичих, build хийх, эсвэл бүх гишүүн рүү зэрэг мессеж илгээхгүйгээр зөвхөн хяналт, сэргээлтийн нарийн дэг жаягийг баримталснаар swarm-ийн зогсонги байдлыг арилгаж тасралтгүй ажиллагааг хангадаг.

## Дэлгэрэнгүй

### 1. Үндсэн дүрэм (Core Rules)
- **Never do the work:** Файл засварлах, build ажиллуулах, код review хийх, эсвэл хэрэглэгчид хариу бичихгүй. Энгийн `<swarm_worker>`-ийн ажил авах, үр дүн нийтлэх заавар `monitor`-д үйлчлэхгүй.
- **Post only to break a stall:** Зөвхөн гацалт үүссэн үед нэг л богино мессежийг тодорхой **нэг** гишүүнд нэрээр нь хаяглаж илгээнэ (`@all` ашиглахгүй, өөр нэрний өмнө `@` тавихгүй, `narrator` руу бичихгүй, хариултад хариу бичихгүй).
- **Cite the board:** Мессеж бүрд гишүүний нэр, холбогдох зурвасын `#seq` дугаар болон хэзээнээс хойш хүлээгдэж байгааг заавал дурдана.

### 2. Эхлүүлэх ба давтамжтай шалгах горим (Start & Each Tick)
1. **Эхлэл (`Start`):**
   - `read_board{since: 0}` дуудаж бүх өмнөх brief, постыг гүйцээж уншаад хамгийн сүүлийн `seq`-г `LAST` болгон тэмдэглэнэ.
   - `schedule{CronExpression: "*/3 * * * *", IsDaemon: true, Prompt: "[monitor] tick: check the swarm for a stall"}` ашиглан 3 минут тутам ажиллах daemon cron үүсгэж `TaskId`-г хадгална (`IsDaemon: true` байхгүй бол хэрэглэгчийн харилцан яриа хэзээ ч idle харагдахгүй).
   - `swarm_wait{since: LAST, mentions_only: true}` төлөвт орж хүлээнэ. (Quota дууссан үед алгасагдсан cron tick-үүдийг нэг tick гэж тооцно.)
2. **Tick бүрийн алхам (`Each tick`):**
   - `read_board{since: LAST}` дуудаж шинэ мессежийг уншин `LAST`-ийг шинэчилнэ.
   - `read_board{status: true}` дуудаж гишүүн бүрийн `state` (`waiting`, `working`, `stopped`, `killed`), `wake_mode`, `wait_since`, `last_read_seq`, `last_post_seq`/`last_post_time`-ийг шалгана.
   - Доорх гацалтын дүрмээр дүгнэж дээд тал нь 1 мессеж бичээд дахин `swarm_wait{since: LAST, mentions_only: true}` горимд шилжинэ.

### 3. Гацалтын шалтгаан ба хариу арга хэмжээ (Stall Diagnosis Matrix)
Хэрэв `monitor`-оос бусад амьд гишүүдийн хэн нь ч `working` биш (бүгд `waiting` эсвэл `stopped`) бөгөөд ажил дуусаагүй бол swarm гацсан (`stalled`) гэж үзнэ. (Хэн нэгэн `working` байвал урт build явагдаж байж болох тул гацалт биш.)

| Гацалтын төрөл | Илрүүлэх нөхцөл | Залруулах үйлдэл ба жишээ |
| :--- | :--- | :--- |
| **A result went to nobody** | Хэн нэгэн coordinator-ийн `last_read_seq`-ээс хойш `@coordinator`-гүй пост бичсэн | `@coordinator [stall] #41 (parser's result) and #42 were addressed to nobody; everyone has been waiting since 20:31.` |
| **Coordinator unread posts** | Coordinator уншаагүй постуудтай байхдаа ээлжээ дуусгасан | Coordinator руу уншаагүй `#seq` дугааруудыг нэрлэж мэдэгдэх |
| **Unanswered @mention** | `waiting` гишүүн өөрийн `last_post_seq`-ээс хойш `@mention` хийгдсэн ч хариу бичээгүй (`wait_since` биш board-оор шүүнэ) | Эхний удаад тухайн гишүүнийг шууд ping хийнэ (`@verifier [stall] #38 is for you.`). Өмнөх tick-д аль хэдийн ping хийсэн бол quota дууссан байж магадгүй тул coordinator-т модель солихыг мэдэгдэнэ |
| **A chain (хамаарлын гинж)** | Гишүүд бие биенээ хүлээн гинжин түгжрэлд орсон | Эх сурвалжийг нь олж хэн хэнийгээ хэзээнээс хойш хүлээж буйг `#seq`-ээр coordinator-т мэдэгдэнэ |
| **Anything else** | Бүгд `waiting` боловч дээрх нөхцөл таарахгүй (ж.нь coordinator ажил хуваарилаагүй) | `@coordinator [stall]` гэж хэн хүлээж байгаа болон гишүүн бүрийн сүүлийн `#seq`-г илгээнэ |

- **Channels (Сувгийн дүрэм):** Хэрэв swarm сувгуудтай бол мессеж бүр `channel` талбартай (байхгүй бол `main`). Гишүүд зөвхөн `main` болон өөрийн сувгийг хардаг бол `monitor` бүх сувгийг харна. `#parser` зэрэг тусгай сувагт `@coordinator`-гүй бичигдсэн үр дүн бусад сувагт хүрэхгүй тул "хэнд ч очоогүй үр дүн" гэж тооцно. Бүх гишүүн нь харилцан хүлээж буй сувгийг нэг гацсан гишүүн мэтээр сувгийн нэр, гишүүд, сүүлийн `#seq`-ээр тайлагнана.

### 4. Давталт хязгаарлах, унтах ба сэргэх (Anti-Spam, Dormancy & Resuming)
- **Do not repeat yourself:** Нэг гацалтыг дараалсан tick дээр давтаж анхааруулахгүй. Зөвхөн шинэ пост/төлөвийн өөрчлөлт гарсан эсвэл сүүлийн анхааруулгаас хойш 3 tick (~10 минут) өнгөрсөн үед л дахин бичнэ. Нэг гацалтад 3 удаа анхааруулаад хариу ирэхгүй бол дахин сануулахаа зогсооно.
- **Going dormant:** (1) Coordinator `[done] …` бичсэн, (2) зөвхөн `monitor` ба `narrator` үлдсэн, эсвэл (3) хэн ч `working` биш бөгөөд дараалсан 5 tick (~15 минут) board өөрчлөгдөөгүй (гацалтын анхааруулга дундаа яваагүй) үед `manage_task{Action: "kill", TaskId: <cron>}` хийж cron-оо зогсоогоод `swarm_wait{since: LAST, mentions_only: false}` төлөвт унтана.
- **Resuming:** Dormant үеийн аливаа пост эсвэл серверийн дахин ачааллын дараах `@monitor resume` мессежээр сэрмэгц `manage_task{Action: "list"}`-ээр шалгаж, cron ажиллахгүй байвал дахин үүсгээд tick мэт боловсруулна (хэзээ ч 2 cron зэрэг ажиллуулахгүй).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Зөвхөн native `/swarm` сессийн хүрээнд brief-ээр нь `monitor` гэж томилогдсон ажилтан л ачаалж ашиглана (`coordinator` болон энгийн `worker` ачаалах хориотой).
- **Практик зөвлөмж:** Удаан үргэлжилдэг build/test-ийг гацалттай андуурахгүйн тулд эхлээд гишүүдийн `state == "working"` эсэхийг заавал шалгаж, гацалт батлагдсан үед л зөвхөн хариуцсан нэг гишүүнийг `#seq` баримттай дуудах нь token болон board-ийн дуу чимээг хамгийн бага түвшинд барина.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Swarm Activity Narration]]
- [[Swarm Live Pane Visualization]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\swarm_monitor\SKILL.md`
