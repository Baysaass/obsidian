---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/visual-ui-auditor)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Visual UI Auditor

## Гол санаа
Энэхүү ур чадвар нь энгийн код шалгагчдын (ESLint, Biome, TypeScript) харж чаддаггүй орон зайн амьсгал (spatial breathing room), оптик тэнцвэр, өнгөний зохицол болон AI slop дизайны алдааг илрүүлдэг **Multimodal Vision Quality Gate** тогтолцоо юм. Компонентыг Playwright эсвэл Headless Chrome дээр бодитоор рендерлэж, өндөр нягтралтай дэлгэцийн зураг (Desktop 1080p/1440px ба Mobile 375px/390p) авч frontier vision загваруудаар **Anti-Slop Pillar 7** болон **40 заавал биелүүлэх дүрэм (R-01 – R-40)**-ийн дагуу аудит хийдэг. Хэрэв оноо шаардлага хангахгүй бол өөрөө засварлах (self-healing) CSS diff гаргаж баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Хатуу хамгаалалтын дүрмүүд (Hard Guardrails)
- **Zero-Tolerance Anti-Slop Visual Ban**: Ерөнхий хөх-ягаан градиент (`from-blue-600 to-purple-600`), бүдгэрүүлсэн неон гэрэлтдэг бөмбөлгүүд, дөрвөлжин товчлуур дээрх `rounded-full` хэтрүүлэг (pill button addiction), хүрээгүй хөвсөн картуудыг хатуу хориглоно.
- **Dual-Probe Reconciliation**: Загвар/прототиптой харьцуулахдаа зөвхөн пиксел/layout биш, мөн бүтцийн үүргээр ангилсан агуулгын шалгалтыг (`heading`, `eyebrow`, `cta`, `body`) хослуулан гүйцэтгэнэ.
- **Evidence-Bound Citation**: Аудитын дүгнэлт бүр нь бодит хэмжилт, screenshot дээрх ажиглалт эсвэл tension ID (`T-*`)-тай заавал холбогдсон байх ёстой.
- **Verbatim Copy Preservation Check**: Маркетингийн текстийг эх баримттай харьцуулж хуудас бүрийн үгийн тоогоор (per-page word count ledger) зохиосон эсвэл гээсэн текстгүй гэдгийг баталгаажуулна.
- **Crisp 1px Grounded Border Contract**: Карт, контейнер, оролтын талбарууд нь тод 1px хүрээтэй (`border border-neutral-200/80 dark:border-neutral-800`) болон 3 шатлалт радиустай байна (`rounded-lg` контрол, `rounded-xl` карт, `rounded-2xl` модал; NFR хүснэгтэд 6px/8px/12px).
- **WCAG 2.2 AA Contrast & Touch Target**: Энгийн текст $\ge 4.5:1$, том гарчиг $\ge 3:1$ контрасттай; интерактив контролууд хамгийн багадаа $44 \times 44\text{ px}$ (`min-h-[44px] min-w-[44px]`) хэмжээтэй байна.
- **Tabular Numerals & Anti-Jitter**: Бүх динамик тоон утга, цагийн тэмдэгт, метрик тоолуур дээр `tabular-nums` (`font-variant-numeric: tabular-nums`) ашиглана.

### 2. Интерактив, Motion ба Mobile шалгалтын дохионууд
- Primary CTA/nav/card дээр `noHoverChange` эсвэл зөвхөн текст өнгө солих хялбар эффект байхыг хориглоно (5-state interactive contract мөрдөнө).
- **`glHidden`**: `[data-gl]` элемент нь арын `#gl` canvas-ийг хаасан тунгалаг бус CSS `background`-тай байх ёсгүй (`[]` буюу 0 элемент).
- **`reduced.hiddenText`**: `prefers-reduced-motion: reduce` идэвхтэй үед `opacity: 0` дээр гацсан текст 0 байх ёстой.
- **`mobile.throttled.blankAt1s`**: 4x CPU + slow 4G хязгаарлалттай үед `t = 1.0s` дээр дэлгэц хоосон (`false`, `lumaStd > 3`) байж болохгүй.

### 3. NFR гэрээ ба Гүйцэтгэлийн хязгаар
| Хэмжүүр | Шаардлага |
| :--- | :--- |
| **Visual Audit Score Floor** | 7 домэйн шалгалтаар нийлбэр оноо $\ge 90/100$ |
| **Dual-Probe Precision** | 1440px ба 375px viewport-д Stitched pixel diff $\le 1.5\%$, 0 дутуу role node |
| **Vision Inference Latency** | Зураг шалгах ба рубрик үүсгэх хугацаа $< 4.0\text{ s}$ |
| **Core Web Vitals** | LCP < 1.8s, INP < 100ms, CLS < 0.05 |
| **Model Cascade & Fallback** | `Gemini 4 (Carbon/Neon/Hydrogen/Argon)`, `Claude Sonnet 5.5 High`, `Muse Wonder High`, `Composer 2.5 Fast` -> Fallback: `Gemini 3.8 Flash`, `Claude Opus 4.6` |
| **CLI / MCP** | `vibes skill exec visual-ui-auditor <audit|eval|verify|generate|blueprint>` / `vibes_visual_audit`, `vibes_visual_heal`, `vibes_ast_query`, `vibes_verify_gate` |

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Frontend UI хөгжүүлэлтийн дараа (Phase 5/6 QA Gate), дизайн прототипийг кодтой тулгах, эсвэл хүртээмж (WCAG 2.2 AA) ба дэлгэцийн чанарыг deploy хийхийн өмнө шалгахад ашиглана.
- **Хэрэгжүүлэх дараалал**:
  1. Playwright/Headless Chrome ашиглан 1440px/1080p desktop болон 375px/390p mobile дээр зураг авч, Dual-Probe шалгалт хий.
  2. 1px хүрээ, 3 шатлалт `border-radius`, `tabular-nums`, контраст болон $44 \times 44\text{ px}$ touch target-ийг баталгаажуул.
  3. `prefers-reduced-motion: reduce` болон 4x CPU / slow 4G mobile орчинд анхны дүрслэл хоосон гарахгүй байгааг шалга.
  4. Оноо < 90 бол CSS diff засвар хийж, эцэст нь `node scripts/check-anti-slop.js --strict` ажиллуул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Video]]
- [[Anti-Slop]]
- [[UI UX Pro Max]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\visual-ui-auditor\SKILL.md`
