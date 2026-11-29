---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/production-ready-hardener)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Production Ready Hardener

## Гол санаа
**Production-Ready Hardener** нь аппликейшнийг production орчинд deploy хийхээс өмнө архитектур, frontend, backend, аюулгүй байдал, тест, гүйцэтгэл, SEO болон DevOps-ийн бүх давхаргыг цогцоор нь шалгаж бэхжүүлэх (hardening) 7 үе шаттай мастер зохицуулагч (master orchestrator) аргачлал юм. Энэ нь салангид шалгалтуудыг орлох биш, харин холбогдох мэргэшсэн skill-үүдийг дараалсан системтэй аудит болгон нэгтгэснээр production дээр гарах ноцтой доголдол, аюулгүй байдлын цоорхой, гүйцэтгэлийн саатлаас урьдчилан сэргийлдэг.

## Дэлгэрэнгүй

### 7 үе шаттай Hardening Workflow болон Жинлэсэн Үнэлгээ

Аудит нь доорх 7 үе шатыг дарааллаар гүйцэтгэж, эцэст нь **Production Readiness Report** (0–100 оноо, A/B/C/D/F үнэлгээтэй) гаргана:

| Үе шат (Phase) | Жин | Гол чиглэл ба шалгах шалгуурууд |
| :--- | :--- | :--- |
| **1. Architecture & Code Quality** | 10% | Clean Architecture (`Domain → Use Cases → Adapters → Infrastructure`), SOLID/DRY, spec-first API (OpenAPI/GraphQL), RFC 9457 Problem Details error handling, TypeScript `strict: true` (no `any`), API хил дээрх Zod/Pydantic validation, CVE/dependency аудит, `node scripts/check-anti-slop.js --strict` (0 placeholder/stub/debug log) |
| **2. Frontend Hardening** | 15% | Server Components default (`'use client'` зөвхөн шаардлагатай үед), Suspense + Error boundaries, React Hook Form + Zod, hydration mismatch-гүй байдал, WCAG 2.2 (a11y) ба i18n, mobile (320px+) responsive, `next/image` (WebP/AVIF) ба `next/font`, TanStack Query (`staleTime`, `gcTime`) + Zustand/Jotai, design tokens |
| **3. Backend & AI Services** | 15% | Prisma 6 / Drizzle managed migrations, connection pooling (PgBouncer/Supavisor), индекс ба `EXPLAIN ANALYZE`, N+1 сэргийлэлт, автомат backup/restore тест, rate limiting ба idempotency keys, cursor-based pagination, durable jobs (Temporal/BullMQ/Inngest), graceful shutdown (`SIGTERM`), `/healthz` ба `/readyz` |
| **4. Security Hardening** | **25%** | OAuth 2.0/OIDC, RBAC/ABAC middleware, Supabase/PostgreSQL RLS бүх public хүснэгтэд, хатуу Firebase rules, CORS allow-list (production-д `*` хориотой), хатуу CSP ба HSTS (`max-age=31536000; includeSubDomains; preload`), zero-trust secrets, parameterized SQL, XSS/CSRF хамгаалалт, файл төрөл/хэмжээний шалгалт, webhook signature, audit logging |
| **5. Testing & Quality Assurance** | 15% | Unit test (≥80% coverage: Vitest/Jest, pytest/go test), жинхэнэ DB-тэй integration test (test containers), Playwright E2E, visual regression, fuzz testing, retry & circuit breakers, Pino/Sentry бүтэцлэгдсэн лог, CodeRabbit PR review, CI дээр `tsc --noEmit` ба lint алдаагүй байх |
| **6. Performance & GEO/SEO** | 10% | Core Web Vitals (`LCP < 2.5s`, `INP < 200ms`, `CLS < 0.1`), tree-shaking ба dynamic imports, олон давхаргат CDN/Redis кэш, SEO meta/OG/canonical, Schema.org ба XML sitemap, `robots.txt`, GEO (`llms.txt`, semantic HTML, AEO), Lighthouse score ≥ 90 |
| **7. DevOps & Deployment** | 10% | Multi-stage Docker (non-root user, `HEALTHCHECK`, `.dockerignore`), CI/CD (`lint → test → build → deploy`), zero-downtime rolling/blue-green deploy ба rollback, OpenTelemetry/Prometheus/Grafana, SLIs/SLOs (error rate < 0.1%, p99 latency < 500ms, uptime > 99.9%), incident runbooks, ADR/CHANGELOG шинэчлэл |

> **Үнэлгээний томьёо:** $\text{Overall Score} = 0.10\text{P}_1 + 0.15\text{P}_2 + 0.15\text{P}_3 + 0.25\text{P}_4 + 0.15\text{P}_5 + 0.10\text{P}_6 + 0.10\text{P}_7$
> - **95–100:** Production-ready | **80–94:** Жижиг засвар шаардлагатай | **60–79:** Ноцтой асуудалтай | **< 60:** Deploy хийх боломжгүй

### Hard Guardrails (Заавал мөрдөх хязгаарлалтууд)
1. **Zero Blocker Gate:** Нийт оноо `< 95` эсвэл тайланд ямар нэг **P0 / Critical** асуудал үлдсэн бол production deployment-ийг хатуу хориглоно.
2. **Strict Anti-Slop Verification:** Хувилбар бүр `node scripts/check-anti-slop.js --strict` шалгалтыг 0 алдаа, 0 анхааруулгатай давах ёстой.
3. **Deterministic Probes:** Backend нь өгөгдлийн сангийн холболтыг шалгах `/healthz` (liveness) болон `/readyz` (readiness) JSON endpoint-той байна.
4. **Zero Exception Leaks:** Production error handler нь дотоод stack trace, DB schema, нууц орчны хувьсагчийг хэрэглэгчид харуулалгүй, correlation request ID бүхий стандарт error envelope буцаана.

### Автомат Сканнер ба CLI/MCP Командууд
```bash
# Төслийн статик чеклист аудит хийх
python scripts/production_readiness_scanner.py /path/to/project

# TypeScript, lint, тест болон build оношилгоог хамт ажиллуулах
python scripts/production_readiness_scanner.py /path/to/project --run-tsc --run-lint --run-tests --run-build

# Vibes CLI болон strict anti-slop шалгалт
vibes skill exec production-ready-hardener audit
node scripts/check-anti-slop.js --strict
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Аппликейшнийг production-д гаргахаас өмнө бүрэн хэмжээний pre-launch аудит хийх, бүх давхаргыг хамарсан чанар ба аюулгүй байдлын баталгаажуулалт шаардлагатай үед.
- **Ажлын дараалал:** 1-р үе шатаас 7-р үе шат хүртэл алгасалгүй шалгаж, хамгийн өндөр жинтэй **Security (25%)** болон **P0 Critical Issues**-ийг нэн тэргүүнд зассаны дараа `>= 95/100` оноонд хүргэнэ.
- **Тайлан ба гаралт:** `PRODUCTION_READINESS_REPORT.md` тайланд зөрчил бүрийг Critical / Warning / Recommendation гэж ангилж, тэргүүлэх дараалалтай засах төлөвлөгөө (Remediation Plan) гаргана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Property Mutation Testing Expert]]
- [[Prompt Injection Firewall]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\production-ready-hardener\SKILL.md`
