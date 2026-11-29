---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ci-cd-devops-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# CI CD DevOps Architect

## Гол санаа
`ci-cd-devops-architect` нь орчин үеийн үйлдвэрлэлийн (production) CI/CD дамжуулах хоолой, өөрчлөгддөггүй (immutable) контейнер ба Kubernetes 1.30+ дэд бүтэц, мөн Infrastructure as Code (OpenTofu/Terraform)-ийг аюулгүй байдлын хатуу инвариантуудын дагуу загварчлах архитектур юм. Энэ нь зөвхөн энгийн Docker/YAML тохиргоо бус, харин root эрхгүй distroless build, нууц үггүй OIDC үүлэн нэвтрэлт, эмзэг байдлын скан, мөн өгөгдлийн сан устгахаас хамгаалсан IaC шалгах хаалгыг (gate) нэгтгэдэг.

## Дэлгэрэнгүй

### 1. DevOps-ийн 5 Үндсэн Инвариант (Key DevOps Invariants)
1. **Immutable Artifacts**: Контейнер image-ийг CI-д ганцхан удаа бүтээнэ; Staging дээр шалгасан яг ижил binary/digest Production руу шилжинэ (зөвхөн орчны хувьсагчид өөрчлөгдөнө).
2. **Non-Root Runtime**: Контейнерийг хэзээ ч `root` эрхээр ажиллуулахгүй (`USER nonroot`, UID 65532 `gcr.io/distroless/nodejs24-debian12:nonroot`, эсвэл Kubernetes дээр `runAsNonRoot: true`, `runAsUser: 65532`).
3. **No Hardcoded Secrets (Keyless OIDC)**: GitHub Secrets дотор статик IAM түлхүүр хадгалахгүй; `id-token: write` эрхтэй GitHub OIDC токеноор AWS IAM / Vault-аас богино хугацааны эрх авна.
4. **Frozen Lockfile & Pinned Actions**: Бүх CI алхам `--frozen-lockfile` (`pnpm install --frozen-lockfile` / `npm ci`) ашиглаж, гуравдагч талын Action-уудыг `@master`/`@main` биш тодорхой хувилбар эсвэл commit SHA-д бэхэлнэ.
5. **Stateful IaC Deletion Gate**: Автомат OpenTofu/Terraform pipeline нь `tofu show -json tfplan` гаралтыг шалгаж, production өгөгдлийн сан эсвэл storage (`aws_db_instance`, `aws_rds_cluster`, `aws_s3_bucket`, `google_sql_database_instance`, `azurerm_postgresql_flexible_server`) дээр `delete` үйлдэл байвал автоматаар зогсооно.

### 2. Multi-Stage Distroless Dockerfile ба CI Pipeline
- **Dockerfile бүтэц**:
  - *Builder stage* (`node:24-alpine`): Corepack-аар `pnpm` идэвхжүүлж, эхлээд `package.json` ба `pnpm-lock.yaml` хуулж layer cache ашиглаад `pnpm install --frozen-lockfile`, дараа нь `pnpm run build && pnpm prune --prod` хийнэ.
  - *Runner stage* (`gcr.io/distroless/nodejs24-debian12:nonroot`): `USER nonroot` дор зөвхөн `node_modules`, `dist`, `package.json`-ийг `--chown=nonroot:nonroot`-аар хуулж ажиллуулна.
- **GitHub Actions CI (`.github/workflows/ci.yml`)**:
  - `concurrency` бүлэгт `cancel-in-progress: true` тохируулна.
  - `validate` job: `pnpm install --frozen-lockfile` → Biome lint/format (`npx @biomejs/biome ci .`) → TypeScript check (`pnpm exec tsc --noEmit`) → Vitest (`pnpm test`).
  - `security-scan` job (`needs: validate`): `aquasecurity/trivy-action` (`scan-type: 'fs'`, `ignore-unfixed: true`, `severity: 'CRITICAL,HIGH'`).
- **Keyless OIDC Deploy & Canary Gate (`deploy-prod.yml`)**: `v*.*.*` tag дээр `permissions: { id-token: write, contents: read, attestations: write }` эрхээр `aws-actions/configure-aws-credentials@v4` ашиглан ECR рүү `${GITHUB_SHA}` image түлхэж, дараа нь `/api/health` endpoint руу 5 удаа canary health check хийн унавал автоматаар rollback хийнэ.

### 3. OpenTofu/Terraform Destructive Change Gate ба Kubernetes 1.30+
- `auditTerraformPlanSafety(plan)` функц нь `plan.resource_changes`-ийг шалгаж, хамгаалагдсан stateful төрлүүд дээр `actions.includes('delete')` илэрвэл `safe: false` болон `blockedDeletions` жагсаалт буцааж auto-apply хийхээс сэргийлнэ.
- Kubernetes `Deployment` стандарт: `runAsNonRoot: true`, `runAsUser: 65532`, CPU/Memory `requests` ба `limits`, мөн `readinessProbe` (`/api/health`) заавал тодорхойлно.

### 4. Экосистемийн интеграц ба Чанарын хаалга
- **Хамтрагч ур чадварууд**: `docker-container-expert`, `kubernetes-gitops-platform-expert`, `sbom-supply-chain-security-expert` (CycloneDX SBOM attestation), `zero-trust-secret-vault`, `self-healing-cloud-orchestrator`, `github-actions-expert`, `biome-linter-formatter-expert`.
- **Pre-Disk ба Anti-Slop шалгалт**: `vibes verify-gate` болон `node scripts/check-anti-slop.js --strict` ашиглан дутуу placeholder кодыг хориглоно; P99 API Gateway latency < 85ms, OpenAPI 3.1/TypeSpec, RFC 9457 error contract, Idempotency-Key зэрэг NFR инвариантыг сахина.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шинэ төслийн GitHub Actions / GitLab CI/CD үүсгэх, Node.js/Bun/Go/Rust-д зориулсан multi-stage non-root Dockerfile бичих, Trivy скан болон SBOM тохируулах, эсвэл OpenTofu/Terraform болон Kubernetes deployment-ийг production стандартад нийцүүлэх үед ашиглана.
- **Шалгах дараалал**: Контейнер root эрхгүй эсэх, lockfile түгжигдсэн эсэх, бүх Action хувилбар pin хийгдсэн эсэх, статик нууц түлхүүрийн оронд OIDC ашигласан эсэх, мөн IaC plan нь stateful нөөц устгахаас хамгаалагдсан эсэхийг тогтмол шалгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Docker & Containerization]]
- [[Zero Trust Secret Management]]
- [[GitHub Actions CI/CD]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ci-cd-devops-architect\SKILL.md`
