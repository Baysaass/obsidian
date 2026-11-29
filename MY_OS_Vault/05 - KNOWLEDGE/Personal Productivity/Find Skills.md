---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/find-skills)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/productivity
---

# Find Skills

## Гол санаа
`Find Skills` нь нээлттэй агент ур чадварын экосистемээс (`open agent skills ecosystem`) шаардлагатай модуляр ур чадваруудыг (`skills`) олж илрүүлэх, чанарыг нь баталгаажуулах, суулгах аргачлал юм. Хэрэглэгчийн хэрэгцээнд нийцсэн бэлэн workflow, зааварчилгаа, хэрэгсэл аль хэдийн байгаа эсэхийг `Skills CLI` болон `skills.sh` сангаас шалгаснаар давхар ажил хийлгүй, батлагдсан шилдэг туршлагыг шууд нэвтрүүлэх боломжийг олгодог. Чанарын шүүлтүүргүй зөвлөмж өгөхөөс сэргийлж суулгалтын тоо, эх сурвалжийн нэр хүнд, GitHub оддын тоогоор баталгаажуулдаг нь найдвартай байдлыг хангана.

## Дэлгэрэнгүй
`Skills CLI` (`npx skills`) нь агент ур чадварын багцын менежер (`package manager`) бөгөөд агентын чадварыг мэргэшсэн мэдлэг, ажлын урсгал, хэрэгслээр өргөтгөнө.

### Үндсэн CLI командууд
```bash
# Түлхүүр үгээр эсвэл интерактив хэлбэрээр хайх (GitHub эзэмшигчээр шүүж болно)
npx skills find [query] [--owner <owner>]

# GitHub болон бусад эх сурвалжаас ур чадвар суулгах
npx skills add <package>

# Глобал түвшинд асуултгүйгээр шууд суулгах
npx skills add <owner/repo@skill> -g -y

# Суулгасан бүх ур чадварыг шинэчлэх
npx skills update

# Өөрийн шинэ ур чадвар үүсгэх (тохирох бэлэн skill олдоогүй үед)
npx skills init <skill-name>
```

### Хайлт ба зөвлөмжийн 6 алхамт дараалал
1. **Хэрэгцээг тодорхойлох**: Домэйн (жишээ нь React, testing, design, deployment), тодорхой даалгавар (тест бичих, анимаци хийх, PR review гэх мэт), мөн нийтлэг даалгавар мөн эсэхийг ялгана.
2. **Leaderboard шалгах**: CLI хайлт хийхийн өмнө `https://skills.sh/` дээрх эрэмбийг шалгаж, хамгийн их суулгагдсан, шалгагдсан ур чадвар байгаа эсэхийг нягтална (жишээ нь: `vercel-labs/agent-skills`, `anthropics/skills`).
3. **Тодорхой түлхүүр үгээр хайх**: Ерөнхий үгнээс илүү нарийвчилсан хослол ашиглана (`"testing"` гэхээс `"react testing"`). Хайлт илэрцгүй бол ижил утгатай үгээр солино (`"deploy"` → `"deployment"` эсвэл `"ci-cd"`).
4. **Чанарыг баталгаажуулах (Шалгуур)**:
   - **Install count**: 1,000+ суулгалттайг илүүд үзнэ; 100-аас доош бол болгоомжилно.
   - **Source reputation**: Албан ёсны эх сурвалжууд (`vercel-labs`, `anthropics`, `microsoft`) нь үл мэдэгдэх зохиогчдоос илүү найдвартай.
   - **GitHub stars**: Эх репозитор нь 100-аас цөөн одтой бол эргэлзээтэй гэж үзнэ.
5. **Сонголтыг танилцуулах**: Ур чадварын нэр ба үүрэг, суулгалтын тоо ба эх сурвалж, суулгах команд (`npx skills add ...`), дэлгэрэнгүй мэдээллийн `skills.sh` холбоосыг хамт өгнө.
6. **Суулгах эсвэл шинээр санал болгох**: Хэрэглэгч зөвшөөрвөл `-g -y` тугаар суулгана; хэрэв огт олдохгүй бол шууд туслахын зэрэгцээ `npx skills init` ашиглан өөрийн ур чадварыг үүсгэхийг санал болгоно.

### Түгээмэл ангилал ба жишээ түлхүүр үгс

| Ангилал (`Category`) | Хайлтын жишээ түлхүүр үгс (`Example Queries`) |
| :--- | :--- |
| Web Development | `react`, `nextjs`, `typescript`, `css`, `tailwind` |
| Testing | `testing`, `jest`, `playwright`, `e2e` |
| DevOps | `deploy`, `docker`, `kubernetes`, `ci-cd` |
| Documentation | `docs`, `readme`, `changelog`, `api-docs` |
| Code Quality | `review`, `lint`, `refactor`, `best-practices` |
| Design | `ui`, `ux`, `design-system`, `accessibility` |
| Productivity | `workflow`, `automation`, `git` |

## Практикт хэрэглэх нь
- Хэрэглэгч "Хэрхэн X хийх вэ?", "X хийх skill олж өгөөч", "Үүнийг хийх бэлэн skill байгаа юу?" гэж асуусан үед шууд ашиглана.
- Агентын боломжийг шинэ домэйнээр (дизайн, тест, deployment, PR review, changelog гэх мэт) өргөтгөх сонирхол илэрхийлсэн үед эхлээд `skills.sh` болон `npx skills find` ашиглан шалгана.
- Олдсон ур чадварыг зөвхөн нэрээр нь бус суулгалтын тоо болон эх сурвалжийн найдвартай байдлаар нь шүүсний дараа санал болгоно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Personal Productivity]]
- [[Agentic Coding Workflow Expert]]
- [[MCP Server Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\find-skills\SKILL.md`
