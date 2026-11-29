---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/speculative-multi-draft-synthesizer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Speculative Multi Draft Synthesizer

## Гол санаа
**Speculative Multi-Draft Synthesis** нь ганц AI загвараар код бичүүлэхэд үүсдэг танин мэдэхүйн сохор цэгүүдийг даван туулахын тулд **ялгаатай загварын бүлүүдийг (heterogeneous drafting agents) зэрэгцүүлэн ажиллуулж**, гарсан хувилбаруудыг **Abstract Syntax Tree (AST)** зангилааны түвшинд задлан шинжилж нэгтгэдэг архитектур юм. Ингэснээр нэг загварын алгоритмын хурд, нөгөө загварын төрлийн хатуу баталгаа, гурав дахь загварын алдаа барих хамгаалалтыг **Frontier Arbiter**-аар дамжуулан нэг төгс шийдэл болгон нийлүүлдэг.

## Дэлгэрэнгүй

### 1. Зэрэгцээ ноорогчдын мэргэшсэн үүрэг (Heterogeneous Prompt Specialization)
Ижил загварыг давхардуулан дуудахыг хатуу хориглодог; харин дор хаяж хоёр өөр загварын бүлд ялгаатай үүрэг онооно:
- **Drafter Alpha (Algorithmic Minimizer — `Grok 4.7 High Fast` / `Composer 2.5 Fast`)**: Big-O хугацааны нарийвчлал, санах ойн хуваарилалтгүй (zero-allocation) хурдан замд төвлөрнө.
- **Drafter Beta (Type & Invariant Maximizer — `Claude Sonnet 5.5 High` / `Claude Opus 5.5 Medium`)**: `any`-гүй branded types, tagged unions, болон хатуу хөрвүүлэгчийн инвариантуудыг бүтээнэ.
- **Drafter Gamma (Error & Telemetry Sentinel — `Gemini 4 Argon Medium` / `GPT-5.6 Sol Medium`)**: Retry budget, тусгай домен алдааны шатлал, rate limiting болон бүтэцлэгдсэн телеметрийг хариуцна.
- **Drafter Delta (Generative UI Explorer — `Muse Wonder High`)**: Хариу үйлдэлтэй layout болон микро-анимейшн бүтээнэ.

### 2. AST задлал ба Тоон үнэлгээний томьёо
**Frontier Arbiter** нь текстийг шууд залгах бус, нэр дэвшигч бүрийг AST-ийн 4 хэсэгт хувааж үнэлнэ:
1. **Slice T (Type Schema)**: Интерфэйс, branded types, Zod схем.
2. **Slice A (Algorithmic Core)**: Үндсэн давталт, хувиргалтын шугам, математик тооцоолол.
3. **Slice E (Defensive Boundary)**: Хамгаалалтын нөхцөл, оролтын шалгалт, алдаа сэргээх зам.
4. **Slice L (Resource Lifecycle)**: Цэвэрлэгээний горим, abort signal дамжуулалт, санах ойн алдагдлаас сэргийлэлт.

Нэр дэвшигчдийг нэгтгэхээс өмнө дараах томьёогоор оноо өгнө:
$$S_{\text{total}} = 0.30 \cdot S_{\text{types}} + 0.30 \cdot S_{\text{algo}} + 0.25 \cdot S_{\text{resilience}} + 0.15 \cdot S_{\text{anti-slop}}$$

### 3. Ажлын урсгал, Хатуу хязгаарлалт ба NFR
```
User Prompt/Spec ─► Parallel Promise.allSettled (Alpha, Beta, Gamma)
                 ─► AST Slicing & Metric Scoring
                 ─► Frontier Arbiter (AST Node Reconciliation)
                 ─► Ephemeral WASM / Node Sandbox Verification
                 ─► Synthesized Gold Artifact
```
- **Хязгаарлагдмал зэрэгцүүлэлт**: $N \in [2, 4]$ нооргийг `Promise.allSettled`-аар 15 секундийн хатуу timeout дотор (эсвэл дамжуулсан `timeoutMs` дотор) гүйцэтгэнэ.
- **Арбитрийн хоцрогдол**: AST задлал, оноо тооцоолол, нэгтгэл нь нийт $< 3.5\text{ s}$ дотор багтах бөгөөд эхний оролдлогоор 0 синтаксийн алдаатай хөрвүүлэгдэнэ.
- **Тусгаарлагдсан шалгалт**: Нийлүүлсэн код дискэнд бичигдэхээс өмнө заавал `ephemeral-wasm-sandbox-executor` эсвэл Node sandbox дотор амжилттай ажиллах ёстой.
- **Бэлэн байдлын нөөц (Availability Fallback)**: `Gemini 4` бүлийн загвар олдохгүй бол `Gemini 3.8 Flash`, `Claude Opus 5.5` олдохгүй бол `Claude Opus 4.6` руу автоматаар шилжинэ.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Өндөр ач холбогдолтой алгоритм, төрлийн хатуу баталгаа болон алдаа даах чадварыг зэрэг шаарддаг нарийн төвөгтэй модуль бичих үед.
- **Код дахь хэрэгжүүлэлт**: `MultiDraftDispatcher.dispatchParallelDrafts()` ашиглан зэрэгцээ хувилбар цуглуулж, `AstArbiter.reconcileDrafts()` (`generateObject` + `SynthesisSchema`) функцээр хамгийн сайн AST хэсгүүдийг сонгон нэгтгэнэ.
- **Интеграци**: `living-codebase-ast-graph`, `ephemeral-wasm-sandbox-executor`, `formal-spec-z3-verifier`, болон `anti-slop` чадваруудтай хамтран эцсийн кодыг баталгаажуулна. CLI: `vibes skill exec speculative-multi-draft-synthesizer <audit|eval|verify|generate|blueprint>`.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Multi-Agent Orchestration]]
- [[Spec Driven Development Expert]]
- [[Living Codebase AST Graph]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\speculative-multi-draft-synthesizer\SKILL.md`
