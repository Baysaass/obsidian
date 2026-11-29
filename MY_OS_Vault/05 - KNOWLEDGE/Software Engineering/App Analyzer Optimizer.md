---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/app-analyzer-optimizer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# App Analyzer Optimizer

## Гол санаа
App Analyzer Optimizer нь Next.js, React, Node.js, Go, Python болон Rust програмуудын архитектурыг гүнзгий аудит хийх, гүйцэтгэлийн гацаа (*bottleneck*) илрүүлэх, bundle хэмжээ болон өгөгдлийн сангийн query-г оновчлоход зориулсан 5 үе шаттай системчилсэн протокол юм. Програмын хэмжээ томрох тусам дугуй хамаарал (*circular dependency*), N+1 query, болон том client bundle-аас үүдэлтэй удаашрал, техникийн өр (*technical debt*) хуримтлагддаг тул баримт нотолгоонд суурилсан (*evidence-based*) хэмжилт ба хатуу хязгаарлалтаар (*hard guardrails*) үүнийг шийдвэрлэх нь чухал. Ингэснээр Core Web Vitals-ийн зорилтот үзүүлэлтүүд (LCP < 1.8s, INP < 100ms) болон client JS payload-ийн төсвийг (< 150KB gzipped) тогтвортой хангана.

## Дэлгэрэнгүй

### 1. Шинжилгээний 5 үе шаттай протокол (*5-Phase Analysis Protocol*)

1. **Phase 1 — Architecture Discovery (Архитектурын илрүүлэлт):** Төслийн бүх файлын бүтцийг зураглаж, хамгийн том файлуудыг мөрийн тоогоор ялган, дугуй хамаарлыг илрүүлнэ.
   ```bash
   find . -type f -name "*.ts" -o -name "*.tsx" -o -name "*.go" | head -100
   find . -name "*.ts" -exec wc -l {} + | sort -rn | head -20
   npx madge --circular --extensions ts,tsx src/
   ```
2. **Phase 2 — Bundle Analysis (Next.js / Vite Bundle шинжилгээ):**
   ```bash
   ANALYZE=true next build
   npx @next/bundle-analyzer
   npx vite-bundle-visualizer
   npx depcheck
   npx bundle-phobia-cli check package.json
   ```
   - **Анхаарах улаан тугнууд (*Red flags*):** Нэг chunk > 500KB (uncompressed), бүхэл санг импортлох (`import _ from 'lodash'`-ийн оронд `import debounce from 'lodash/debounce'`), `Moment.js` ашиглах (`date-fns` эсвэл `Temporal`-аар солих), `node_modules` client bundle рүү алдагдах.
3. **Phase 3 — Database Query Analysis (Өгөгдлийн сангийн query шинжилгээ):**
   - PostgreSQL дээр `pg_stat_statements` ашиглан удаан query-г олж, том хүснэгт дээр sequential scan үүсэж буй дутуу индексийг `pg_stats`-аар шалгана.
   - Drizzle (`drizzle(client, { logger: true })`) болон Prisma дээр query logging идэвхжүүлж N+1 query илрүүлнэ.
   ```sql
   SELECT query, mean_exec_time, calls, total_exec_time
   FROM pg_stat_statements
   ORDER BY mean_exec_time DESC
   LIMIT 20;
   ```
4. **Phase 4 — AI-Assisted Code Review (AI тусламжтай код шалгалт):**
   - **CodeRabbit** (автомат PR review, pattern илрүүлэлт), **Sourcegraph Cody** (бүх codebase дахь семантик хайлт), **GitHub Copilot**, **Cursor / Windsurf** зэрэг хэрэгслүүдийг ашиглан 30-аас дээш мөртэй функц, давхардсан бизнес логик, async функц дахь алдаа барилтын дутагдал, API-г шууд дуудсан UI компонент зэргийг илрүүлнэ.
5. **Phase 5 — Performance Profiling (Гүйцэтгэлийн профайлинг):**
   - **Frontend (React / Next.js):** React DevTools Profiler, Chrome DevTools Performance tab, Lighthouse CI (`lhci autorun`).
   - **Backend (Node.js):** `node --prof server.js`, `node --prof-process`, Clinic.js (`clinic doctor -- node server.js`, `clinic flame -- node server.js`).
   - **Go:** `go tool pprof http://localhost:6060/debug/pprof/profile?seconds=30` болон `go tool pprof -http=:8080 profile.out`.

### 2. Түгээмэл гацааны хэв маяг ба шийдлүүд (*Bottleneck Patterns & Fixes*)

| Bottleneck | Шинж тэмдэг (Symptom) | Шийдэл (Fix) |
|---|---|---|
| **N+1 queries** | Жагсаалтын урттай пропорциональ DB дуудалт хийгдэх | `.include()` / `JOIN` эсвэл DataLoader нэмэх |
| **Missing indexes** | Шүүлтүүртэй баганууд дээр query удаашрах | `CREATE INDEX CONCURRENTLY` ашиглах |
| **Unoptimized images** | LCP өндөр, хуудас удаан ачаалагдах | Next.js `<Image>`, WebP, lazy loading |
| **Over-fetching** | Ганц талбар хэрэгтэй үед бүх объектыг татах | Зөвхөн шаардлагатай баганыг (*specific columns*) сонгох |
| **No pagination** | Бүхэл хүснэгтийг татаж авах | `LIMIT/OFFSET` эсвэл cursor pagination нэмэх |
| **Blocking main thread** | INP өндөр, UI гацах | `useTransition`, web workers ашиглах |
| **No caching** | Ижил өгөгдлийг дахин дахин татах | Redis, React Query `staleTime`, HTTP cache |
| **Bundle bloat** | JS payload хэт том байх | Tree-shaking, code splitting, lazy imports |

### 3. Хатуу хязгаарлалт ба NFR стандартууд (*Hard Guardrails & Invariants*)
- **Dynamic Imports:** 50KB gzipped-аас хэтэрсэн хүнд client сангууд (дата визуализаци, syntax highlighter, PDF generator) нь `next/dynamic` эсвэл `React.lazy` ашиглан динамик импорт хийгдэх ёстой.
- **Deterministic Tree-Shaking:** Том utility сангууд дээр `import * as ...` хэлбэрийн wildcard импортыг хориглож, `madge`-аар илэрсэн circular imports болон ашиглагдаагүй exported тэмдэгтүүдийг арилгана.
- **Evidence-Based DB Optimization:** Шинэ индекс нэмэхийн өмнө sequential scan арилсан эсвэл buffer багассаныг батлах `EXPLAIN ANALYZE` нотолгоо заавал гаргана.
- **Төсөв ба Чанарын хэмжүүр:** Анхны client JS bundle < 150KB gzipped, давхардсан сангийн хувилбар 0, LCP < 1.8s, INP < 100ms; placeholder-гүй бүрэн кодыг `node scripts/check-anti-slop.js --strict`-ээр шалгана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Одоо байгаа codebase-ийн архитектур болон техникийн өрийг аудит хийх, API route удаашрах, client bundle томрох, N+1 query үүсэх зэрэг гүйцэтгэлийн гацааг илрүүлэх, code splitting хийх боломжийг шинжлэх, эсвэл AI-тусламжтай код шалгалт явуулах үед ашиглана.
- **Хэрэгжүүлэх дараалал:** Эхлээд Phase 1–3-аар бүтэц, bundle болон өгөгдлийн сангийн бодит тоон баримт (`madge`, bundle analyzer, `pg_stat_statements`, `EXPLAIN ANALYZE`) цуглуулж, дараа нь хүснэгтийн дагуу хамгийн өндөр нөлөөтэй засвараас эхлэн оновчлол хийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Performance Web Vitals]]
- [[Database ORM Expert]]
- [[Scalability & Clean Code]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\app-analyzer-optimizer\SKILL.md`
