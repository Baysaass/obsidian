---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ai-safety-governance-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# AI Safety Governance Expert

## Гол санаа
AI Safety Governance Expert нь AI системийг аюулгүй, найдвартай, хууль эрх зүйн шаардлагад нийцүүлэн ажиллуулах давхар хамгаалалт болон засаглалын (governance) архитектур юм. Үүнд Constitutional AI болон **NeMo Guardrails / Llama Guard 3** ашигласан ажиллах үеийн шүүлтүүр, NLI-д суурилсан хуурамч мэдээлэл (hallucination) илрүүлэлт, **Fairlearn** шударга байдлын аудит, **EU AI Act / GDPR Art. 22 / NIST AI RMF** эрсдэлийн ангилал, мөн **C2PA + Ed25519** криптограф гарын үсэг багтдаг. Зөвхөн загварын дотоод сургалтад найдах нь хангалтгүй тул оролт, гаралт болон шийдвэр гаргалтын шат бүрд баталгаатай хяналтын хаалт тавих нь эрсдэлээс сэргийлэх үндэс болдог.

## Дэлгэрэнгүй

### 1. Constitutional AI & NeMo Guardrails
Бүх AI үйлдэлд үүсгэхийн өмнөх (pre-generation), дараах (post-generation) болон хайлтын (retrieval) цэгүүдэд бүтэцлэгдсэн бодлого суулгана. Colang 2.0 урсгалаар харилцааны төлөвийг удирдаж, зөрчил илэрвэл шууд зогсооно (`check_jailbreak`, `check_topic_restriction`, `check_hallucination`, `check_toxicity`).

### 2. Давхар хамгаалалтын архитектур (5-Layer Runtime Defense)
1. **System Prompt**: Үндсэн хязгаар ба зан төлөвийн дүрэм тогтоох.
2. **Input Filter**: `LlamaGuard.checkPrompt(prompt)` ашиглан prompt injection, jailbreak, хориотой сэдвийг илрүүлж хаах.
3. **Model Generation**: Үндсэн LLM хариу үүсгэх.
4. **Output Filter**: `LlamaGuard.checkResponse` болон `PIIRedactor.redact` ашиглан хортой агуулга ба хувийн мэдээллийг (PII) нууцлах.
5. **Delivery**: Баталгаажсан аюулгүй хариуг хэрэглэгчид хүргэх.

### 3. Hallucination Detection, Bias Audit & Model Cards
- **Citation & NLI Grounding Verification**: Хариунаас баримтын өгүүлбэрүүдийг салгаж (`spacy`), `SelfCheckNLI` ашиглан эх баримттай тулгана. Guardrail-ийн хувьд `0.7` (SelfCheckNLI жишээнд `0.85`) босгоос доош оноотой өгүүлбэрийг үндэслэлгүй (hallucinated) гэж тэмдэглэнэ.
- **Automated Bias Auditing (`fairlearn`)**: Хүн ам зүйн тэгш байдал (demographic parity), тэгш боломж (equal opportunity), equalized odds-ийг хянаж, `demographic_parity_difference > 0.1` бол анхааруулга өгнө.
- **Model Cards**: *Intended Use*, *Limitations*, *Training Data*, *Performance Metrics* (MMLU, HumanEval, fairness), *Ethical Considerations* гэсэн 5 заавал байх хэсгийг автоматаар бүрдүүлнэ.

### 4. Зохицуулалтын ангилал (EU AI Act, NIST AI RMF, GDPR Art. 22, SOC2)

| Эрсдэлийн түвшин (EU AI Act) | Жишээ систем ба Зорилго | Шаардлага ба Хаалт |
| :--- | :--- | :--- |
| `UNACCEPTABLE_RISK` | `social_scoring`, `subliminal_manipulation` | Бүрэн хориглоно — загвар дуудахаас өмнө алдаа шиднэ |
| `HIGH_RISK` | `employment`, `education`, `credit_scoring`, биометр, аюулгүй байдал | **GDPR Art. 22 HITL**: Заавал баталгаажсан `humanReviewerSignOffId` шаардана |
| `LIMITED_RISK` | `chatbot`, `deepfake`, `emotion_recognition` | Ил тод байдлын мэдэгдэл (clear disclosures) шаардлагатай |
| `MINIMAL_RISK` | Ерөнхий бага эрсдэлт хэрэглээ | Стандарт хяналт |

- **NIST AI RMF**: *Govern, Map, Measure, Manage* чиг үүргийг хэрэгжүүлнэ.

### 5. Криптограф эх сурвалжийн баталгаажуулалт (C2PA Provenance & Ed25519)
Синтетик медиа болон өндөр нөлөө бүхий AI гаралт бүрд `SHA-256` (`promptDigestSha256`, `outputDigestSha256`) болон `Ed25519` тоон гарын үсэг бүхий **C2PA provenance manifest** хавсаргаж, текстийн хувьд үл үзэгдэх watermarking (жишээ нь SynthID) болон ил мэдэгдэл ашиглана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: AI бүтээгдэхүүнийг production-д гаргахын өмнө, ялангуяа PII мэдээлэл боловсруулах, RAG үнэн зөв байдал баталгаажуулах, зээл/ажилд авах/боловсрол зэрэг EU AI Act-ийн `HIGH_RISK` шийдвэр гаргах, эсвэл синтетик медиа үүсгэхэд.
- **Хэрэгжүүлэх дараалал**: Оролт/гаралтын `LlamaGuard` / NeMo Guardrails давхарга болон PII redactor холбоно; `classify_eu_ai_act_risk` логикоор хориотой кэйсийг хааж, `HIGH_RISK` урсгалд хүний баталгаажуулалт (`humanReviewerSignOffId`) заавал шаардана; эцэст нь Fairlearn аудит болон Ed25519 C2PA гарын үсгийг идэвхжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[AI Prompt Engineering Expert]]
- [[AI Media Generation Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ai-safety-governance-expert\SKILL.md`
