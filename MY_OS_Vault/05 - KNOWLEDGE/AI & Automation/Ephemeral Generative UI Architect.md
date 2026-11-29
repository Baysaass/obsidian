---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ephemeral-generative-ui-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Ephemeral Generative UI Architect

## Гол санаа
**Ephemeral Generative UI** нь уламжлалт урьдчилан бэлдсэн статик загвар эсвэл энгийн текст хариу буцаадаг чатбот архитектурыг халж, тухайн агшны асуултын контекст, өгөгдлийн бүтэц болон хэрэглэгчийн танин мэдэхүйн ачаалалд тохируулан интерфэйсийг шууд урсгалаар (`streaming`) үүсгэдэг 2026 оны парадигм юм. React 19 RSC болон Vercel AI SDK ашиглан хэдхэн миллисекундэд optimistic skeleton гаргаж, амьд тоон өгөгдөл дамжуулан, хэрэглэгчийн үйлдлийг хуудас дахин ачаалахгүйгээр LLM-ийн дараагийн сэтгэлгээний эргэлт рүү буцаан дамжуулдаг хоёр чиглэлт хаалттай гогцоог бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. Ephemeral UI-ийн 4 шинж ба 5 үндсэн тулгуур (5 Pillars)
Эфемер UI нь (1) агшин зуур синтезлэгддэг (*synthesized on-the-fly*), (2) шатласан урсгалтай (*streaming & progressive*), (3) анхдагчаар түр зуурын (*transient by default* — шийдвэр гарсны дараа хураангуй audit badge болж архивлагдана), (4) хоёр чиглэлт үйлдэлтэй (*bidirectional & actionable*) байна.

```text
1. LLM Tool Call ──► 2. Optimistic Skeleton (<WidgetSkeleton />)
                            │
                            ▼
3. Progressive StreamableValue ──► 4. Fully Hydrated Interactive RSC
                                          │
                                          ▼
5. User Interaction (Click/Slider) ──► 6. Typed Server Action Feedback
                                          │
                                          ▼
                                      7. Next LLM Reasoning Turn (No Reload)
```

1. **Progressive Server-Streamed RSC**: `createStreamableUI` болон `createStreamableValue` (`ai/rsc`) ашиглан серверээс шууд skeleton илгээж, паралелаар өгөгдөл урсган (`metricStream.update` → `metricStream.done`), эцсийн интерактив RSC компонент (`ui.done`) болгоно.
2. **Client-Side Tool Invocation Dispatcher**: `useChat` + `toolInvocations` (`createDataStreamResponse`) ашиглан бүтэцлэгдсэн JSON-ийг клиент талын төрөлжсөн бүртгэл (`ToolRegistry`) болон `WidgetErrorBoundary`-аар дамжуулан аюулгүй дүрсэлнэ.
3. **Dynamic Multi-Slot Layout Orchestration**: LLM нь `LayoutManifest` (`single-card`, `split-master`, `dashboard-3col`, `timeline-feed`) үүсгэж, `headerSlot`, `primarySlot`, `secondarySlot`, `actionSlot` хэсгүүдэд олон виджетийг зэрэг урсгана.
4. **Closed-Loop Bidirectional Feedback**: Виджет доторх товч, сонголт нь төрөлжсөн React 19 Server Action өдөөж, агентын төлөвийг шинэчилнэ.
5. **Affective & Cognitive Adaptation**: Хэрэглэгчийн `AffectVector` өндөр ачаалал эсвэл бухимдал заавал олон табтай самбарыг энгийн ганц шийдвэрийн карт болгож, фонт болон товчны хэмжээг томруулан хөдөлгөөнт шилжилтийг багасгана.

### 2. Sovereign Visual Hierarchy & Anti-Slop дүрэм
| Хэмжигдэхүүн | Заавал мөрдөх гэрээ (Contract) |
| :--- | :--- |
| **Container & Border** | Level 1 гадаргуу, 1px тод хүрээ (`border-neutral-200/80 dark:border-neutral-800 rounded-xl shadow-xs`). |
| **3-Түвшний Radius** | `rounded-lg` (8px) — товч, input, badge; `rounded-xl` (12px) — карт, виджет; `rounded-2xl` (16px) — үндсэн модал/sheet. |
| **Typography** | Eyebrow `text-[11px] uppercase tracking-wider`; Metric `font-mono text-xl font-bold tabular-nums`. |
| **5-State Contract** | Интерактив элемент бүр `idle`, `hover`, `active`, `focus-visible`, `disabled`/`loading` төлөвийг дэмжинэ. |
| **Accessibility** | Динамик slot нь `role="region"`, `aria-live="polite"`, урсгалын үед `aria-busy="true"` байна. |
| **Anti-Slop хориг** | Нил ягаан-цэнхэр AI градиент, хөвөгч неон гэрэлтэлт, тэгш өнцөгт карт дээрх шаардлагагүй pill товчийг хатуу хориглоно (`rounded-full` зөвхөн avatar болон status chip-д). |

### 3. Гүйцэтгэлийн шаардлага (NFR)
- **TTFS (Time to First Skeleton Stream)**: `<= 100ms`
- **Hydration Readiness**: Бүрэн интерактив болох хугацаа `<= 450ms`
- **Web Vitals**: `LCP < 1.8s`, `INP < 100ms`, `CLS <= 0.02` (хамгийн ихдээ `0.05`)

## Практикт хэрэглэх нь
- Хэрэглэгчийн асуултад текст биш шууд интерактив самбар, суудал сонгогч, санхүүгийн үзүүлэлт эсвэл шийдвэр гаргах карт үүсгэдэг AI аппликейшн бүтээх үед.
- Next.js / React 19 RSC болон Vercel AI SDK ашиглан хоцрогдол багатай, layout shift-гүй (`CLS <= 0.02`) streaming UI угсрах үед.
- LLM tool call-ийн бүтэц алдагдахаас хамгаалсан `WidgetErrorBoundary` fallback болон хүртээмжийн (`aria-busy`, `aria-live`) стандарт нэвтрүүлэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Vercel AI SDK Expert]]
- [[Senior Frontend]]
- [[Affective Computing Emotion AI]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ephemeral-generative-ui-architect\SKILL.md`
