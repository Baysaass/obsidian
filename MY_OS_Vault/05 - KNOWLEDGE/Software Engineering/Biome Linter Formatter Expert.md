---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/biome-linter-formatter-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Biome Linter Formatter Expert

## Гол санаа
**Biome v2** нь уламжлалт ESLint болон Prettier хослолыг орлох зориулалттай, Rust хэл дээр бичигдсэн хэт хурдан нэгдмэл linter, formatter болон import зохион байгуулагч юм. Ганц `biome.json` тохиргооны файлаар JS, TS, JSX, JSON, CSS кодыг секундийн дотор шалгаж цэгцэлснээр ESLint + Prettier-ээс **10–100 дахин хурдан** ажилладаг. Түүнчлэн Biome v2 нь **GritQL (`.grit`)** ашиглан төслийн архитектурын тусгай AST дүрмүүдийг шууд Rust парсерын хурдаар шалгах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалтын дүрмүүд (Hard Guardrails)
- **Ганц нэгдмэл хэрэгсэл (`biome.json`)**: Ижил файлын өргөтгөл дээр ESLint, Prettier-ийг Biome-той зэрэг ажиллуулахгүй; `biome migrate` хийсний дараа хуучин `.eslintrc*`, `.prettierrc*` файлуудыг устгана.
- **CI дээр зөвхөн унших горим (`biome ci`)**: CI pipeline дотор `biome check --write` биш заавал `biome ci .` ажиллуулж, runner-ийн файлуудыг өөрчлөхгүйгээр зөрчилтэй commit-ийг унагаана.
- **`formatWithErrors: false`**: Синтаксийн алдаатай файлыг чимээгүйгээр дахин форматлахаас сэргийлж продакшнд заавал `false` байлгана.
- **VCS Ignore синхрончлол**: `vcs: { enabled: true, clientKind: "git", useIgnoreFile: true }` тохируулж `dist/`, `.next/`, `node_modules/` зэргийг алгасна.
- **Алдааны хатуу түвшин**: `noUnusedVariables`, `useHookAtTopLevel`, `noPrecisionLoss`, `noDangerouslySetInnerHtml` дүрмүүдийг `"error"` түвшинд тавина.

### 2. Каноник `biome.json` (v2.0 Стандарт)
```json
{
  "$schema": "https://biomejs.dev/schemas/2.0.0/schema.json",
  "vcs": { "enabled": true, "clientKind": "git", "useIgnoreFile": true },
  "files": { "ignoreUnknown": false, "includes": ["src/**/*", "scripts/**/*", "tests/**/*"] },
  "formatter": {
    "enabled": true,
    "formatWithErrors": false,
    "indentStyle": "space",
    "indentWidth": 2,
    "lineEnding": "lf",
    "lineWidth": 100
  },
  "organizeImports": { "enabled": true },
  "linter": {
    "enabled": true,
    "rules": {
      "recommended": true,
      "complexity": { "noExcessiveCognitiveComplexity": "warn", "noVoid": "error" },
      "correctness": { "noUnusedVariables": "error", "useHookAtTopLevel": "error" },
      "suspicious": { "noExplicitAny": "warn", "noArrayIndexKey": "warn" },
      "style": { "useConst": "error", "useTemplate": "error" }
    }
  },
  "javascript": {
    "formatter": { "quoteStyle": "single", "semicolons": "always", "trailingCommas": "es5" }
  }
}
```

### 3. CLI командууд ба Pre-Commit Hook (Lefthook)
```bash
npx @biomejs/biome init                   # Шинэ төсөлд эхлүүлэх
npx @biomejs/biome migrate eslint --write # ESLint-ээс шилжүүлэх
npx @biomejs/biome migrate prettier --write # Prettier-ээс шилжүүлэх
npx @biomejs/biome check --write ./src    # Format + lint + import sort нэг дор
npx @biomejs/biome ci ./src               # CI шалгалт (файл өөрчлөхгүй)
```

```yaml
# lefthook.yml
pre-commit:
  parallel: true
  commands:
    biome-check:
      glob: "*.{js,ts,cjs,mjs,d.cts,d.mts,jsx,tsx,json,jsonc,css}"
      run: npx @biomejs/biome check --write --no-errors-on-unmatched --staged {staged_files}
      stage_fixed: true
```

### 4. Захиалгат AST дүрэм (Biome v2 GritQL)
```grit
language js

`console.log($args)` as $call where {
  register_diagnostic(
    span = $call,
    message = "Use structured Pino logger (logger.info) instead of raw console.log in production modules.",
    severity = "error"
  )
}
```

## Практикт хэрэглэх нь
- **Шинэ төсөл эхлүүлэхэд**: JavaScript, TypeScript, JSX, CSS ашигласан шинэ төсөлд секундийн доторх lint болон форматлалт суулгах үед ашиглана.
- **Удааширсан ESLint + Prettier-ээс шилжихэд**: Томоохон codebase эсвэл monorepo-ийн CI болон pre-commit хурдыг 10–100x нэмэгдүүлэх үед `biome migrate` ашиглан шилжүүлнэ.
- **Архитектурын дүрэм тулгахад**: Түүхий SQL эсвэл `console.log` зэргийг хориглох тусгай AST инвариантуудыг `.grit` плагин хэлбэрээр нэвтрүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Autonomous TDD Debugger]]
- [[Autonomous Red Teamer]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\biome-linter-formatter-expert\SKILL.md`
