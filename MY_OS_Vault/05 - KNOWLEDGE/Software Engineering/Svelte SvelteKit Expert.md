---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/svelte-sveltekit-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Svelte SvelteKit Expert

## Гол санаа
**Svelte 5** болон **SvelteKit 3+** нь хуучин Svelte 3/4-ийн далд реактив синтаксийг (`let`, `$:`, `<slot>`) халж, **Runes** (`$state`, `$derived`, `$effect`, `$props`, `$bindable`) болон төрөлжсөн **Snippets** системд шилжсэн server-first вэб архитектур юм. Энэ загвар нь реактив өгөгдлийн урсгалыг компонент болон `.svelte.ts` модулиудад ижилхэн нарийвчлалтай удирдахын зэрэгцээ SvelteKit-ийн `use:enhance` форм үйлдэл болон сааталгүй Promise streaming-ээр анхны HTML ачааллыг хурдасгадаг.

## Дэлгэрэнгүй

### 1. Суурилуулалт ба хувилбарын дүрэм
Шинэ төслийг заавал албан ёсны `sv` CLI-аар (хамгийн сүүлийн Svelte 5 + SvelteKit 3+ + Vite 8+ суулгана) үүсгэнэ:
```bash
npx sv create my-svelte-app
# Хуучин төслийг шинэчлэх:
npm install svelte@latest @sveltejs/kit@latest
```

### 2. Svelte 5 Runes-ийн бүрэн лавлах

| Rune | Зорилго | Svelte 4 хуучин синтакс |
|---|---|---|
| `$state(val)` | Гүн (deeply) реактив төлөвийн proxy | `let val = ...` |
| `$state.raw(val)` | Өнгөц (shallow) реактив төлөв (том, immutable өгөгдөлд) | Байхгүй |
| `$derived(expr)` | Кэшлэгдсэн реактив тооцоолол | `$: val = expr` |
| `$derived.by(() => {})` | Олон мөртэй нарийн тооцоолсон утга | `$: { ... }` |
| `$effect(() => {})` | DOM угсарсны дараах side-effect ба цэвэрлэгээ | `onMount`, `afterUpdate`, `$: { ... }` |
| `$effect.pre(() => {})` | DOM шинэчлэлтийн өмнөх эффект (ж.нь scroll байрлал) | `beforeUpdate` |
| `$props()` | Төрөлжсөн (type-safe) компонентын props задлах | `export let prop` |
| `$bindable()` | Хоёр талын (`bind:value`) холболтыг ил зөвшөөрөх | Шууд хоёр талын холболт |
| `$inspect(val)` | Dev горимд гүн төлөвийг автоматаар хянах | `$:` дотор `console.log(val)` |

### 3. Snippets ба TypeScript Generic компонент
Svelte 5 дээр `<slot>` хуучирсан бөгөөд оронд нь `Snippet` төрөл болон `{@render ...}` ашигладаг:
- Компонентын `Props` интерфэйсэд `header: Snippet`, `row: Snippet<[T]>`, `empty?: Snippet` гэж тодорхойлно.
- Хэрэглэгч талдаа `{#snippet tableRow(user: User)} ... {/snippet}` хэлбэрээр бичиж, атрибут шиг дамжуулна.

### 4. SvelteKit 3+ Server Actions, Progressive Enhancement ба Streaming
- **Streaming (`+page.server.ts`)**: Хурдан үндсэн өгөгдлийг `await` хийж буцаах ба удаан телеметрийн Promise-ийг `await` хийлгүй (`streamedMetrics: fetchLiveMetrics()`) шууд буцааснаар SSR HTML гацахгүй, UI дээр `{#await data.streamedMetrics}` блокоор үзүүлнэ.
- **Optimistic UI + `use:enhance`**: Форм илгээхэд JavaScript ажиллахгүй үед ч энгийн POST хүсэлтээр ажиллах ба JS идэвхтэй үед `use:enhance` ашиглан `pendingTasks` түр зуурын жагсаалтыг `let allTasks = $derived([...pendingTasks, ...data.tasks])` байдлаар нэгтгэж харуулна.
- **Хуваалцсан реактив класс (`.svelte.ts`)**: `SessionStore` гэх мэт класст `profile = $state<UserSessionProfile | null>(null)` болон `isAuthenticated = $derived(...)` талбар ашиглаж модулиуд хооронд реактив төлөв хуваалцана.

### 5. Хатуу дүрмүүд ба NFR (Hard Guardrails)
1. **`$props`-ийг `$effect`-ээр хуулахыг хориглох**: Props-оос төлөв ургуулах бол `$effect` биш зөвхөн `$derived` ашиглана.
2. **Svelte 5 Runes-ийн хатуу мөрдөлт**: Хуучин `export let` болон `$:` реактив мэдэгдэл бичихийг хориглоно.
3. **Тоон хэмжүүр ба UI стандарт**: Метрик, тоо баримтууд дээр `tabular-nums`, 1px тод хүрээ, 5 төлөвт интерактив гэрээ мөрдөж, LCP < 1.8s, INP < 100ms, CLS < 0.05 хангана.

## Практикт хэрэглэх нь
- Шинэ SvelteKit 3+ төсөл үүсгэх, эсвэл хуучин Svelte 3/4 кодыг Svelte 5 руу шилжүүлэхдээ `$:`, `export let`, `<slot>` бүгдийг `$derived`, `$props`, `Snippet`-ээр соль.
- Форм үйлдэл бичихдээ API endpoint тусад нь бичихийн оронд `+page.server.ts` `actions` + `use:enhance` ашиглан JS-гүй үед ч ажиллах прогрессив сайжруулалт хий.
- Хуудасны ачааллыг түгждэг удаан өгөгдлийг `load` функцэд `await` хийлгүй streaming Promise хэлбэрээр дамжуул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/State Management Expert]]
- [[05 - KNOWLEDGE/Branding & Design/SVG Animation Motion Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\svelte-sveltekit-expert\SKILL.md`
