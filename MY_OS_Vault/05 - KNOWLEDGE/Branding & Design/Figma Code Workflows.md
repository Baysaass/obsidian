---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (figma/figma-code-workflows)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Figma Code Workflows

## Гол санаа
**Figma Code Workflows** нь одоо байгаа локал төсөл, статик HTML файл эсвэл GitHub репозиторыг Figma руу импортлох, эсвэл холбогдсон GitHub кодын өөрчлөлтийг Figma руу татаж шинэчлэх шийдвэрийн мод ба гүйцэтгэлийн протокол юм. Энэ нь хэрэглэгчийн хүссэн эцсийн гаралтыг **Editable Design layers**, **Runnable Code Layer**, болон **Standalone Code/Make** гэсэн гурван төрөлд нарийн ангилж, эх сурвалжийн төрлөөс (`github`, `git`, `upload`) хамааран тохирох дамжуулах сувгийг сонгодог. Мөн Gallery-д нийтлэгдсэн төслийн урьдчилсан шалгалт болон credential-ийн аюулгүй байдлыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Гаралт ба очих цэг сонгох матриц

| Оролт (Input) | Хэрэглэгчийн хүссэн гаралт | Дараагийн үйлдэл |
| :--- | :--- | :--- |
| Ажиллаж буй апп эсвэл статик HTML | Тодорхойгүй (зөвхөн Figma руу оруулах гэсэн) | **"Editable design layers or a code layer?"** гэж асуугаад хариу хүлээнэ |
| Ажиллаж буй апп | Editable Design layers | `figma-generate-design` ачаалж Design файлд `generate_figma_design` дуудна |
| Статик HTML | Editable Design layers | Design файлд `html_to_figma` дуудна |
| Ажиллаж буй апп / Статик HTML | Runnable Code Layer эсвэл Standalone Code/Make | Энэ урсгалаар үргэлжлүүлж `send_code_to_figma` дуудна |

- **Code Layer эсэх эрх шалгах**: Runnable очих цэг сонгохын өмнө `whoami` дуудаж `whoami.code_layers_enabled === true` үед л Design Code Layer ашиглана; эс бөгөөс Standalone Code/Make ашиглана.
- **Дэлгэцийн тооны эвристик**: Хэрэв очих цэг эсвэл төрөл тодорхойгүй бол дэлгэцийн тоо $<10$ эсвэл тодорхойгүй бол **Code Layer**, $\ge 10$ бол **Standalone** сонгоно (хэрэглэгчээс дэлгэц тоолохыг асуухгүй).
- **Өмнөх холбоос сэргээх**: Локал эх сурвалжид `.figma/entity_refs.json` байвал `fileKey`, `componentGuid`, `nodeId`-г дахин ашиглана. Шинэ файл шаардлагатай бол `create_new_file` дуудна.

### 2. Gallery урьдчилсан шалгалт (Pre-sync Check)
- Одоо байгаа runnable зорилт дээр Gallery-д нийтлэгдсэн эсэхийг шалгахдаа аливаа push хийхийн өмнө `publish_to_gallery` дээр `action: "prepare"`, `upfrontReview: "if_published"` дуудна (Code Layer бол `nodeId` өгнө, Standalone Make бол `nodeId` алгасна).
- Идэвхтэй Gallery зорилт мөн бол `share-to-figma-gallery` ачаалж changelog үүсгэн зөвшөөрөл авна. `not_in_gallery` эсвэл алдаа гарвал энгийн импортыг зогсоохгүйгээр үргэлжлүүлнэ.

### 3. Эх сурвалж дамжуулах гурван зам (`send_code_to_figma`)
Локал төсөл дээр эхлээд `git remote get-url origin` болон `git status -sb` ажиллуулж аль урсгалд байгааг тогтооно:

1. **`github` (GitHub-аас холбоостой ажиллах)**:
   - Хэрэглэгч GitHub URL өгсөн, pull/sync хийх эсвэл commit хийгдээгүй өөрчлөлтгүй `origin` нь GitHub дээр байвал `github` ашиглана (дахин татах холбоос хадгалагдана).
   - Анх удаа импортлоход `.figma/make` тохиргооны скрипт дутуу бол `fileKey`-тэй хоосон `send_code_to_figma` дуудаж `nextStep.preparationInstructions` аваад хэрэглэгчийн зөвшөөрлөөр commit + push хийнэ.
   - Design файлд шинэ layer бол `github.createLayer: true`, байгаа layer бол `github.nodeId` (`38-6` $\rightarrow$ `"38:6"`) өгнө.
2. **`git` (GitHub-гүй локал прототип)**:
   - GitHub remote байхгүй эсвэл Git repo болоогүй локал хавтас байвал `git init` хийж commit-лоод `git` сувгаар илгээнэ:
     - `send_code_to_figma` дээр `git: { action: "open" }` дуудна.
     - `git remote add figma <remote_url>` нэмнэ (`origin`-ийг хэвээр үлдээнэ).
     - Нууц үгийг remote URL эсвэл config-д хадгалахгүйгээр команд бүрт түр credential helper дамжуулна:
       `git -c credential.helper= -c credential.helper='!f() { echo username=<username>; echo password=<password>; }; f' push figma HEAD:main`
     - `base_sha` байвал `base_branch`-ийг fetch + merge хийнэ (хэзээ ч force-push хийхгүй), дараа нь `nextStep.thenCall`-оор ingest хийнэ.
3. **`upload`**: Зөвхөн `git` боломжгүй үед локал архив илгээхэд ашиглана (`upload`-д хэзээ ч GitHub URL өгөхгүй).

### 4. Импортын хариу ба `nextStep` дагах
Хариу бүрт ирэх `nextStep` заавар болон үргэлжлүүлэх аргументуудыг өөрчлөлгүй дарааллаар нь гүйцэтгэж, баталгаажаагүй үе шатыг дууссан мэтээр мэдээлэхгүй байна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Локал веб апп, статик HTML эсвэл GitHub репозиторыг Figma-ийн editable design layers, runnable code layer, эсвэл standalone Make файл болгон оруулах, мөн холбогдсон GitHub салбараас Figma код руу шинэчлэл татах үед ашиглана.
- **Хэзээ ашиглахгүй вэ**: Гол зорилго нь зөвхөн Figma Gallery-д нийтлэх, локал шинэ код бичих, эсвэл Figma дахь гаралтын төрөл тодорхойгүй ерөнхий хүсэлт өгсөн үед эхлээд хэрэглэгчээс гаралтын төрлийг асууна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Figma Create New File]]
- [[Figma Code Connect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\figma\skills\figma-code-workflows\SKILL.md`
