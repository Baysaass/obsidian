---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/vue-frontend-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Vue Frontend Expert

## Гол санаа
**Vue Frontend Expert** нь **Vue 3.5+** (Composition API, `<script setup>`) болон **Nuxt 4+** (SSR/SSG, Nitro server routes) ашиглан өндөр реактив, төрөлжсөн (type-safe), өргөтгөх боломжтой вэб аппликейшн хөгжүүлэх үйлдвэрлэлийн стандарт (production-grade) аргачлал юм. Энэхүү мэдлэг нь **Pinia** төлөвийн удирдлага, **VueUse** composable сан, **Tailwind CSS v4** болон hydration алдаанаас сэргийлэх хатуу инвариантуудыг нэгтгэж, хуучирсан Options API болон Vuex-ийг орлодог. Ингэснээр код цэвэр, баталгаатай type inference-тэй болж, Nuxt 4+ SSR гүйцэтгэлийн Core Web Vitals (LCP, INP, CLS) шаардлагыг тогтвортой хангадаг.

## Дэлгэрэнгүй

### 1. Хувилбарын стандарт ба төсөл үүсгэх (Mandatory Scaffolding Protocol)
Шинэ төслийг заавал хамгийн сүүлийн тогтвортой хувилбараар эхлүүлнэ (Nuxt 3 нь EOL тул үргэлж `app/` бүтэцтэй **Nuxt 4+** ашиглана):
```bash
# Nuxt 4+ (latest)
npx nuxi@latest init my-nuxt-app
# Vue 3.5+ + Vite 8+ (latest)
npm create vue@latest my-vue-app
```

### 2. Vue 3.5+ Composition API ба `<script setup>` үндсэн загвар
- Options API-ийн оронд `<script setup lang="ts">`-ийг анхдагчаар ашиглах (илүү сайн TypeScript inference, бага boilerplate, өндөр гүйцэтгэл).
- **Reactive Props Destructure (Vue 3.5+)**: `toRefs` шаардлагагүйгээр `const { label, value, threshold = 100 } = defineProps<Props>()` хэлбэрээр шууд задалж реактив чанарыг хадгална.
- **`defineModel<T>()` (Vue 3.4+)**: Хоёр чиглэлт `v-model` холболтыг цэвэр макрогоор тодорхойлно (`const isActive = defineModel<boolean>('active', { default: false })`).
- **`useTemplateRef<T>()` (Vue 3.5+)**: DOM элементийн reference-ийг type-safe байдлаар авна (`useTemplateRef<HTMLDivElement>('container')`).
- **`onWatcherCleanup()` (Vue 3.5+)**: `watch` доторх SSE/EventSource, таймер зэрэг нөөцийг дараагийн гүйлт эсвэл component unmount болохоос өмнө автоматаар цэвэрлэнэ.

```typescript
// composables/useEventFeed.ts
import { ref, watch, onWatcherCleanup, type Ref } from 'vue';

export function useEventFeed(streamUrl: Ref<string>) {
  const events = ref<string[]>([]);
  const isConnected = ref(false);

  watch(streamUrl, (newUrl) => {
    const sse = new EventSource(newUrl);
    isConnected.value = true;
    sse.onmessage = (event) => {
      events.value = [event.data, ...events.value.slice(0, 49)];
    };
    sse.onerror = () => { isConnected.value = false; };
    onWatcherCleanup(() => {
      sse.close();
      isConnected.value = false;
    });
  }, { immediate: true });

  return { events, isConnected };
}
```

### 3. Төлөв удирдлага ба Composable экосистем
- **Pinia (Setup Store)**: Vuex ашиглахгүй; `defineStore('name', () => { ... })` хэлбэрээр `ref`, `computed`, function буцаана.
- **VueUse**: `useWindowSize`, `onClickOutside`, `useStorage` зэрэг түгээмэл логикийг дахин бичихгүйгээр [VueUse](https://vueuse.org/)-аас ашиглана.
- **`ref` vs `reactive` & `computed` vs `watch`**: Энгийн утгад `ref` (эргэлзээтэй үед ч `ref`), гүн бүтэцтэй объектод `reactive`; төлөвөөс уламжлах утгад `watch` биш `computed`, харин API дуудлага, DOM өөрчлөлт зэрэг side-effect-д `watch` ашиглана.

### 4. Nuxt 4+ SSR ба Nitro Server API
- **Data Fetching**: Hydration mismatch-аас сэргийлж `useAsyncData` эсвэл `useFetch` ашиглана.
- **Nitro API Routes**: `server/api/` дотор `defineEventHandler` + `zod` schema validation (`getQuery`, `createError`) ашиглаж төрөлжсөн backend endpoint бичнэ.

```typescript
// Hydration-safe SSR fetch with deterministic key
const { data, status, error, refresh } = await useAsyncData<ClusterMetricsResponse>(
  `metrics-${clusterId.value}`,
  () => $fetch('/api/metrics', { query: { clusterId: clusterId.value } }),
  { watch: [clusterId], lazy: false }
);
```

### 5. Хатуу хязгаарлалт ба NFR гэрээ (Hard Guardrails & Invariants)
| Ангилал | Заавал мөрдөх дүрэм / Стандарт |
| :--- | :--- |
| **Props Immutability** | `<script setup>` дотор props-ийг шууд өөрчлөх (`props.foo = bar`) хориотой; `defineModel()` эсвэл `defineEmits()` ашиглана. |
| **SSR Hydration Keying** | Nuxt 4+ дээр `useAsyncData` бүрийн эхний аргумент нь заавал детерминистик, давтагдашгүй кэш түлхүүр (cache key string) байна. |
| **Tabular Numerals** | Тоолуур, timestamp, хоцрогдол (latency), үнийн бүх үзүүлэлтэд CSS `tabular-nums` заавал ашиглана. |
| **UI & Anti-Slop** | 5-state interactive contract, 1px crisp borders, 3 шатлалт radius (`6px`/`8px`/`12px`), placeholder/stub кодгүй 100% бүрэн хэрэгжүүлэлт. |
| **Core Web Vitals NFR** | `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`. |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Шинэ Vue 3.5+ эсвэл Nuxt 4+ төсөл эхлүүлэх, `<script setup>` ба Composition API руу код шинэчлэх (refactor), Pinia дээр глобал төлөв зохион байгуулах, Vue Router эсвэл Nuxt file-based routing болон SSR/SSG хэрэгжүүлэх үед.
- **Хэрэгжүүлэх зөвлөмж**:
  1. Компонентын интерфейсийг `defineProps<T>()`, `defineModel<T>()`, `defineEmits<T>()`-ээр эхнээс нь хатуу төрөлжүүлэх.
  2. Nuxt хуудаснуудад API өгөгдлийг `server/api/` Nitro route-аар Zod validation-тай гаргаж, клиент талд тогтвортой түлхүүртэй `useAsyncData`-аар татах.
  3. Бодит хөтөч дээр visual audit хийж (`vibes visual-audit`, `vibes verify-gate`), тоон үзүүлэлтүүдэд `tabular-nums` болон төлөвийн шилжилтүүд (`pending`, `error`, `data`) бүрэн ажиллаж байгааг шалгах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Senior Frontend]]
- [[Tailwind Expert]]
- [[Design System Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\vue-frontend-expert\SKILL.md`
