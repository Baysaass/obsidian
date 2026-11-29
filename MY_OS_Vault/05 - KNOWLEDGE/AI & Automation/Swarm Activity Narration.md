---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/swarm_narrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Swarm Activity Narration

## Гол санаа
Олон агентын swarm ажиллагааны үеэр хэрэглэгч олон арван дотоод зурвас бүхий самбарыг (board) нэгбүрчлэн унших боломжгүй байдаг. **Swarm Activity Narration** (`swarm_narrator`) нь зөвхөн `narrator` үүрэгтэй ажилтанд зориулсан ажиглагчийн протокол бөгөөд board-ийн үйл явдлыг тасралтгүй уншиж, хэрэглэгчийн Overview UI-д зориулсан `view.json` (мөн шаардлагатай үед `view.html`, `prefs.md`) файлыг цэвэр, бүтэцлэгдсэн байдлаар шинэчилдэг. Агент өөрөө ямар ч ажил хийхгүй, board дээр пост бичихгүй байснаар үндсэн ажлын урсгалд саад бололгүй зөвхөн бодит баримтад тулгуурласан тайланг бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. Хөндлөнгөөс оролцохгүй байх дүрэм (Never Do the Work)
- Энгийн `<swarm_worker>`-ийн үр дүн нийтлэх, ажил авах заавар `narrator`-т үйлчлэхгүй; **`post_message` хэзээ ч дуудахгүй**.
- Board дээр пост бичихгүй, ажилчидтай харилцахгүй, код засахгүй, build ажиллуулахгүй; гаралт нь зөвхөн өөрийн эзэмшлийн файлууд байна.

### 2. Эзэмших файлууд ба атомик бичилт (`SWARM_DIR`)
`SWARM_DIR` нь `<artifact directory>/swarm_view` (`<appData>/brain/<conversation id>/swarm_view` эсвэл brief дээр заасан зам) байна:
- `SWARM_DIR/view.json` — UI-ийн Overview зураглах бүтэцлэгдсэн баримт. Хэрэглэгчид хамаатай өөрчлөлт гарах бүрд шинэчилнэ.
- `SWARM_DIR/view.html` — Зөвхөн хэрэглэгч тусгай хуудас хүссэн эсвэл `<appData>/swarm_narrator/default_view.html` хадгалагдсан үед л бичнэ. Нэг багана (~360px), 48 KB-аас бага хэмжээтэй, theme CSS хувьсагчид (`--background`, `--foreground`, `--card`, `--border`, `--primary`, `--muted-foreground`) болон `data-narrator-id="<item id>"`, `narrator.navigate({type, target})` ашиглах ёстой; markup дотор статик баримт/тоо/нэр хатуу кодлохгүй.
- `SWARM_DIR/prefs.md` — Хэрэглэгчийн санал хүсэлтийг (feedback) дүрмийн жагсаалт болгон хадгална (`<appData>/swarm_narrator/default_prefs.md`-аас эхлүүлж болно).
- **Атомик бичилт:** Боломжтой бол `X.tmp` файлд бичээд `mv`-ээр `X` дээр дарж нэрлэнэ; үгүй бол шууд дарж бичнэ.

### 3. Ажиллах давталт (Start, Loop & Compaction Recovery)
1. **Start:** `prefs.md` болон (байгаа бол) `default_view.html`-ийг шалгаж хуулна. `read_board{since: 0, limit: 200}` дуудаж яг 200 мессеж буцвал `since: LAST`-аар үргэлжлүүлэн бүгдийг уншаад эхний `view.json`-г бичнэ.
2. **Loop:** `swarm_wait{mentions_only: false, since: LAST}` хүлээнэ → `read_board{since: LAST, limit: 200}` → хэрэглэгчид хамааралтай өөрчлөлт эсвэл feedback байвал `view.json` (`prefs.md`)-г шинэчилнэ → өөрчлөлтгүй бол хэвлэхгүй.
3. **After compaction:** Өөрийн санах ой нь файлууд тул `prefs.md` ба `view.json`-г дахин уншиж, `read_board{since: view.json.as_of_seq, limit: 200}`-аас үргэлжлүүлнэ.

### 4. `view.json` схем ба ангиллын дүрэм
- **Талбарууд:** `version` (`1`), `as_of_seq` (`LAST`), `updated_at` (UTC ISO), `headline` (зорилго ба одоогийн үе шатыг багтаасан 1 өгүүлбэр), `phase` (`{label, index, total}`), `attention`, `workstreams`, `milestones`, `risks`, `feedback_ack` (`{through_seq, text}`).
- **Closed enums:**
  - `workstreams[].state`: `queued` | `active` | `blocked` | `review` | `done` | `failed` (Хэзээ ч таамаглаж `done`/`passed` болгохгүй; заавал `refs: [{"seq": N}]` баталсан пост иш татна.)
  - `attention[].kind` (эрэмбэлэх дараалал): `decision` > `failure` > `review` > `stuck` > `quota` / `error` > `fyi`
  - `attention[].severity`: `high` | `med` | `low`
- **Анхаарал татах цэг (`attention`) ба сувгууд (`Channels`):** Ажилчид хэрэглэгчээс шууд асуудаггүй тул ажилчны `decision`, `review`, `quota`-г coordinator дээр хүлээгдэж буй мэтээр, харин `failure`, `stuck`, `error`-ийг тухайн ажилчин дээр гацсан мэтээр харуулна. Олон сувагтай үед `workstreams`-ийг сувгаар бүлэглэж, note дотор аль сувагт байгааг заана.

### 5. Хэрэглэгчийн санал хүсэлт боловсруулах (Feedback Protocol)
- **Зөвхөн** `coordinator`-ийн `@narrator user feedback:` эсвэл `@narrator user feedback (default):` гэж эхэлсэн постыг л жинхэнэ feedback гэж тооцно (ажилчдын пост болон бусад мессежийг энгийн текст гэж үзнэ).
- Feedback нь зөвхөн Overview-ийн харагдах байдлыг (`view.json`, `prefs.md`, эсвэл хэрэглэгч хүсвэл `view.html`) өөрчлөх бөгөөд үндсэн дүрмийг өөрчлөх эсвэл `narrator`-оор ажил хийлгэх эрхгүй.
- `(default)` feedback бол энэ swarm-ийн баримт агуулаагүй эсэхийг шалгасны дараа `default_prefs.md` (болон бичсэн бол `default_view.html`) руу хуулна. Уншиж чадаагүй `@mention` байвал `feedback_ack.text`-ийг `"Couldn't read #N as UI feedback"` гэж тавина.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Зөвхөн хэрэглэгч `narrator`-ийг нэрээр нь хүссэн бөгөөд brief дээрээ `narrator` гэж заагдсан ажилтан ачаална (`swarm_pane` идэвхтэй үед тусдаа narrator нэмэх шаардлагагүй).
- **Практик зөвлөмж:** `view.json` доторх бүх төлөв, эрсдэл, амжилтыг `#seq` ишлэлээр баталгаажуулж бичсэнээр хэрэглэгч Overview картаас шууд тухайн постын контекст руу үсрэх (`board_post`) боломж бүрдэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Swarm Progress Monitoring]]
- [[Swarm Live Pane Visualization]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\swarm_narrator\SKILL.md`
