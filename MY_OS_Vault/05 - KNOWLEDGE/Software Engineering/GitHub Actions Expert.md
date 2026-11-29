---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/github-actions-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# GitHub Actions Expert

## Гол санаа
**GitHub Actions Expert** нь аюулгүй байдал, детерминистик давтагдах чадвар, болон гүйцэтгэлийн хурдыг дээд түвшинд хангасан CI/CD дамжуулах шугам (`.github/workflows/`) зохион бүтээх энтерпрайз стандарт юм. Энэ нь **OIDC (OpenID Connect)** нууц үггүй үүлэн баталгаажуулалт, гуравдагч талын action-уудыг 40 тэмдэгттэй **commit SHA**-аар хөдөлгөөнгүй бэхлэх, хамгийн бага эрхийн `permissions: {}` зарчим, уугуул багц кэш, болон **SLSA Level 3** build provenance баталгаажуулалтыг цогцоор нь тодорхойлдог.

## Дэлгэрэнгүй

### 1. Орчин үеийн (2026) GitHub Actions-ийн үндсэн тулгуурууд

| Чиглэл | Стандарт шаардлага ба Механизм |
|---|---|
| **Zero Static Credentials (OIDC)** | AWS/GCP/Azure руу урт хугацааны нууц түлхүүр хадгалахгүй, `permissions: id-token: write` ашиглан богино хугацааны JWT-ээр IAM role авна. |
| **Full SHA Action Pinning** | `@v4` эсвэл `@main` гэх мэт өөрчлөгдөх tag биш, 40 тэмдэгттэй бүтэн commit SHA болон тайлбартай бэхэлнэ (`actions/checkout@11bd7190... # v4.2.2`). |
| **Least-Privilege Permissions** | Workflow түвшинд `permissions: {}` (бүгдийг хаах) зарлаж, зөвхөн тухайн job-д хэрэгтэй эрхийг (`contents: read`, `id-token: write`) нээнэ. |
| **Supply Chain Provenance** | `actions/attest-build-provenance` ашиглан SLSA Level 3 баталгаажуулалт болон CycloneDX SBOM үүсгэнэ. |
| **Native Caching & Concurrency** | `setup-node` (`cache: 'pnpm'`), `setup-python` (`cache: 'uv'`) кэш ашиглах ба `concurrency` бүлгээр хуучирсан PR build-ийг цуцална. |

### 2. Гол архитектурын загварууд

#### Загвар 1: Хамгаалагдсан CI Pipeline (`.github/workflows/ci.yml`)
```yaml
name: CI Pipeline

on:
  push:
    branches: [main, develop]
  pull_request:
    branches: [main, develop]

permissions: {}

concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true

jobs:
  lint-and-typecheck:
    name: Code Quality & Type Check
    runs-on: ubuntu-latest
    timeout-minutes: 10
    permissions:
      contents: read
    steps:
      - name: Checkout Source Code
        uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
        with:
          fetch-depth: 1
      - name: Install pnpm Package Manager
        uses: pnpm/action-setup@a3252b78c470c02df07e9d59298aecedc3ccdd6d # v3.0.0
        with:
          version: 9.15.4
          run_install: false
      - name: Setup Node.js Runtime
        uses: actions/setup-node@39370e3970a6d050c480ffad4ff0ed4d3fdee5af # v4.1.0
        with:
          node-version: 22
          cache: 'pnpm'
      - run: pnpm install --frozen-lockfile
      - run: pnpm run lint
      - run: pnpm run typecheck

  test-matrix:
    needs: [lint-and-typecheck]
    runs-on: ${{ matrix.os }}
    timeout-minutes: 15
    permissions:
      contents: read
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        node-version: [20, 22, 24]
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - uses: pnpm/action-setup@a3252b78c470c02df07e9d59298aecedc3ccdd6d # v3.0.0
        with:
          version: 9.15.4
          run_install: false
      - uses: actions/setup-node@39370e3970a6d050c480ffad4ff0ed4d3fdee5af # v4.1.0
        with:
          node-version: ${{ matrix.node-version }}
          cache: 'pnpm'
      - run: pnpm install --frozen-lockfile
      - run: pnpm test -- --coverage
```

#### Загвар 2: Нууц үггүй OIDC Cloud Deploy (`.github/workflows/deploy.yml`)
```yaml
permissions: {}

concurrency:
  group: production-deployment
  cancel-in-progress: false

jobs:
  deploy-cloud:
    runs-on: ubuntu-latest
    environment:
      name: production
    permissions:
      id-token: write
      contents: read
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - uses: aws-actions/configure-aws-credentials@e3ddf1e3cb0f23561c4d1c6a56b5b9eb29570d8c # v4.0.2
        with:
          role-to-assume: arn:aws:iam::123456789012:role/github-actions-production-deployer
          aws-region: ap-southeast-1
          audience: sts.amazonaws.com
      - run: aws sts get-caller-identity
```

#### Загвар 3: Дахин ашиглагдах Composite Action (`using: 'composite'`)
Төслийн орчин бэлтгэх давтагдах алхмуудыг `.github/actions/setup-project/action.yml` дотор `inputs` болон `runs: using: 'composite'` хэлбэрээр тусгаарлан модульчилна (мөн олон репо/workflow хооронд `workflow_call` ашиглана).

### 3. Заавал мөрдөх инвариантууд (Hard Guardrails)
1. **Explicit Permissions Invariant**: Workflow эсвэл job бүр `permissions:` блок тодорхойлно (`permissions: write-all` эсвэл орхигдуулахыг хатуу хориглоно).
2. **Immutable SHA Pinning**: Продакшн workflow дахь бүх гуравдагч талын action-ийг 40 тэмдэгттэй бүтэн commit SHA-аар бэхэлнэ.
3. **Zero Plaintext Secrets in Scripts**: `run:` команд дотор `${{ secrets.TOKEN }}` шууд оруулахыг хориглоно (команд тарилга болон лог алдагдлаас сэргийлж зөвхөн `env:` хувьсагчаар дамжуулна).
4. **Concurrency Cancel-In-Progress Gate**: `pull_request` дээр ажилладаг CI workflow бүр `${{ github.workflow }}-${{ github.ref }}` хүрээнд `cancel-in-progress: true` тохируулна (харин production deploy дээр давхцахаас сэргийлж `cancel-in-progress: false` байна).

### 4. CLI, MCP ба NFR Зорилт
- **NFR Зорилт**: Кэш ашиглан CI build хугацаа `< 4 минут`, гуравдагч талын action 100% SHA бэхэлгээ, 0 plaintext secret leak.
- **SaaT CLI & MCP**: `vibes skill exec github-actions-expert <audit|eval|verify|generate|blueprint>` | MCP: `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - Шинээр `.github/workflows/` pipeline үүсгэх эсвэл хуучин CI/CD тохиргоог орчин үеийн аюулгүй байдлын стандартад нийцүүлэх үед.
  - PR шалгалт (lint, typecheck, unit test, E2E test), матриц тест (Ubuntu/macOS/Windows), эсвэл дахин ашиглагдах `workflow_call` / composite action бичих үед.
  - AWS/GCP/Azure руу статик API түлхүүр ашиглахын оронд OIDC холболт тохируулах болон build provenance / SBOM баталгаажуулалт нэмэх үед.
- **Хэрэгжүүлэх зөвлөмж**: `sbom-supply-chain-security-expert`, `zero-trust-secret-vault`, болон `docker-container-expert`-тай уялдуулан rootless distroless build ба нууц түлхүүрийн эргэлтийг бүрэн автоматжуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[CI/CD DevOps Architect]]
- [[Zero-Trust Secret Vault]]
- [[SBOM Supply Chain Security Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\github-actions-expert\SKILL.md`
