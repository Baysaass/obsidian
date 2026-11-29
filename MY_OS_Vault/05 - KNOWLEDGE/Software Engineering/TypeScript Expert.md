---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/typescript-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# TypeScript Expert

## Гол санаа
TypeScript 5.8+ хувилбарт суурилсан дэвшилтэт төрлийн систем (type system), хатуу горим (strict mode), generic програмчлал, branded types болон runtime хилийн баталгаажуулалтыг үйлдвэрлэлийн түвшинд хэрэгжүүлэх стандарт юм. Энэ нь `any` болон төрөл алдагдлаас сэргийлж, монорепогийн бүтээмж ба домэйн загварчлалын аюулгүй байдлыг хангадаг.

## Дэлгэрэнгүй

### TypeScript 5.x Болон 5.5–5.8 Гол Боломжууд

- **`const` Type Parameters (TS 5.0):** Generic аргументаас шууд literal болон `readonly` төрлийг inference хийнэ (`function identity<const T>(value: T): T`).
- **`using` / `await using` Declarations (TS 5.2):** Explicit Resource Management ашиглан scope дуусах үед `[Symbol.dispose]` эсвэл `[Symbol.asyncDispose]` автоматаар дуудна (файл ба өгөгдлийн сангийн холболт хаах).
- **`NoInfer<T>` Utility Type (TS 5.4):** Generic inference үед хоёрдогч аргумент (`fallback: NoInfer<T>`) нь төрлийг санамсаргүй өргөтгөхөөс (unintended type widening) сэргийлнэ.
- **Inferred Type Predicates (TS 5.5):** `.filter((x) => x !== null)` болон `typeof x === 'string'` буцаадаг туслах функцээс `x is Type` төрлийн predicate-ийг гар аргаар бичилгүйгээр автоматаар гаргана.
- **Isolated Declarations (TS 5.5):** `"isolatedDeclarations": true` тохиргоогоор export хийгдсэн бүх функцэд буцаах төрлийг заавал ил бичүүлж, `.d.ts` файлуудыг параллелиар хурдан үүсгэх боломж олгоно (монорепогийн build-ийг эрс хурдасгана).
- **Iterator Helper Methods (TS 5.6 — ES2025):** `.values().filter(...).map(...).toArray()` гэх мэт native iterator методуудыг бүрэн төрөлжүүлнэ.

### Санал Болгох Хатуу `tsconfig.json` Тохиргоо (Next.js / Monorepo)
```json
{
  "compilerOptions": {
    "target": "ES2022",
    "lib": ["ES2022", "DOM", "DOM.Iterable"],
    "module": "Preserve",
    "moduleResolution": "Bundler",
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true,
    "noImplicitOverride": true,
    "isolatedModules": true,
    "isolatedDeclarations": true,
    "verbatimModuleSyntax": true,
    "forceConsistentCasingInFileNames": true,
    "skipLibCheck": true
  }
}
```
> *Анхаарах:* Vite, Next.js зэрэг bundler-т суурилсан төсөлд `"moduleResolution": "Bundler"` ба `"module": "Preserve"`, харин Node.js/Bun/Deno runtime дээр `"NodeNext"` ашиглана.

### Домэйн Загварчлал ба Runtime Баталгаажуулалтын Дүрэм
- **Branded Types:** Ижил суурь төрөлтэй боловч утгын хувьд ялгаатай өгөгдлийг (жишээ нь primary key болон мөнгөн дүнгийн нэгж) хольж дуудах аюулаас сэргийлэхийн тулд branded type (`type Brand<T, B extends string> = T & { readonly __brand: B }` эсвэл `unique symbol`) ашиглана.
- **Deterministic Runtime Boundary Validation:** HTTP payload, environment variable, message queue зэрэг процессийн хил давж буй гаднын оролтыг хэзээ ч шууд `as Type`-аар хувиргахгүй; заавал **Zod** эсвэл **ArkType** зэрэг schema validator-аар (`schema.parse()`) шалгаж, compile-time төрлийг schema-аас гаргаж авна.

### Чанар ба Гүйцэтгэлийн Инвариантууд (NFR & Anti-Slop)
- `tsc --noEmit` шалгалтаар **0 алдаатай** байх.
- Код дотор `as any` болон `@ts-ignore` огт ашиглахгүй (**0 тохиолдол**).
- Бүх гадаад хил дээр **100% runtime schema validation** хийх.
- Загваргүй/дутуу кодгүй байдлыг `node scripts/check-anti-slop.js --strict`-аар баталгаажуулах.

## Практикт хэрэглэх нь
- Дэвшилтэт generic constraint-тэй TypeScript код бичих, utility/type helper болон branded type үүсгэх үед.
- Одоо байгаа кодын санд хатуу төрлийн хамгаалалт (`tsconfig.json` strict тохиргоо) нэвтрүүлж `any` бохирдлыг арилгах үед.
- REST, tRPC, Zod зэрэг төрөлжсөн API гэрээ (contract) загварчлах болон монорепо бүтцийн хурдыг `isolatedDeclarations`-аар нэмэгдүүлэхэд хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Zod Schema Validation]]
- [[Monorepo Architecture]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\typescript-expert\SKILL.md`
