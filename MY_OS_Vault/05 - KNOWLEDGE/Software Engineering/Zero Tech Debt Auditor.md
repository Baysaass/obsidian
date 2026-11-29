---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/zero-tech-debt-auditor)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Zero Tech Debt Auditor

## Гол санаа
`zero-tech-debt-auditor` нь програм хангамж хөгжүүлэлтийн мөчлөгийн төгсгөлд кодын санд хуримтлагдсан техникийн өрийг (technical debt) автоматаар сканнердаж, рефактор хийн, продакшнд гарахаас өмнө **Zero Debt** төлөвт хүргэх бие даасан аудитын систем юм. Аппликейшн нь үхмэл код, төрлийн аюулгүй байдлын алдагдал, илүүдэл цикломатик төвөгшил, тойрог хамаарал (circular dependency) болон AI-ийн дутуу үлдээсэн ул мөр гэсэн 5 хэмжигдэхүүний хатуу шалгуурыг бүгдийг нь давсан тохиолдолд л продакшнд бэлэн гэж үзнэ.

## Дэлгэрэнгүй

### 1. Техникийн өрийг устгах 5 хэмжигдэхүүний матриц

| Өрийн хэмжигдэхүүн | Илрүүлэх хэрэгсэл / AST шалгалт | Зөвшөөрөгдөх босго (Gate) | Автомат засварын арга |
| :--- | :--- | :--- | :--- |
| **1. Dead Code & Orphaned Exports** | `npx knip --production` | `0` ашиглагдаагүй файл, export, dependency | Үхмэл файл устгах, илүү `export` авах, `package.json` цэвэрлэх |
| **2. Type Safety Erosion** | `tsc --noEmit --strict` + `any` / `@ts-ignore` AST скан | `0` тодорхой `any` болон тайлбаргүй `@ts-expect-error` | Zod схем, discriminated union, эсвэл generic constraint-оор солих |
| **3. Cyclomatic Complexity & God Functions** | Biome / AST функцийн урт ба салааллын тоо | Хатуу дээд хязгаар: $\le 60$ мөр/функц (инвариант дээд тал нь 80), complexity $\le 12$ | Цэвэр туслах функц болгон задлах, early-return guard ашиглах |
| **4. Circular Module Dependencies** | `living-codebase-ast-graph` / Tarjan DFS цикл илрүүлэгч | `0` импортын тойрог ($A \to B \to A$) | Дундын интерфэйс/төрлийг бие даасан `types.ts` эсвэл `contracts.ts` руу гаргах |
| **5. AI Slop & Placeholder Artifacts** | `node scripts/check-anti-slop.js --strict` | `0` алдаа, `0` анхааруулга | Дутуу логикийг бүрэн бичих, бүтэцлэгдсэн алдааны боловсруулалт нэмэх, илүү тайлбар устгах |

### 2. Хатуу хамгаалалт ба NFR гэрээ
- **Zero Explicit Any & Type Erosion Gate**: Продакшн код `tsc --noEmit --strict`-ээр алдаагүй хөрвүүлэгдэнэ; `any` болон хамгаалалтгүй `@ts-ignore` хориглоно.
- **Audit Execution Speed**: 1,000 хүртэлх файлтай репозиторид AST болон dead-code бүрэн аудит $< 10\text{ s}$ дотор дуусна.
- **Security & Coverage**: OWASP Top 10 цоорхой 0, хатуу кодлосон нууц түлхүүр (hardcoded secrets) 0, домэйн логикийн branch coverage $\ge 90\%$.
- **Formal Mathematical Proof Gating**: Шаардлагатай үед `formal-theorem-verifier-lean4` болон `formal-spec-z3-verifier`-тэй холбогдож төлөвийн инвариантыг математикаар баталгаажуулна.

### 3. Каноник автомат шалгалтын пайплайн (`scripts/verify-zero-debt.sh`)
```bash
#!/usr/bin/env bash
set -euo pipefail

npx knip --production
npx tsc --noEmit --strict
npx @biomejs/biome ci ./src
node scripts/check-anti-slop.js --strict
```
- **Knip тохиргоо (`knip.json`)**: `files`, `dependencies`, `exports`, `types`, `duplicates` бүгдийг `"error"` түвшинд тохируулна.
- **Статик ба граф шинжилгээ**: `analyzeSourceTechDebt` нь `any` хэрэглээ болон мөрийн салааллын (`if`, `else if`, `case`, `for`, `while`, `catch`, `?:`, `&&`, `||`) тоог хянадаг; `detectImportCycles` нь DFS active-stack ашиглан модулийн графаас импортын циклийг илрүүлдэг.
- **Продакшны шалгах хуудас**: `knip` 0, `tsc --strict` 0, circular dependency 0, magic number/URL-уудыг `constants.ts` / `env.ts` рүү гаргасан, `check-anti-slop.js --strict` 0 алдаа/анхааруулгатай байх.
- **CLI & MCP**: `vibes skill exec zero-tech-debt-auditor <audit|eval|verify|generate|blueprint>`, MCP: `vibes_skill_dispatch`, `vibes_critic_validate`, `vibes_self_heal`, `vibes_eval_sandbox`, `vibes_verify_invariants`.

## Практикт хэрэглэх нь
- Релиз гаргахын өмнөх CI/CD шат эсвэл продакшнд шилжүүлэх бэлэн байдлын (production-readiness) сүүлийн шалгалтад заавал ажиллуулна.
- Олон файлын рефактор эсвэл AI-аар үүсгэсэн кодын дараа үхмэл код, илүүдэл export, `any` төрөл болон модулийн тойрог хамаарлыг цэвэрлэхэд хэрэглэнэ.
- Том хэмжээний томруулсан функцийг (god-function) жижиг, тестлэгдэхүйц цэвэр функц болгон хуваах аудитын шалгуур болгон ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Anti-Slop Directive]]
- [[Living Codebase AST Graph]]
- [[Production Ready Hardener]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\zero-tech-debt-auditor\SKILL.md`
