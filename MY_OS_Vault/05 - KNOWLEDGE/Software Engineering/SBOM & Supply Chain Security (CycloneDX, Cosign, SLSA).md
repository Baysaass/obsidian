---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/sbom-supply-chain-security-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# SBOM & Supply Chain Security (CycloneDX, Cosign, SLSA)

## Гол санаа
Програм хангамжийн нийлүүлэлтийн сүлжээний аюулгүй байдал (Supply Chain Security) нь build pipeline, container registry болон багцын хамаарлуудыг typosquatting, хортой `postinstall` скрипт болон артефакт өөрчлөлтөөс хамгаалах цогц хамгаалалт юм. Үүнд **SLSA Level 3 provenance**, **CycloneDX 1.6 SBOM**, болон **Sigstore Cosign OIDC keyless signing** стандартуудыг хослуулан ашигласнаар артефактын гарал үүсэл, бүрэлдэхүүн хэсгийг криптографийн аргаар баталгаажуулж, Kubernetes cluster дээр баталгаажаагүй image ажиллахаас сэргийлнэ.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалтын дүрмүүд (Hard Guardrails)
- **Full 40-Char SHA Action Pinning**: Гуравдагч талын GitHub Action бүрийг хувирдаг tag (`@v4`) бус, 40 тэмдэгт бүхий бүрэн commit SHA (`uses: owner/action@<sha> # vX.Y.Z`) дээр бэхлэх.
- **Least-Privilege Workflow Permissions**: Workflow-ийн дээд түвшинд `permissions: contents: read` зарлаж, `id-token: write`, `packages: write`, `attestations: write` эрхүүдийг зөвхөн release job дээр олгох.
- **Disable CI Lifecycle Scripts**: CI орчинд `npm ci --ignore-scripts` эсвэл `pnpm install --frozen-lockfile` (`onlyBuiltDependencies` зөвшөөрөгдсөн жагсаалттай) ашиглах.
- **Digest-Only Artifact Signing**: Container image-ийг tag-аар нь бус гагцхүү хувиршгүй `@sha256:...` digest-ээр нь Sigstore Cosign OIDC ашиглан гарын үсэг зурж баталгаажуулах.
- **No Curl-Pipe-Shell Execution**: Алсын скриптийг шууд `sh`/`bash` руу дамжуулахгүйгээр эхлээд татаж, SHA-256 checksum эсвэл Sigstore bundle шалгасны дараа ажиллуулах.
- **Machine-Readable VEX over Blanket Ignores**: Ашиглагдах боломжгүй (non-exploitable) CVE-г сканнерийн алдааг унтрааж нуухын оронд гарын үсэг зурсан OpenVEX (`status: "not_affected"`) баримтаар тайлагнах.

### 2. Нийлүүлэлтийн сүлжээний хамгаалалтын матриц

| Халдлагын суваг | Хамгаалалтын хяналт | Стандарт хэрэгсэл | Хэрэгжүүлэх үе шат |
| :--- | :--- | :--- | :--- |
| **Хортой `postinstall` npm/PyPI hook** | Lifecycle скрипт идэвхгүйжүүлэх + frozen lockfile | `npm ci --ignore-scripts` / `pnpm install --frozen-lockfile` | Local Dev & CI Build |
| **Dependency Confusion & Typosquatting** | Scoped registry холболт + provenance шалгалт | `npm audit signatures` + Socket.dev / OSV-Scanner | Pre-Merge PR Gate |
| **Registry дэх өөрчлөгдсөн Container Image** | OIDC Keyless криптограф гарын үсэг | **Sigstore Cosign** + Rekor Transparency Log | CI Release & K8s Admission |
| **Transitive хамаарлын Zero-Day CVE** | Машин унших Software Bill of Materials | **Syft (CycloneDX 1.6 JSON)** + **Grype / Trivy** | Release Artifact & Runtime Monitor |

### 3. Гол стандарт ба CLI / Workflow загварууд

- **Cosign Keyless Signing & CycloneDX SBOM Attestation**: Урт хугацааны GPG хувийн түлхүүр хадгалалгүйгээр GitHub OIDC (`id-token: write`) болон Fulcio/Rekor ашиглан digest дээр гарын үсэг зурна:
```bash
IMAGE_URI="ghcr.io/${{ github.repository }}@${{ steps.build.outputs.digest }}"
syft "$IMAGE_URI" -o cyclonedx-json=sbom.cdx.json
cosign sign --yes "$IMAGE_URI"
cosign attest --yes --predicate sbom.cdx.json --type cyclonedx "$IMAGE_URI"
```
- **GitHub Artifact Attestations & npm Provenance**:
  - `npx @cyclonedx/cyclonedx-npm --output-file dist/sbom.cdx.json --spec-version 1.6`
  - `npm publish --provenance --access public`
  - `actions/attest-build-provenance` болон `actions/attest-sbom` ашиглан SLSA v1.0 provenance ба SBOM хавсаргах.
- **Lockfile ба SBOM автомат шалгалт (TypeScript)**:
  - `package-lock.json` дахь багц бүр зөвхөн итгэмжлэгдсэн HTTPS registry-ээс (`https://registry.npmjs.org/`) татагдсан, `sha512-` integrity hash-тай эсэх, мөн `hasInstallScript` байгаа эсэхийг шалгах.
  - `CycloneDX` BOM бүрийн компонентод `hashes` байгаа эсэх болон хориглосон copyleft лиценз (`GPL-2.0`, `GPL-3.0`, `AGPL-3.0`) орсон эсэхийг шалгах.
- **OpenVEX ба Kyverno Admission Gate**:
  - `vex.openvex.json` (`@context: "https://openvex.dev/ns/v0.2.0"`, `status: "not_affected"`, `justification: "vulnerable_code_not_in_execute_path"`) баримтыг `grype --vex` эсвэл `trivy image --vex` командаар ашиглах.
  - Kubernetes дээр **Kyverno `ClusterPolicy`** (`validationFailureAction: Enforce`) тохируулж, Fulcio OIDC issuer (`https://token.actions.githubusercontent.com`), Rekor (`https://rekor.sigstore.dev`) болон `https://cyclonedx.org/bom` attestation баталгаажаагүй image-ийг ажиллуулахгүй хаах.

### 4. Production баталгаажуулалтын шалгах хуудас
- [ ] Бүх гуравдагч талын GitHub Actions бүрэн 40-тэмдэгт commit SHA дээр pin хийгдсэн.
- [ ] PR бүр дээр `--ignore-scripts` горимтой `npm audit signatures` болон lockfile integrity шалгалт ажилладаг.
- [ ] Release бүр CycloneDX 1.6 SBOM, SLSA provenance bundle болон Sigstore Cosign OIDC гарын үсэгтэй.
- [ ] Нөлөөлөлгүй CVE-үүд `--exit-code 0`-оор дарагдах биш OpenVEX файлаар баримтжуулагдсан.
- [ ] Kubernetes admission controller (`Kyverno` / `PolicyController`) гарын үсэггүй эсвэл mutable tag-тай image-ийг хаадаг.

## Практикт хэрэглэх нь
- CI/CD release pipeline, Docker container build, npm/PyPI багц түгээлтийн аюулгүй байдлыг хатууруулах үед ашиглана.
- Хамаарлын (dependency) нийлүүлэлтийн сүлжээг хянах, лиценз болон CVE эмзэг байдлын аудит хийх, OpenVEX ашиглан худал дохиоллыг (false positives) цэгцлэхэд хэрэглэнэ.
- Kubernetes production орчинд зөвхөн криптографийн гарын үсэг ба SBOM баталгаатай container ажиллуулах бодлого тохируулахад мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[GitHub Actions]]
- [[Docker Container Hardening]]
- [[Kubernetes & GitOps]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\sbom-supply-chain-security-expert\SKILL.md`
