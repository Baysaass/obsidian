---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ai-code-review-autonomous)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# AI Code Review Autonomous

## Гол санаа
**AI Code Review Autonomous** нь AI агент өөрийн бичсэн кодыг хэрэглэгчид хүргэх эсвэл диск рүү хадгалахаас өмнө заавал гүйцэтгэдэг **5 үе шаттай бие даасан хяналтын протокол (5-Pass Self-Review Protocol)** юм. AI код бичих үед гардаг хамгийн түгээмэл алдаа болох "бичсэн кодоо эргэж уншилгүйгээр эвдэрхий эсвэл аюулгүй бус кодыг итгэлтэйгээр танилцуулах" эрсдэлийг синтакс, логик, архитектур, аюулгүй байдал, гүйцэтгэл гэсэн 5 хэмжигдэхүүнээр системтэй шүүж арилгадаг.

## Дэлгэрэнгүй

### 1. 5 шатлалт хяналтын протокол (The 5-Pass Self-Review Protocol)

| Шат (Pass) | Гол асуулт | Шалгах үндсэн зүйлс |
| :--- | :--- | :--- |
| **PASS 1: SYNTAX** | Алдаагүй хөрвүүлэгдэх/задлагдах уу? | TypeScript strict төрөл (`any` байхгүй), бодит import-ууд (phantom import байхгүй), JSX/HTML хаалтууд, хүрэх боломжгүй (unreachable) код |
| **PASS 2: LOGIC** | Зорьсон логик зөв ажиллах уу? | `null`/`undefined` ба хоосон массивын edge case, давталтын off-by-one алдаа, `async/await` дутуу эсэх, state mutation гаж нөлөө, race condition |
| **PASS 3: ARCH** | Төслийн архитектурт нийцэх үү? | DDD/MVC хэв маяг, давхцаагүй utility дахин ашиглалт, SRP (Single Responsibility), нэршлийн конвенц, circular dependency-гүй байдал |
| **PASS 4: SECURITY** | Production-д аюулгүй юу? | Parameterized SQL (SQLi хамгаалалт), XSS цэвэрлэгээ, route-ийн auth/authz баталгаажуулалт (IDOR шалгах), нууц түлхүүр ил гаргаагүй байдал, CORS/CSP |
| **PASS 5: PERF** | Ачаалал дор хурдан ажиллах уу? | ORM-ийн N+1 query зайлсхийх, хязгааргүй массив үйлдэлгүй байх, list endpoint-д pagination, memory leak (хаагдаагүй stream/listener), React re-render |

### 2. Файл хоорондын нийцэл ба Ноцтой байдлын ангилал (Cross-File & Severity)
- **Cross-File Consistency (`CrossFileCheck`)**: `importConsistency`, `typeContractAlignment`, `schemaSync` (DB схем -> ORM -> API төрөл), `routeRegistration`, `envVarRegistration` (`.env.example` бүртгэл).
- **Ноцтой байдлын 4 зэрэглэл**:
  - **P0 — Blocker**: Хөрвүүлэгдэхгүй, runtime crash, өгөгдлийн алдагдал, аюулгүй байдлын цоорхой -> Танилцуулахаас өмнө **шууд засна**.
  - **P1 — Critical**: Гол бизнесийн логик алдаа, error handling дутуу -> Танилцуулахаас өмнө **засна**.
  - **P2 — Major**: Архитектурын зөрчил, гүйцэтгэлийн уналт, accessibility цоорхой -> Тухайн ээлжинд тэмдэглэж **засна**.
  - **P3 — Minor**: Хэв маягийн жижиг зөрүү -> Чимээгүй засна.

### 3. Diff Hunk Risk Scorer ба Хатуу хамгаалалт (Hard Guardrails)
- **Эрсдэлийн үнэлгээ (`auditGitDiffHunk`)**: `dangerouslySetInnerHTML` эсвэл `eval(` илэрвэл `+50` оноо, хоосон `catch` блок илэрвэл `+40` оноо өгч блоклох шалтгааныг бүртгэнэ.
- **Баримтад суурилсан дүгнэлт**: Олдсон алдаа бүр заавал файлын зам болон мөрийн дугаар (file & line links)-тай байна; тодорхойгүй ерөнхий санал бичих хориотой.
- **P0/P1 Zero-Tolerance Gate**: Шийдэгдээгүй P0 эсвэл P1 алдаа үлдсэн бол PR болон кодын баталгаажуулалтыг хаана.
- **Pre-Approval AST/Compiler Smoke Check**: Статик синтакс/AST шалгалт даваагүй кодыг батлахыг хориглоно.
- **Actionable Diff & Zero Sycophancy**: Алдаа бүрт шууд орлуулах diff эсвэл код өгөх ба хоосон магтаал бичихгүй.

## Практикт хэрэглэх нь
- **Идэвхжүүлэх нөхцөл (Trigger Conditions)**:
  - Зөвхөн чатад харуулах биш файл руу бичих аливаа код үүсгэх үед.
  - Authentication, төлбөр тооцоо, өгөгдлийн мутаци, API endpoint зэрэг чухал замд өөрчлөлт оруулах үед.
  - 50 мөрөөс урт эсвэл олон файл дамнасан код бичих үед.
- **Ажлын дадал**: Код бичсэний дараа файлыг эргүүлэн уншиж, ядаж Pass 1–2-г (production код бол бүх 5 pass-ийг) заавал давж, import болон `await` бүрийг баталгаажуул.
- **CLI & MCP**: `vibes skill exec ai-code-review-autonomous <audit|eval|verify|generate|blueprint>` болон `vibes_critic_validate`, `node scripts/check-anti-slop.js --strict`.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[AI LLM Integration Expert]]
- [[Anti-Slop Engineering]]
- [[Autonomous TDD Debugger]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ai-code-review-autonomous\SKILL.md`
