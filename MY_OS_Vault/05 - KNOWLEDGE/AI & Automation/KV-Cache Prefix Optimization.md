---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/kv-cache-prefix-optimizer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# KV-Cache Prefix Optimization

## Гол санаа
Орчин үеийн том хэлний загварууд (Gemini 4 Argon/Pro, Claude 5.5/5.1, GPT-5.6 Sol, Grok 4.7) нь өмнөх токенуудын **KV-Cache**-ийг дахин ашиглахдаа эхлэл буюу **prefix matching** алгоритм ашигладаг тул угтвар хэсэгт ганц байт өөрчлөгдөхөд л дараагийн бүх кэш хүчингүй болдог. **Deterministic Prompt Prefix Engineering** нь системийн заавар, tool-ийн схем, төслийн бүтцийн зургийг тогтвортой (byte-identical) хэлбэрээр эхэнд нь түгжиж (`cache pin`), хувьсах өгөгдлийг төгсгөлд нь тусгаарладаг аргачлал юм. Ингэснээр 100k+ токены контекст дээр ч кэшийн онолтыг 90%–98% хүртэл өсгөж, эхний токен гарах хугацааг (TTFT) ~10 дахин хурдасган, токены зардлыг 70%–80% бууруулдаг.

## Дэлгэрэнгүй

### 1. Өндөр кэштэй промптын бүтэц (Anatomy of a High-Cache Prompt)
Загвар нь эхний токеноос эхлэн яг таарсан хэсгийг кэшээс уншдаг тул промптыг статик болон динамик хоёр бүсэд хатуу зааглах ёстой:

```text
[STATIC PREFIX: CACHE PINNED (90%+ HIT RATE)]
  ├── System Directives & Behavioral Guardrails (Өөрчлөгдөхгүй)
  ├── Skill Ecosystem Registry (Цагаан толгойн дарааллаар)
  ├── Tool Definitions (Түлхүүр ба параметрүүд эрэмбэлэгдсэн)
  └── Workspace Schema & Architecture Map (Сессийн туршид тогтвортой)
------------------------ [CACHE BOUNDARY PIN] ------------------------
[DYNAMIC SUFFIX: VOLATILE PER TURN]
  ├── Ephemeral Turn Timestamp & User Message (Тухайн ээлжийн мессеж)
  └── Real-Time Tool Execution Results (Бодит цагийн үр дүн)
```

### 2. Детерминистик сериалчлал ба кэш түгжих загвар (TypeScript)
JSON объектын түлхүүрийн дараалал болон `Object.values(tools)`-ээс гарах дараалал өөрчлөгдөхөөс сэргийлж каноник эрэмбэлэлт (`canonical JSON serialization`) ба `cache_control: { type: 'ephemeral' }` тэмдэглэгээг ашиглана:

```typescript
export function serializeCanonicalJson(obj: unknown): string {
  if (obj === null || typeof obj !== 'object') {
    return JSON.stringify(obj);
  }
  if (Array.isArray(obj)) {
    return `[${obj.map((item) => serializeCanonicalJson(item)).join(',')}]`;
  }
  const sortedKeys = Object.keys(obj as Record<string, unknown>).sort();
  const entries = sortedKeys.map(
    (key) => `${JSON.stringify(key)}:${serializeCanonicalJson((obj as Record<string, unknown>)[key])}`
  );
  return `{${entries.join(',')}}`;
}

export function sortToolsCanonically(tools: ToolDefinition[]): ToolDefinition[] {
  return [...tools].sort((a, b) => a.name.localeCompare(b.name));
}
```

Fallback буюу загвар шилжих үед (`Gemini 4 Argon/Pro` ↔ `Gemini 3.8 Flash`, `Claude Opus 5.5` ↔ `Claude Opus 4.6`) ижил угтварын бүтэц болон FNV-1a хэшээр (`computePrefixDescriptor`) угтварын тогтвортой байдлыг хянаж кэшийг шууд дахин дулаацуулах (**prefix portability**) боломжтой.

### 3. Гүйцэтгэл ба зардлын зорилтот хэмжүүрүүд (NFR Targets)

| Хэмжүүр | Оновчлоогүй суурь (Baseline) | KV-Cache оновчилсон зорилт | Сайжруулалт |
| :--- | :--- | :--- | :--- |
| **Cache Hit Ratio** | 0% – 20% | **90% – 98%** (NFR: $\ge 90\%$) | **4.5x – 5x өндөр** |
| **Time-to-First-Token (TTFT)** | 3,200ms – 5,500ms | **250ms – 450ms** (NFR: $< 500\text{ms}$) | **~10x хурдан** |
| **Prompt Token Cost** | 100% бүтэн үнэ | **20% – 25% хөнгөлөлттэй** ($\ge 70\%$ хэмнэлт) | **75% – 80% хямд** |

### 4. Зайлсхийх алдаанууд ба шилдэг туршлага (Anti-Patterns & Best Practices)

| Алдаатай загвар (Anti-Pattern) | Үр дагавар | Инженерийн шийдэл |
| :--- | :--- | :--- |
| System prompt дотор огноо/цаг (`timestamp`) эсвэл санамсаргүй session ID оруулах | Хэрэглэгч бүрийн сесс дээр 100% cache bust болох | Цаг ба ID-г аппын header эсвэл сүүлийн user мессеж рүү шилжүүлэх |
| `Object.values(tools)` ашиглан санамсаргүй дарааллаар tool дамжуулах | JSON string өөрчлөгдөж KV-cache эвдрэх | Tool-ийн нэр болон JSON Schema түлхүүрийг цагаан толгойн дарааллаар эрэмбэлэх |
| Ярианы дундуур системийн зааврын үгсийг өөрчлөх | 100k+ токены контекстийг бүтэн үнээр дахин унших | Статик промптын загварыг хувилбартай (versioned), хувиршгүй байлгах |

- **Телеметрийн хяналт**: `usage.prompt_tokens_details.cached_tokens` утгыг бүртгэж, санамсаргүй cache invalidation гарсан эсэхийг шууд илрүүлэх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** 100k-аас дээш токен бүхий том контексттэй AI агент ажиллуулах үед, олон ээлжийн (multi-turn) код бичих давталт дээр TTFT удааширсан үед, эсвэл Anthropic `cache_control: { type: 'ephemeral' }` болон Gemini explicit context caching тохируулах шаардлагатай үед ашиглана.
- **Хэрэгжүүлэх дараалал:** Системийн заавар, эрэмбэлэгдсэн tool тодорхойлолт, кодын бүтцийн зураглалыг дээд хэсэгт нэгтгэн `cache_control` тэмдэглэгээ тавьж, зөвхөн тухайн ээлжийн цаг хугацаа, хэрэглэгчийн оролт, tool-ийн хариуг төгсгөлд нь залгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Context Window Engineering]]
- [[LLM FinOps & Model Routing]]
- [[Prompt Engineering]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\kv-cache-prefix-optimizer\SKILL.md`
