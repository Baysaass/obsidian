---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/openapi-swagger-codegen-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# OpenAPI Swagger Codegen Expert

## Гол санаа
OpenAPI 3.1 (JSON Schema 2020-12-той бүрэн нийцсэн) ашигласан **Contract-First** хөгжүүлэлт нь серверийн код бичихээс өмнө API гэрээг нарийн тодорхойлж, интерактив баримтжуулалт (Scalar, Swagger UI, Redoc) болон клиент SDK, TanStack Query v5 hook-уудыг автоматаар үүсгэх боломжийг олгодог. Ингэснээр гар аргаар бичдэг төрөлгүй `fetch()` дуудлага, API schema drift болон клиент-серверийн зөрүүг компиляцийн түвшинд бүрэн арилгана.

## Дэлгэрэнгүй

### 1. Экосистемийн гол хэрэгслүүд (Core Tooling Stack)
- **OpenAPI 3.1.0**: JSON Schema 2020-12 стандарттай бүрэн нийцсэн API гэрээний тодорхойлолт.
- **Interactive Docs**: Scalar, Swagger UI, Redoc.
- **Type-Safe Codegen**:
  - `openapi-typescript` + `openapi-fetch`: OpenAPI схемээс TypeScript төрөл (`paths`) болон compile-time шалгалттай `fetch` клиент үүсгэнэ.
  - `Orval`: `react-query` (TanStack Query v5) зориулалттай `useQuery`, `useMutation`, `signal` болон `customFetch` mutator бүхий hook-уудыг автоматаар гаргана.
  - Microsoft `Kiota`: Олон хэл дээрх SDK (multi-language SDK) үүсгэхэд ашиглана.
- **Governance & Contract Testing**: `Spectral` (CI/CD pipeline дэх schema linting), Prism эсвэл Pact (автомат гэрээний тест).

### 2. OpenAPI 3.1 болон Type-Safe Клиентийн жишээ

```yaml
# specs/openapi.yaml
openapi: 3.1.0
info:
  title: Vibes Core Service API
  version: 1.0.0
paths:
  /orders:
    post:
      operationId: createOrder
      summary: Place an atomic order
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/CreateOrderRequest'
      responses:
        '201':
          description: Order created successfully
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/OrderResponse'
        '400':
          $ref: '#/components/responses/ValidationError'
```

**Orval тохиргоо (`orval.config.ts`)**:
```typescript
import { defineConfig } from 'orval';

export default defineConfig({
  api: {
    input: './specs/openapi.yaml',
    output: {
      mode: 'tags-split',
      target: './src/api/generated/endpoints',
      schemas: './src/api/generated/models',
      client: 'react-query',
      httpClient: 'fetch',
      override: {
        query: { useQuery: true, useMutation: true, signal: true },
        mutator: { path: './src/api/custom-fetch-instance.ts', name: 'customFetch' },
      },
    },
  },
});
```

**Type-Safe дуудлага (`openapi-fetch`)**:
```typescript
import createClient from 'openapi-fetch';
import type { paths } from './generated/schema';

export const apiClient = createClient<paths>({ baseUrl: 'https://api.vibesplug.internal/v1' });

export async function submitOrder(customerId: string, productId: string, quantity: number, totalCents: number) {
  const { data, error } = await apiClient.POST('/orders', {
    body: { customerId, items: [{ productId, quantity }], totalCents }
  });
  if (error) throw new Error(`Order placement failed: ${error}`);
  return data; // Type: OrderResponse
}
```

### 3. Хатуу хамгаалалтын дүрэм ба NFR (Hard Guardrails & Invariants)
1. **Mandatory Unique `operationId` Invariant**: OpenAPI 3.1 спесификацийн үйлдэл бүр давтагдашгүй, тодорхой `operationId` (жишээ нь `listUsers`, `createOrder`) агуулах ёстой. Дутуу эсвэл давхардсан `operationId` нь SDK үүсгэлтийг эвддэг тул хатуу хориглоно.
2. **Schema Linting via Spectral in CI Gates**: `spectral lint openapi.yaml` нь CI шалгалтад **0 алдаатай** гарах ёстой; синтаксийн зөрчил эсвэл тодорхойлогдоогүй `$ref` бүхий схемийг код үүсгэлт рүү нэвтрүүлэхгүй.
3. **Production Architecture Contracts**: Idempotency keys, RFC 9457 Problem Details алдааны бүтэц, 100% client SDK төрлийн ижилсэл (type sync), мөн `vibes verify-gate` болон `node scripts/check-anti-slop.js --strict` шалгалтаар баталгаажуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - Серверийн код бичихээс өмнө орчин үеийн RESTful API гэрээг эхлүүлэх үед.
  - Фронтендэд зориулсан type-safe клиент (`openapi-fetch`) болон TanStack Query hook (`Orval`) автоматаар үүсгэх үед.
  - Scalar эсвэл Swagger UI ашиглан интерактив баримтжуулалт, мөн Prism/Pact-аар гэрээний тест тохируулах үед.
  - Гар аргаар бичсэн, баталгаажуулалтгүй `fetch()` дуудлагуудыг автоматаар үүсгэгдсэн төрөлжсөн клиент рүү шилжүүлэх үед.
- **CLI & MCP хэрэглээ**: `vibes skill exec openapi-swagger-codegen-expert <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_verify_gate` багажуудаар автоматаар шалгаж үүсгэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design & Spec-Driven Development]]
- [[TanStack Query]]
- [[API Drift Healing]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\openapi-swagger-codegen-expert\SKILL.md`
