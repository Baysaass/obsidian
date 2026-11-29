---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/authentication-identity-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Authentication Identity Expert

## Гол санаа
Орчин үеийн веб болон мобайл аппликейшнд хэрэглэгчийг баталгаажуулах (authentication), эрх олгох (authorization — RBAC/ABAC) болон таних тэмдгийг удирдах нь аюулгүй байдлын хамгийн эмзэг давхарга юм. Энэхүү мэдлэг нь Clerk, Supabase Auth, Auth.js v5, Better Auth зэрэг үйлчилгээнүүдийг зөв сонгохоос гадна Argon2id нууц үг hash-лах, богино хугацаатай JWT + HttpOnly refresh token эргүүлэлт, OAuth 2.1 + PKCE, WebAuthn/Passkeys болон серверийн талын эрх шалгах стандартыг нэгтгэдэг. Мөн GDPR болон Apple/Google-ийн бодлогод нийцсэн өөртөө үйлчлэх бүртгэл устгах (self-service account deletion) урсгалыг заавал хэрэгжүүлэхийг шаарддаг.

## Дэлгэрэнгүй

### 1. Identity Provider сонгох гарын авлага
| Үйлчилгээ | Хамгийн тохиромжтой | Гол давуу тал | Үнийн загвар |
| :--- | :--- | :--- | :--- |
| **Clerk** | Шинэ SaaS болон B2B бүтээгдэхүүн | Шилдэг DX, бэлэн UI компонент, байгууллага/багийн (orgs/teams) удирдлага | MAU-аар (10k хүртэл үнэгүй) |
| **Supabase Auth** | Supabase ашиглаж буй апп | PostgreSQL RLS-тэй шууд интеграци, олон төрлийн OAuth | Supabase багцад орсон |
| **Auth.js v5** | Өөрөө байршуулах (Self-hosted) хяналт | Өгөгдлийн бүрэн эзэмшил, vendor lock-in байхгүй, Edge дэмжинэ | 100% Үнэгүй / OSS |
| **Better Auth** | Орчин үеийн TypeScript-first апп | Бүрэн TS plugin экосистем, 2FA, passkeys суурилагдсан | 100% Үнэгүй / OSS |

### 2. Техникийн стандарт ба Каноник жорууд

#### Нууц үг Hash-лах (Argon2id)
```typescript
import argon2 from 'argon2';

export async function hashPassword(password: string): Promise<string> {
  return argon2.hash(password, {
    type: argon2.argon2id,
    memoryCost: 65536, // 64 MB
    timeCost: 3,
    parallelism: 4,
  });
}
```

#### JWT болон Refresh Token архитектур
- **Access token**: Богино хугацаатай (<= 15 минут), зөвхөн санах ойд (in-memory) хадгална.
- **Refresh token**: 7–30 хоног, `HttpOnly`, `Secure`, `SameSite=Strict` cookie дотор хадгалж эргүүлэлт (rotation) хийнэ.

#### OAuth 2.1 + PKCE
- Олон нийтийн бүх OAuth клиентэд S256 аргаар `code_verifier` ба `code_challenge` үүсгэж, CSRF-ээс хамгаалах `state` параметр заавал дамжуулна (`oslo/oauth2`).

#### Next.js 16 Middleware (Clerk) ба Auth.js v5
```typescript
// Clerk middleware.ts
import { clerkMiddleware, createRouteMatcher } from '@clerk/nextjs/server';
const isPublicRoute = createRouteMatcher(['/', '/sign-in(.*)', '/sign-up(.*)', '/api/webhooks(.*)']);

export default clerkMiddleware(async (auth, req) => {
  if (!isPublicRoute(req)) await auth.protect();
});
```
- **Auth.js v5**: `DrizzleAdapter(db)` ашиглан `database` эсвэл `jwt` сешн стратегиар `handlers, auth, signIn, signOut`-г экспортлож, `jwt` болон `session` callback-аар `role`-ийг дамжуулна.

#### Серверийн талын RBAC (Role-Based Access Control)
```typescript
type Role = 'viewer' | 'editor' | 'admin' | 'super_admin';
const permissions: Record<Role, string[]> = {
  viewer: ['read:posts'],
  editor: ['read:posts', 'write:posts', 'delete:own_posts'],
  admin: ['read:posts', 'write:posts', 'delete:any_post', 'manage:users'],
  super_admin: ['*'],
};

export function hasPermission(userRole: Role, required: string): boolean {
  const allowed = permissions[userRole] || [];
  return allowed.includes('*') || allowed.includes(required);
}
```

#### WebAuthn / Passkeys (`@simplewebauthn/server`)
- `generateRegistrationOptions` функцэд `rpName`, `rpID`, `userID`, `userName`, `attestationType: 'none'` болон `authenticatorSelection: { residentKey: 'preferred', userVerification: 'preferred' }` тохируулж нууц үггүй баталгаажуулалт хийнэ.

### 3. Продакшны аюулгүй байдлын шалгах жагсаалт (Security Checklist)
- [ ] Нууц үгийг `argon2id` эсвэл `bcrypt` (cost >= 12)-ээр hash-ласан.
- [ ] JWT access token <= 15 минутад хүчингүй болдог; refresh token нь `HttpOnly` cookie дотор байгаа.
- [ ] Бүх нээлттэй OAuth клиентэд PKCE заавал мөрдүүлсэн.
- [ ] Эрх шалгалтыг (authorization) зөвхөн UI дээр бус Server Actions болон API route дээр хэрэгжүүлсэн.
- [ ] Нэвтрэх (login) болон бүртгүүлэх (signup) endpoint дээр rate limiting тавьсан.
- [ ] Хэрэглэгчийн тохиргоо болон нийтийн URL (`/delete-account` эсвэл `/data-deletion`) дээр өөртөө үйлчлэх бүртгэл ба өгөгдөл устгах урсгалыг Apple App Store 5.1.1(v) болон Google Play Data Safety шаардлагад нийцүүлэн хийсэн.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Нэвтрэх/бүртгүүлэх урсгал, сешн удирдлага, OAuth 2.1 интеграци, RBAC/ABAC эрхийн систем, Passkeys/MFA, Next.js App Router-ийн route хамгаалалт болон бүртгэл устгах функц хөгжүүлэх үед ашиглана.
- **Хамтран ажиллах хүрээ**: Supabase RLS тохиргоог `supabase-security-expert`, олон түрээслэгчтэй (multi-tenant) эрхийн матрицыг `saas-multi-tenant`, өгөгдөл устгах хуулийн нийцлийг `compliance-gdpr-privacy-expert`-тэй уялдуулна.
- **Алхамчилсан арга**: Эхлээд төслийн шаардлагад нийцэх Identity Provider-аа сонгоод -> Middleware/Session хамгаалалтыг тавьж -> Server-side RBAC болон Rate Limiting нэмээд -> `/delete-account` урсгал болон аюулгүй байдлын шалгалтаар баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Supabase Security Expert]]
- [[Compliance GDPR Privacy Expert]]
- [[Passkeys WebAuthn Identity Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\authentication-identity-expert\SKILL.md`
