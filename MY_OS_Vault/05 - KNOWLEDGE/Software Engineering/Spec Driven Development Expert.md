---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/spec-driven-development-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Spec Driven Development Expert

## Гол санаа
**Spec-Driven Development (SDD)** буюу спецификацид суурилсан хөгжүүлэлт нь тодорхойгүй харилцан ярианы prompt-оос шууд код бичүүлэх эрсдэлийг арилгадаг **Contract-First Lifecycle** арга зүй юм. Ямар ч бүтээгдэхүүний код эсвэл тест бичихийн өмнө машин уншигдахуйц албан ёсны гэрээнүүдийг (**Microsoft TypeSpec**, **OpenAPI 3.1**, **JSON Schema Draft 2020-12**, **Gherkin BDD**, **Pact Consumer-Driven Contracts**) бичиж, шалгаж, баталгаажуулснаар frontend, backend болон AI агентуудын хоорондох **schema drift** (бүтцийн зөрүү)-ээс бүрэн сэргийлдэг.

## Дэлгэрэнгүй

### 1. SDD-ийн 5 хууль (SDD Invariants)
1. **Spec as Single Source of Truth (SSoT)**: Код хэзээ ч спецификацийг тодорхойлохгүй; харин спецификаци нь кодыг үүсгэж эсвэл хатуу шалгана. Spec шинэчлэхгүйгээр гараар DTO/model засах нь anti-slop зөрчилд тооцогдоно.
2. **Zero-Drift Bi-Directional Gate**: CI/CD commit бүрд клиент болон серверийн хэрэгжүүлэлтийг Spectral linter болон schema validator-аар үндсэн спецификацийн эсрэг шалгана.
3. **Behavioral Invariant Locking (BDD)**: Бизнесийн онцгой тохиолдлуудыг (edge cases) кодчилол эхлэхээс өмнө `Given-When-Then` бүтэцтэй гүйцэтгэгдэх Gherkin сценараар түгжинэ.
4. **Hermetic Mockability**: Спецификаци нь Prism эсвэл MSW зэрэг хоцрогдолгүй mock сервер рүү шууд хөрвүүлэгддэг байх бөгөөд frontend/backend багууд зэрэгцэн хөгжүүлэх боломжийг олгоно.
5. **Strict Semantic Versioning & Non-Breaking Evolution**: Талбар устгах эсвэл төрөл өөрчлөх нь албан ёсны deprecation хуваарийн дагуу явагдах ба major хувилбар ахиулаагүй breaking өөрчлөлтийг lint шатанд зогсооно.

### 2. Бүтээгдэхүүний спецификацийн 3 тулгуур загвар
- **Microsoft TypeSpec (`specs/billing-api.tsp`)**: `@typespec/http`, `@typespec/rest`, `@typespec/openapi3` сангуудыг ашиглан `@service`, `enum`, `model` (`@minValue`, `@minItems`, `@header("Idempotency-Key")`), болон `@route` интерфэйсүүдийг (201, 404, 409 гэх мэт статусын кодтойгоор) модульчлан тодорхойлно.
- **Гүйцэтгэгдэх Gherkin BDD (`.feature`)**: `Feature`, `Background`, `Scenario` бүтцээр жишээлбэл `Idempotency-Key` давхцсан үед өгөгдлийн санд давхар бичлэг үүсгэлгүй өмнөх бичлэгийг буцаах инвариантыг тодорхойлно.
- **Consumer-Driven Contract Test (`PactV3` + `Vitest`)**: `provider.given(...).uponReceiving(...).withRequest(...).willRespondWith(...)` загвараар `like`, `regex`, `integer` matcher ашиглан хэрэглэгч ба үйлчилгээ үзүүлэгчийн гэрээг CI дээр автоматаар баталгаажуулна.

### 3. Заавал мөрдөх хамгаалалтын дүрэм (Hard Guardrails)
| Дүрэм | Шалгах агуулга |
| :--- | :--- |
| **Spec-First Authority** | Route handler-уудыг спецификацитай зөрүүлэн гараар бичихийг хориглоно |
| **Boundary Schema Parsing** | Серверийн бүх route нь `request.body` болон query параметрийг үүсгэгдсэн схемээр (Zod / TypeSpec codegen) заавал задлан шалгана |
| **No Unsafe Type-Casting** | `as any` эсвэл `as unknown as T` ашиглан гэрээний төрлийг алгасахыг хориглоно |
| **Mandatory CI Contract Gates** | Домен бүрийн функц Gherkin эсвэл Pact/Vitest гэрээний тесттэй байх ёстой |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Шинэ microservice, REST API, эсвэл full-stack аппын гэрээг загварчлах, баг болон олон агентуудын зэрэгцээ хөгжүүлэлтийн өмнө API хил хязгаарыг тогтоох үед.
- **Интеграци**: Шаардлага тодорхойлохдоо `prd-architect`, `domain-driven-design-expert`-тай; API болон код үүсгэхдээ `api-design-expert`, `openapi-swagger-codegen-expert`, `autonomous-api-drift-healer`-тэй; формал баталгаажуулалт хийхдээ `formal-spec-z3-verifier`, `structured-output-contracts`-тай хамтран ажиллана.
- **CLI ба Чанарын хяналт**: `vibes skill exec spec-driven-development-expert <audit|eval|verify|generate|blueprint>` болон `node scripts/check-anti-slop.js --strict` ашиглан OpenAPI 3.1 / TypeSpec нийцэл, RFC 9457 алдааны формат, P99 < 85ms шаардлагыг хянана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design Expert]]
- [[OpenAPI Swagger Codegen Expert]]
- [[Structured Output Contracts]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\spec-driven-development-expert\SKILL.md`
