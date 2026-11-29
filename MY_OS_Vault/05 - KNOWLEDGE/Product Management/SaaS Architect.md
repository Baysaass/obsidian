---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/saas-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# SaaS Architect

## Гол санаа
**SaaS Architect** нь арилжааны SaaS платформ бүтээх болон өргөжүүлэх мастер амьдралын мөчлөгийн удирдагч (orchestrator) юм. Энэ нь цоо шинэ санааг 4–6 долоо хоногт MVP болгон гаргах (**Mode A: Greenfield 0-to-1**) болон одоо байгаа дан түрээслэгчтэй апп-ыг олон түрээслэгчтэй (multi-tenant) SaaS болгон хувиргах (**Mode B: Modernization 1-to-N**) бүтэцлэгдсэн дарааллыг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. Mode A: Greenfield SaaS MVP (0 to 1)
1. **Idea Validation & Scoping**: Хэрэглэгчийн асуудлыг нэг өгүүлбэрээр тодорхойлж, гүнзгий код бичихээс өмнө 3+ урьдчилсан амлалт (pre-commitments / LOI) баталгаажуулж, MVP-г 4–6 долоо хоногт гаргахаар хязгаарлана.
2. **2026 Modern SaaS Stack Blueprint**:
   - **Frontend & UI**: Next.js 16 App Router + React 19 + TypeScript; Tailwind CSS v4 + Base UI / shadcn/ui.
   - **Data & Auth**: PostgreSQL (Neon Serverless / Supabase) + Drizzle ORM эсвэл Prisma 6; Clerk, Auth.js v5 эсвэл Supabase Auth (OAuth2 PKCE).
   - **Billing, Email & Jobs**: Stripe / Midtrans / DOKU (webhook sync); Resend + React Email; BullMQ / Trigger.dev v3; Vercel / Cloudflare Edge.
3. **Multiple-Entry Points Architecture (`cloud-hosting-expert`)**:
   - **Public Entry** (`example.com`): Маркетинг, үнийн санал, баримт бичиг, блог.
   - **Tenant Dashboard** (`app.example.com/dashboard` эсвэл `[tenant].example.com`): Нэвтэрсэн хэрэглэгчийн workspace.
   - **Super Admin Subdomain** (`admin.example.com`): Хэрэглэгчийн route-аас хатуу тусгаарлагдсан глобал хяналт, tenant provisioning, moderation болон feature override удирдлага.
4. **Pre-Launch Quality Gate**: Edge JWT + Redis session кэш, бүх billing event дээр webhook signature шалгалт, Sentry алдаа хяналт + rate limiting, 2–3 үнийн шатлал (trial урсгалтай), мөн заавал байх **Legal & Privacy Trio** (`/terms`, `/privacy`, `/delete-account` буюу `/data-deletion`).

### 2. Mode B: SaaS Transformation & Modernization (1 to N)
Одоогийн кодын санг `python scripts/saas_transformation_scanner.py`-аар оноожуулж (Multi-Tenancy, Auth/RBAC, Billing, Feature Gating) дараах 9 үе шаттай pipeline-аар шилжүүлнэ:
1. Discovery & Architecture Audit (`saas_transformation_scanner.py`)
2. Multi-Tenancy & Data Isolation (`saas-multi-tenant`, RLS policies)
3. Identity & RBAC Management (`authentication-identity-expert`)
4. Billing, Subscriptions & Webhooks (`saas-billing`)
5. Workspace & Team Collaboration (Invites, Roles)
6. Frontend App Shell & Multi-Entry Points
7. Feature Gating, Limits & Metering
8. Production Hardening, Testing & Security Audit (`production-ready-hardener`)
9. Deployment, Multi-Tenant Monitoring & Launch

### 3. Архитектурын гэрээ ба NFR инвариант
- P99 API Gateway Latency < 85ms, OpenAPI 3.1 / TypeSpec хатуу схем нийцэл, RFC 9457 Problem Details алдааны формат, Idempotency-Key шаардлага, `vibes verify-gate` болон `node scripts/check-anti-slop.js --strict` баталгаажуулалт.

## Практикт хэрэглэх нь
- Тэгээс эхлэн шинэ SaaS бүтээгдэхүүн төлөвлөх болон зах зээлд гаргах үед.
- Одоогийн single-tenant эсвэл дотоод веб апп-ыг олон түрээслэгчтэй арилжааны SaaS болгон хувиргах үед.
- Workspace isolation, RBAC, super-admin тусгаарлалт, feature gating тохируулах эсвэл SaaS архитектурын аудит хийх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[SaaS Billing]]
- [[SaaS Multi-Tenant]]
- [[PRD Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\saas-architect\SKILL.md`
