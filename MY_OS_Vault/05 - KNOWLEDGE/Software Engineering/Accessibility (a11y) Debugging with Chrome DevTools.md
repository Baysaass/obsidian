---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/a11y-debugging)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Accessibility (a11y) Debugging with Chrome DevTools

## Гол санаа
Chrome DevTools MCP ашиглан вэб хуудасны хүртээмж (accessibility / a11y)-г `web.dev` удирдамжийн дагуу системтэй шалгах, алдааг илрүүлэх аргачлал юм. Энгийн визуал харагдац ба DOM бүтцээс ялгаатай нь screen reader болон туслах технологиуд **Accessibility Tree**-г уншдаг тул `take_snapshot`, `lighthouse_audit`, `evaluate_script` зэрэг хэрэгслээр бодит семантик бүтэц, keyboard navigation, color contrast болон tap target хэмжээг баталгаажуулах нь чухал.

## Дэлгэрэнгүй

### Үндсэн ойлголтууд (Core Concepts)
- **Page Targeting**: `take_snapshot`, `list_console_messages`, `evaluate_script`, `press_key`, `take_screenshot`, `lighthouse_audit` зэрэг хуудас чиглэсэн tool-үүд нь `pageId` параметр шаарддаг (`list_pages` эсвэл `new_page`-аас авна).
- **Accessibility Tree vs DOM**: Элементийг `CSS opacity: 0`-оор нуух нь `display: none` эсвэл `aria-hidden="true"`-аас өөрөөр screen reader-т нөлөөлдөг. `take_snapshot` нь туслах технологийн "харж" буй Accessibility Tree-г буцаадаг тул семантик бүтцийн үнэн зөв эх сурвалж болдог.
- **web.dev баримт бичиг унших**: `https://web.dev/articles/accessible-tap-targets` гэх мэт нийтлэлийн төгсгөлд `.md.txt` залгаж (`https://web.dev/articles/accessible-tap-targets.md.txt`) цэвэр markdown хувилбарыг унших боломжтой.

### Шалгалтын 8 үе шат (Workflow Patterns)

| № | Шалгалтын чиглэл | Ашиглах хэрэгсэл ба арга | Гол анхаарах зүйл |
|---|---|---|---|
| 1 | **Automated Audit (Lighthouse)** | `lighthouse_audit` (`mode: "navigation"`) | 0–100 оноо (`--experimentalStructuredContent` үед 0–1 `summary.scores[].score`), `report.json`-ийг бүхлээр нь уншилгүй Node.js/jq-ээр шүүх |
| 2 | **Browser Issues & Audits** | `list_console_messages` (`types: ["issue"]`, `includePreservedMessages: true`) | Дутуу label, буруу ARIA атрибут зэрэг Chrome-ийн автомат илрүүлсэн асуудлыг шалгах |
| 3 | **Semantics & Structure** | `take_snapshot` + `take_screenshot` | `h1`, `h2`, `h3` гарчгийн шатлал алгассан эсэх, DOM дараалал визуал унших дараалалтай таарах эсэх |
| 4 | **Labels, Forms & Text Alternatives** | `take_snapshot` + `evaluate_script` | Товч/оролтын талбарууд accessible name-тэй эсэх, зураг `alt` тексттэй эсэх, **Find Orphaned Form Inputs** шалгах |
| 5 | **Focus & Keyboard Navigation** | `press_key` (`"Tab"`, `"Shift+Tab"`) + `take_snapshot` | Keyboard trap байгаа эсэх, focus логик дарааллаар шилжих, modal нээгдэхэд focus дотор нь баригдах (trap) |
| 6 | **Tap Targets and Visuals** | `evaluate_script` (**Measure Tap Target Size**) | `web.dev` стандартаар tap target хамгийн багадаа `48x48` пиксел, хоорондоо хангалттай зайтай байх (`uid` дамжуулна) |
| 7 | **Color Contrast** | `evaluate_script` (**Check Color Contrast**) + `take_screenshot` | Өнгөний ялгарлын харьцаа шалгах; gradient эсвэл зураг дээрх текстийг `take_screenshot`-аар харааны үнэлгээ хийх |
| 8 | **Global Page Checks** | `evaluate_script` (**Global Page Checks**) | Компонент түвшний тестэд орхигддог хуудасны ерөнхий (`document`-level) хүртээмжийн тохиргоо шалгах |

### Стандарт CLI болон JS Snippets
Lighthouse-ийн `report.json`-оос унасан шалгалтуудыг (`selector`, `snippet`) context дүүргэлгүй ялгаж авах:
```bash
node -e "const r=require('<path/to/report.json>'); Object.values(r.audits).filter(a=>a.score!==null && a.score<1).forEach(a=>console.log(JSON.stringify({id:a.id, title:a.title, items:a.details?.items})))"
```

Холбоотой `<label>` эсвэл ARIA нэргүй (orphaned) form input-уудыг `evaluate_script`-ээр илрүүлэх:
```js
() =>
  Array.from(document.querySelectorAll('input, select, textarea'))
    .filter(i => {
      const hasId = i.id && document.querySelector(`label[for="${i.id}"]`);
      const hasAria =
        i.getAttribute('aria-label') || i.getAttribute('aria-labelledby');
      return !hasId && !hasAria && !i.closest('label');
    })
    .map(i => ({
      tag: i.tagName,
      id: i.id,
      name: i.name,
      placeholder: i.placeholder,
    }));
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Семантик HTML, ARIA label, focus state, гарын навигаци (keyboard navigation), tap target хэмжээ болон өнгөний ялгарал (color contrast)-ийг амьд хөтөч дээр шалгах үед.
- **Хэрэгжүүлэх дараалал**: Эхлээд `lighthouse_audit` болон `list_console_messages`-ээр суурь асуудлуудыг илрүүлж, дараа нь `take_snapshot`-аар Accessibility Tree ба гарын фокусыг шалгаад, эцэст нь `evaluate_script` snippet-үүдээр form label, tap target, contrast-ийг баталгаажуулна. Gradient дэвсгэр дээр автомат шалгалт ажиллахгүй бол `take_screenshot`-аар харааны шалгалт хийнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Accessibility Testing Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\a11y-debugging\SKILL.md`
