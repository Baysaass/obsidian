---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/living-codebase-ast-graph)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Living Codebase AST Graph

## Гол санаа
Томоохон кодын санд (codebase) AI агентууд рефакторинг хийхдээ `ripgrep` эсвэл regex зэрэг энгийн текст хайлт ашиглах нь нэр давхцсан өөр хувьсагчийг эвдэх, гуравдагч талын интерфэйсийг гэмтээх ноцтой эрсдэлтэй. **Living Codebase AST Graph** нь TypeScript, Python, Go, Rust хэлнүүдийн уугуул Abstract Syntax Tree (AST) дээр суурилан кодыг динамик, асуулга хийх боломжтой мэдлэгийн граф болгон загварчилдаг. Ингэснээр өөрчлөлтийн нөлөөллийн радиус (Blast Radius)-ыг нарийн тооцоолох, тойргийн хамаарлыг (circular dependency) математик аргаар илрүүлэх, мөн олон агентын код бичих дарааллыг топологийн дагуу зөв зохион байгуулах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Граф бүтээх архитектур ба Үндсэн зангилаанууд
1. **Multi-Language Native AST Parsers**: TypeScript (`ts.createProgram` & `TypeChecker`), Python (`ast.parse`), Go (`go/parser`), Rust (`syn`) ашиглан тэмдэгтүүдийг (symbols) задлан шинжилнэ. Regex-ээр семантик шинжилгээ хийхийг хатуу хориглоно.
2. **In-Memory Graph Index**:
   - **Node (`AstSymbolNode`)**: `id` (`filePath#symbolName`), `kind` (`function | class | interface | type | variable`), `exported` төлөв.
   - **Edges**: Inbound edges (дуудагч буюу callers) болон Outbound edges (хамаарал буюу dependencies).
3. **Persistent Memory Serialization**: XERJ MCP (`xerj_brain_link`, `xerj_memory_store`) ашиглан графыг сесс хооронд хадгалж, агентын санах ойг сэргээнэ.

### 2. Гурван гол граф шинжилгээний аргачлал

| Аргачлал | Алгоритм / Механизм | Зорилго ба Дүрэм |
| :--- | :--- | :--- |
| **Blast Radius Analysis** | Inbound edge-үүдийг BFS/транзитив байдлаар мөшгөх | Симбол өөрчлөгдөхөд өртөх бүх файл, функц, API маршрутыг илрүүлнэ. |
| **Cycle Detection** | **Tarjan's Strongly Connected Components (SCC)** | `A -> B -> C -> A` хэлбэрийн тойргийн хамаарлыг илрүүлж, DAG бүтэц рүү салгах хүртэл commit-ийг хориглоно. |
| **Topological Task Sequencing** | **Kahn's Algorithm** | Хамаарлын зэргээр (Tier 0 -> Tier N) эрэмбэлж, суурь схем/төрлийг эхлээд, хэрэглэгч модулийг дараа нь зэрэгцээгээр үүсгэнэ. |

#### Blast Radius Эрсдэлийн ангилал
- **Critical Risk (Public Contract)**: Экспортлогдсон API route handlers (`/api/`, `/routes/`, `/models/`), хуваалцсан өгөгдлийн сангийн DDL схем, эсвэл $\ge 5$ inbound dependent-тэй public SDK интерфэйсүүд. Өөрчлөхийн өмнө заавал impact manifest үүсгэж баталгаажуулна.
- **Moderate Risk (Service Layer)**: Дотоод бизнес логик болон domain үйлчилгээнүүд.
- **Low Risk (Leaf Utility)**: Гаднаас хамааралгүй бие даасан private туслах функцүүд.

### 3. TypeScript & Python Хэрэгжүүлэлтийн гол загвар

```typescript
// Blast Radius болон Tarjan SCC, Kahn Topological Tiers үндсэн бүтэц
export interface AstSymbolNode {
  id: string; // filePath#symbolName
  filePath: string;
  symbolName: string;
  kind: 'function' | 'class' | 'interface' | 'type' | 'variable';
  exported: boolean;
  dependencies: string[];
}

export interface BlastRadiusReport {
  targetSymbol: string;
  totalAffectedNodes: number;
  criticalPaths: string[];
  affectedFiles: string[];
}
```
- Python-д `ast.NodeVisitor`-ийг өвлөж `visit_FunctionDef`, `visit_ClassDef`, `visit_Name` (`ast.Load`) ашиглан `file_path#name` зангилаа ба ирмэгүүдийг цуглуулна.
- XERJ-д хадгалахдаа `XerjBrainLinkPayload` (`sourceNamespace: 'codebase-ast'`, `relation: 'calls' | 'extends' | 'implements' | 'depends_on'`) бүтцээр `xerj_brain_link` дуудна.

### 4. Хатуу хязгаарлалт ба NFR үзүүлэлтүүд (Invariants)
- **Full Graph Build Overhead**: 500+ файлтай репозиторийн AST граф индексжүүлэлт $\le 250\text{ms}$.
- **Blast Radius Query Speed**: Inbound хамаарлын шинжилгээ $\le 10\text{ms}$.
- **Strict Acyclic Guarantee**: Индексжүүлсэн модулиудад 0 шийдэгдээгүй тойргийн хамаарал.
- **CLI & MCP Dispatch**: `vibes skill exec living-codebase-ast-graph <audit|eval|verify|generate|blueprint>` болон `vibes_ast_query`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- Олон файл эсвэл олон модуль хамарсан рефакторинг (функцийн нэр өөрчлөх, интерфэйс шинэчлэх, legacy код хөрвүүлэх) хийхээс өмнө нөлөөллийн радиусыг тооцоолоход ашиглана.
- Олон AI дэд агент (swarm) зэрэгцэн код бичих үед хамаарлын зөрчил үүсгэхгүйн тулд Kahn-ийн топологи дарааллаар (Tier 0 схемээс эхлэн) ажил хуваарилах үед хэрэглэнэ.
- Бүтээгдэхүүний build дээр `undefined` initialization алдаа эсвэл circular import ажиглагдвал Tarjan SCC шалгалтаар мөчлөгийг илрүүлж задална.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Zero Tech Debt Auditor]]
- [[Scalability & Clean Code]]
- [[TypeScript Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\living-codebase-ast-graph\SKILL.md`
