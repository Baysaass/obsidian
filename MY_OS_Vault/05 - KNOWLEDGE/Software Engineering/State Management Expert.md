---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/state-management-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# State Management Expert

## Гол санаа
Орчин үеийн React болон Next.js аппликейшнд **State Management** (төлөв удирдах архитектур) нь зөвхөн сан сонгох асуудал биш, харин өгөгдлийн гарал үүслээр нь **Server State**, **URL State**, **Form State**, **UI/Local State**, **Global Client State**, болон **Cross-tab State** гэж ялгаж салгах системтэй хандлага юм. Асинхрон API өгөгдлийг клиент төлөвт хуулж хадгалахгүйгээр TanStack Query-д даатгаж, глобал клиент төлөвт **Zustand 5** эсвэл **Jotai 2** зэрэг хөнгөн, сонгомол (selective) шийдлийг ашигласнаар илүүц re-render болон Next.js SSR-ийн өгөгдөл алдагдлаас сэргийлдэг.

## Дэлгэрэнгүй

### 1. Төлөвийн ангилал ба ялгах дүрэм (State Category Separation)
Сан сонгохоос өмнө төлөвийг ангилах нь хамгийн эхний алхам бөгөөд **Server data-г клиент төлөвт хадгалахгүй** байх алтан дүрэм үйлчилнэ:

| Ангилал (Category) | Тайлбар | Санал болгох шийдэл |
|---|---|---|
| **Server State** | API, өгөгдлийн сангаас ирэх өгөгдөл | TanStack Query / SWR |
| **URL State** | Замын параметр, хайлтын шүүлтүүр | `useSearchParams`, `nuqs` |
| **Form State** | Оролтын утга, баталгаажуулалтын алдаа | React Hook Form + Zod |
| **UI/Local State** | Modal, drawer, toggle зэрэг локал UI | `useState` / `useReducer` |
| **Global Client State** | Theme, auth төлөв, сагс (cart) | Zustand / Jotai |
| **Cross-tab State** | Хөтчийн таб хоорондын синк | Zustand + `BroadcastChannel` |

### 2. Сангийн харьцуулалт ба сонголт (Library Selection Guide)

| Шалгуур | Zustand 5 | Jotai 2 | Valtio | Redux Toolkit |
|---|---|---|---|---|
| **Mental Model** | Ганц store, actions | Атомик, доороос дээш (bottom-up) | Proxy-д суурилсан, mutable | Flux, reducers |
| **Bundle хэмжээ** | ~1KB | ~3KB | ~3KB | ~15KB+ |
| **DevTools** | Redux DevTools | Jotai DevTools | Redux DevTools | Суурилагдсан |
| **Async дэмжлэг** | Гар аргаар эсвэл middleware | `atomWithQuery` | `snapshot` | `createAsyncThunk` |
| **Хамгийн тохиромжтой** | Ерөнхий глобал төлөв | Нарийн уялдаатай атомик төлөв | Энгийн mutable төлөв | Хатуу дүрэмтэй том баг |

- **Үндсэн зөвлөмж**: Анхдагч сонголтоор **Zustand**, нарийн уялдаатай (fine-grained) реактив атом шаардлагатай үед **Jotai**, харин хатуу конвенцтой том энтерпрайз багт **Redux Toolkit** ашиглана.

### 3. Zustand 5-ын гол хэв маягууд
- **Middleware гинжлэл**: `devtools` -> `persist` (`partialize`-аар зөвхөн хэрэгтэй талбарыг хадгалах) -> `subscribeWithSelector` -> `immer`.
- **Slice Pattern**: Том store-ийг `StateCreator<AppStore, [], [], AuthSlice>` хэлбэрээр салгаж, нэг `useAppStore`-д нэгтгэнэ.
- **Сонгомол захиалга (Selective Subscriptions)**: Store бүхэлдээ өөрчлөгдөхөд биш, зөвхөн `useUiStore((s) => s.theme)` эсвэл React-аас гадна `useUiStore.subscribe(...)` ашиглан re-render-ийг хязгаарлана.

### 4. Jotai 2 ба Next.js App Router SSR аюулгүй байдал
- **Атомик төлөв**: `atomWithStorage`, read-only derived `atom((get) => ...)`, мөн Suspense шаардахгүй `loadable(userAtom)` ашиглана.
- **SSR Per-Request Store (Чухал дүрэм)**: Next.js App Router дээр модуль түвшний Zustand singleton-ийг SSR үед өөрчилбөл сервер дээр хэрэглэгч хооронд төлөв холилдох (cross-request state leak) эрсдэлтэй. Тиймээс `createStore` + `React.createContext` ашиглан хүсэлт бүрд тусдаа store үүсгэж, `useShallow`-оор slice-уудыг уншина:

```tsx
const storeRef = useRef<WorkspaceFilterStoreApi | null>(null);
if (!storeRef.current) {
  storeRef.current = createWorkspaceFilterStore({ selectedTagIds: initialTagIds });
}
return useStore(store, useShallow(selector));
```

### 5. Гүйцэтгэл ба чанарын шаардлага (NFR)
- **Web Vitals**: LCP < 1.8s, INP < 100ms, CLS < 0.05.
- **UI & Anti-Slop**: Илүүц давхардсан төлөв эсвэл хэт нарийн төвөгтэй store үүсгэхээс зайлсхийх, 5 төлөвт интерактив гэрээ, `tabular-nums`, 1px тод хүрээ мөрдөнө.

## Практикт хэрэглэх нь
- Шинэ React/Next.js төсөл эхлүүлэхдээ эхлээд бүх төлөвийг дээрх 6 ангилалд хувааж, сервер өгөгдлийг клиент store-оос салга.
- Prop drilling буюу олон давхар Context API-г цэвэрлэх, эсвэл Redux-аас хөнгөн шийдэл рүү шилжих үед Zustand 5 (slices + `useShallow`) нэвтрүүл.
- Next.js App Router дээр анхны өгөгдлийг Server Component-оос дамжуулах бол модуль singleton биш `WorkspaceStoreProvider` / `createStore` контекст фабрик заавал ашигла.
- Алхамт форм, undo/redo, эсвэл таб хоорондын синк хэрэгтэй үед URL state (`nuqs`) болон `persist` / `BroadcastChannel` хослуул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Svelte SvelteKit Expert]]
- [[05 - KNOWLEDGE/Software Engineering/Supabase Security Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\state-management-expert\SKILL.md`
