---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/affective-computing-emotion-ai)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Affective Computing Emotion AI

## Гол санаа
**Affective Computing & Emotion AI** нь программ хангамж болон бие даасан AI агентуудад хүний харилцааны 80 хүртэлх хувийг эзэлдэг дуу хоолойн өнгө, хэлбэлзэл, хурд, зогсолт (*pause intervals*) болон нүүрний бичил хувирлыг бодит цагт мэдрэх чадвар олгодог парадигм юм. Түүхий аудио/видео урсгалыг **Russell 2D Circumplex Model (Valence–Arousal)** орон зайд тасралтгүй буулгаснаар систем хэрэглэгчийн сэтгэл зүйн төлөвт нийцүүлэн дуу хоолойн өнгө, харилцааны хэмнэл болон UI бүтцийг динамикаар өөрчилдөг.

## Дэлгэрэнгүй

### 1. Russell 2D Circumplex загвар ба `AffectVector`
Сэтгэл хөдлөлийг $[-1.0, +1.0]$ завсар дахь хоёр тасралтгүй координатаар илэрхийлнэ:
- **Valence ($V$)**: Тааламжтай байдал (сөрөг = бухимдалтай/шаналсан, эерэг = сэтгэл хангалуун/баяртай).
- **Arousal ($A$)**: Мэдрэлийн идэвхжил (бага = нойрмог/тайван, их = түгшсэн/цоглог).

| Квадрант ($V, A$) | Сэтгэл хөдлөлийн төлөв | UI ба агентын дасан зохицол (`UIAdaptationContract`) |
| :--- | :--- | :--- |
| **$A > 0.3, V < -0.1$** (`agitated`) | Бухимдсан, уурласан, сандарсан | **De-escalation**: `calm-slate` сэдэв, `compact-single` (ганц CTA кард), `animationSpringDamping: 45`, агентын яриа удаашрах (`0.85x`) |
| **$A < -0.2, V < 0.1$** (`fatigued`) | Ядарсан, төөрөлдсөн, уйдсан | **High-Contrast Focus**: `high-contrast-focus` сэдэв, томруулсан үсэг (+20%), тодорхой заавар, `speechPacingMultiplier: 0.9` |
| **$A > 0.2, V > 0.2$** (`delighted`) | Баяртай, урам зоригтой | **Rich Dynamic**: `vibrant-standard` сэдэв, `exploratory-multi` олон таб/график, `animationSpringDamping: 22`, `1.05x` хэмнэл |
| **Тэнцвэртэй бусад** (`calm`) | Тайван, төвлөрсөн | `vibrant-standard`, `balanced` нягтрал, `animationSpringDamping: 28`, `1.0x` хэмнэл |

### 2. Сэтгэл хөдлөлийн интерфейсийн гурван тулгуур хууль ба NFR
1. **Zero-STT Latency зарчим**: Сэтгэл хөдлөлийн шинжилгээ (pitch mean/variance, jitter, shimmer, `pauseRatio`, `energyRms`) заавал **түүхий аудио долгион (raw PCM waveform)** эсвэл multimodal token embedding дээр шууд ажиллах ёстой. Текст рүү хөрвүүлэх (STT) нь хоолойн чичирхийлэл, амьсгаа, хэмнэлийн мэдээллийг устгадаг.
2. **Dynamic UI De-escalation**: Хэрэглэгч стресстэй/бухимдалтай ($V < -0.3$ ба $A > 0.3$) үед UI хөдөлгүүр бүх popup, banner, чимэглэлийн анимацийг зогсоож ганц үндсэн шийдлийн кард руу хумих ёстой.
3. **Biometric Privacy Invariant**: Түүхий аудио болон нүүрний дүрсийг диск эсвэл өгөгдлийн санд хэзээ ч хадгалахгүй (`0 bytes` PII storage); зөвхөн түр санах ойд (RAM) боловсруулаад шууд устгаж, зөвхөн нэргүй `AffectVector` тоон утгыг бүртгэнэ.

### 3. Гүйцэтгэл ба Хүртээмжийн шаардлага (Guardrails & NFR)
- **Акустик боловсруулалтын саатал**: $\le 50\text{ms}$.
- **UI дасан зохицох хурд**: $\le 16\text{ms}$ (60fps); Web Vitals: `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`.
- **WCAG 2.2 AA Contrast**: Бүх төлөвийн сэдэв нь текст $\ge 4.5:1$, UI компонент $\ge 3.0:1$ тодосголтын харьцаатай байна; 1px хурц хүрээ, 3 шатлалт radius (`6px/8px/12px`), `tabular-nums` тоон формат мөрдөнө.
- **Gemini Multimodal Live интеграци**: `GoogleGenAI` WebSocket сессээр `responseModalities: ['AUDIO']` ашиглан `gemini-4-argon` (fallback: `gemini-3.8-flash`) дээр бодит цагийн просоди ба эмоциональ тохируулга хийнэ.
- **CLI / MCP**: `vibes skill exec affective-computing-emotion-ai <audit|eval|verify|generate|blueprint>` ба `vibes_skill_dispatch`, `vibes_visual_audit`, `vibes_ast_query`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Хэрэглэгчийн үйлчилгээ, теле-эрүүл мэнд, сургалт болон дуут AI агенттай (*WebRTC voice AI*) системүүдэд хэрэглэгчийн бухимдал, ядаргааг эрт илрүүлж харилцааг зөөлрүүлэх үед.
- Хэрэглэгчийн танин мэдэхүйн ачаалалд нийцүүлэн интерфэйсийн нягтрал, үсгийн хэмжээ, өнгө ба анимацийг бодит цагт хувиргадаг (*adaptive generative UI*) систем зохион бүтээхэд.
- Биометрийн мэдээлэл хадгалахгүйгээр (GDPR/privacy-by-design) мультимодаль сэтгэл хөдлөлийн телеметри дамжуулах шаардлагатай үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Voice AI Realtime Agent]]
- [[Ephemeral Generative UI Architect]]
- [[AI LLM Integration Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\affective-computing-emotion-ai\SKILL.md`
