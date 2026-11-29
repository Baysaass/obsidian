---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/browser-automation-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Browser Automation Expert

## Гол санаа
**Browser Automation Expert** нь **Stagehand v0.4+**, **Browser-Use**, болон **Playwright Stealth** зэрэг орчин үеийн agentic веб автоматжуулалтын фреймворкуудыг Vision LLM-тэй хослуулан хүний оролцоогүйгээр вебийг ойлгох, чиглүүлэх, нарийн төвөгтэй урсгалуудыг гүйцэтгэх бие даасан веб агентуудыг (autonomous web agents) бүтээх стандарт юм. Энэ нь хэврэг CSS/XPath селектор дээр суурилсан уламжлалт автоматжуулалтаас татгалзаж, семантик DOM ойлголт, anti-bot илрүүлэлтээс зайлсхийх техник, мөн пикселийн түвшний **Visual QA** шалгалтыг нэгтгэдэг. Ингэснээр агентууд зөвхөн код бичиж таамаглах бус, бодит дэлгэцийн зургийг (`screenshot`) харж UI/CSS алдааг бие даан баталгаажуулах чадвартай болдог.

## Дэлгэрэнгүй

### 1. Үндсэн гүйцэтгэлийн чадварууд (Core Capabilities)
| Чиглэл | Технологи ба аргачлал | Зорилго ба давуу тал |
| :--- | :--- | :--- |
| **Autonomous Execution Frameworks** | **Stagehand v0.4+** (`page.act()`, `page.extract()`, `page.observe()`), **Browser-Use** | Хэврэг CSS/XPath селектор ашиглахгүйгээр байгалийн хэлээр DOM-той харилцах, accessibility tree болон visual bounding box ашиглан олон алхамт зорилго биелүүлэх. |
| **Evasion & Anti-Bot Bypassing** | **Playwright Stealth**, **Fingerprint Masking**, **Human Behavior Mimicry** | `navigator.webdriver`-ийг нуух, Datadome/Cloudflare Turnstile/Kasada хамгаалалтыг тойрох, Canvas/WebGL/AudioContext/WebRTC хурууны хээ хуурамчаар үүсгэх, Bezier муруй хулганы хөдөлгөөн ба органик бичилтийн хэмнэл оруулах. |
| **Visual QA & Layout Diffing** | **Gemini 4 Argon/Pro Vision** (fallback: **Gemini 3.8 Flash Vision**), **Claude Sonnet 5.5 Vision** | Өндөр нарийвчлалтай viewport screenshot дээр visual regression аудит, layout drift илрүүлэлт, өнгөний ялгарал (`contrast`), modal давхцал шалгах. |

### 2. Бүтээгдэхүүний стандарт кодын загварууд (Canonical Implementation Recipes)

**Stagehand v0.4+ (TypeScript) — Семантик үйлдэл ба Zod бүтэцлэгдсэн өгөгдөл таталт:**
```typescript
import { Stagehand } from '@browserbase/stagehand';
import { z } from 'zod';

const stagehand = new Stagehand({
  env: 'LOCAL',
  modelName: 'claude-sonnet-5.5-20261022',
});
await stagehand.init();
const page = stagehand.page;

try {
  await page.goto('https://example-store.com');
  await page.act({ action: `Search for "${targetProduct}" in the search input and press Enter` });
  const productData = await page.extract({
    instruction: 'Extract the top 3 product names, prices, and availability status',
    schema: z.object({
      products: z.array(z.object({
        title: z.string(),
        price: z.string(),
        inStock: z.boolean(),
      })),
    }),
  });
} finally {
  await stagehand.close();
}
```

**Browser-Use (Python) — Vision-тэй олон алхамт агент:**
```python
from browser_use import Agent
from langchain_google_genai import ChatGoogleGenerativeAI

llm = ChatGoogleGenerativeAI(model="gemini-3.8-flash", temperature=0.1)
agent = Agent(task=goal, llm=llm, use_vision=True, max_actions_per_step=3)
result = await agent.run(max_steps=25)
```

### 3. Visual QA давталт ба Хатуу хязгаарлалтууд (Visual QA Loop & Hard Guardrails)
**The Visual QA Loop (5 алхам):**
1. **Code**: HTML/CSS/React компонент бичнэ.
2. **Serve**: Орон нутгийн dev серверийг background-д асаана.
3. **Capture**: Mobile (`375px`), Tablet, Desktop (`1280px`) viewport хэмжээнүүдээр Playwright/Puppeteer эсвэл `browser_subagent`-аар screenshot авна.
4. **Analyze**: Зургийг Vision LLM ашиглан харааны шатлал, contrast, тэгшилгээг шинжилнэ.
5. **Correct**: Код юу хэлж байгаагаас үл хамааран бодит харагдсан дүрс дээр үндэслэн margin, padding, flexbox зөрүүг засна.

**4 Хатуу инвариант (Hard Guardrails):**
1. **Zero Blind CSS Guessing**: UI загварчлалыг `375px` mobile болон `1280px` desktop хэмжээнд screenshot авч нүдээр/Vision-ээр баталгаажуулалгүй дуусгахыг хатуу хориглоно.
2. **Stealth Fingerprint Masking**: Гадаад домэйн дээр ажиллах үед `navigator.webdriver`-ийг нууж, бодит viewport болон Bezier курсорын хөдөлгөөн заавал тохируулна.
3. **Structured Zod Schema Parsing**: Stagehand/Playwright-аар татсан өгөгдлийг түүхий текстээр бус заавал хатуу `Zod` схемээр (`page.extract({ schema })`) шалгаж буцаана.
4. **Deterministic Cleanup**: Санах ойн алдагдал болон өнчин Chromium процесс үлдээхгүйн тулд `browser.close()` / `context.close()` дуудалтыг заавал `finally` блок дотор баталгаажуулна (`max_steps <= 30`, workflow completion rate >= 95%, visual diff tolerance <= 0.5%).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Динамик JS-rendered веб хуудсууд дээр бүтэцлэгдсэн өгөгдөл татах, олон алхамт форм бөглөх, эсвэл вэб урсгал автоматжуулах үед.
  - Хэрэглэгч *"CSS засаад өг, товч зөрчихсөн байна"*, *"Mockup-тай яг ижил болго"*, *"Mobile дэлгэц дээр responsive эсэхийг шалга"* гэж хүссэн үед Visual QA горимыг идэвхжүүлнэ.
- **Практик зөвлөмж**:
  - Хязгааргүй давталтаас сэргийлж үргэлж `max_steps <= 30` хязгаар тавьж, эгзэгтэй шилжилтийн цэг бүр дээр screenshot авч Vision шалгалт хий.
  - E2E тест болон визуал аудит хийхдээ `e2e-testing-expert`, `visual-ui-auditor`, `accessibility-testing-expert`, болон `web-scraper` skill-үүдтэй хослуулан ажиллуул (`vibes skill exec browser-automation-expert <audit|eval|verify|generate|blueprint>`).

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[E2E Testing Expert]]
- [[Visual UI Auditor]]
- [[Web Scraper]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\browser-automation-expert\SKILL.md`
