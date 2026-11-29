---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/dependency-upgrade-migrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Dependency Upgrade Migrator

## Гол санаа
**Dependency Upgrade Migrator** нь програм хангамжийн хамаарлын (dependencies) шинэчлэлт, томоохон хувилбар шилжилтийн эвдрэл (**breaking changes**), аюулгүй байдлын эмзэг байдал засах болон **codemod** автоматжуулалтыг эрсдэлгүй гүйцэтгэх инженерийн стандарт юм. Системийн хамаарлуудыг зэрэг бөөнөөр нь эсвэл сохроор `--force` хийж шинэчлэх нь runtime алдаа ба хувилбарын зөрчил үүсгэдэг тул шинэчлэлийн эрсдэлийн матриц, lockfile-ийн сахилга бат, monorepo каталог болон өмнө/дараах регресс тестийн хяналтыг заавал мөрдөх шаардлагатай.

## Дэлгэрэнгүй

### 1. Шинэчлэлийн стратегийн матриц (Upgrade Strategy Matrix)
| Шинэчлэлийн төрөл | Эрсдэлийн түвшин | Стратеги | Хэрэгслүүд |
| :--- | :--- | :--- | :--- |
| **Patch** (`1.0.x`) | Бага (Low) | Тест давсны дараа auto-merge хийх | Renovate, Dependabot |
| **Minor** (`1.x.0`) | Дунд (Medium) | Тест + товч хяналтаар auto-merge | Renovate + test suite |
| **Major** (`x.0.0`) | Өндөр (High) | Тусгай салбар (branch), migration guide, гар хяналт | Manual + codemods |
| **Security** (аль нь ч) | Ноцтой (Critical) | Нэн даруй шинэчлэх, hotfix | `npm audit fix`, manual |

### 2. Шинэчлэлийн өмнөх шалгах хуудас (Pre-Upgrade Checklist)
- `pnpm audit` / `npm audit` ажиллуулж эмзэг байдлыг илрүүлэх.
- Зорилтот хувилбарын CHANGELOG болон migration guide-ийг шалгах.
- Одоогийн хувилбар дээр бүх тест амжилттай давж байгаа суурь (baseline) төлөвийг баталгаажуулах.
- Тусгай салбар (`branch`) үүсгэж, `lockfile`-аа нөөцлөх (backup).
- Peer dependency нийцтэй байдал ба breaking changes жагсаалтыг шалгаж, codemod шаардлагатай файлуудыг ялгах.

### 3. Автоматжуулсан хэрэгслүүд ба Renovate тохиргоо
- **Шинэчлэл шалгах CLI:**
  - `npx taze major` (major шинэчлэлтүүдийг харах), `npx taze minor -w` (бичих), `npx taze -r` (monorepo-д рекурсив).
  - `npx ncu` / `npx ncu -u` / `npx ncu --target minor`.
- **Renovate Bot (`renovate.json`):** `patch`-ийг шууд automerge, `minor`-ийг `ci/test`, `ci/build` шалгалтаар automerge, харин `major` болон `typescript`, `react`, `next` зэрэг цөм хамаарлыг `"automerge": false` болгож `"manual-review"` шошготой үлдээнэ.

### 4. Гол Framework-үүдийн Major шилжилт ба Codemod
- **React 18 → 19:** `forwardRef` шаардлагагүй болсон (`ref` энгийн prop хэлбэрээр дамжина), `useFormState` (`react-dom`)-ийг `useActionState` (`react`) орлоно, `use()` hook нь promise болон context уншина.
- **Next.js 14 → 15:** `params` болон `searchParams` нь page/layout/route дотор `Promise` (async) болсон тул `await params` ашиглана; `fetch()` анхдагчаар кэшлэгдэхгүй (`cache: 'force-cache'` эсвэл route handler-д `export const dynamic = 'force-static'` шаардлагатай).
- **Tailwind CSS v3 → v4:** Тохиргоо `tailwind.config.js`-ээс CSS доторх `@import 'tailwindcss';` ба `@theme { ... }` руу шилжсэн; `@tailwind base/components/utilities` заавар байхгүй болсон; `bg-opacity-50` нь `bg-black/50` болж өөрчлөгдсөн.
- **Codemod автоматжуулалт (`jscodeshift` / `ts-morph`):** Жишээ нь `forwardRef` дуудалт болон импортыг AST-аар цэвэрлэх скрипт бичиж ажиллуулна:
  `npx jscodeshift -t codemods/remove-forward-ref.ts src/ --extensions=tsx,ts`

### 5. Аюулгүй байдал, Цэвэрлэгээ ба Monorepo Catalog
- **Эмзэг байдал засах:** `pnpm audit`, `pnpm audit --fix`, эсвэл transitive хамааралд `pnpm patch <package>@<version>` ба `package.json` дахь `"pnpm": { "overrides": { ... } }` ашиглана.
- **Илүүдэл цэвэрлэх:** `npx depcheck --ignores="@types/*"` (ашиглагдахгүй сан олох), `pnpm dedupe` (давхардал арилгах), `pnpm why <package>` (яагаад суусныг харах).
- **Monorepo Alignment:** `pnpm-workspace.yaml` дотор `catalog:` хэсэгт `react`, `typescript`, `@tanstack/react-query` зэрэг цөм хамаарлуудын хувилбарыг нэгтгэж ижилсүүлнэ.

### 6. Хориотой алдаанууд ба Хатуу дүрэм (Guardrails)
- **Сохор `npm audit fix --force` хориглоно:** Breaking change шинжилгээгүйгээр major хувилбар руу албадан шинэчлэхгүй.
- **Нэг удаад нэг major хамаарал:** Бүх санг зэрэг шинэчлэхээс зайлсхийж, нэг нэгээр нь тусгай branch дээр шалгана.
- **Frozen Lockfile Invariant:** `pnpm-lock.yaml`, `bun.lockb`, эсвэл `package-lock.json`-ийг заавал commit хийж, CI орчинд lockfile-гүй эсвэл unfrozen build ажиллуулахгүй.
- **SaaT CLI:** `vibes skill exec dependency-upgrade-migrator <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- React, Next.js, Tailwind зэрэг томоохон framework-ийн хувилбарыг ахиулах, эсвэл `audit` тайлангийн дагуу эмзэг байдал засах үед хэрэглэнэ.
- Monorepo төслийн багцууд хоорондын хувилбарын зөрчлийг (`pnpm catalog`) цэгцлэх, Renovate/Dependabot бодлого тохируулах, эсвэл хуучирсан API-г `jscodeshift` codemod-оор их хэмжээгээр шинэчлэхэд мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Monorepo Architect]]
- [[Living Codebase AST Graph]]
- [[Zero Tech Debt Auditor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\dependency-upgrade-migrator\SKILL.md`
