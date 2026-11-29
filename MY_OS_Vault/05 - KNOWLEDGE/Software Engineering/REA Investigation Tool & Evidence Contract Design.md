---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/rea-tool-design)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# REA Investigation Tool & Evidence Contract Design

## Гол санаа
REA-ийн шинжилгээний хэрэгсэл болон CLI/MCP гэрээний дизайн нь нэгдмэл цөм (shared producer core), хатуу шалгагдсан өгөгдлийн схем, болон баримт бүрийн гарал үүслийг нотлох `Evidence` семантик дээр суурилдаг. Хэрэгсэл бүр буцааж буй баримтдаа `ReaEvidenceSpan` болон ямар мужийг бодитоор шалгасныг илтгэх `examinedScope`-ийг заавал хавсаргаснаар хоосон үр дүнг "нотолгоо байхгүй" гэж андуурах эрсдэлийг арилгадаг. Мөн CLI болон MCP гадаргуу нь түүхий байт боловсруулалтыг давхардуулахгүйгээр нэг ижил нормалчлалын логикийг дуудах ёстой.

## Дэлгэрэнгүй

### Үндсэн хамгаалалтын дүрмүүд (Hard Guardrails)
1. **Single Shared Producer Core**: CLI командууд (`rea <cmd>`) болон MCP tool handler-үүд (`rea_*`) нь яг ижил дундын цөм нормалчлалын функцийг дуудна; түүхий бинар задлах эсвэл тэмдэгт шийдэх логикийг transport adapter-т давхар бичихгүй.
2. **Mandatory Evidence Span Provenance**: Буцаагдсан баримт бүр жижиг үсгийн SHA-256 `artifactDigest`, `provider`, `addressOrPath`, болон `'verified' | 'inferred'` итгэлцлийг агуулсан `ReaEvidenceSpan`-тай байна.
3. **Explicit Examined Scope Reporting**: Хариу бүр—ялангуяа хоосон үр дүн—`examinedScope` (`sectionOrModule`, `startAddress`, `endAddress`, `completeCoverage`) талбарыг бөглөсөн байх ба дуудагч нь шалгаагүй секцийг нотолгоогүйтэй андуурахгүй.
4. **Bounded Pagination & Cursor Discipline**: Хязгааргүй декомпиляцийн текст, тэмдэгтийн хүснэгт эсвэл cross-reference массив буцаахгүй; `maxItems` / `maxInstructions` хязгаар тавьж, үргэлжлүүлэх `nextCursor` буцаана.
5. **Preserve Same-Address Symbol Alternatives**: Ижил виртуал хаяг хуваалцдаг давхардсан болон alias тэмдэгтүүдийг дуугүй хаяхгүй; баталгаажсан бүх хувилбарыг тодорхой дарааллаар (deterministic order) гаргана.
6. **Strict Zod Schema Validation at Boundary**: Орж ирэх аргумент ба гарч буй үр дүнгийн дугтуй хоёуланг нь `.strict()` Zod схемээр шалгаж, бүртгэлгүй талбар орж ирвэл шууд алдаа өгнө.

### Хэрэгслийн зааг ба эзэмшлийн матриц

| Давхарга / Гадаргуу | Үндсэн хариуцлага | Хориглосон эсрэг хэв маяг (Anti-Pattern) |
| :--- | :--- | :--- |
| **Provider Engine** (`ghidra`, `lldb`, `static`, `browser`) | Түүхий баримт, виртуал хаяг, байт муж, native тэмдэгтийн хүснэгтийг нэг удаа гарган авах | CLI текст хэлбэржүүлэх эсвэл ижил хаяг дээрх хувилбар тэмдэгтүүдийг хаях |
| **Shared Application Core** | Баримтыг нормалчлах, баталгаажсан `ReaEvidenceSpan` холбох, хамрах хүрээ ба хуудаслалтын хязгаарыг мөрдүүлэх | CLI командууд болон MCP tool handler-үүдийн хооронд ялгаатай бизнес логик бичих |
| **CLI Surface** (`rea <cmd>`) | Flag унших, дундын цөмийг дуудах, хүнд уншигдах эсвэл `--json` гаралт хэвлэх | Түүхий бинар байтыг дахин задлах эсвэл `Evidence` итгэлцлийн түвшинг өөрчлөх |
| **MCP Tool Surface** (`rea_*`) | Хатуу JSON Schema оролт/гаралтын гэрээ болон тодорхой алдааны код мөрдүүлэх | Pagination cursor-гүйгээр олон мегабайт декомпиляцийн гаралт буцаах |

### TypeScript гэрээний бүтэц ба Zod шалгалт

```typescript
import { z } from 'zod';

export interface ReaEvidenceSpan {
  readonly artifactDigest: string;
  readonly provider: 'ghidra' | 'lldb' | 'browser' | 'static';
  readonly addressOrPath: string;
  readonly byteLength?: number;
  readonly confidence: 'verified' | 'inferred';
}

export interface ReaExaminedScope {
  readonly sectionOrModule: string;
  readonly startAddress: string;
  readonly endAddress: string;
  readonly completeCoverage: boolean;
  readonly nextCursor: string | null;
}

export interface ReaToolResult<T> {
  readonly tool: string;
  readonly schemaVersion: string;
  readonly examinedScope: ReaExaminedScope;
  readonly data: T;
  readonly evidence: readonly ReaEvidenceSpan[];
}

export const ReaEvidenceSpanSchema = z.object({
  artifactDigest: z.string().regex(/^[a-f0-9]{64}$/, 'Must be a lowercase SHA-256 hex digest'),
  provider: z.enum(['ghidra', 'lldb', 'browser', 'static']),
  addressOrPath: z.string().min(1),
  byteLength: z.number().int().positive().optional(),
  confidence: z.enum(['verified', 'inferred'])
}).strict();

export const ReaDecompileRequestSchema = z.object({
  binarySha256: z.string().regex(/^[a-f0-9]{64}$/),
  functionAddressOrSymbol: z.string().min(1),
  maxInstructions: z.number().int().min(16).max(4096).default(512),
  includeCrossReferences: z.boolean().default(true)
}).strict();
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Шинэ REA шинжилгээний хэрэгсэл зохион бүтээх, одоогийн CLI/MCP гэрээг аудит хийх, эсвэл `Evidence` ба `examinedScope` семантикт өөрчлөлт оруулах үед.
- **Дизайны шаардлагатай гаралт**: Дизайны хүсэлт бүрд санал болгож буй зааг (boundary), оролт/үр дүнгийн бүтэц, `Evidence` семантик, хамгийн ойрын хувилбар (nearest alternative) болон баталгаажуулалтын аргыг тодорхойлно.
- **Шалгалтын сахилга**: Эх код, баримтжуулалт, болон амьд каталог өөр өөр хувилбар тайлбарлаж байж болзошгүй тул эхлээд шинжээчийн асуултад хамгийн ойр одоогийн гэрээ ба хэрэгслийг заавал шалгана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[REA Provider & Analysis Performance Optimization]]
- [[REA CI & Test Suite Auditing]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\rea-tool-design\SKILL.md`
