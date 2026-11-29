---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/generative_ui)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Antigravity Generative UI & Interactive Surfaces

## Гол санаа
**Generative UI** нь энгийн текст болон Markdown-аас давсан интерактив диаграмм, өгөгдлийн дүрслэл, хяналтын самбар, сургалтын интерактив UI виджетийг чат дотор шууд (inline) эсвэл бие даасан artifact хэлбэрээр HTML/Tailwind/JS-ээр үүсгэж харуулах аргачлал юм. Энэ нь хэрэглэгчид нарийн төвөгтэй мэдээллийг харааны болон интерактив байдлаар хурдан ойлгуулах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Ажлын урсгал (Workflow)
1. **HTML Artifact үүсгэх**: Shell эсвэл Python скриптээр биш, зөвхөн native файл үүсгэх tool (`write_file`) ашиглан `.html` файлыг artifact хавтсанд хадгална (`ArtifactMetadata`-д `UserFacing: true`, `RequestFeedback: false` тохируулна).
2. **Inline шигтгэх (сонголтоор)**: Хэрэв чат дотор шууд харагдах виджет бол хариундаа `<agent-embed>` таг оруулна:

```html
<agent-embed src="file:///<artifact_path>/widget.html"></agent-embed>
```

### 2. Байршлын сонголт: Inline ба Standalone

| Шалгуур | Inline Embed (`<agent-embed>`) | Standalone Side-Pane Artifact |
|---|---|---|
| **Өндөр** | Хамгийн ихдээ `800px` viewport (тохиромжтой нь `<= 450px`) | `> 450px` буюу бүтэн хуудасны орон зай шаардсан үед |
| **Хэрэглээ** | Богино интерактив тохируулга, график, жижиг симуляци | Олон табтай dashboard, өргөн хүснэгт, бүрэн хэмжээний explorer |
| **Загварчлал** | Flush inline layout: `<body class="bg-transparent ... p-0 m-0">`, гадна card хайрцаггүй | Solid background (`bg-[var(--background)]`) болон `bg-[var(--card)] border border-[var(--border)]` карт бүлэглэл |
| **Хариу дахь холболт** | `<agent-embed>` таг ашиглана (`height` атрибут тавихгүй, учир нь үл тоогддог) | `<agent-embed>` ашиглахгүй, artifact-ийн холбоосыг текстээр дурдана |

### 3. CSP хязгаарлалт ба Tailwind CSS
- Гаднын бүх CDN-ийг Content Security Policy (CSP) хаадаг бөгөөд зөвхөн зөвшөөрөгдсөн ганц gstatic Tailwind скриптийг `<head>` хэсэгт оруулна:

```html
<script src="https://www.gstatic.com/antigravity/web/dev/tailwindcss.min.js"></script>
```

### 4. Системийн сэдэв (Theming) ба Semantic Tokens
Iframe контейнер нь `margin: 0`, `padding: 0`, тунгалаг дэвсгэр, `--foreground` текст, болон `14px` үндсэн текстийн хэмжээг автоматаар тохируулдаг. Хамгийн бага текстийн хэмжээ `12px` (`text-xs`) байна.

- **Зөвшөөрөгдсөн Semantic Tokens**:
  - **Гадаргуу (Surfaces)**: `--background`, `--content`, `--card`, `--sidebar`
  - **Хүрээ (Borders)**: `--card-border`, `--border`
  - **Текст**: `--foreground`, `--muted-foreground`, `--placeholder`, `--code-foreground`
  - **Төлөв ба өнгө (Accents & Status)**: `--primary` / `--primary-foreground`, `--secondary` / `--secondary-foreground`, `--accent`, `--link`, `--success`, `--warning`, `--error`
  - **График (Chart series)**: `--chart-1` – `--chart-6`
- **Хориглох зүйлс**:
  - Хатуу кодчилсон өнгө (`bg-slate-900`, `text-white`) ашиглахгүй (Light/Dark горимд контраст эвдэрнэ).
  - `:root` дээр локал өнгөний fallback зарлахгүй, мөн `var(--vscode-*)` эсвэл `var(--app-*)` дотоод токен ашиглахгүй.

### 5. Стандарт Inline Boilerplate & Canvas Theme Sync

```html
<!DOCTYPE html>
<html>
<head>
  <script src="https://www.gstatic.com/antigravity/web/dev/tailwindcss.min.js"></script>
</head>
<body class="bg-transparent text-[var(--foreground)] antialiased p-0 m-0">
  <div class="py-2 space-y-3">
    <div class="flex items-center justify-between gap-4 pb-2 border-b border-[var(--card-border)] text-xs">
      <label class="text-[var(--muted-foreground)] flex items-center gap-2">
        Concurrency
        <input id="workers" type="range" min="1" max="32" value="8" class="accent-[var(--primary)]" />
      </label>
      <span id="readout" class="font-mono tabular-nums text-[var(--foreground)]">8 workers</span>
    </div>
    <div id="chart" class="w-full"></div>
  </div>
</body>
</html>
```

- **Canvas-ийн сэдэв шинэчлэлт**: `<canvas>` ашиглах үед `document.documentElement.classList.contains('light')` эсвэл `getComputedStyle(document.documentElement)` ашиглан өнгөө авч, `window.addEventListener('themechange', draw)` эвентээр төлөвийг алдалгүй дахин зурна.
- **Чухал хэмжээний анхааруулга**: Inline виджетийн дээд контейнер дээр хэзээ ч `h-screen`, `min-h-screen`, `100vh`, эсвэл `height: 100%` ашиглаж болохгүй; iframe-ийн өндөр контентоос хамаарч тооцоологддог тул виджет нарийсаж эвдэрдэг. Оронд нь padding ашиглан зай авна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - Статик текст эсвэл Mermaid диаграммаас илүү интерактив тооцоолуур, слайдертай симуляци, динамик график, эсвэл харааны тайлбар шаардлагатай үед.
- **Хэрэгжүүлэх зөвлөмж**:
  - Чат дахь тайлбарыг виджет дотор давхар бичихгүй, хэсгүүдийг гадна картын оронд `border-[var(--card-border)]` тусгаарлагчаар зааглана.
  - Тоон үзүүлэлтүүдэд `font-mono tabular-nums` ашиглаж утга өөрчлөгдөхөд байрлал чичиргээ үүсгэхгүй байна.
  - Хэрэв inline виджет `450px`-ээс хэтэрч дотроо scroll хийх шаардлагатай бол тэр даруй Standalone artifact болгон хувиргана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Ephemeral Generative UI Architect]]
- [[Design System Architect]]
- [[Visual UI Auditor]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\generative_ui\SKILL.md`
