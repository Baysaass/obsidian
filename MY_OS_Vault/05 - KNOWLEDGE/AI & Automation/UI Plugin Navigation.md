---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/ui-plugin-navigation)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# UI Plugin Navigation

## Гол санаа
UI plugin буюу UI extension нь туслах хажуугийн самбарт (auxiliary / side pane) харагддаг sidecar-т суурилсан веб самбар юм. Энэ аргачлал нь хэрэглэгчийн одоогийн даалгаварт тохирох идэвхтэй plugin-ийн самбарыг илрүүлж, чат дотор `sidecar://` холбоос бүхий нэг дарж нээгдэх товчлуур (**pill**) хэлбэрээр санал болгох дүрмийг тодорхойлдог.

## Дэлгэрэнгүй

### Хэзээ Pill Санал Болгох Вэ?
1. **Контекстийн хамаарал (Contextual relevance):** Идэвхжсэн UI plugin-ийн `description` / `display_name`-ийг уншиж, хэрэглэгчийн одоо хийж буй үйлдэлд түүний UI үнэхээр тустай бол санал болгоно.
2. **Шинэ UI plugin самбар идэвхжсэний дараа:** Хэрэглэгч шинэ UI plugin самбар үүсгэж идэвхжүүлсний дараа шууд нээх товчлуур болгож pill гаргана.
- *Хязгаарлалт:* Зөвхөн үнэхээр хэрэгцээтэй үед хэмнэлттэй гаргах бөгөөд хэрэглэгч аль хэдийн нээсэн эсвэл хаасан pill-ийг давтаж харуулахгүй.

### Алхам 1: UI Plugin Самбар ба View-г Илрүүлэх
Sidecar бүр өөрийн `<sidecar-id>/` хавтас дотор `sidecar.json` файлтай бөгөөд дараах 3 байршлын аль нэгд хадгалагдана:
- `~/.gemini/config/sidecars/<sidecar-id>/`
- `~/.gemini/config/plugins/<plugin>/sidecars/<sidecar-id>/` (эсвэл `~/.gemini/config/plugins/<plugin>/sidecars.json`-д заасан гадаад хавтас)
- `~/.gemini/<app-name>/builtin/plugins/<plugin>/sidecars/<sidecar-id>/` (эсвэл тухайн plugin-ийн `sidecars.json`-д заасан хавтас)

**`sidecar.json` доторх шалгах талбарууд:**
- `has_web_ui: true` байх ёстой.
- `ui_config.views` дотор `entrypoint: SIDECAR_UI_ENTRYPOINT_AUX_PANE` бүхий бичлэг байх ёстой.
- **`sidecar-id`:** Энгийн sidecar бол хавтасны нэр; харин plugin-ийн sidecar бол `<plugin>/<sidecar-folder>` хэлбэрийн namespace-тэй байна.
- **`view-path`:** Тухайн view-ийн `path` талбар (жишээ нь `/` эсвэл `host.html?view=auxpane`).

### Алхам 2: `sidecar://` Pill Холбоос Үүсгэх
Стандарт Markdown холбоосын синтаксаар бичнэ:
```markdown
[Label](sidecar://<sidecar-id>/<view-path>)
```
Жишээ:
```markdown
[<Sidecar Name>](sidecar://<sidecar-id>/)
[<Sidecar Name>](sidecar://<sidecar-id>/host.html?view=auxpane)
```

### Шошго ба Хатуу Хязгаарлалтууд
- **Label сонгох дараалал:** Эхлээд view-ийн `title`, дараа нь sidecar-ийн `display_name`, эсвэл `sidecar_id` (plugin-д харьяалагддаг бол plugin-ийн нэрийг ашиглаж болно).
- **Идэвхтэй төлөв:** Зөвхөн **идэвхжсэн бөгөөд ажиллаж буй (enabled and running)** plugin-ийн `AUX_PANE` view-д л pill гаргана; ажиллаагүй plugin-ийн холбоос хэзээ ч үүсгэхгүй.
- **Таамгаар биш баримтаар:** `description` нь ярианы сэдэвтэй таарахгүй бол хүчилж pill гаргахгүй.
- **Нэг самбарт нэг pill:** Нэг ижил view рүү олон давхар холбоос гаргахгүй.

## Практикт хэрэглэх нь
- Хэрэглэгч ажиллаж байгаа даалгавартаа туслах side-pane UI plugin-ийг нээхэд хурдан товчлуур хэрэгтэй үед.
- Хэрэглэгч шинэ UI extension/plugin суулгаж идэвхжүүлсний дараа тэр даруй шалгах боломж олгох үед `sidecar.json` файлыг шалгаад зөв `sidecar://<sidecar-id>/<view-path>` холбоосыг чатад оруулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Sidecar Architecture]]
- [[Antigravity Plugins]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\ui-plugin-navigation\SKILL.md`
