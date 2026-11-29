---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/accessibility-testing-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Accessibility Testing Expert

## Гол санаа
Вэб аппликейшны хүртээмжийг (a11y) автомат, хагас автомат болон гар аргаар цогц байдлаар баталгаажуулах практик систем юм. `@axe-core/playwright`, Pa11y, Lighthouse CI ашиглан CI/CD шугамд **WCAG 2.1 / 2.2 Level AA/AAA** болон хууль эрх зүйн шаардлагуудыг (ADA, EAA) автоматжуулахын зэрэгцээ screen reader (NVDA, VoiceOver), keyboard focus trap болон Material Design 3 (M3)-ийн төлөвийн стандарт хэмжээсийг хянадаг.

## Дэлгэрэнгүй

### Автомат тестийн урсгал (Playwright + Axe-Core)
```typescript
import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test.describe('Accessibility Automated Audits', () => {
  test('homepage should have zero critical or serious a11y violations', async ({ page }) => {
    await page.goto('/');

    const accessibilityScanResults = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'])
      .analyze();

    expect(accessibilityScanResults.violations).toEqual([]);
  });

  test('modal dialog should trap focus and pass a11y audit', async ({ page }) => {
    await page.goto('/dashboard');
    await page.click('button#open-modal');

    const modal = page.locator('[role="dialog"]');
    await expect(modal).toBeVisible();

    const modalAudit = await new AxeBuilder({ page })
      .include('[role="dialog"]')
      .analyze();

    expect(modalAudit.violations).toEqual([]);

    await page.keyboard.press('Escape');
    await expect(modal).toBeHidden();
  });
});
```

### Pa11y CI тохиргоо (`.pa11yci.json`)
```json
{
  "defaults": {
    "standard": "WCAG2AA",
    "timeout": 15000,
    "runners": ["axe", "htmlcs"],
    "ignore": [
      "WCAG2AA.Principle1.Guideline1_4.1_4_3.G18.Abs"
    ]
  },
  "urls": [
    "http://localhost:3000/",
    "http://localhost:3000/login",
    "http://localhost:3000/pricing",
    "http://localhost:3000/docs"
  ]
}
```

### Гар болон Screen Reader шалгах хуудас
- **Tab Navigation**: Бүх интерактив элемент (`<button>`, `<a>`, `<input>`) логик унших дарааллаар focus авдаг байх.
- **Focus Indicators**: Тод ялгарах focus хүрээ (`outline: 2px solid var(--focus-color)` + `outline-offset`).
- **No Keyboard Traps**: Зөвхөн `Tab`, `Shift+Tab`, `Esc` товчлуураар компонент руу орж, гарах боломжтой байх.
- **Landmarks**: `<header>`, `<nav>`, `<main>`, `<footer>`, `<aside>` зэрэг семантик тагууд зөв хэрэглэгдсэн байх.
- **ARIA Attributes**: `aria-expanded`, `aria-controls`, `aria-haspopup`, `aria-live` утгууд динамикаар шинэчлэгдэх.

### Material Design 3 (M3) Төлөв ба Хүрэх хэмжээ (Touch Target)

| M3 Төлөв | State Layer Opacity | Тайлбар |
|---|---|---|
| **Hover** | `8%` (`0.08`) | `on-surface` эсвэл `primary` давхарга |
| **Focus** | `10%` (`0.10`) | Өндөр ялгаралтай focus хүрээтэй хосолсон |
| **Pressed** | `10%` (`0.10`) | Дарах үеийн давхарга |
| **Dragged** | `16%` (`0.16`) | Чирэх үеийн давхарга |
| **Disabled** | `38%` (`0.38`) | Container болон агуулгын тунгалагшил |

- **Хамгийн бага хүрэх талбай**: Бүх интерактив товчлуур болон control-ийн bounding box нь `48×48dp`-ээс багагүй байна.
- **Гүйцэтгэл ба UI шаардлага**: `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`, 1px цэвэр хүрээ, `tabular-nums`, 5-төлөвт интерактив гэрээ.
- **CLI командаар шалгах**: `vibes skill exec accessibility-testing-expert <audit|eval|verify|generate|blueprint>`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: CI/CD шугамд автомат хүртээмжийн тест нэмэх, WCAG 2.1 / 2.2 Level AA болон ADA/EAA шаардлагын аудит хийх, modal-ийн focus trap, дутуу ARIA label эсвэл screen reader навигацийн алдааг засах үед.
- **Практик зөвлөмж**: Автомат Axe/Pa11y шалгалтыг заавал гарын (`Tab`, `Esc`) навигаци болон M3 `48×48dp` хэмжээний шалгалттай хослуулан хэрэгжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Accessibility (a11y) Debugging with Chrome DevTools]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\accessibility-testing-expert\SKILL.md`
