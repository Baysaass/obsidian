---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/autonomous-api-drift-healer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Autonomous API Drift Healer

## Гол санаа
Микросервис болон fullstack системд backend-ийн API схем өөрчлөгдөх үед frontend эсвэл мобайл клиентүүдтэй зөрөх (client-server desynchronization) эрсдэл байнга тулгардаг. Autonomous API Drift Healer нь OpenAPI 3.1, gRPC Protocol Buffers болон GraphQL схемүүдийн өөрчлөлтийг тасралтгүй харьцуулан ангилж, эвдэх өөрчлөлт (breaking change) илэрсэн үед автоматаар урвуу нийцтэй адаптер (backward-compatible shim), Zod баталгаажуулалтын шинэчлэл болон self-healing Pull Request үүсгэх замаар zero-downtime шилжилтийг хангадаг. Ингэснээр хуучин клиентүүдийг унагахгүйгээр API-г аюулгүй хувьсгах боломжтой болдог.

## Дэлгэрэнгүй

### 1. API Drift ангиллын таксономи (Drift Classification Taxonomy)
| Drift төрөл | Ноцтой байдал | Нөлөөлөл | Өөрөө сэргээх стратеги (Self-Healing Strategy) |
| :--- | :--- | :--- | :--- |
| **Field Renaming** | Өндөр (Breaking) | Хуучин клиентүүд `undefined` шинж чанар дээр унана | Хуучин талбарыг шинэ нэр рүү хөрвүүлэх getter shim үүсгэнэ |
| **New Required Param** | Өндөр (Breaking) | Хуучин хүсэлтүүд `400 Bad Request` алдаа авна | Middleware дээр серверийн талын default fallback утга нэмнэ |
| **Type Broadening** (`string` -> `string \| string[]`) | Дунд | Ганц утга хүлээж байгаа хэрэглэгчид алдаа гаргана | Клиентийн талд массив болгон хэвийн болгогч (normalizer) үүсгэнэ |
| **Field Addition (Optional)** | Бага (Additive) | Эвдэх нөлөөгүй (Non-breaking) | TypeScript төрөл болон Zod схемийг автоматаар дахин үүсгэнэ |

### 2. Тасралтгүй өөрөө сэргээх гогцоо (Continuous Self-Healing Loop)
1. **Trigger**: Backend схем өөрчлөгдсөн Git commit хийгдэнэ.
2. **Drift Detection Sentinel**: Staging OpenAPI спецификацийг Production-той харьцуулж `DriftReport` (`breakingChanges`, `additiveChanges`, `hasDrift`) гаргана.
3. **Шалгалт (Is Breaking?)**:
   - **Үгүй (Additive)**: Frontend-ийн TypeScript төрөл болон Zod схемийг автоматаар шинэчилнэ.
   - **Тийм (Breaking)**: Compatibility Layer нийлэгжүүлж (middleware default mapping + adapter shim), Zod клиент шалгалтыг шинэчлэн, E2E тестийг Ephemeral Sandbox дээр ажиллуулаад Self-Healing PR үүсгэнэ.

### 3. Каноник TypeScript хэрэгжүүлэлт
- **Гэрээ харьцуулагч (`AutonomousApiDriftHealer.compareContracts`)**: `baseline` ба `updated` гэрээг харьцуулан устгагдсан талбар, төрөл нь өөрчлөгдсөн талбар болон шинээр нэмэгдсэн `required` талбарыг `breakingChanges` жагсаалтад, харин шинэ optional талбарыг `additiveChanges` жагсаалтад ангилна.
- **Урвуу нийцтэй адаптер (`healPayloadDrift`)**:
```typescript
export interface FieldMigrationRule {
  legacyField: string;
  modernField: string;
}

export function healPayloadDrift(
  rawPayload: Record<string, unknown>,
  rules: readonly FieldMigrationRule[]
): { normalized: Record<string, unknown>; driftedFields: string[] } {
  const normalized: Record<string, unknown> = { ...rawPayload };
  const driftedFields: string[] = [];

  for (const rule of rules) {
    if (rule.legacyField in normalized && !(rule.modernField in normalized)) {
      normalized[rule.modernField] = normalized[rule.legacyField];
      delete normalized[rule.legacyField];
      driftedFields.push(rule.legacyField);
    }
  }

  return { normalized, driftedFields };
}
```

### 4. Хатуу хязгаарлалтууд (Hard Guardrails) ба Түгээмэл алдаанууд
1. **Чимээгүй устгалт хориглох**: Урвуу нийцтэй shim эсвэл шилжилтийн адаптергүйгээр хүсэлт/хариуны талбарыг устгах, нэр солихыг хатуу хориглоно.
2. **Runtime схем синхрончлол**: API гэрээ өөрчлөгдөх бүрд Zod/TypeSpec клиент шалгагчийг зэрэг шинэчилнэ; схем алгассан төрөлгүй (untyped) хандалт хориотой (`openapi-typescript` ашиглан автоматжуулах).
3. **Хувилбаргүй Breaking Change хориглох**: Эвдэх өөрчлөлт нь заавал серверийн default fallback-тай эсвэл тодорхой route угтвар (`/v2/`) дор хувилбарлагдсан байна.
4. **Адаптерийн телеметр ба цуцлалт**: Үүсгэсэн адаптер бүр нь хуучин хэрэглээ 0 болох үед аюулгүй устгах боломжийг олгохын тулд телеметр бүртгэл эсвэл `Sunset` deprecation header хавсаргана.
5. **Зайлсхийх зүйлс**: Клиент аудитгүйгээр талбар устгах (`@deprecated` болгохын оронд), эсвэл таарахгүй талбарыг чимээгүй орхих (Zod `.strict()` эсвэл `.passthrough()` ашиглах).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Backend API endpoint болон payload схем шинэчлэгдэхэд frontend дуудалт эвдрэх эрсдэлтэй үед, хуучин веб/мобайл клиентийг зогсолтгүйгээр API-ийн үндсэн хувилбар шилжүүлэхэд, эсвэл deploy хийхийн өмнө микросервисийн гэрээг CI дээр аудит хийхэд ашиглана.
- **Хэрэгжүүлэх дараалал**: Эхлээд OpenAPI/Proto/GraphQL гэрээг үнэний нэг эх сурвалж (SSoT) болгож CI дээр `compareContracts` шалгалт холбоно -> Breaking өөрчлөлт илэрвэл `healPayloadDrift` / middleware fallback болон `Sunset` header нэмнэ -> Frontend дээр `openapi-typescript` ба Zod схемийг автоматаар үүсгэж E2E тестээр баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design Expert]]
- [[Spec Driven Development Expert]]
- [[OpenAPI Swagger Codegen Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\autonomous-api-drift-healer\SKILL.md`
