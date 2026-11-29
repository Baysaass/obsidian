---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/computer-use-os-agent-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Computer Use OS Agent Expert

## Гол санаа
Computer-Using Agent (CUA) буюу компьютер удирдах агент нь дэлгэцийн харааны ойлголт (`1000x1000` нормалчилсан координат), DOM болон Accessibility Tree (AXTree)-ийн хосолсон шинжилгээ, мөн түр зуурын VM sandbox ашиглан дурын десктоп болон вэб аппликейшнийг бие даан удирдах архитектур юм. Энэ нь API-гүй хуучин системүүд (Citrix, VNC, desktop GUI) болон орчин үеийн вэб интерфэйсийг автоматжуулахад чухал ач холбогдолтой. Аюулгүй байдлын үүднээс CUA-г хэзээ ч үндсэн хост үйлдлийн систем дээр шууд ажиллуулахгүй, харин хатуу тусгаарлалт болон эрсдэлтэй үйлдлийн хяналтын хаалга (action policy gate)-аар хамгаалдаг.

## Дэлгэрэнгүй

### 1. CUA Хүлээн авах ба Үйлдлийн Архитектур (Perception & Action)

| Орчин (Modality) | Үндсэн дохио (Primary Signal) | Нөөц дохио (Fallback Signal) | Нарийвчлал ба Хоцролт | Зорилтот орчин |
| :--- | :--- | :--- | :--- | :--- |
| **Web / Electron Apps** | Accessibility Tree (AXTree) + Set-of-Marks (SoM) ID | Normalized Vision Bounding Boxes (`[y_min, x_min, y_max, x_max]`) | `99.4%` нарийвчлал, `< 150ms` | Chromium / Playwright / Electron |
| **Legacy Desktop / Remote VNC / Citrix** | High-DPI Vision Grounding (`1000x1000` normalized grid) | OCR Text Box Detection | `94.8%` нарийвчлал, `< 450ms` | Linux Xvfb / macOS Virtualization / Windows Sandbox |

### 2. Хатуу хамгаалалтын дүрэм (Hard Guardrails & Invariants)
- **Disposable Sandbox Isolation Only**: CUA-г хөгжүүлэгчийн хост үйлдлийн систем (host OS) дээр хэзээ ч шууд ажиллуулахгүй. Зөвхөн түр зуурын microVM, Docker Xvfb контейнер эсвэл гарах урсгалын (egress firewall) дүрэмтэй тусгаарлагдсан хөтөчийн орчинд ажиллуулна.
- **HiDPI ба `[0, 1000]` Координатын хөрвүүлэлт**: Vision загвараас гарсан `[0, 1000]` хэмжээст координатыг `devicePixelRatio` (Retina/HiDPI) болон физик дэлгэцийн хэмжээнд нийцүүлэн хөрвүүлж, `[0, width - 1]` болон `[0, height - 1]` хязгаарт хатуу барина (clamping).
- **Mandatory HITL (Human-in-the-Loop) Gate**: Буцаах боломжгүй үйлдэл (`delete`, `pay`, `transfer`, `submit order`, `drop`, `format`, `uninstall`) болон нууц өгөгдөл (`isSensitiveInput`) оруулах үед OS руу оролт илгээхийн өмнө `REQUIRE_HITL` төлөвөөр зогсоож хүний зөвшөөрөл авна.
- **Аюултай OS товчлуурын хослолыг хаах**: `Meta+Q`, `Alt+F4`, `Control+Alt+Delete`, `Meta+Shift+Backspace` зэрэг үйлдлийн системийн эрсдэлтэй хослолуудыг action policy түвшинд `DENY` болгоно.
- **Before/After Frame Hash Verification**: Даралт болон товчлуур бүрийн өмнө ба дараа perceptual эсвэл SHA-256 дэлгэцийн зургийн хэш (screenshot digest) авч, UI гацсан эсэхийг шалгаснаар сохор давталт (blind retry loop)-аас сэргийлнэ.
- **Screen-Content Prompt Injection Firewall**: Итгэмжлэгдээгүй вэб хуудас, имэйл, PDF-ээс OCR болон AXTree-ээр уншсан текстийг төлөвлөгч (planner) prompt руу оруулахаас өмнө шалгаж цэвэрлэнэ (`[REDACTED_SUSPECTED_VISUAL_PROMPT_INJECTION]`).

### 3. Координат хөрвүүлэлт ба Үйлдлийн Схем (Canonical Pattern)
```typescript
import { z } from 'zod';

export const CuaActionSchema = z.discriminatedUnion('type', [
  z.object({
    type: z.literal('click'),
    xNorm: z.number().min(0).max(1000),
    yNorm: z.number().min(0).max(1000),
    button: z.enum(['left', 'right', 'double']).default('left'),
    targetDescription: z.string().min(1),
  }),
  z.object({
    type: z.literal('type_text'),
    text: z.string(),
    pressEnter: z.boolean().default(false),
    isSensitiveInput: z.boolean().default(false),
  }),
  z.object({
    type: z.literal('key_combo'),
    keys: z.array(z.string()).min(1).max(4),
  }),
  z.object({ type: z.literal('screenshot') }),
]);

export interface ViewportMetrics {
  widthPx: number;
  heightPx: number;
  devicePixelRatio: number;
}

export function mapNormalizedToViewportPx(
  xNorm: number,
  yNorm: number,
  viewport: ViewportMetrics
): { xPx: number; yPx: number } {
  const xPx = Math.round((xNorm / 1000) * viewport.widthPx);
  const yPx = Math.round((yNorm / 1000) * viewport.heightPx);
  return {
    xPx: Math.max(0, Math.min(viewport.widthPx - 1, xPx)),
    yPx: Math.max(0, Math.min(viewport.heightPx - 1, yPx)),
  };
}
```

### 4. Гүйцэтгэл ба Anti-Slop Стандарт
- **CLI & MCP**: `vibes skill exec computer-use-os-agent-expert <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_verify_gate`.
- **NFR хязгаар**: P99 API Gateway хоцролт `< 85ms`, OpenAPI 3.1 / TypeSpec хатуу схем, RFC 9457 Problem Details алдааны гэрээ, `Idempotency-Key` хэрэгжилт.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: API байхгүй десктоп програм, Citrix/VNC алсын дэлгэц, Electron апп эсвэл олон алхамт вэб UI урсгалыг автоматжуулах шаардлагатай үед.
- **Хэрэгжүүлэх дараалал**:
  1. Агентыг эхлээд Docker Xvfb эсвэл microVM sandbox дотор байрлуулж, egress firewall тохируулна.
  2. Вэб/Electron орчинд AXTree + SoM ID-г тэргүүнд ашиглаж, десктоп орчинд `1000x1000` vision grounding болон OCR-ийг нөөц дохио болгоно.
  3. Төлбөр хийх, файл устгах, нууц үг оруулах зэрэг үйлдэл бүрийг `evaluateActionSafety` маягийн бодлогын шалгалтаар шүүж `REQUIRE_HITL` эсвэл `DENY` болгоно.
  4. Дэлгэцээс авсан текстийг prompt injection шүүлтүүрээр дамжуулсны дараа LLM рүү өгнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Web Scraper]]
- [[Desktop Electron Expert]]
- [[AI LLM Integration Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\computer-use-os-agent-expert\SKILL.md`
