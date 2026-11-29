---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (gdrive/gdrive)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Google Drive CLI Integration (gdrive)

## Гол санаа
**`gdrive` CLI skill** нь Google Drive дээрх файл болон фолдеруудыг хайх, унших, татах, байршуулах, шинэчлэх, экспортлох, сэтгэгдэл бичих, эрх удирдах болон өөрчлөлтийг хянах бүх үйлдлийг терминалаар гүйцэтгэдэг хэрэгсэл юм (гэхдээ Google Doc, Sheet, Slides-ийн доторх текстийг засахад ашигладаггүй). Энэ CLI нь бүх командыг **`readonly`** (унших, хайх, экспортлох) болон **`mutate`** (өөрчлөх, хуулах, устгах, хуваалцах) гэсэн хоёр хатуу namespace-д хуваадаг тул терминалын зөвшөөрлийн бодлогоор унших үйлдлүүдийг автоматаар зөвшөөрч, өгөгдөлд өөрчлөлт оруулах эсвэл эрх задлах эрсдэлтэй үйлдлүүдийг найдвартай хязгаарлаж чаддаг.

## Дэлгэрэнгүй

### 1. Суулгалт ба Нэвтрэлт (Setup & Authentication)
- **Анхны тохиргоо**: Эхлээд нэг удаа skill-ийн скриптийг ажиллуулж хоёртын файлыг татаж, агентийн `PATH` дээр бүртгэнэ (Windows PowerShell: `& "<path\to\this\skill>\scripts\gdrive.cmd" --version`, Bash: `<path/to/this/skill>/scripts/gdrive --version`). Үүний дараа заавал нүцгэн `gdrive` командыг дуудна; учир нь зөвхөн `gdrive` нь хэрэглэгчийн нэвтрэлтийг авдаг.
- **Нэвтрэлтийн хоёр горим**:
  1. **Antigravity удирдах үед**: `"needs authentication"` гэж гарвал plugin card харуулж хэрэглэгчээр **Sign in** даруулна (`gdrive auth login` ажиллуулахгүй). Олон бүртгэлтэй бол PowerShell дээр `$env:AGY_ACCOUNT = "me@example.com"; gdrive ...` эсвэл Bash дээр `AGY_ACCOUNT=me@example.com gdrive ...` ашиглана.
  2. **CLI өөрөө удирдах үед**: `no credentials found: run gdrive auth login` гэж гарвал `gdrive auth login`-ийг background-д ажиллуулж, лог доторх URL-ийг хэрэглэгчид өгч баталгаажуулаад `gdrive auth status`-аар шалгана.
  3. **403 алдаа**: Хэрэв 403 алдаа нь дутуу зөвшөөрөл эсвэл scope нэрлэсэн бол дахин нэвтрүүлэх биш, эрх дутууг тайлагнана.

### 2. Аюулгүй ажиллагааны хатуу дүрмүүд (Safety Rules)
- **Эхлээд `readonly`, зөвшөөрөлгүй `mutate` хийхгүй**: Устгах болон хуваалцах эрхийг өргөтгөх нь буцаах боломжгүй (one-way door) тул хэрэглэгч тодорхой хүсээгүй бол хэзээ ч ажиллуулахгүй.
- **`mutate empty-trash` анхааруулга**: Хогийн сав дахь бүх файлыг бүрмөсөн устгах тул хэрэглэгч шууд шаардаагүй л бол огт ажиллуулахгүй.
- **`mutate share --type anyone` анхааруулга**: Линк мэдэх хүн бүр унших боломжтой болгох тул зөвхөн хэрэглэгч олон нийтийн линк хүссэн үед л ашиглана.
- **Зөөхийн өмнө шалгах (`mv`)**: Хуваалцсан фолдероос файлыг гадагш зөөхөд тухайн фолдероор дамжуулж байсан бусдын хандах эрх чимээгүйгээр устах тул заавал урьдчилж нягтална.

### 3. Гол командуудын лавлах (Namespace Architecture)
| Төрөл | Командууд | Зориулалт ба Тайлбар |
|---|---|---|
| **Хайлт & Уншилт (`readonly`)** | `ls [FOLDER_ID] --max N`, `count`, `tree`, `recent`, `starred` | Файл, фолдер жагсаах (`ls` нь анхдагчаар хязгааргүй тул `--max N` өгч контекст дүүрэхээс сэргийлнэ) |
| **Нарийвчилсан хайлт** | `search --name-contains`, `--content-contains`, `--name-exact`, `--type`, `--modified-after`, `--include-trashed` | Нэр болон агуулгаар хайх (Google Docs/Sheets-ийг `--name-exact`-аар хайхдаа `.gsheet` өргөтгөл бичихгүй) |
| **Мэдээлэл & Эрх** | `info`, `url`, `capabilities --filter canEdit,canComment`, `permissions`, `audit-permissions`, `quota`, `revisions`, `shared-drives` | Файлын ID нь `drive.google.com` URL-ийн `/d/` эсвэл `/folders/`-ийн дараах хэсэг; `--json` флагаар JSON гаралт авна |
| **Татах & Экспорт** | `download FILE_ID --out`, `export FILE_ID --format md\|pdf\|docx\|xlsx\|pptx\|csv\|tsv\|txt\|html` | Хоёртын файл татах эсвэл Google Workspace баримтыг хүссэн формат руу хөрвүүлэх |
| **Файл үүсгэх & Засах (`mutate`)** | `upload`, `update`, `mkdir`, `create-shortcut`, `cp`, `mv`, `rename`, `trash`, `untrash`, `empty-trash --confirm`, `batch -f ops.json` | `update` нь файлын ID/линк/эрхийг хадгалж агуулгыг шинэчилнэ; `.ipynb` байршуулахдаа `--mime-type "application/vnd.google.colaboratory"` өгнө |
| **Эрх & Сэтгэгдэл** | `share`, `remove-permission`, `list-comments`, `add-comment`, `reply-comment`, `resolve-comment` | `reply-comment`/`resolve-comment` дээр хариултын биш үндсэн **thread ID** өгнө; линк агуулсан сэтгэгдэл дээр эрхийн шалгалт алгасах бол `--ignore-sharing-checks` ашиглана |
| **Үйл ажиллагаа хянах (`watch`)** | `readonly watch --watch_actions=commented,edited [--watch_mode=poll] [--mime_type=docs] [--json]` | Анхдагч `events` горим нь Workspace Events API + Pub/Sub (GCP project шаардана) ашиглах ба `Drive Event Watcher Active` / `[Discovery] Created WES subscription` мөрүүдээр баталгаажна |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Хэрэглэгч `drive.google.com` линк хуваалцах, фолдер дотор юу байгааг асуух, файл хайх, татах, байршуулах, шинэчлэх, эсвэл Docs/Sheets/Slides-ийг Markdown, PDF, CSV рүү экспортлох үед.
  - Файлын хандах эрхийг шалгах/өөрчлөх, сэтгэгдэл унших/нэмэх, эсвэл Drive-ийн үйл ажиллагааг бодит хугацаанд (`watch --json`) хянах үед.
- **Хэрэгжүүлэх дараалал**:
  1. Анхны удаад `gdrive.cmd --version` (эсвэл `gdrive --version`) ажиллуулж CLI-г идэвхжүүлнэ.
  2. Эхлээд үргэлж `gdrive readonly ...` командуудаар (`info`, `capabilities --filter`, `ls --max 50`, `permissions`) орчныг шалгана.
  3. Хэрэглэгч зөвшөөрсөн тохиолдолд л `gdrive mutate ...` үйлдэл хийж, бүх read командад бүтэцлэгдсэн өгөгдөл авахын тулд `--json` флаг ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Chrome DevTools CLI]]
- [[File Upload & Media Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\gdrive\skills\gdrive\SKILL.md`
