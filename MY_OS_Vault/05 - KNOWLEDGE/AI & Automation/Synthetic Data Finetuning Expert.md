---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/synthetic-data-finetuning-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Synthetic Data Finetuning Expert

## Гол санаа
Томоохон frontier загваруудын API зардал болон хоцрогдол (latency) өндөрссөн үед тусгай домэйнд зориулсан авсаархан жижиг хэлний загвар (**SLM**, 1B–8B параметр) сургаж локал эсвэл edge орчинд ажиллуулах нь өндөр үр ашигтай шийдэл болдог. **Synthetic Data Finetuning Expert** нь анхдагч баримт бичиг, кодоос синтетик сургалтын өгөгдөл үүсгэх, LLM-as-a-judge болон давхцал арилгах шүүлтүүрээр цэвэрлэх, **Unsloth** ба Hugging Face TRL ашиглан 4-bit **QLoRA** / **DPO** сургалт хийх, улмаар **GGUF** формат руу хөрвүүлэн Ollama/`llama.cpp`-ээр бага хоцрогдолтой ажиллуулах үйлдвэрлэлийн бүрэн мөчлөгийг тодорхойлдог.

## Дэлгэрэнгүй

### 1. Синтетик өгөгдөл ба Fine-Tuning мөчлөг (4 үе шат)
```text
1. SEED EXTRACTION & SYNTHESIS: [Raw Docs / Codebase] -> [Frontier LLM / Distilabel] -> Raw Instruction Pairs (10k+)
2. QUALITY FILTERING: Raw Pairs -> [LLM-as-a-Judge Rubric Scorer / MinHash Deduplication] -> Curated Gold Dataset (2k-5k)
3. 4-BIT QLORA FINE-TUNING: Base Model (e.g. Qwen 2.5-Coder, Llama 3.3, Mistral) + LoRA Adapters -> SFT / DPO Loop (Unsloth)
4. QUANTIZATION & LOCAL DEPLOYMENT: Merged 16-bit Weights -> [llama.cpp GGUF Export (q4_k_m, q8_0)] -> Local Ollama (<50ms latency)
```

### 2. Зайлшгүй мөрдөх хязгаарлалт ба чанарын шаардлага (Hard Guardrails & NFRs)
- **Mandatory Quality Filtering & De-duplication:** Түүхий синтетик өгөгдлийг шууд сургалтад оруулах хориотой. Заавал автомат LLM-as-a-judge үнэлгээ (rubric score ≥ 4/5), MinHash давхардал арилгалт болон уртын цэвэрлэгээ хийнэ.
- **Test Set Contamination Barrier:** Холдаут (holdout) үнэлгээний өгөгдөл рүү мэдээлэл алдагдах (data leakage) болон benchmark цээжлэхээс сэргийлж n-gram болон вектор төстэй байдлын (vector similarity) шалгалт заавал гүйцэтгэнэ.
- **Memory-Bounded 4-Bit QLoRA Invariant:** ≤ 24GB хэрэглэгчийн VRAM дээр OOM алдаа гаргахгүйн тулд `load_in_4bit=True`, `torch.bfloat16`, gradient checkpointing тохиргоог заавал ашиглана.
- **Deterministic Seed & Digest Verification:** Сургалт бүрд `random_state=3407` түгжиж, экспорт хийсэн GGUF жинг SHA-256 digest-ээр баталгаажуулсны дараа model registry-д байршуулна.
- **NFR гэрээ:**
  - *Curated Dataset Yield:* Түүхий синтетик багцаас ≥ 35% өндөр дохиотой жишээг хадгалж, hallucination-ийг 100% шүүнэ.
  - *Edge Inference SLA:* Экспортлогдсон `q4_k_m` GGUF загвар стандарт Apple Silicon эсвэл RTX 4090 дээр ≥ 40 tokens/sec хурдтай ажиллах ёстой.

### 3. Практик кодын загвар (Synthesis & GGUF Export)
- **Бүтэцлэгдсэн синтетик жишээ үүсгэх (Pydantic + Fallback Invariant):**
```python
class SyntheticInstructionPair(BaseModel):
    user_instruction: str = Field(description="Realistic developer query")
    input_context: str = Field(description="Code snippet or API contract")
    ground_truth_response: str = Field(description="Flawless, production-grade output")
    quality_score: int = Field(ge=1, le=5, description="Self-evaluated quality score")
# Availability Fallback: FRONTIER_MODEL_AVAILABLE == "true" үед gemini-4-argon, үгүй бол gemini-3.8-flash
```
- **GGUF руу экспорт хийх ба Ollama `Modelfile`:**
```python
model.save_pretrained_gguf("custom-domain-coder", tokenizer, quantization_method="q4_k_m")
# Modelfile:
# FROM ./custom-domain-coder-q4_k_m.gguf
# PARAMETER temperature 0.2
# SYSTEM You are an expert domain coder.
```

### 4. Оркестраци, CLI ба Token хэмнэлт
- **Холбогдох ур чадварууд:** `local-slm-edge-ai-expert`, `llm-finops-router`, `adaptive-model-cascade`, `ai-prompt-engineering-expert`, `structured-output-contracts`, `python-programming-expert`, `data-pipeline-etl-expert`.
- **CLI / MCP:** `vibes skill exec synthetic-data-finetuning-expert <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.
- **Model Cascade & Fallback:** `Gemini 4` (`Carbon/Hydrogen/Neon/Argon/Pro`) боломжгүй үед `Gemini 3.8 Flash` руу, `Claude Opus 5.5` бол `Claude Opus 4.6` руу алдаагүй шилжинэ.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:**
  - Төслийн код, API баримт бичгээс тусгай домэйний синтетик өгөгдөл (SFT/DPO) бэлтгэх үед.
  - Нээлттэй жинтэй загвар (Llama 3.3, Qwen 2.5, Mistral)-ыг 4-bit QLoRA ашиглан тодорхой даалгаварт нарийвчлан сургах үед.
  - Загварын хариултын хэв маягийг **DPO** (Direct Preference Optimization)-оор нийцүүлж, локал Ollama/`llama.cpp` дээр `q4_k_m` эсвэл `q8_0` GGUF хэлбэрээр байршуулах үед.
- **Хэрэглээний зөвлөмж:** Сургалт эхлүүлэхийн өмнө үнэлгээний багцтай давхцал (contamination) байгаа эсэхийг заавал шалгаж, чанарын оноо ≥ 4/5 жишээг л үлдээснээр цөөн (2k–5k) атлаа өндөр чанартай датасетээр илүү сайн SLM гаргаж авна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Swarm Progress Monitoring]]
- [[Swarm Activity Narration]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\synthetic-data-finetuning-expert\SKILL.md`
