---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/graphql-apollo-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# GraphQL Apollo Expert

## Гол санаа
**GraphQL API**-ийг Apollo экосистем (Apollo Server, Apollo Client, Apollo Federation v2) болон **NestJS GraphQL** ашиглан production түвшинд бүтээхэд уян хатан хайлтын бүтэц ба гүйцэтгэл, аюулгүй байдлын хатуу хязгаарлалтыг тэнцвэржүүлэх нь чухал. Resolver-ийн давхарласан бүтэц нь өгөгдлийн санд **N+1 query** гацалт үүсгэдэг тул хүсэлт бүрд тусгаарлагдсан **DataLoader** batching ашиглаж ганц `WHERE id = ANY($1)` буюу `IN` хүсэлт рүү нэгтгэх шаардлагатай. Мөн AST гүний хязгаар (`maxDepth <= 8`), mutation оролтын шалгалт, error masking болон Apollo Client-ийн `InMemoryCache` (`keyFields`) тохиргоо нь найдвартай API-ийн үндэс болдог.

## Дэлгэрэнгүй

### 1. Үндсэн Үзэл Баримтлал ба Загварууд

| Сэдэв | Шийдэл / Аргачлал | Гол хэрэгжилт |
| :--- | :--- | :--- |
| **Schema загварчлал (NestJS)** | **Code-First** (TS-д санал болгоно) vs Schema-First | `@ObjectType()`, `@Field()`, `@Resolver()`, `@Query()` ашиглан `.gql` автоматаар үүсгэж single source of truth хадгална. |
| **N+1 Query шийдэл** | Request-Scoped `DataLoader` | Хүсэлт бүрийн `context` дотор шинэ `DataLoader` үүсгэж нэг execution tick доторх ID-уудыг багцалж (batch) нэг SQL query болгоно. |
| **Apollo Federation v2** | Subgraph entity ба reference batching | `@Directive('@key(fields: "id")')` болон `@ResolveReference()` дотор дан мөр хайхгүйгээр `DataLoader.load(id)` дуудна. |
| **Frontend State (Apollo Client)** | `useQuery` + `InMemoryCache` | `typePolicies` дотор `keyFields` тодорхойлж entity-үүдийг кэшийн мөргөлдөөнгүйгээр нормчилно (normalize). |

### 2. Request-Scoped DataLoader ба AST Гүний Хамгаалалт
* **Түрээслэгчээр тусгаарлагдсан DataLoader**: DataLoader-ийг глобал биш HTTP хүсэлт бүрийн context factory дотор үүсгэснээр хэрэглэгч/түрээслэгч хооронд кэш задрахаас сэргийлнэ:
  ```typescript
  export function createAuthorPostsLoader(repo: PostRepository, tenantId: string) {
    return new DataLoader<string, PostSummary[]>(async (authorIds) => {
      const rows = await repo.findPostsByAuthorIds(authorIds, tenantId);
      const grouped = new Map<string, PostSummary[]>();
      for (const row of rows) {
        const list = grouped.get(row.authorId) ?? [];
        list.push(row);
        grouped.set(row.authorId, list);
      }
      return authorIds.map((id) => grouped.get(id) ?? []);
    });
  }
  ```
* **AST Query Depth Limit (`maxDepth = 8`)**: Resolver ажиллахаас өмнө `ValidationContext`-ийн `OperationDefinition` дээр `selectionSet` гүнийг тоолж, хэтэрвэл `GRAPHQL_DEPTH_LIMIT_EXCEEDED` кодтой `GraphQLError` буцаана.

### 3. Хатуу Хамгаалалт ба Инвариантууд (Hard Guardrails)
1. **Request-Scoped DataLoader Batching**: Nested field resolver дотор багцлаагүй (unbatched) DB query хийхийг хориглоно; хүсэлтийн контекстэд `DataLoader({ cache: true })` ашиглана.
2. **Query Depth & Complexity Cost Limits**: Цикл буюу гүн давхарласан DoS хүсэлтийг хаахын тулд `maxDepth <= 8` болон query complexity төсөв заавал мөрдөнө.
3. **Production Introspection-ийг хаах**: Баталгаажсан хөгжүүлэгчийн API түлхүүрээр хамгаалаагүй бол production орчинд `introspection: false` тохируулна.
4. **Federation v2 `__resolveReference` Batching**: Federated subgraph дахь `__resolveReference` дуудалтыг заавал `DataLoader`-оор багцалж шийднэ.
5. **Оролтын Шалгалт ба Алдаа Нууцлалт**: Mutation `InputType` талбаруудыг Zod эсвэл `class-validator`-аар шалгаж, `formatError` дотор өгөгдлийн сангийн түүхий stack trace-ийг нууж бүтэцлэгдсэн `extensions.code` буцаана.
6. **Client Cache Key Policies**: `InMemoryCache` дотор `typePolicies` (`keyFields`) тодорхойлж детерминистик кэшлэлт хийнэ.

### 4. Зохицуулалт ба NFR Стандарт
* **Холбогдох ур чадварууд**: `api-design-expert`, `spec-driven-development-expert`, `js-backend-expert`, `database-orm-expert`, `sse-websocket-streaming-expert`, `senior-frontend`, `vue-frontend-expert`, `tanstack-query-expert`, `rate-limit-abuse-prevention`, `autonomous-api-drift-healer`, `formal-spec-z3-verifier`.
* **NFR & Anti-Slop**: API Gateway P99 latency < 85ms, OpenAPI 3.1 / TypeSpec схемийн нийцэл, `Idempotency-Key` хэрэгжилт, placeholder-гүй бүрэн код (`node scripts/check-anti-slop.js --strict`).

## Практикт хэрэглэх нь
* NestJS, Express, Apollo Server эсвэл GraphQL Yoga/Pothos ашиглан GraphQL сервер байгуулах үед.
* React (`@apollo/client`) эсвэл Vue (`@vue/apollo-composable`) frontend дээр нормчилсон кэштэй өгөгдөл татахад.
* `@key`, `@shareable`, `@external` бүхий Apollo Federation v2 subgraph архитектур зохиомжлоход.
* Nested resolver-оос үүдэлтэй N+1 өгөгдлийн сангийн ачааллыг `DataLoader`-оор арилгахад.
* GraphQL endpoint-ийг depth limit, complexity шинжилгээ, Persisted Queries болон introspection хязгаарлалтаар хамгаалах үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design & OpenAPI Contracts]]
- [[Database ORM & Type-Safe SQL]]
- [[TanStack Query & Server State]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\graphql-apollo-expert\SKILL.md`
