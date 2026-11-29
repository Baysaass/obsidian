---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/reverse-engineer-anything)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Reverse Engineer Anything

## Гол санаа
Reverse Engineer Anything (REA) нь бэлэн бинар файл, програм хангамжийн багц, firmware болон вэб аппликейшны эх кодгүй эсвэл бодит ажиллах зан төлөвийг шинжлэх, декомпиляци хийх, баталгаатай нотлох баримт (Evidence) цуглуулахад зориулсан систем юм. Энэ нь баримт нотолгооны нарийвчлал болон аюулгүй байдлыг хамгийн дээд түвшинд хангахын тулд тусгаарлагдсан sandbox орчин, SHA-256 агуулгын баталгаажуулалт, мөн өөрчлөлтгүй (non-destructive) шалгалтын зарчмуудыг мөрддөг. Хэрэв эх кодын бүрэн сан байгаа энгийн тохиолдол бол REA биш энгийн репозиторын хэрэгслүүдийг ашиглана.

## Дэлгэрэнгүй

### 1. Хатуу хязгаарлалтууд (Hard Guardrails / Declarative Invariants)
1. **Тусгаарлагдсан Sandbox ба Аюулгүй гүйцэтгэл**: Итгэлцэлгүй бинар файл, firmware болон stripped гүйцэтгэх файлуудыг ХЭЗЭЭ Ч үндсэн OS (host OS) дээр шууд ажиллуулахгүй. Динамик tracing болон задлах скриптийг зөвхөн тусгаарлагдсан контейнер sandbox эсвэл read-only disassembly горимд ажиллуулна.
2. **Детерминистик нотолгоо ба Digest хамаарал**: Реверс-инженерингийн аливаа баримтат мэдэгдэл (exported symbols, function offsets, strings, cryptographic constants) нь ЗААВАЛ зорилтот файлын `SHA-256` digest, provider engine ID/хувилбар (жишээ нь `Ghidra 11.x`, `LLDB`, `Hopper`) болон виртуал хаягийн мужаар (virtual address range) баталгаажсан байх ёстой.
3. **Өөрчлөлтгүй шалгалт (Strict Non-Destructive Inspection)**: Эх бинар файл болон firmware-ийн дүрсийг strictly immutable/read-only гэж үзнэ. Декомпиляци хийсэн код, AST эсвэл санах ойн dump-ийг тусдаа ажлын талбарын файл (workspace artifact) болгон хадгална.
4. **Шалгасан хүрээ ба Сөрөг нотолгооны хязгаар (Negative Proof Bound)**: Хоосон тэмдэгт эсвэл функцийн мөр олдохгүй байх нь ЗӨВХӨН шалгасан byte range/section дотор л байхгүйг нотолно. Секцийн хамрах хүрээний тодорхой метадатагүйгээр бүхэл бинарыг "цэвэр" эсвэл unstripped гэж дүгнэхгүй.

### 2. Домейны гүйцэтгэл ба чанарын шаардлага (NFRs)
- **Статик triage хурд**: $\le 50\text{ MB}$ хэмжээтэй бинарын эхний header болон тэмдэгтийн (symbol) шинжилгээ $\le 15.000\text{ ms}$ дотор дуусна.
- **Криптограф бүрэн бүтэн байдал**: Бүх гаргаж авсан Evidence блокуудад $100\%$ баталгаажих SHA-256 хаяглалт.
- **Host хязгаар зөрчихгүй байх**: Тусгаарлагдсан sandbox-аас гадуур $0$ субпроцесс ажиллуулах.
- **Математик баталгаажуулалт**: Төлөвийн инвариантуудыг математикаар нотлохын тулд `formal-theorem-verifier-lean4` болон `formal-spec-z3-verifier`-тэй холбогдоно.

### 3. Холболт ба Сэргээх горим (Connect Only When Needed)
- Хэрэв REA MCP хэрэгслүүд бэлэн байгаа бол оношилгоо, тохиргоог давтаж хийхгүйгээр шууд зорилтот файл руу орно. Холбогдсон серверийн бодит tool list болон schema-г ашиглана.
- Хэрэгсэл байхгүй, хаагдсан эсвэл provider дутуу үед `references/connection-and-recovery.md` дагуу шалтгааныг ангилна (client approval, shell PATH, бүртгэл, эсвэл engine бэлэн байдал бүгд өөр шийдэлтэй; жишээ нь статик JavaScript шалгалтад Hopper/Ghidra шаардлагагүй, харин Android шалгалтад тусдаа JADX/Java хэрэгтэй).
- **Оношилгоо ба Тохиргооны төлөвлөгөө (CLI)**:
  - Тохиргоо өөрчлөхгүйгээр оношлох:
    `npx -y rea-agents@latest doctor --client <client_id> --json`
    *(Дэмжигдэх client ID-ууд: `claude_code`, `claude_desktop`, `codex`, `cursor`, `gemini_cli`, `windsurf`, `devin`, `opencode`, `antigravity`, `copilot_cli`, `commandcode`, `vscode`, `grok_build`, `omp`, `grok_bot`)*
  - Read-only тохиргоо засварлах төлөвлөгөө бэлдэх:
    `npx -y rea-agents@latest setup --client <client_id> --dry-run --json`

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Эх кодоор нотлогдоогүй бүтээгдэхүүний зан төлөв, эмхэтгэсэн бинар файл (binary), firmware, эсвэл илгээсэн багцын ажиллагааг декомпиляци, runtime нотолгоо эсвэл харьцуулалтаар шалгах шаардлагатай үед ашиглана.
- **Анхаарах зүйлс**:
  1. Эх код бүрэн нээлттэй байгаа энгийн шинжилгээнд REA ашиглах шаардлагагүй.
  2. Хугацаа хэтэрсэн (timeout) эсвэл MCP холболт тасарсан үед ижил дуудлагыг сохроор давтахгүй, сэргээх зааврын дагуу `rea doctor` ажиллуулж асуудлыг ангилсны дараа үргэлжлүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[REA Tool Design]]
- [[Formal Spec Z3 Verifier]]
- [[SBOM Supply Chain Security Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\reverse-engineer-anything\SKILL.md`
