---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/solidjs-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# SolidJS Expert

## Гол санаа
SolidJS 2+ болон SolidStart нь Virtual DOM (VDOM)-ийн diffing ачаалалгүйгээр нарийн ширхэгтэй реактив шинэчлэлт (fine-grained reactivity) хийдэг веб фреймворк бөгөөд signal өөрчлөгдөхөд зөвхөн холбогдох DOM зангилааг шууд шинэчилдэг. React-аас ялгаатай нь SolidJS-ийн компонент функц зөвхөн ганц удаа (setup хэлбэрээр) ажилладаг тул `props`-ийг destructuring хийхгүй байх, реактив урсгалд зориулсан тусгай хяналтын компонент (`<Show>`, `<For>`, `<Index>`, `<Switch>`) ашиглах, мөн SolidStart-ийн серверийн хил хязгаарыг (`'use server'`) хатуу сахих нь реактив чанар болон гүйцэтгэлийг ($<2\text{ ms}$ DOM update, $<15\text{ KB}$ gzipped runtime, $60\text{ fps}$) баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Төсөл эхлүүлэх ба Үндсэн примитивүүд
- **Албан ёсны `@latest` суулгалт:**
```bash
npm init solid@latest my-solid-app
# Эсвэл шууд багц суулгах:
npm install solid-js@latest @solidjs/start@latest
```
- **Реактив примитивүүд:** `createSignal` (атомын утга), `createMemo` (тооцоолсон утга), `createEffect` (гаж нөлөө), `createStore` / `produce` (гүн бүтэцтэй state мод), `createResource` (асинхрон өгөгдөл).

### 2. Хатуу дүрмүүд ба Инвариантууд (Hard Guardrails)
1. **Components Run Exactly Once (Компонент ганц л удаа ажиллана):** Компонент функц нь render бус setup функц юм. Функцийн үндсэн биед шууд state өөрчлөх side-effect, timer, subscription бичихийг хориглоно; бүгдийг `createEffect`, `onMount`, эсвэл event handler дотор байрлуулна.
2. **No Props Destructuring Invariant (`props`-ийг задалж болохгүй):** `const { count } = props` гэх мэтээр destructuring хийх нь реактив getter proxy-г устгадаг. Заавал `props.count` гэж хандах, эсвэл `mergeProps(defaultProps, props)` ба `splitProps(props, ['keys'])` ашиглана.
3. **Dedicated Control Flow Primitives:** DOM node дахин ашиглах оновчлолыг алдахгүйн тулд JavaScript-ийн `items.map(...)` эсвэл гурвалсан оператор (ternary)-ийн оронд `<For>`, `<Index>`, `<Show>`, `<Switch>` ашиглана.
4. **SolidStart Server Boundary Invariant:** Өгөгдлийн сан, нууц түлхүүр (secrets), хувийн орчны хувьсагчид хандах функцүүд заавал `'use server'` директивтэй эсвэл `*.server.ts` файлд байх ёстой.

### 3. Реактив Props хадгалах ба SolidStart Server Action загвар
```tsx
// Props-ийн реактив чанарыг алдахгүйгээр default утга болон attribute салгах
import { mergeProps, splitProps } from 'solid-js';

export function UserCard(rawProps: { name: string; role?: string; class?: string }) {
  const props = mergeProps({ role: 'Member' }, rawProps);
  const [local, others] = splitProps(props, ['class']);

  return (
    <div class={`rounded-lg border p-4 ${local.class || ''}`} {...others}>
      <h3 class="font-bold">{props.name}</h3>
      <p class="text-sm text-slate-500">{props.role}</p>
    </div>
  );
}
```

```tsx
// SolidStart Server Action + createStore + <For> + tabular-nums
import { For } from 'solid-js';
import { createStore, produce } from 'solid-js/store';
import { action, json } from '@solidjs/router';

export const updateCartServerAction = action(async (formData: FormData) => {
  'use server';
  const itemId = formData.get('itemId') as string;
  const quantity = parseInt(formData.get('quantity') as string, 10);
  return json({ success: true, itemId, quantity });
});
```

### 4. Стандартын шаардлага ба Экосистемийн уялдаа (NFRs & Integration)
| Үзүүлэлт | Зорилтот хязгаар / Стандарт |
| :--- | :--- |
| **DOM шинэчлэлтийн хоцрогдол** | $< 2\text{ ms}$ (Zero VDOM reconciliation overhead) |
| **Үндсэн runtime хэмжээ** | $< 15\text{ KB}$ gzipped |
| **Rendering Frame Rate** | $60\text{ fps}$ locked (high-frequency streaming үед) |
| **Core Web Vitals ба UI** | LCP $< 1.8\text{ s}$, INP $< 100\text{ ms}$, CLS $< 0.05$; 1px border, `tabular-nums`, 5-state interactive contract |
| **Шалгалтын хэрэгсэл** | `vibes skill exec solidjs-expert <audit\|eval\|verify\|generate\|blueprint>`, `vibes verify-gate`, `node scripts/check-anti-slop.js --strict` |

- **Хавсран ашиглах чадварууд:** `tailwind-expert` (Tailwind CSS v4 `@theme`), `typescript-expert`, `state-management-expert`, `performance-web-vitals`, `modern-css-native-expert`, `visual-ui-auditor`, `anti-slop`.

## Практикт хэрэглэх нь
- Virtual DOM diffing саад болж буй өндөр хурдтай, бодит цагийн веб апп (low-latency dashboard, санхүүгийн streaming терминал, edge-rendered app) хөгжүүлэхэд ашиглана.
- React-аас SolidJS руу код шилжүүлэхдээ: (1) компонент ганц удаа ажиллах дүрэм, (2) `mergeProps`/`splitProps`, (3) `<For>`/`<Show>` руу хөрвүүлэлтийг хамгийн түрүүнд шалгана.
- Бүх SolidStart серверийн үйлдэлд `'use server'` болон `*.server.ts` тусгаарлалтыг мөрдөж, UI чанарыг `tabular-nums`, 5 төлөвтэй интерактив загвар болон `anti-slop` шалгалтаар баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Tailwind Expert|Tailwind Expert]]
- [[05 - KNOWLEDGE/Software Engineering/State Management Expert|State Management Expert]]
- [[05 - KNOWLEDGE/Software Engineering/Performance Web Vitals|Performance Web Vitals]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\solidjs-expert\SKILL.md`
