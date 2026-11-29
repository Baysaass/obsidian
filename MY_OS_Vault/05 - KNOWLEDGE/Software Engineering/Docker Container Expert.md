---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/docker-container-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Docker Container Expert

## Гол санаа
`Docker Engine 27+` болон `Docker Compose v2` дээрх орчин үеийн containerization стандарт нь аль болох жижиг хэмжээтэй, давтагдахуйц (reproducible), аюулгүй байдлыг дээд зэргээр хангасан image бүтээхэд чиглэдэг. BuildKit-ийн cache болон secret mount, олон шатлалт (multi-stage) бүтээлт, Google Distroless `nonroot` (UID 65532) орчин ашигласнаар эцсийн image-ээс shell, package manager, болон root эрхийг бүрэн устгаж халдлагын гадаргууг багасгадаг. Ингэснээр build хурд огцом нэмэгдэж, нууц түлхүүр image-ийн давхаргад үлдэх эрсдэлгүй production дэд бүтэц бий болно.

## Дэлгэрэнгүй

### 1. Орчин үеийн containerization стандартууд
- **BuildKit үндсэн хөдөлгүүр**:
  - `Dockerfile`-ийн эхний мөрөнд `# syntax=docker/dockerfile:1.7` гэж заавал заана.
  - Package manager-ийн кэшийг хадгалахад `--mount=type=cache` ашиглана (`/root/.local/share/pnpm/store`, `/root/.cache/pip`, `/var/cache/apt`, `/go/pkg/mod`).
  - Нууц түлхүүр эсвэл токен дамжуулахдаа image-ийн давхаргад үлдээхгүйн тулд `--mount=type=secret,id=npmrc` ашиглана.
- **Rootless & Distroless гүйцэтгэл**:
  - Контейнерийг хэзээ ч `root` (UID 0)-оор ажиллуулахгүй. Google Distroless `nonroot` (UID 65532) эсвэл shell-гүй (`/sbin/nologin`) системийн хэрэглэгч ашиглана.
  - `gcc`, `npm`, `cargo` зэрэг build хэрэгслүүдийг зөвхөн завсрын `builder` шатанд үлдээж эцсийн `runner` шатанд огт хуулахгүй.
- **Compose Specification**:
  - Хуучин `docker-compose.yml`-ийн оронд `compose.yaml` нэршил ашиглана.
  - `HEALTHCHECK` болон `depends_on: service: condition: service_healthy` дараалал, мөн CPU/санах ойн хатуу хязгаарлалт, `cap_drop: ALL`, read-only filesystem тохируулна.

### 2. Production Multi-Stage Distroless Node.js загвар
```dockerfile
# syntax=docker/dockerfile:1.7
FROM node:22-alpine AS builder
WORKDIR /app

RUN corepack enable && corepack prepare pnpm@9.15.4 --activate
COPY package.json pnpm-lock.yaml ./

RUN --mount=type=cache,id=pnpm,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile

COPY . .
RUN pnpm run build && pnpm prune --prod

FROM gcr.io/distroless/nodejs22-debian12:nonroot AS runner
WORKDIR /app
USER nonroot

COPY --from=builder --chown=nonroot:nonroot /app/node_modules ./node_modules
COPY --from=builder --chown=nonroot:nonroot /app/dist ./dist
COPY --from=builder --chown=nonroot:nonroot /app/package.json ./package.json

ENV NODE_ENV=production
ENV PORT=3000
EXPOSE 3000
CMD ["dist/index.js"]
```

### 3. Static Go/Rust Binary загвар (`Dockerfile.go`)
- `golang:1.24-alpine` дээр `ca-certificates`, `tzdata` суулгаж, `go.mod`, `go.sum` хуулсны дараа `--mount=type=cache,target=/go/pkg/mod` болон `--mount=type=cache,target=/root/.cache/go-build` ашиглана.
- `CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -ldflags="-w -s"` командаар CGO-гүй static binary гарган жижиг runner image рүү зөөнө.
- Multi-architecture бүтээлтэд `docker buildx`, supply-chain аюулгүй байдалд CycloneDX SBOM attestation баталгаажуулалт хийнэ.

## Практикт хэрэглэх нь
- Node.js, Python, Go, Rust, эсвэл Bun програмуудад зориулж `Dockerfile` шинээр бичих эсвэл хэмжээ/хурдыг оновчлох үед.
- Олон контейнерээс бүрдэх дотоод болон staging орчныг `compose.yaml`-аар зохион байгуулах, `service_healthy` хамаарал тохируулах үед.
- CI/CD дээр BuildKit cache ашиглан build хугацааг богиносгох, мөн rootless/distroless рүү шилжүүлж контейнерийн халдлагын гадаргууг багасгах үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Kubernetes GitOps Platform Expert]]
- [[CI-CD DevOps Architect]]
- [[SBOM Supply Chain Security Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\docker-container-expert\SKILL.md`
