---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/supabase-security-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Supabase Security Expert

## Гол санаа
**Supabase Security Expert** нь Supabase-д суурилсан аппликейшнийг **Row Level Security (RLS)**, **Auth v3 (PKCE урсгал)**, API түлхүүрийн тусгаарлалт, болон Storage хамгаалалтаар баталгаажуулах аргачлал юм. Хамгийн гол зарчим нь клиент талд зөвхөн RLS-ээр хязгаарлагддаг `anon` түлхүүрийг ашиглаж, RLS-ийг бүхэлд нь алгасдаг `service_role` түлхүүрийг зөвхөн сервер талд тусгаарлан, multi-tenant хүснэгт бүрд `FORCE ROW LEVEL SECURITY` болон индексжүүлсэн гишүүнчлэлийн бодлого мөрдүүлэхэд оршино.

## Дэлгэрэнгүй

### 1. Supabase Auth v3 — PKCE урсгал (Анхдагч стандарт)
Auth v3 нь хуучин implicit flow-г халж, OAuth болон magic link баталгаажуулалтад **PKCE (Proof Key for Code Exchange)** урсгалыг анхдагчаар ашигладаг:
- Хөтөч дээр: `createBrowserClient(url, anonKey, { auth: { flowType: 'pkce', autoRefreshToken: true, persistSession: true, detectSessionInUrl: true } })`.
- Сервер дээр (Next.js App Router): `createServerClient` + `await cookies()` ашиглан `getAll` болон `setAll` cookie удирдлагаар сешн уншина.

### 2. API түлхүүрийн аюулгүй байдал

| Түлхүүрийн төрөл | Зорилго | Хаана ашиглах |
|---|---|---|
| `anon` key | Нийтийн клиент хандалт — RLS-ээр хязгаарлагдана | Frontend (хөтөч) |
| `service_role` key | БҮХ RLS-ийг алгасаж бүрэн эрхээр хандана | Зөвхөн Backend (сервер) |

- **Анхааруулга**: `service_role` түлхүүрийг хэзээ ч клиент код эсвэл `NEXT_PUBLIC_*` хувьсагчид ил гаргаж болохгүй.

### 3. RLS бодлогын аудит ба гүнзгий хамгаалалт (Defense-in-Depth)
- **Түгээмэл алдаа**: `USING (true)` бичвэл нэвтрээгүй (anonymous) хэрэглэгч хүртэл бүх мөрийг уншина. Хамгийн багадаа `auth.role() = 'authenticated'` эсвэл workspace гишүүнчлэлээр шүүнэ.
- **RLS аудит SQL**:
  - RLS бодлогогүй `public` хүснэгтүүдийг `pg_tables` болон `pg_policies`-аар илрүүлэх.
  - RLS идэвхжсэн боловч нэг ч бодлогогүй тул бүх хандалтыг гацааж буй хүснэгтийг `pg_class.relrowsecurity = true` шалгалтаар олох.
- **Хамгаалагдсан `SECURITY DEFINER` функц**:
  - `ALTER TABLE ... FORCE ROW LEVEL SECURITY;` тохируулна.
  - Туслах функц (ж.нь `public.is_workspace_member`) бичихдээ `SECURITY DEFINER`, `SET search_path = ''`, `STABLE` болон `(SELECT auth.uid())` кэшлэгдэх дэд хайлтыг ашиглана.
  - `INSERT` болон `UPDATE` бодлого дээр `USING`-аас гадна `WITH CHECK` заавал тодорхойлж, бүх Foreign Key багана дээр RLS хурд (< 15ms P99) хангах **B-Tree индекс** үүсгэнэ.

### 4. Supabase Linter ба Storage хамгаалалт
```bash
npm install -g supabase
supabase db lint --project-id <your-project-id>
```
Linter нь RLS идэвхгүй хүснэгт, `NOW()`/`RANDOM()` зэрэг хувирамтгай функц ашигласан бодлого, `search_path`-гүй `SECURITY DEFINER` функц зэргийг автоматаар илрүүлнэ.
- **Storage**: Bucket-ийг `public: false` үүсгэж, `fileSizeLimit` ба `allowedMimeTypes` зааж, `createSignedUrl(..., 3600)` ашиглана. `storage.objects` дээр `auth.uid()::text = (storage.foldername(name))[1]` RLS бодлого тавина.

### 5. Продакшн шалгах хуудас (Checklist)
- [ ] Auth v3 клиент дээр `flowType: 'pkce'` идэвхтэй.
- [ ] Storage bucket-ууд анхдагчаар private.
- [ ] JWT хугацаа зөв тохируулагдсан (зөвлөмж: 1 цаг + refresh token) ба бүртгэлд имэйл баталгаажуулалт шаардана.
- [ ] `supabase db lint` ноцтой алдаагүй давсан.
- [ ] Админ хэрэглэгчдэд MFA идэвхжүүлж, Realtime сувгийг баталгаажсан хэрэглэгчээр шүүсэн.
- [ ] `auth.uid()` бодлогыг anonymous болон өөр хэрэглэгчийн сешнээр туршсан.

## Практикт хэрэглэх нь
- Шинэ хүснэгт эсвэл multi-tenant систем зохиох бүрд `ENABLE` болон `FORCE ROW LEVEL SECURITY` идэвхжүүлж, `WITH CHECK` болон FK индексээ хамт миграцид бич.
- Supabase Auth тохируулахдаа implicit биш PKCE урсгал болон `@supabase/ssr` cookie хандлагыг мөрд.
- Продакшн руу гаргахын өмнө `supabase db lint` ажиллуулж, `service_role` түлхүүр фронтенд багцад ороогүйг баталгаажуул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/State Management Expert]]
- [[05 - KNOWLEDGE/AI & Automation/Structured Output Contracts]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\supabase-security-expert\SKILL.md`
