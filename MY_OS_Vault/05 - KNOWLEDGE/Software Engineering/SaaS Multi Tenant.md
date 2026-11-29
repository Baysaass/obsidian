---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/saas-multi-tenant)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# SaaS Multi Tenant

## Гол санаа
Multi-tenant SaaS архитектур гэдэг нь олон байгууллага буюу tenant-уудад (`workspaces`) нэг дэд бүтцээр үйлчлэхдээ тэдгээрийн өгөгдлийг хооронд нь найдвартай тусгаарлах загварчлалын зарчим юм. Энэ нь ялангуяа PostgreSQL болон Supabase дээр Row Level Security (RLS), JWT custom claims, мөн Role-Based Access Control (RBAC)-ийг хослуулан өгөгдөл алдагдах эрсдэлийг өгөгдлийн сангийн түвшинд хаахад чухал ач холбогдолтой. Зөв тусгаарлалтын стратеги болон хатуу хамгаалалтын дүрмүүдийг (guardrails) эхнээс нь мөрдсөнөөр систем хямд зардлаар, өндөр гүйцэтгэлтэй, аюулгүй өргөжих боломжтой болдог.

## Дэлгэрэнгүй

### 1. Tenant тусгаарлалтын стратегиуд (Tenant Isolation Strategies)

| Стратеги | Тусгаарлалтын түвшин | Зардал | Төвөгшил | Тохиромжтой тохиолдол |
| :--- | :--- | :--- | :--- | :--- |
| **Shared Schema + RLS** | Мөрийн түвшин (Row-level) | Бага | Дунд | Стандарт SaaS (< 1M tenant) |
| **Schema per Org** | Хүснэгтийн түвшин (Table-level) | Дунд | Өндөр | Зохицуулалт хатуу салбар (HIPAA, санхүү) |
| **DB per Org** | Өгөгдлийн сангийн түвшин (Database-level) | Өндөр | Маш өндөр | Enterprise, тусгай зохицуулалттай салбар |

### 2. Стратеги 1: Shared Schema + RLS (Ихэнх SaaS-д зөвлөмж болгох загвар)

Төв `workspaces` (tenant) хүснэгт, хэрэглэгч-байгууллагын холбоос `workspace_members` (role: `'owner'`, `'admin'`, `'member'`, `'viewer'`) болон tenant-д харьяалагдах бүх хүснэгтэд `workspace_id` багана заавал байна:

```sql
CREATE TABLE workspaces (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    slug        TEXT UNIQUE NOT NULL,
    plan        TEXT NOT NULL DEFAULT 'free' CHECK (plan IN ('free', 'pro', 'enterprise')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE workspace_members (
    workspace_id    UUID REFERENCES workspaces(id) ON DELETE CASCADE,
    user_id         UUID REFERENCES auth.users(id) ON DELETE CASCADE,
    role            TEXT NOT NULL DEFAULT 'member' CHECK (role IN ('owner', 'admin', 'member', 'viewer')),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (workspace_id, user_id)
);

CREATE TABLE projects (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    workspace_id    UUID NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    created_by      UUID REFERENCES auth.users(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

- **RLS бодлого ба гүйцэтгэлийн оновчлол**: Хүснэгт бүрд `ALTER TABLE <table> ENABLE ROW LEVEL SECURITY;` болон `FORCE ROW LEVEL SECURITY;` тохируулна. Хүсэлт бүрд `workspace_members` руу join хийж удаашруулахгүйн тулд `workspace_id` болон `role`-ийг хэрэглэгчийн Session JWT-ийн Custom Claims-д суулгаж (`auth.jwt()->>'workspace_id'`) шалгах нь оновчтой.
- **Role шалгах туслах функц (`user_has_role`)**: `role_hierarchy TEXT[] := ARRAY['viewer', 'member', 'admin', 'owner']` дарааллаар `array_position()` ашиглан `SECURITY DEFINER` функцээр хамгийн бага шаардлагатай эрхийг шалгана.

### 3. Стратеги 2: Schema per Org ба Super Admin архитектур

- **Schema per Org**: Tenant бүр шинээр бүртгүүлэхэд `create_tenant_schema(p_slug)` функцээр `tenant_<slug>` schema динамикаар үүсгэж, холболт бүрийн эхэнд `SET search_path TO tenant_acme, public;` тохируулан зөвхөн тухайн байгууллагын хүснэгтүүд рүү хандуулна.
- **Super Admin Architecture**: Бүх tenant-ийн өгөгдлийг удирдах тусдаа систем бөгөөд DNS болон middleware түвшинд зөвхөн `admin.yourdomain.com` домайнаар, `isSuperAdmin` шалгалттай нэвтрүүлнэ. Cross-tenant query хийхэд RLS алгасдаг service role key ашиглах тул frontend код руу хэзээ ч ил гаргаж болохгүй.
- **RBAC (TypeScript)**: `ROLE_PERMISSIONS` зураглал болон `can(userRole, permission)` туслах функцээр API handler түвшинд зөвшөөрлийг шалгана (`owner` нь `['*']`, `admin`, `member`, `viewer` нь тодорхой эрхүүдтэй).

### 4. Заавал мөрдөх хатуу дүрмүүд (Hard Guardrails) ба NFR шалгуур

1. **Заавал `tenant_id` / `workspace_id` багана**: Хуваалцсан хүснэгт бүрд `NOT NULL` гадаад түлхүүр (`REFERENCES workspaces(id)`) болон тодорхой B-Tree индекс үүсгэх.
2. **RLS идэвхжүүлэх ба албадах**: `ENABLE ROW LEVEL SECURITY` болон `FORCE ROW LEVEL SECURITY` хоёуланг нь ашиглаж, хүснэгтийн эзэмшигч ч тусгаарлалтыг алгасах боломжгүй болгох.
3. **`USING` ба `WITH CHECK` хос нөхцөл**: `INSERT`, `UPDATE` бодлогод өөр tenant руу бичлэг шахахаас сэргийлж хоёр нөхцөлийг хоёуланг нь заах.
4. **Service Role Key-г клиент талд ил гаргахгүй байх**: `NEXT_PUBLIC_*` эсвэл `VITE_*` орчны хувьсагчид хэзээ ч оруулахгүй байх.
5. **NFR зорилт**: P99 query latency < 15ms, олон tenant-тай хүснэгтүүдэд 100% RLS хамрагдсан байдал, бүх foreign key дээр B-Tree индекс.

## Практикт хэрэглэх нь
- Олон байгууллага, баг буюу workspace-д үйлчилдэг SaaS програм шинээр бүтээх эсвэл single-tenant кодыг хувиргах үед ашиглана.
- PostgreSQL / Supabase дээр Row Level Security бодлого бичих, JWT custom claims-аар гүйцэтгэлийг сайжруулах, эсвэл tenant доторх RBAC (owner/admin/member/viewer) нэвтрүүлэх үед хэрэглэнэ.
- HIPAA, санхүүгийн зохицуулалттай өгөгдөлд Shared Schema + RLS болон Schema-per-Org хувилбаруудын аль тохирохыг сонгох, мөн cross-tenant ажиллах тусгаарлагдсан Super Admin удирдлагын самбар зохиомжлоход мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Database ORM]]
- [[Supabase Security]]
- [[SaaS Billing]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\saas-multi-tenant\SKILL.md`
