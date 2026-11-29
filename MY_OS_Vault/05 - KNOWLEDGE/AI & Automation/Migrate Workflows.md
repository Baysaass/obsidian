---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/migrate-workflows)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Migrate Workflows

## Гол санаа
**Migrate Workflows** нь хуучирсан (deprecated) legacy workflow файлуудыг (`.agents/workflows/*.md`, `workflows.json`) орчин үеийн skill бүтэц (`.agents/skills/<name>/SKILL.md`) руу автоматаар, аюулгүй бөгөөд давхардалгүй (idempotent) байдлаар шилжүүлэх процесс юм. Орчин үеийн skill нь хуучин workflow-ийн бүх боломжийг хадгалаад зогсохгүй `/<name>` slash команд, агентын семантик илрүүлэлт (semantic discovery), мөн туслах скрипт, загвар, лавлах материал зэрэг олон файлын бүтцийг дэмждэг давуу талтай.

## Дэлгэрэнгүй

### 1. Хуучин Workflow ба Шинэ Skill-ийн харьцуулалт
- **Глобал эх үүсвэрүүд**: `~/.gemini/config/global_workflows/*.md`, `~/.gemini/config/workflows/*.md`, мөн `~/.gemini/config/workflows.json` manifest.
- **Workspace эх үүсвэрүүд**: `<workspace_root>` дахь `.agents/workflows/*.md`, `_agents/workflows/*.md`, `.agent/workflows/*.md`, `_agent/workflows/*.md` болон `workflows.json` manifest.
- **Зорилтот зам (Target Paths)**: Глобал бол `~/.gemini/config/skills/<name>/SKILL.md`, workspace бол `<workspace>/.agents/skills/<name>/SKILL.md`.
- *Тэмдэглэл*: Хэрэглэгчид тайлагнахдаа замыг үйлдлийн системд тохирсон хэлбэрээр (Windows дээр `\`, macOS/Linux дээр `/`) бичнэ.

### 2. Автомат шилжүүлгийн 3 алхам

#### Step 1: Discover Existing Workflows (Илрүүлэх ба шалгах)
Глобал болон workspace хавтаснуудыг скан хийж legacy `.md` файл болон `workflows.json`-ийг олно. Тухайн нэрээр `<target_skill_dir>/<name>/SKILL.md` аль хэдийн үүссэн эсэхийг шалгаж төлөвийг `Pending` эсвэл `Already Migrated` гэж ангилна. Хэрэв бүгд шилжсэн бол шинэ файл дарж бичилгүйгээр шууд хуучин файлыг архивлах алхам руу орно.

#### Step 2: Convert Each Workflow to a Skill (Idempotent хөрвүүлэлт)
1. **Overwrite Protection (Давхар бичихээс хамгаалах)**: Хэрэв `<target_dir>/<name>/SKILL.md` аль хэдийн байгаа бол **огт дарж бичихгүй** (хэрэглэгчийн гараар хийсэн сайжруулалтыг хадгална), шууд архивлалтад шилжинэ.
2. **Format (Загварчлах)**: Эх `.md` файлын агуулгыг уншиж, стандарт YAML frontmatter (`name` болон нэг өгүүлбэрээр юу хийдэг, хэзээ ашиглахыг тайлбарласан `description`) үүсгэн анхны бүх заавар, аргументуудыг бүрэн хадгална:
   ```markdown
   ---
   name: <name>
   description: <concise one-sentence description of what the skill does and when to use it>
   ---

   # <Title>

   <Workflow instructions and guidelines>
   ```
3. **Write**: `<target_dir>/<name>/SKILL.md` файлыг үүсгэнэ.
4. **Archive Safely (Аюулгүй архивлах)**: Хуучин `.md` файлыг устгалгүйгээр `<name>.md.bak` болгож нэрийг нь өөрчилнө (Linux/macOS дээр `mv`, Windows дээр `Move-Item`/файлын хэрэгслээр), мөн `workflows.json` manifest-аас шилжсэн бичлэгийг хасна.

#### Step 3: Verify and Confirm (Баталгаажуулах)
Бүх зорилтот `SKILL.md` файлууд үүссэн, мөн legacy workflow файлууд `.md.bak` өргөтгөлтэй болж архивлагдсан эсэхийг нягтлаад эцсийн тайланг (шинээр шилжсэн, алгассан, архивласан файлууд) танилцуулна.

## Практикт хэрэглэх нь
- Хуучин `.agents/workflows/` эсвэл `global_workflows/` бүтэцтэй төсөл, орчныг Antigravity-ийн орчин үеийн `SKILL.md` стандарт руу шилжүүлэх үед ашиглана.
- Шилжүүлгийн явцад өгөгдөл алдах эрсдэлгүй бөгөөд аль хэдийн үүссэн skill-ийг хамгаалж, хуучин файлыг `.bak` хэлбэрээр үлдээдэг тул давтан ажиллуулахад аюулгүй.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Migrate Agent Settings]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\migrate-workflows\SKILL.md`
