---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/permissioned-github)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Permissioned GitHub

## Гол санаа
`Permissioned GitHub` нь хязгаарлагдмал орчинд (agent environment) GitHub-тай `gh` CLI болон `git` командаар аюулгүй харилцах, зөвшөөрөлгүй үйлдэл амжилтгүй болох үед хэрэглэгчээс нарийн заагласан зөвшөөрөл (permission) хүсэх стандарт аргачлал юм. Энэ нь агент дур мэдэн GitHub API руу шууд хандах эсвэл илүү эрх хүсэхээс сэргийлж, минимал бөгөөд тодорхой нөөцийн түвшинд (least-privilege) ажиллах баталгааг өгдөг.

## Дэлгэрэнгүй

### 1. GitHub-тай харилцах үндсэн дүрмүүд
- **GitHub CLI (`gh`)**: Бүх GitHub үйлдэлд заавал `-R ORG/REPO` параметрийг дамжуулж `gh` ашиглана. `curl` ашиглах эсвэл GitHub API сервер рүү шууд хандах скрипт бичихийг хориглоно.
- **Branch болон репозиторий үйлдлүүд (`git`)**: Зөвхөн HTTPS протоколоор `git` команд ашиглана (SSH хориотой).
- **Гаралтын хязгаарлалт**: `gh` командын гаралтыг pipe (`|`) хийх эсвэл redirect хийхийг хориглоно.

### 2. Зөвшөөрлийн формат (`Permission Format`)
Зөвшөөрлийг `<command-binary>.<action>(<resource_json>)` бүтцээр бичнэ. Шаардлагагүй хоосон талбаруудыг бөглөхгүйгээр цомхон (`lean`) байлгах ёстой.

| Талбар | Утга ба заавар | Дэмжигдэх үйлдлүүд (`actions`) |
| :--- | :--- | :--- |
| `org` | Заавал оруулна. Бүх байгууллага бол `'*'` | — |
| `repo` | Заавал оруулна. Бүх репо бол `'*'` | — |
| `pr` | Pull Request дугаар эсвэл `'*'` | `read` (`gh search prs` орно), `create`, `update`, `approve`, `merge` |
| `issue` | Issue дугаар эсвэл `'*'` | `read`, `create`, `update` (сэтгэгдэл, засвар, хаах, дахин нээх) |
| `contents` | Зөвхөн `'*'` утга авна (бүтэн репо унших эрх) | `read` (clone, pull, fetch, checkout, `gh search commits`) |
| `branch` | Салбарын нэр эсвэл `'*'` | `create` (шинэ салбар push), `update` (байгаа салбар push / force-push), `delete` |
| `path` | Workflow файлын зам (жишээ нь `ci.yml` эсвэл `.github/workflows/ci.yml`), нэр эсвэл ID биш | `dispatch` (`gh workflow run`, `ref` шаардлагатай), `read` (`gh run list/view/watch`) |
| `ref` | Workflow-ийн `--ref` (branch эсвэл tag нэр, эсвэл `'*'`) | `workflow.read` үед заавал `path: '*'` ба `ref: '*'` байна |

**Анхаарах хязгаарлалтууд:**
- `workflow.read` нь `gh run list`, `gh run view`, `gh run watch` зэрэг **workflow runs**-д хамаарах ба репо-өргөн (`path: '*'`, `ref: '*'`) байх ёстой. `gh run rerun`, `gh workflow list`, `gh workflow view` зэргийг дэмжихгүй (workflow тодорхойлолтыг `git.read`-ээр татаж уншина).
- Дэмжигдээгүй үйлдэл шаардлагатай бол шууд зогсоод хэрэглэгчид шалтгааныг тайлбарлана.

### 3. Жишиг командууд ба зөвшөөрлүүд
```shell
# Issue үүсгэх
gh issue create --title "Bug report" --body "Description" -R myorg/myrepo
# Permission: gh.create({"org": "myorg", "repo": "myrepo", "issue": "*"})

# PR дээр сэтгэгдэл үлдээх / зөвшөөрөх
gh pr comment 123 --body "Looks good" -R myorg/myrepo
# Permission: gh.update({"org": "myorg", "repo": "myrepo", "pr": "123"})

gh pr review 123 --approve --body "Looks good" -R myorg/myrepo
# Permission: gh.approve({"org": "myorg", "repo": "myrepo", "pr": "123"})

# Салбар үүсгэх ба шинэчлэх
git push origin feature/my-feature
# Шинэ салбар: git.create({"org": "myorg", "repo": "myrepo", "branch": "feature/my-feature"})
# Байгаа салбар: git.update({"org": "myorg", "repo": "myrepo", "branch": "feature/my-feature"})

# Workflow ажиллуулах ба хянах
gh workflow run ci.yml --ref main -R myorg/myrepo
# Permission: workflow.dispatch({"org": "myorg", "repo": "myrepo", "path": "ci.yml", "ref": "main"})

gh run list -R myorg/myrepo
# Permission: workflow.read({"org": "myorg", "repo": "myrepo", "path": "*", "ref": "*"})
```

### 4. Зөвшөөрөл хүсэх дараалал
1. Команд зөвшөөрлийн улмаас **амжилтгүй болсон тохиолдолд л** зөвшөөрөл хүснэ (урьдчилан шаардлагагүй prompt гаргахгүй).
2. Тухайн үйлдэлд тохирох хамгийн нарийн зөвшөөрлийн мөрийг бэлтгэнэ.
3. `ask_custom_permission` хэрэгслийг дуудаж зөвшөөрөл авна.
4. Амжилттай авсны дараа анхны саатсан командыг дахин ажиллуулна.

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Агентын орчинд GitHub repository clone хийх, push хийх, PR/Issue үүсгэх болон шинэчлэх, эсвэл GitHub Actions workflow ажиллуулж хянах үед команд эрхийн алдаа (`permission denied` / restriction) өгөхөд ашиглана.
- **Хэрэглэх зарчим**: Хэрэглэгчийн туршлагыг хүндэтгэж зөвхөн бодитоор алдаа гарсан үйлдэл дээр `ask_custom_permission` дуудах, мөн `org`, `repo`, `pr`, `issue`, `branch`-ийг аль болох тодорхой зааж өгөх нь аюулгүй ажиллагааны үндсэн зарчим юм.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[GitHub Actions]]
- [[Principle of Least Privilege]]
- [[Command Line Interfaces]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\permissioned-github\SKILL.md`
