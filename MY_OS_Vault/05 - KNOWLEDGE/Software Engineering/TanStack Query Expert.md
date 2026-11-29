---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/tanstack-query-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# TanStack Query Expert

## Гол санаа
TanStack Query v5 нь орчин үеийн React (v18/19) болон Next.js (App Router) аппликейшнуудад серверийн өгөгдлийг (server state) тунхаглалын аргаар (declarative) татах, кэшлэх, хүчингүй болгох (cache invalidation) болон өөдрөг шинэчлэлт (optimistic UI updates) хийх стандарт шийдэл юм. Энэ нь гар аргаар `useEffect` болон `useState` ашиглан өгөгдөл татах алдаа ихтэй хэв маягийг халж, `queryOptions()` болон `useSuspenseQuery` ашиглан бүрэн төрлийн аюулгүй (type-safe) архитектур бүрдүүлдэг. Мөн TanStack Router болон TanStack Start экосистемтэй хосолсноор SPA болон SSR full-stack аппликейшны өгөгдлийн урсгалыг нэгдсэн байдлаар удирдах боломжийг олгоно.

## Дэлгэрэнгүй

### Үндсэн дүрмүүд (Core Rules of Thumb)
- TanStack Query боломжтой үед өгөгдөл татахын тулд `useEffect` хэзээ ч бүү ашигла.
- Query-ийн өгөгдлийг дотоод React state руу хуулж бүү синхрончил (`useEffect(() => setLocalState(data), [data])` гэх мэт); оронд нь render хийх явцад өгөгдлийг шууд тооцоол (derive state during render).
- **Stale != Garbage Collected**: `staleTime` нь дэвсгэр дээр хэзээ дахин татахыг (background refetch) тодорхойлдог бол `gcTime` нь идэвхгүй өгөгдөл санах ойд хэр удаан хадгалагдахыг заана.
- Query тодорхойлолтыг (query definition) компонент болон route loader хооронд дахин ашиглахын тулд `queryOptions()` туслах функцийг заавал ашигла.

### Ахисан түвшний хэв маягууд (Advanced Query Patterns)

1. **`queryOptions()` Helper — Компонент ба Loader-т хуваалцах хэв маяг**
```typescript
import { queryOptions } from '@tanstack/react-query';

export const userQueryOptions = (userId: string) =>
  queryOptions({
    queryKey: ['users', userId],
    queryFn: () => fetchUser(userId),
    staleTime: 5 * 60 * 1000, // 5 minutes
  });

// Компонент дотор:
const { data } = useQuery(userQueryOptions(userId));

// TanStack Router loader дотор:
export const Route = createFileRoute('/users/$userId')({
  loader: ({ context: { queryClient }, params }) =>
    queryClient.ensureQueryData(userQueryOptions(params.userId)),
  component: UserPage,
});
```

2. **Custom Hook ба `useSuspenseQuery`**
React Suspense архитектурт `useQuery`-г custom hook болгон хийсвэрлэж `useSuspenseQuery` ашиглана:
```typescript
export function useUser(userId: string) {
  return useSuspenseQuery(userQueryOptions(userId));
}
```

3. **Query Key Factories (Том хэмжээний системд заавал)**
Үсгийн алдаа болон кэш хүчингүй болгох (invalidation) хүрээний алдаанаас сэргийлэхийн тулд массивт суурилсан (array-based), хатуу төрөлжүүлсэн factory бүтэц ашиглана:
```typescript
export const userKeys = {
  all: ['users'] as const,
  lists: () => [...userKeys.all, 'list'] as const,
  list: (filters: string) => [...userKeys.lists(), { filters }] as const,
  details: () => [...userKeys.all, 'detail'] as const,
  detail: (id: string) => [...userKeys.details(), id] as const,
};
```

4. **Optimistic Updates (v5 Best Practice)**
Серверийн хариу ирэхээс өмнө кэшийг урьдчилан шинэчилж хэрэглэгчид шууд хариу үйлдэл (instant feedback) үзүүлэх ба алдаа гарвал өмнөх төлөв рүү буцаана:
```typescript
const mutation = useMutation({
  mutationFn: updateTodo,
  onMutate: async (newTodo) => {
    await queryClient.cancelQueries({ queryKey: todoKeys.lists() });
    const previous = queryClient.getQueryData(todoKeys.lists());
    queryClient.setQueryData(todoKeys.lists(), (old) =>
      old?.map(t => t.id === newTodo.id ? newTodo : t)
    );
    return { previous };
  },
  onError: (err, _, context) => {
    queryClient.setQueryData(todoKeys.lists(), context?.previous);
  },
  onSettled: () => queryClient.invalidateQueries({ queryKey: todoKeys.lists() }),
});
```

5. **TanStack Router ба TanStack Start**
- **TanStack Router**: `createRootRoute`, `createRoute`, `createRouter` ашиглан бүрэн type-safe route, search params болон `loader` (`queryClient.ensureQueryData(...)`) бүхий SPA чиглүүлэлт хийнэ.
- **TanStack Start**: TanStack Router дээр server functions болон SSR-ийг нэмж full-stack аппликейшн бүтээх боломжийг олгоно.

### Чанар ба NFR шаардлагууд (Sovereign Invariants)
| Хэмжигдэхүүн | Шаардлага ба Стандарт |
| :--- | :--- |
| **Гүйцэтгэлийн NFR** | LCP < 1.8s, INP < 100ms, CLS < 0.05 |
| **UI ба Anti-Slop** | 1px тод хүрээ (crisp borders), 3 түвшний радиус (`6px`/`8px`/`12px`), `tabular-nums`, 5-төлөвт интерактив контракт, хуурамч mock ба placeholder-гүй код |
| **Шалгалтын CLI / MCP** | `vibes skill exec tanstack-query-expert <audit\|eval\|verify\|generate\|blueprint>`, `node scripts/check-anti-slop.js --strict`, `vibes verify-gate` |

## Практикт хэрэглэх нь
Дараах нөхцөлүүдэд энэ мэдлэг болон хэв маягийг шууд хэрэглэнэ:
- Хуучин `useEffect` + `useState` өгөгдөл татах кодыг TanStack Query v5 руу шилжүүлэх үед.
- Том хэмжээний аппликейшнд хатуу төрөлжүүлсэн Query Key Factory бүтэц зохион бүтээх үед.
- `useMutation` ашиглан Optimistic Update хийх эсвэл `useInfiniteQuery`-ээр Infinite Scrolling хэрэгжүүлэх үед.
- React Suspense-тэй `useSuspenseQuery` холбох, эсвэл Next.js App Router-т Server Components prefetching болон `HydrationBoundary` hydration тохируулах үед.
- TanStack Router (typed routes, route-level loaders) болон TanStack Start дээр full-stack систем хөгжүүлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Senior Frontend]]
- [[State Management Expert]]
- [[Next.js App Router Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\tanstack-query-expert\SKILL.md`
