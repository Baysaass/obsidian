---
type: knowledge
created: 2026-11-28
source: "Vibes-Plug Core Rules (AGENTS.md)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/productivity
---

# Vibes-Plug Swarm & Token Optimization Protocol

## Гол санаа
**Vibes-Plug Swarm & Token Optimization Protocol** нь олон агенттай AI системийг (`Swarm Mode`) загвараас үл хамааран (`LLM-agnostic`) автоматаар удирдаж, токены зардлыг эрс бууруулахын зэрэгцээ кодын чанар, аюулгүй байдал, хууль эрх зүйн бүрэн байдлыг алдагдуулахгүй байх цогц протокол юм. Энэ нь **Swarm Execution Topologies**, **6 Laws of Token Optimization**, **Non-Degradation Invariant**, **Anti-Slop 7 Pillars** болон **Legal & Privacy Trio** гэсэн таван тулгуур дээр тогтдог.

## Дэлгэрэнгүй

### 1. LLM-Agnostic Tiering ба Availability Fallback Invariant
Swarm архитектур нь даалгаврын нарийн төвөгтэй байдалд нийцүүлэн гурван түвшний загваруудыг (`High Fast / Low-Latency`, `Medium / Balanced`, `High / Extended Thinking`) ашигладаг.

**Availability Fallback Invariant**: Хэрэв frontier загвар хараахан бэлэн биш, quota/rate limit хязгаарт хүрсэн эсвэл түр ажиллахгүй бол систем зогсолт болон stub шийдэл гаргалгүйгээр шууд нөөц зам руу шилжинэ:
- **Gemini 4 Fallback** (Carbon, Hydrogen, Neon, Argon & Pro) → **`Gemini 3.8 Flash`** (1M+ context window, native context caching, sub-100ms TTFT хадгална).
- **Claude Opus 5.5 Fallback** → **`Claude Opus 4.6`** (гүнзгий архитектурын сэтгэлгээ ба домэйн дамнасан логик шалгалт хадгална).

### 2. Automatic Swarm Mode ба Swarm Execution Topologies
Олон домэйн (Frontend + Backend + DB), >2 файл дамнасан өөрчлөлт, эсвэл 2-оос дээш бие даасан алхамтай аливаа даалгаварт AI агент автоматаар **Swarm Director** горимд шилжиж, 3 үндсэн топологиор ажилладаг:

```text
1. FAN-OUT / FAN-IN (Parallel Research & Assembly)
   Director ──┬──► Subagent A (Frontend / UI)   ──┐
              ├──► Subagent B (Backend / API)    ──┼──► Synthesis & Assembly
              └──► Subagent C (DB Schema / RLS)  ──┘

2. PIPELINE SAGA (Sequential Dependent Execution)
   Discovery ──► Foundation ──► Schema/DB ──► APIs ──► Frontend ──► QA/Hardening

3. CRITIC-VALIDATOR LOOP (Zero-Tolerance Quality Gate)
   Implementer Agent ──► Artifact/Code ──► Auditor Agent (code review/fuzzing) ──► Approved
```

Мөн **Cross-Skill Context Synchronization** болон **Circuit Breakers** (>2 удаа гацсан/алдаа гарсан subagent-ийг өөр мэргэшсэн skill рүү шилжүүлэх) зарчим үйлчилдэг. Шинэ төсөл эхлэх бүрт код бичихээс өмнө `PRD.md`, `ERD.md`, `DOCUMENTATION.md` баримтууд автоматаар үүсгэгдэнэ.

### 3. Sovereign Token Optimization Protocol (6 Laws of Token Optimization)
Агентууд аливаа ур чадварын (`skill`) гүн ба нарийвчлалыг бууруулахгүйгээр токены зардлыг багасгах 6 хуулийг мөрдөнө:

1. **The Non-Degradation Invariant (Хамгийн хатуу инвариант)**: Токен хэмнэлт нь хэзээ ч гаралтын нарийвчлал, аюулгүй байдлын аудит, формал баталгаажуулалт эсвэл 3D нарийвчлалыг муутгах ёсгүй. Код нь 100% бүрэн, анхны оролдлогоор ажиллах чадвартай байх ба `// TODO`, `// ...rest of code`, хуурамч mock үлдээхийг хатуу хориглоно.
2. **Deterministic KV-Cache Prefix Pinning** (`kv-cache-prefix-optimizer`): Статик заавар, tool тодорхойлолт, skill индексийг тогтмол дарааллаар эхэнд нь байрлуулж (`byte-identical prefix`), хувьсах timestamp болон ээлжийн оролтыг сүүлд нь тавьснаар Prompt Caching (KV-Cache reuse) ашиглан зардлыг 75–90% бууруулж, TTFT-ийг 10 дахин хурдасгана.
3. **Selective Context Slicing (Fan-Out Context Pruning)**: Subagent дуудах (`invoke_subagent`) үед нийт харилцан ярианы түүхийг бүтнээр нь дамжуулахгүй; зөвхөн дэд даалгаврын зорилго, холбогдох interface type, зорилтот файлын зам болон `CONTEXT_MAP.md`-ийн шаардлагатай хэсгийг нарийвчлан (`surgically targeted slice`) дамжуулна.
4. **Adaptive Model Cascading** (`adaptive-model-cascade`): Даалгаврын нарийн төвөгтэй байдалд тохируулан Fast (AST scan, lint, rapid diff), Medium (whole-repo context, API contracts), High (архитектур, security fuzzing, цогц рефакторинг) загваруудыг динамикаар сонгоно.
5. **Ultra-Compact Session Checkpoints** (`session-memory-manager`): Урт сессүүдэд (>25 turns) төлөвийг `CHECKPOINT.md` дотор `<300` токены нягт YAML хэлбэрт шахна.
6. **High Information Density & Zero Conversational Waste**: Илүүц магтаал, оршилгүйгээр хүснэгт, typed contract, тодорхой мөрийн хязгаар (`StartLine`/`EndLine`) ашиглан контекстын бохирдлыг арилгана.

### 4. Sovereign Anti-Slop Directive (7 Pillars + Automated Verification)
AI-ийн чанаргүй гаралтыг тэглэх 7 тулгуур:
1. **Conversational Slop**: Код төвтэй харилцаа; хиймэл уучлал, зулгуйдал, илүүц урамшууллын үггүй байх.
2. **Placeholder & Truncation Slop**: `// TODO`, `// ... rest of code` эсвэл production хэсэгт хуурамч mock ашиглахыг хориглох.
3. **Speculative Over-Engineering (Hyper-YAGNI)**: Шаардлагагүй хийсвэр давхарга, илүүц factory болон DTO wrapper зохиохгүй байх.
4. **Syntax Narration**: Тайлбар нь синтакс бус, харин далд бизнес эсвэл архитектурын *яагаад* (`WHY`) гэдгийг тайлбарлах; ашиглагдаагүй кодыг бүрмөсөн устгах.
5. **Ghost Hallucinations & AI Smells**: Байхгүй импорт, зохиомол SDK метод болон алдааг чимээгүй дарах (`catch (e) {}`)-ийг хориглох.
6. **Documentation Slop**: PRD болон архитектурын баримтад маркетингийн хоосон үгс бичихгүй; бодит PostgreSQL DDL schema, JSON API contract, хэмжигдэхүүнтэй NFR төсөв тусгах.
7. **UI & Visual Sanitation**: Linear/Stripe/Apple түвшний дизайн; хэт их цэнхэр-нил ягаан градиент, бүдэг neon orb, стандарт тэгш өнцөгт товч дээрх `rounded-full` донтолт, давхарласан glassmorphism зэргээс татгалзах; 5 төлөвт интерактив гэрээ (`5-state interactive contract`), `tabular-nums`, тод 1px хүрээ болон 20-point checklist мөрдөх.
- **Автомат шалгалт (Automated Verification)**: Даалгавар дуусгахын өмнө `node scripts/check-anti-slop.js` ажиллуулж баталгаажуулах.

### 5. Mandatory Legal Trio ба Latest Frontend Invariant
- **Mandatory Legal & Privacy Trio**: Ямар ч шинэ програм (web, mobile, SaaS) үүсгэх үед дараах 3 бүрэлдэхүүнийг бүрэн ажиллагаатайгаар заавал үүсгэнэ (GDPR Art. 17, UU PDP / UU No. 27/2022, Apple App Store Guideline 5.1.1(v), Google Play Data Safety шаардлага):
  1. **Privacy Policy** (`/privacy` эсвэл `/privacy-policy`)
  2. **Terms & Conditions** (`/terms` эсвэл `/terms-and-conditions`)
  3. **User Data Deletion Flow** (`/delete-account` эсвэл `/data-deletion` — олон нийтэд нээлттэй хүсэлтийн хуудас болон backend устгах endpoint)
- **Latest Frontend Framework Invariant**: Шинэ frontend үүсгэхэд хэрэглэгчид орчин үеийн фреймворк сонгох боломж олгож, үргэлж `@latest` CLI болон хамгийн сүүлийн тогтвортой хувилбараар (Next.js 16+, Vite 8 + React 19.2+, Nuxt 4+ / Vue 3.5+, SvelteKit 3+ / Svelte 5, Astro 7+, Angular 22+, SolidJS 2+, HTMX 2.x) эхлүүлж, хуучирсан major хувилбарт түгжихийг хориглоно.

## Практикт хэрэглэх нь
- **Олон агенттай код бичих урсгалд**: Ижил төстэй олон файлыг зэрэг судлах эсвэл Frontend/Backend/DB давхаргыг тусгаарлан хөгжүүлэхэд `Fan-Out / Fan-In` эсвэл `Critic-Validator Loop` топологийг ашиглах.
- **Токен ба контекст хэмнэлтэд**: Subagent бүрт зөвхөн тухайн файлын зам, интерфэйс болон зорилтыг slice байдлаар өгч, статик промптын эхлэлийг тогтмол байлгаснаар KV-cache hit rate-ийг дээд түвшинд барих.
- **Бүтээгдэхүүн гаргалтын шатанд**: Anti-Slop 7 тулгуур болон Legal Trio хуудсуудыг (Privacy, Terms, Data Deletion) төсөл эхлэх үеэс бүрэн хэрэгжүүлснээр App Store/Play Store болон хуулийн шаардлагад шууд нийцүүлэх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Personal Productivity]]
- [[Daily Task AI Agent Swarm Architecture]]
- [[Local-First Markdown Principles]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\rules\AGENTS.md`
