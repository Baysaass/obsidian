---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/bun-runtime-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Bun Runtime Expert

## Гол санаа
**Bun 1.2+ Runtime Expert** нь JavaScriptCore хөдөлгүүр дээр суурилсан **Bun 1.2+** runtime-ийг ашиглан хэт бага хоцролттой (`P99 API Gateway Latency < 85ms`) backend микросервис, REST/WebSocket API хөгжүүлэх стандарт юм. Bun 1.2+ нь гаднын `pg`, `@aws-sdk/client-s3`, `bcrypt`, эсвэл `jest` зэрэг сангуудаас хамаарахгүйгээр өөрийн уугуул (`native`) PostgreSQL драйвер (`Bun.sql`), S3 объект хадгалалт (`Bun.s3`), олон цөмт HTTP кластеринг (`reusePort`), Argon2id нууц үг шифрлэлт (`Bun.password`), мөн Git-д ээлтэй текст lockfile (`bun.lock`) зэргийг нэг дор багтаадаг. Ингэснээр dependency-ийн ачаалал болон хуучин Node.js кодын төвөгшлийг эрс багасгана.

## Дэлгэрэнгүй

### 1. Bun 1.2+ Үндсэн уугуул боломжууд (Core Native Features)
| Боломж | API / Файл | Онцлог ба давуу тал |
| :--- | :--- | :--- |
| **Native PostgreSQL Client** | `import { SQL } from 'bun'` | `pg`/`postgres.js` шаардлагагүй, binary wire protocol-оор шууд холбогдоно. Connection pool (`max`, `idleTimeout`) болон `sql.begin()` атомик гүйлгээ дэмжинэ. |
| **Native Object Storage** | `import { s3 } from 'bun'` (`Bun.s3`) | AWS S3, Cloudflare R2, MinIO-той гаднын SDK-гүйгээр `s3.write()`, `s3.presign()` ашиглан шууд ажиллана. |
| **Multi-Core HTTP Clustering** | `Bun.serve({ reusePort: true })` | Linux `SO_REUSEPORT` ашиглан нэг сервер дээрх олон CPU цөмд ачааллыг автоматаар хуваарилна. |
| **Text Lockfile** | `bun.lock` | Хуучин бинар `bun.lockb`-ийг орлосон энгийн текст формат: Git PR diff цэвэрхэн, merge conflict шийдвэрлэхэд хялбар, аудит хийх боломжтой. |
| **High-Speed Test Runner** | `bun:test` | `describe`, `it`, `expect`, `beforeEach` бүхий Jest/Vitest-тэй нийцтэй, JavaScriptCore дээр ажилладаг хурдан тестийн орчин. |
| **Security & Subprocess** | `Bun.password`, `Bun.spawn` | C-ээр хурдасгасан `argon2id` нууц үг hash хийх, мөн shell injection-гүй массив аргументтай процесс ажиллуулах. |

### 2. Стандарт кодын загварууд (Canonical Code Patterns)

**Native `Bun.sql` ба Атомик гүйлгээ:**
```typescript
import { SQL } from 'bun';

export const sql = new SQL({
  url: process.env.DATABASE_URL!,
  max: 20,
  idleTimeout: 30,
});

// Tagged template нь SQL injection-ээс автоматаар хамгаална
export async function transferFunds(fromId: string, toId: string, amount: number) {
  return await sql.begin(async (tx) => {
    const debit = await tx`
      UPDATE users SET balance = balance - ${amount}
      WHERE id = ${fromId} AND balance >= ${amount}
      RETURNING id, balance
    `;
    if (debit.length === 0) throw new Error('Insufficient funds or sender not found');
    await tx`UPDATE users SET balance = balance + ${amount} WHERE id = ${toId}`;
    return { success: true };
  });
}
```

**Native `Bun.password` (Argon2id) ба `Bun.s3`:**
```typescript
import { s3 } from 'bun';

const hash = await Bun.password.hash(plainPassword, {
  algorithm: 'argon2id',
  memoryCost: 65536, // 64 MiB
  timeCost: 3,
});
const isValid = await Bun.password.verify(plainPassword, hash);

const uploadUrl = s3.presign(`uploads/${fileName}`, { method: 'PUT', expiresIn: 300 });
```

### 3. Хатуу хязгаарлалтууд ба Анти-коммодити протокол (Hard Guardrails)
1. **Tagged Template Parameterization (`Bun.sql`)**: Бүх SQL хүсэлтийг `` sql`SELECT ... WHERE id = ${id}` `` хэлбэрээр бичнэ; хэрэглэгчийн оролтыг `sql.unsafe(...)` эсвэл тэмдэгт мөр залгалттай хэзээ ч бүү ашигла.
2. **Native Argon2id Hashing**: Гаднын C++ `bcrypt` addon эсвэл хурдан SHA hash-ийн оронд заавал `Bun.password.hash(pw, { algorithm: 'argon2id' })` ашиглана.
3. **Opaque RFC 9457 Error Responses**: `Bun.serve`-ийн `error(err)` дотор алдааг сервер талд лог хийж, клиент руу `err.message` эсвэл `err.stack` алдахгүйгээр `application/problem+json` (RFC 9457 Problem Details) буцаана.
4. **Array-Argument `Bun.spawn`**: Команд дуудахдаа хэрэглэгчийн утгыг `Bun.$` руу шууд залгахгүйгээр заавал тодорхой массив (`Bun.spawn(['git', 'status'])`) ашиглана.
5. **CI Lockfile Pinning**: Текст `bun.lock` файлыг Git-д хадгалж, CI/CD орчинд заавал `bun install --frozen-lockfile` ажиллуулна.
6. **Blue-Ocean Synergy**: Энгийн REST boilerplate үүсгэлгүйгээр `autonomous-api-drift-healer` (OpenAPI 3.1 / TypeSpec drift), `formal-spec-z3-verifier`, болон `Idempotency-Key` шалгалтыг хослуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Өндөр хурдтай микросервис, Hono/REST API, эсвэл WebSocket hub шинээр эхлүүлэх үед.
  - Гаднын сан суулгалгүйгээр PostgreSQL (`Bun.sql`) эсвэл S3/R2 (`Bun.s3`) ашиглах шаардлагатай үед.
  - Хуучин Node.js/npm төслийг хурдасгаж, `bun test` болон `bun.lock` руу шилжүүлэх үед.
- **Практик зөвлөмж**:
  - Drizzle ORM-тэй хамт `bun:sql` ашиглах бол `database-orm-expert`, Hono API дизайн хийх бол `js-backend-expert` ба `api-design-expert`-тэй уялдуул (`vibes skill exec bun-runtime-expert <audit|eval|verify|generate|blueprint>`).
  - Production контейнер дотор олон цөмийг бүрэн ашиглахын тулд `reusePort: true` тохиргоотой олон процесс зэрэг асаа.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[JS Backend Expert]]
- [[Database ORM Expert]]
- [[API Design Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\bun-runtime-expert\SKILL.md`
