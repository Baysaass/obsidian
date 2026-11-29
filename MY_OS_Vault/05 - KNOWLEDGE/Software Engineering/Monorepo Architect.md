---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/monorepo-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Monorepo Architect

## Гол санаа
`Monorepo Architect` нь олон аппликейшн болон дундын багцуудыг (`apps/*`, `packages/*`) нэг репозитор дотор өргөжин тэлэх чадвартайгаар зохион байгуулах архитектурын стандарт юм. **Turborepo 2.x**, **moon**, болон **pnpm workspaces**-ийг хослуулан ашигласнаар TypeScript төрөл, UI компонент, өгөгдлийн сангийн схемийг хуваалцаж, алсын кэш (remote caching) болон өөрчлөгдсөн багцын шүүлтүүрээр build/test хугацааг эрс багасгадаг.

## Дэлгэрэнгүй

### Хэрэгслийн сонголтын матриц (Tool Selection Guide 2026)

| Хэрэгсэл | Хамгийн тохиромжтой хэрэглээ | Олон хэлний дэмжлэг (Language Agnostic) |
|---|---|---|
| **Turborepo 2.x** | JS/TS монорепо (Next.js, Vite, Node) | ❌ (JS төвлөрсөн) |
| **moon** | Олон хэл холимог багууд (JS + Go + Rust + Python) | ✅ |
| **Nx** | Enterprise, Angular/React, өргөн plugin экосистем | ❌ (JS төвлөрсөн) |
| **Bazel** | Маш том байгууллага, hermetic builds | ✅ |

### Turborepo 2.x — Стандарт JS/TS монорепо бүтэц

#### Репозиторийн бүтэц (`pnpm-workspace.yaml`)
```yaml
packages:
  - "apps/*"
  - "packages/*"
```

Жишээ SaaS бүтэц:
```text
my-saas/
├── apps/
│   ├── web/          # Next.js 16 үндсэн апп
│   ├── admin/        # Next.js 16 админ панель
│   └── api/          # Hono/Fastify backend
├── packages/
│   ├── ui/           # Дундын Tailwind v4 компонентууд
│   ├── db/           # Drizzle ORM схем + queries
│   ├── auth/         # Auth хэрэгслүүд (session, JWT)
│   ├── email/        # Имэйл загвар (React Email)
│   └── tsconfig/     # Дундын TypeScript тохиргоо
├── turbo.json
├── pnpm-workspace.yaml
└── package.json
```

#### `turbo.json` (v2 синтакс) болон Task Graph
- `build`: `dependsOn: ["^build"]`, `inputs: ["$TURBO_DEFAULT$", ".env*"]`, `outputs: [".next/**", "!.next/cache/**", "dist/**"]`
- `dev`: `cache: false`, `persistent: true`
- `test`: `dependsOn: ["^build"]`, `inputs: ["src/**", "test/**", "vitest.config.*"]`
- `lint`: `inputs: ["src/**", "*.config.*", ".eslintrc*"]`
- `typecheck`: `dependsOn: ["^build"]`
- `db:generate`: `cache: false`

#### Internal Package Pattern (Build алхамгүй хуваалцах)
`packages/ui` эсвэл `packages/db` доторх `package.json`-ий `"exports"` талбарыг шууд эх код (`.ts` / `.tsx`) руу зааснаар хэрэглэгч апп өөрөө хөрвүүлэлт хийнэ:
```json
{
  "name": "@myapp/db",
  "exports": {
    ".": {
      "import": "./src/index.ts",
      "types": "./src/index.ts"
    }
  }
}
```
Харин `@myapp/ui` зэрэг багцад `"private": true`, дэд export (`./button`, `./card`) болон `"peerDependencies"` (`react`, `react-dom`) тодорхойлно.

### Remote Caching ба CI/CD оновчлол
- **Vercel Remote Cache**: `npx turbo login` болон `npx turbo link` эсвэл `TURBO_TEAM`, `TURBO_TOKEN` орчны хувьсагчаар өөрийн сервертэй холбоно.
- **GitHub Actions CI/CD**: Зөвхөн `origin/main`-ээс хойш өөрчлөгдсөн багцуудыг ажиллуулах:
  ```bash
  npx turbo run build test lint typecheck --filter="...[origin/main]" --cache-dir=".turbo"
  ```

### moon — Polyglot Task Runner
JS, Go, Rust, Python хосолсон багт `.moon/workspace.yml` (`apps/*`, `packages/*`, `services/*`) болон үйлчилгээ бүрд `moon.yml` (`language: "go"`, `tasks: build/test`) тодорхойлно.

### Орчин ба чанарын шаардлага (Sovereign Invariants)
- **Уялдах чадварууд**: `living-codebase-ast-graph` (DAG хамаарал), `typescript-expert` (composite projects), `design-system-architect` (`packages/ui`), `ci-cd-devops-architect`, `github-actions-expert`.
- **Anti-Commodity & NFR**: Rootless distroless container, CycloneDX SBOM attestation, zero-trust secret rotation; P99 API Gateway Latency `< 85ms`, OpenAPI 3.1 / TypeSpec схемийн нийцэл, RFC 9457 Problem Details, `Idempotency-Key` болон `node scripts/check-anti-slop.js --strict` шалгалт.
- **KV-Cache & Context Protocol**: Статик заавар ба схемийг prompt-ийн эхэнд бэхэлж, subagent руу `< 250` токены `CONTEXT_MAP.md` хэсгийг дамжуулна.

## Практикт хэрэглэх нь
- Олон аппликейшн (`web`, `admin`, `api`) болон дундын санг нэг репозиторт удирдах үед.
- TypeScript төрөл, Drizzle ORM схем, эсвэл Tailwind v4 UI компонентуудыг апп хооронд давхардуулалгүй хуваалцах шаардлагатай үед.
- CI/CD дээрх build ба тестийн хугацааг remote cache болон `--filter="...[origin/main]"` ашиглан хурдасгах үед.
- Олон тусдаа репозитороос (multi-repo) монорепо руу шилжих эсвэл JS + Go/Rust/Python холимог систем угсрах үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[MPA Orchestrator]]
- [[Turborepo & Remote Caching]]
- [[TypeScript Project References]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\monorepo-architect\SKILL.md`
