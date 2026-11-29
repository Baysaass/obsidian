---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/rea-changelog-update)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# REA Release Changelog Automation

## Гол санаа
REA хувилбар гаргалтын тэмдэглэл (`CHANGELOG.md` болон GitHub release notes) бэлтгэх үйл явц нь зөвхөн урьдчилан бэхэлсэн Git түүхээс машинаар баталгаажуулсан хувь нэмрийн бүртгэл (`contributions.json`) гарган авсны дараа найруулга бичих зарчимд суурилдаг. Энэ нь бот болон хиймэл оюун ухааны таамагласан GitHub хэрэглэгчийн нэрийг хориглож, зөвхөн баталгаажсан хүн оролцогчид болон issue мэдээлэгчдийг давхардалгүйгээр, GitHub-ийн тэмдэгтийн хязгаарт багтаан үнэн зөв алдаршуулах боломжийг олгодог. Уг арга нь release notes бэлтгэх үүрэгтэй бөгөөд merge хийх, tag үүсгэх, эсвэл нийтлэх эрхийг олгодоггүй.

## Дэлгэрэнгүй

### Үндсэн хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Inventory Before Prose**: Release notes бичиж эхлэхээс өмнө base branch-ийн яг тэр commit SHA-аас машинаар баталгаажуулсан хувь нэмрийн жагсаалт (`docs/releases/VERSION.contributions.json`) заавал үүсгэнэ.
2. **Zero Fabricated Handle Attribution**: Тодорхойлогдоогүй commit эзэмшигчийг `user: null` хэвээр үлдээнэ; хэзээ ч GitHub handle таамаглаж бичихгүй бөгөөд анхны зохиогчийн оронд PR нэгтгэсэн (merger) хүнд талархал илэрхийлэхгүй.
3. **Exclude Bot & Agent Accounts from Public Thanks**: `@claude`, `@cursoragent`, `@codex`, `dependabot[bot]`, `github-actions[bot]`, `release-please[bot]` зэрэг бот, агентын бүртгэлүүдийг олон нийтийн `Thanks @...` хэсгээс хасах боловч provenance мета өгөгдөлд нь хадгална.
4. **Single-Entry Credit Deduplication**: Хүн оролцогч болон хаагдсан issue мэдээлэгч бүрийг ажлын нэг нэгжид ганц л удаа дурдана; `Highlights` болон `Changes` хэсэгт давхар талархах эсвэл буцаагдсан (reverted) commit-д кредит өгөхийг хориглоно.
5. **Mandatory Finalization Label Guard**: Гар аргаар зассан тэмдэглэлийг бот дахин дарж бичихээс сэргийлж, Release Please PR-ийн салбар эсвэл биеийг засахаас өмнө `rea:release-notes-finalized` шошгыг (label) заавал тавина.
6. **Ancestry & 65,536-Char Body Gate**: Бүртгэлийн зорилтот SHA нь release PR-ийн base branch-ийн `HEAD`-тэй таарч байгаа эсэхийг болон PR body нь GitHub-ийн $65,536$ тэмдэгтийн хязгаараас хэтрээгүйг шалгана.

### Чанарын хязгаарууд (NFRs)
- **Баталгаажсан хаяглалт**: Худал буюу таамагласан GitHub handle $0$.
- **Ачааллын хязгаар**: PR body-ийн урт $\le 65,536\text{ characters}$.
- **Давхардалгүй гарал үүсэл**: Commit зохиогч болон issue мэдээлэгч бүр хэсэг бүрд яг нэг удаа бичигдэнэ.

### Стандарт CLI ажлын урсгал
Release PR-ийн **base branch** дээрх `.release-please-manifest.json`-оос өмнөх хувилбарыг авч (`rea-agents-VERSION` tag формат, `always-bump-minor` стратегийг өөрчлөхгүй), бүрэн түүх ба tag-уудыг татсаны дараа дараах командуудыг ажиллуулна:

```bash
node scripts/release-notes.mjs inventory \
  --repository morluto/rea --base rea-agents-PREVIOUS \
  --target FULL_BASE_BRANCH_SHA --version VERSION \
  --manifest /tmp/rea-VERSION.contributions.json

node scripts/release-notes.mjs record \
  --manifest /tmp/rea-VERSION.contributions.json \
  --summary \
  --output /tmp/rea-VERSION.record.md
```

*Анхаарах зүйлс*: Сүлжээний алдаа гарвал үүсгэлт зогсох тул хуучин гаралтын файлыг дарж бичихгүйгээр шинэ файл руу дахин ажиллуулна. Баталгаажсан PR хаах холбоостой (closing relationship) issue-ийн мэдээлэгчид л автоматаар орно; жирийн дурдсан issue орохгүй.

### `CHANGELOG.md` бичилтийн бүтэц
Зөвхөн хамгийн сүүлийн `## [VERSION]` хэсгийг шинэчлэн бичихдээ нэг мөр Markdown жагсаалт ашиглана:
- `### Highlights`: Хувилбарыг тодорхойлох цөөн үр дүн (жижиг хувилбарт заавал тооны квота байхгүй).
- `### Changes`: Шинэ боломж болон мэдэгдэхүйц зан төлөвийн өөрчлөлтүүд.
- `### Fixes`: Найдвартай байдал, зөв ажиллагаа, нийцтэй байдал ба аюулгүй байдлын засварууд.
- `### ⚠ BREAKING CHANGES`: Шаардлагатай үед шилжилтийн заавар болон анхны PR/commit холбоосыг хадгална.

Дотоод цэвэрлэгээ, тест, CI, энгийн баримтжуулалтыг ихэвчлэн зөвхөн provenance файлд үлдээнэ. Мөн simulated-provider шалгалтыг real-provider баталгаажуулалтаас заавал ялгаж бичнэ.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Шинэ `rea-agents-VERSION` хувилбар гаргахын өмнө Release Please PR-ийн автоматаар үүсгэсэн нооргийг хянаж цэгцлэх, эсвэл `CHANGELOG.md`-д оролцогчдын талархлыг үнэн зөв оруулах үед.
- **Хэрэгжүүлэх зөвлөмж**:
  - Эхлээд base branch-ийн SHA-г бэхэлж `inventory` ба `record` командуудаар бүртгэлээ үүсгэ.
  - Бот драфтыг биш үүссэн `inventory`-г уншиж, тодорхойгүй эсвэл revert хийгдсэн PR/diff-үүдийг шалга.
  - Засвар хийхийн өмнө PR дээр `rea:release-notes-finalized` label нэмж, дараа нь хэрэглэгчийн үр нөлөөгөөр бүлэглэн `Thanks @...` холбоосуудыг нэг удаагийн зарчмаар оруул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[REA CI & Test Suite Auditing]]
- [[REA Investigation Tool & Evidence Contract Design]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\rea-changelog-update\SKILL.md`
