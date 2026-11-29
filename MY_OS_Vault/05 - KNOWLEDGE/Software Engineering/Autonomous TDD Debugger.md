---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/autonomous-tdd-debugger)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Autonomous TDD Debugger

## Гол санаа
**Autonomous TDD Debugger** нь AI агентийг зүгээр нэг код бичигчээс идэвхтэй, бие даасан Test-Driven Development (TDD) инженер болгон хувиргадаг арга зүй юм. Агент нь хэрэглэгчээс терминалын алдааны лог хуулж өгөхийг шаардахгүйгээр өөрөө тестүүдийг ажиллуулж, stack trace-ийг задлан шинжилж, алдааг илрүүлэн продакшн кодод нарийн засвар хийдэг. Энэхүү давталттай **self-healing loop** нь бүх тест амжилттай (exit code 0) болтол тасралтгүй үргэлжилнэ.

## Дэлгэрэнгүй

### 1. Бие даасан засварлах 5 алхамт цикл (Autonomous Self-Healing Loop)
1. **Execute Test Runner**: Терминал дээр `vitest run`, `cargo test`, `pytest`, эсвэл `go test` зэрэг тест ажиллуулагчийг дуудна.
2. **Parse Stack Trace & Filter Noise**: stdout/stderr гаралтаас унасан файлын зам, мөрийн дугаар, `expected vs actual` утгыг ялгаж авна.
3. **AST Blast-Radius Check**: Алдаатай функц хаанаас дуудагдаж байгааг (caller functions) тогтоож, бизнесийн логикийг тестээс тусгаарлаж шинжилнэ.
4. **Apply Precision Patch**: Жинхэнэ продакшн кодыг засна (хуурамч mock орлуулахгүй).
5. **Re-run & Verify (Max 5 Iterations)**: Тестийг дахин ажиллуулна. Exit code 0 бол амжилттай дуусгана; үгүй бол 2-р алхам руу буцаж дээд тал нь 5 удаа давтана.

### 2. Хэрэгжүүлэлтийн жишээ (TypeScript / Vitest Runner)
```typescript
import { execSync } from 'node:child_process';
import path from 'node:path';

export function runTDDLoop(testPattern = '', maxAttempts = 5): boolean {
  for (let attempt = 1; attempt <= maxAttempts; attempt++) {
    try {
      execSync(`npx vitest run ${testPattern} --reporter=verbose`, {
        encoding: 'utf8',
        stdio: 'pipe',
      });
      return true;
    } catch (err: any) {
      const combined = (err.stdout?.toString() || '') + '\n' + (err.stderr?.toString() || '');
      const frameMatch =
        combined.match(/(?:FAIL|Error:)\s+(.*?):(\d+):(\d+)/) ||
        combined.match(/at\s+(.*?):(\d+):(\d+)/);
      if (frameMatch) {
        const [, file, line] = frameMatch;
        console.warn(`Failure detected at ${path.basename(file)}:${line}`);
      }
      if (attempt === maxAttempts) return false;
    }
  }
  return false;
}
```

### 3. Зөрчиж болохгүй хатуу хязгаарлалтууд (Non-Negotiable Constraints)
- **Zero-Human Intervention**: Хэрэглэгчээс *"Энийг ажиллуулаад алдааг нь хэлээд өгөөч"* гэж асуухыг хориглоно. `run_command` ашиглан терминал дээр өөрөө гүйцэтгэнэ.
- **Respect Test Integrity (Anti-Slop Pillar 2)**: Тест давуулахын тулд унасан тестийг тайлбар болгох, `test.skip` хийх, эсвэл assertion-ийг сулруулахыг хатуу хориглоно.
- **Strict Production Patching Without Fake Mocks**: Продакшн код доторх өгөгдлийн сан эсвэл сервисийг хатуу бичигдсэн (hardcoded) хуурамч mock-оор сольж аргалахыг хориглоно.

### 4. Чанар ба гүйцэтгэлийн стандарт
| Хэмжигдэхүүн | Стандарт ба хэрэгсэл |
| :--- | :--- |
| **Давталтын хязгаар** | Дээд тал нь 5 оролдлого (Circuit breaker) |
| **Branch Coverage** | Domain логикт $\ge 90\%$ |
| **Anti-Slop шалгалт** | `node scripts/check-anti-slop.js --strict` (0 зөрчил, 0 placeholder) |
| **CLI & MCP хэрэгсэл** | `vibes skill exec autonomous-tdd-debugger <audit\|eval\|verify\|generate\|blueprint>` / `vibes_skill_dispatch`, `vibes_critic_validate`, `vibes_self_heal`, `vibes_eval_sandbox`, `vibes_verify_invariants` |

## Практикт хэрэглэх нь
- **Алдаа засах ба тест нэвтрүүлэх**: Хэрэглэгч алдааны бүрэн лог өгөлгүй *"Энэ алдааг бие дааж зас"*, *"Функцээ бичээд бүх тестийг давтал нь шалга"* эсвэл *"Refactor хийгээд баталгаажуул"* гэж даалгасан үед ашиглана.
- **Регрессийн баталгаажуулалт**: `zero-to-prod-orchestrator`-ийн Phase 6 (Automated Testing & Quality Gate) болон `legacy-code-translator`-ийн шилжүүлгийн дараах регресс шалгалтад шууд хэрэглэнэ.
- **Холбогдох хяналт**: Хэрэв 5 оролдлогын дараа тест давахгүй бол circuit breaker ажиллуулж асуудлын яг байршил, stack trace-тэй хамт тайлагнана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Autonomous Red Teamer]]
- [[Biome Linter Formatter Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\autonomous-tdd-debugger\SKILL.md`
