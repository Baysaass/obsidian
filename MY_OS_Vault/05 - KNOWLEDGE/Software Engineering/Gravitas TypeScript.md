---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/gravitas-typescript)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Gravitas TypeScript

## Гол санаа
`GRAVITAS — TypeScript Extension` нь үндсэн `GRAVITAS` инженерийн найдвартай байдлын стандартыг TypeScript, React болон Next.js төслүүдэд зориулан өргөтгөдөг. Энэ нь `tsconfig.json`-ийн хатуу тохиргоог урьдчилан тандах, `tsc` -> `eslint` -> `vitest`/`jest` гэсэн баталгаажуулалтын гинжин дарааллыг мөрдөх, `any` болон `as` төрөл хүчингүй болгогчдоос зайлсхийж төрлийн аюулгүй байдлыг бодит кодоор батлах зарчмыг тогтоодог.

## Дэлгэрэнгүй

### 1. TypeScript тандалтын шалгах хуудас (TypeScript Recon Additions)
Стандарт тандалт дээр дараах шалгалтыг нэмнэ:
- `tsconfig.json`: `strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`, `target`, `lib` тохиргоонууд ямар байгааг шалгах (`cat tsconfig.json | jq '.compilerOptions | {strict, noUncheckedIndexedAccess, exactOptionalPropertyTypes, target, lib}'`).
- `package.json`: TypeScript-ийн хувилбар болон тест гүйцэтгэгч (`vitest` эсвэл `jest`).
- `eslint` тохиргоо: Идэвхтэй байгаа `@typescript-eslint` дүрмүүд.
- `.d.ts` төрлийн зарлалууд болон `tsconfig` дахь `paths` (import alias-д нөлөөлнө).

### 2. TypeScript баталгаажуулалтын гинжин дараалал (Verification Chain)
Үргэлж дараах дарааллаар шалгана:
```bash
tsc --noEmit                           # 1. Эхлээд төрлийн алдааг барина
eslint . --max-warnings 0              # 2. @typescript-eslint дүрмүүд (0 анхааруулга)
vitest run --reporter=verbose          # 3. Тестүүд (эсвэл jest --verbose)

# Нэмэлт:
vitest run --coverage --reporter=verbose
npx type-coverage --strict
```
Шуурхай командууд: `tsc --noEmit 2>&1 | grep "error TS"`, `vitest run src/auth/session.test.ts`, хөгжүүлэлтийн горимд `vitest --watch`.

### 3. Зайлсхийх эсрэг хэв маяг ба Зөв загвар (Anti-Patterns & Patterns)
- **`any` бүү ашигла:** Оронд нь тодорхой төрөл эсвэл ерөнхий төрөл (generics) ашиглана (`function first<T>(arr: T[]): T | undefined`).
- **Алдааг дуугүй болгохын тулд `as` бүү ашигла:** `data as User` гэх бус `type guard` бичнэ:
  ```typescript
  function isUser(obj: unknown): obj is User {
    return typeof obj === 'object' && obj !== null && 'id' in obj;
  }
  ```
- **`undefined` ба `null`-ийг ил тод шалга:** Nullish coalescing (`user.name ?? 'Anonymous'`) болон optional chaining (`users.find(u => u.id === id)?.name`) хэрэглэнэ.
- **Төрлийн аюулгүй үр дүнд Discriminated Unions ашигла:**
  ```typescript
  type Result<T> = { ok: true; data: T } | { ok: false; error: string };
  ```

### 4. Түгээмэл TypeScript алдааны горимууд (Common Failure Modes)

| Алдаа (Failure) | Үндсэн шалтгаан (Root Cause) | Засвар (Fix) |
| :--- | :--- | :--- |
| `Object is possibly undefined` | Нэмэлт (optional) шинж чанарыг шалгалгүй хандсан | `?.` эсвэл `null` шалгалт нэмэх |
| `Type 'string' is not assignable to 'number'` | Буруу төрөл дамжуулсан | Функцийн гарын үсгийг шалгаж дуудагчийг засах |
| `Property does not exist on type` | Интерфэйсийн зөрүү | Интерфэйсийг шинэчлэх эсвэл зөв талбар ашиглах |
| `Cannot find module` | `tsconfig`-д path alias байхгүй | `tsconfig` дахь `paths`-д нэмэх |
| `Argument of type X is not assignable to Y` | Generic төрөл зөрсөн | Generic хязгаарлалтыг (constraints) шалгах |
| Implicit `any` in strict mode | Төрлийн тэмдэглэгээ орхигдсон | Тодорхой төрөл бичих |

### 5. Тестийн бүтэц (Vitest)
`find src/ -name "*.test.ts"` ашиглан төслийн тестийн байршлын конвенцыг шалгана. Тест бүрд `beforeEach(() => { vi.clearAllMocks(); })`, `describe` / `it('[behavior] when [condition]')` болон Arrange-Act-Assert бүтцийг баримталж, гадаад модулийг `vi.mock(...)`-аар орлуулна.

## Практикт хэрэглэх нь
- `typescript`, `ts`, `tsx`, `react`, `next`, `vitest`, `jest` ашигласан төслүүд дээр үндсэн `GRAVITAS`-тай хослуулан ашиглана.
- Ямар ч засвар дууссаны дараа `tsc --noEmit` болон `eslint . --max-warnings 0`-ийг заавал түрүүлж давж, дараа нь `vitest` / `jest` тестээр баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Gravitas]]
- [[Gravitas Python]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\gravitas-typescript\SKILL.md`
