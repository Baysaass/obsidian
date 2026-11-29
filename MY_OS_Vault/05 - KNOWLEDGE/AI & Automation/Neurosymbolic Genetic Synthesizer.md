---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/neurosymbolic-genetic-synthesizer)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Neurosymbolic Genetic Synthesizer

## Гол санаа
Энэхүү мэдлэг нь стандарт LLM-ийн нэг удаагийн таамаглалаар (single-pass stochastic completion) шийдэхэд гацдаг NP-hard алгоритм, математикийн таамаглал болон нарийн хуваарилалтын бодлогуудыг шийдвэрлэх **Neurosymbolic Genetic Synthesizer** архитектурыг тайлбарладаг. Уг систем нь LLM-ийг генетик мутацийн оператор болгон ашиглаж, Quality-Diversity (MAP-Elites) архив, AST кроссовер болон SMT/Z3 формаль шүүлтүүрийг тусгаарлагдсан sandbox үнэлгээтэй хослуулснаар кодын оновчлолыг үе дамжин сайжруулдаг.

## Дэлгэрэнгүй

### 1. Гурван үндсэн бүрэлдэхүүн хэсэг
1. **Quality-Diversity (MAP-Elites)**: Зөвхөн ганц скаляр оноо (fitness) хөөхийн оронд зан төлөвийн шинж чанаруудаар (жишээ нь: алгоритмын нарийвчлал ба санах ойн зарцуулалт) ангилагдсан олон элит хувилбарыг архивт хадгална.
2. **FunSearch Evolution Loop**: LLM нь зөвхөн AST хувилбар үүсгэх генетик мутацийн үүрэг гүйцэтгэж, харин тусгаарлагдсан микро-sandbox нь бодит гүйцэтгэлийг хэмжих үл эвдэгдэх үнэлгээний цэг (evaluation oracle) болно.
3. **AST Recombination & Invariant Filtering**: Эцэг нэр дэвшигчдийн оновчтой AST дэд моднуудыг нэгтгэж (crossover), SAT/SMT solver-уудаар математик нөхцөлийг зөрчсөн буруу мутацийг ажиллуулахаас өмнө шүүнэ.

### 2. Хатуу инвариантууд ба Хязгаарлалтууд (Hard Guardrails)
- **Тусгаарлагдсан эфемер Sandbox**: Бүх мутаци WebAssembly эсвэл тусгаарлагдсан дэд процесст ажиллана (`timeout` $\le 2000\text{ ms}$, `memory` $\le 256\text{ MB}$, `eval`, `process.exit`, `child_process` хориотой). Үндсэн агент дээр хэзээ ч шууд ажиллуулахгүй.
- **MAP-Elites Ортогональ Ниш**: Хүснэгтийн нүд бүр `[0, 1]` завсарт хашигдсан олон хэмжээст шинж чанараар индекслэгдэнэ. Шинэ нэр дэвшигч нь тухайн ижил ниш дотор $f_{\text{new}} > f_{\text{incumbent}}$ үед л өмнөх элитийг орлоно.
- **AST ба Formal SMT шүүлтүүр**: Кодыг ажиллуулахын өмнө AST parser болон Z3/constraint validator нь синтакс ба математикийн урьдчилсан нөхцөлийг шалгаж, буруу кодод токен үрэхээс сэргийлнэ.
- **Генетик олон янз байдал**: Архив нь дор хаяж $k \ge 5$ ялгаатай ниш элитийг хадгалж, эрт гацахаас сэргийлэн tournament selection эсвэл epsilon-greedy ($\epsilon = 0.15$) түүвэрлэлт ашиглана.

### 3. MAP-Elites Архивын загвар (TypeScript)
```typescript
export interface CandidateGenome {
  id: string;
  code: string;
  fitnessScore: number;
  cyclomaticComplexity: number;
  memoryFootprintKb: number;
}

export class MapElitesGridArchive {
  private readonly cells = new Map<string, CandidateGenome>();

  public insertCandidate(candidate: CandidateGenome): boolean {
    const nicheKey = `c${Math.min(10, Math.floor(candidate.cyclomaticComplexity / 2))}_m${Math.min(10, Math.floor(candidate.memoryFootprintKb / 64))}`;
    const incumbent = this.cells.get(nicheKey);
    if (!incumbent || candidate.fitnessScore > incumbent.fitnessScore) {
      this.cells.set(nicheKey, candidate);
      return true;
    }
    return false;
  }

  public getEliteCount(): number {
    return this.cells.size;
  }
}
```

### 4. Гүйцэтгэлийн NFR болон Токен үр ашгийн шалгуур
- **Үнэлгээний хоцрогдол**: Sandbox дахь нэг нэр дэвшигчийн үнэлгээ $\le 500\text{ ms}$.
- **Аюулгүй байдал**: $0$ sandbox escape (хязгааргүй давталт, санах ойн алдагдал, хориотой дуудалтыг $100\%$ барина).
- **Нийцэлт ба сайжруулалт**: 20 үеийн туршид анхны seed програмаас дор хаяж $15\%$ fitness өсөлт.
- **Токен ба KV-Cache**: Статик бодлогын тодорхойлолтыг cache хийж зөвхөн эцэг элитийн AST хэсгийг дамжуулна (KV-Cache Hit Rate $\ge 92\%$, subagent slice $< 350$ токен).

## Практикт хэрэглэх нь
- Энгийн CRUD бус, гүйцэтгэлийн хязгаарт тулсан алгоритм, комбинаторик оновчлол, эсвэл цаг хугацаа-санах ойн тэнцвэрийг (Pareto frontier) олон хувилбараар хайх үед ашиглана.
- Эхлээд WASM эсвэл хязгаарлагдмал sandbox (`ephemeral-wasm-sandbox-executor`) болон Z3 формаль шалгагчийг (`formal-spec-z3-verifier`) холбож аюулгүй үнэлгээний орчин бэлтгэнэ.
- Мутацийн алхам бүрд зөвхөн хамгийн өндөр оноотой ганц хувилбарыг хадгалалгүй, ялгаатай цикломатик нарийвчлал ба санах ойн ниш бүрд элитүүдийг (`k >= 5`) хадгалж олон чиглэлээс зэрэг хөгжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Ephemeral WASM Sandbox Execution]]
- [[Formal Verification with Z3 & Lean 4]]
- [[KV-Cache Prefix Optimization]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\neurosymbolic-genetic-synthesizer\SKILL.md`
