---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/video)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/branding
---

# Video

## Гол санаа
Энэхүү ур чадвар нь AI видео үүсгүүр, AI аватар болон програмчилсан (programmatic) видео фреймворк ашиглан маркетингийн видео контентыг үр ашигтай, давтагдахуйц байдлаар бүтээх арга зүйг тодорхойлдог. Бүтээгдэхүүний танилцуулга, тайлбар видео, сошиал клип эсвэл зар сурталчилгаа хийхэд зорилго, платформ болон техникийн орчноос хамааран хамгийн зөв үйлдвэрлэлийн аргыг сонгох нь чухал. Ялангуяа код дээр суурилсан **Hyperframes (HTML)** болон **Remotion (React)** нь олон хувилбараар, өгөгдөлд суурилан видеог автоматаар рендер хийхэд тохиромжтой.

## Дэлгэрэнгүй

### 1. Эхлэхийн өмнөх контекст шалгалт
Ажил эхлүүлэхийн өмнө төслийн орчинд `.agents/product-marketing.md` (эсвэл `.claude/product-marketing.md`, `product-marketing-context.md`) болон `.agents/brand.md` / `.agents/design.md` файлууд байгаа эсэхийг шалгаж, өнгө, фонт, лого, motion хэв маягийг шууд уншина. Үндсэн 3 бүлэг мэдээллийг тодруулна:
1. **Video Goal**: Төрөл (demo, explainer, testimonial, social clip, ad, tutorial), зорилтот платформ (YouTube, TikTok/Reels/Shorts, website, ads, sales deck), урт.
2. **Production Approach**: Хөтлөгч хэрэгтэй эсэх (AI avatar, voiceover, screen recording), бэлэн материал (screenshots, logos, product UI), AI-generated B-roll шаардлагатай эсэх, нэг удаагийн эсвэл давтагдах template эсэх.
3. **Technical Context**: Tech stack (Node.js, Python гэх мэт), видео хэрэгслийн API key, төсвийн хязгаарлалт.

### 2. Видео бүтээх 4 үндсэн арга барил
| Арга барил | Тохирох зорилго | Хэрэгслүүд | Хэзээ сонгох вэ |
| :--- | :--- | :--- | :--- |
| **Programmatic** | Загварчилсан, өгөгдөлд суурилсан, бөөнөөр үйлдвэрлэх | Remotion, Hyperframes | Бүтээгдэхүүний шинэчлэлт, хувьчилсан видео, тогтмол контент |
| **AI Generation** | Текст/зураг prompt-оос шинэ дүрс үүсгэх | Veo, Runway, Kling, Seedance | B-roll, hero shot, бодитоор зураг авах боломжгүй дүрслэл |
| **AI Avatars** | Зураг авалтгүйгээр ярьдаг хөтлөгч бүтээх | HeyGen, Synthesia | Тайлбар, хичээл, олон хэлний контент |
| **Editing/Repurposing** | Урт видеог богино клип болгон хэрчих | Descript, Opus Clip, CapCut | Подкаст/вебинар → сошиал клип |

### 3. Програмчилсан видео: Hyperframes ба Remotion
Хоёр хэрэгсэл хоёулаа headless browser ашиглан вэб хуудсыг видео болгон рендерлэдэг боловч бичих хэл болон цагийн удирдлагаараа ялгаатай:

- **Hyperframes (HTML/CSS/JS — HeyGen-ий open-source фреймворк)**:
  - Нэг HTML файл нь composition болно (`data-composition-id`, `data-duration`, `data-width`, `data-height`).
  - Дэлгэц дээрх элемент бүрийг `class="clip"` (`data-start`, `data-duration`, `data-track-index`) хэлбэрээр тэмдэглэж, `window.__timelines`-д бүртгэгдсэн зогсоосон (paused) GSAP timeline-аар хөдөлгөөнийг удирдана.
  - CLI командууд:
    ```bash
    npx hyperframes init my-video && cd my-video
    npx hyperframes preview
    npx hyperframes render -o output.mp4
    ```
  - Кодоос рендер хийхэд `@hyperframes/producer` (`createRenderJob` + `executeRenderJob`) ашиглана.
- **Remotion (React / TypeScript)**:
  - `npx create-video@latest` ашиглан эхлүүлнэ.
  - Composition нь `useCurrentFrame()`-ээр одоогийн кадрын дугаарыг уншиж, `<AbsoluteFill>` болон `<Sequence from={...}>` компонентуудаар UI рендерлэдэг React компонент байна.
- **Сонгох шалгуур**: Бэлэн HTML/CSS/browser animation байвал **Hyperframes**, бэлэн React codebase байвал **Remotion** сонгоно.

### 4. Түгээмэл алдаа ба Хэрэгслийн интеграци
- Сошиал платформд 9:16, YouTube/вэбсайтад 16:9, feed-д 1:1 харьцаа баримтална.
- **Over-producing**: Ялангуяа TikTok дээр хэт өнгөлсөн биш, бодит мэт контент илүү гүйцэтгэлтэй байдаг.
- **Cropping the product**: Дэлгэц дүүрэн зураг дээр push-in хийхэд бүтээгдэхүүний ирмэг ба лого таслагддаг тул зургийг захын зайтай (margin) байрлуулж, zoom-ийг бага байлга.
- **Tool Integrations**: HeyGen (AI avatars, MCP дэмжлэгтэй), Hyperframes (Programmatic), Remotion (Programmatic), Runway (AI generation).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Маркетингийн видео, бүтээгдэхүүний demo, сошиал клип эсвэл код ашиглан олон хувилбартай видео автоматаар үйлдвэрлэх шаардлага тулгарахад ашиглана.
- **Хэрэгжүүлэх алхам**:
  1. Эхлээд `.agents/product-marketing.md` болон `.agents/brand.md` файлуудаас брэндийн өнгө, фонт, лого, мессежийг тат.
  2. Зорилго ба давтамжаас хамааран Programmatic (Hyperframes/Remotion), AI Generation, AI Avatars эсвэл Repurposing аргын алийг ашиглахаа шийд.
  3. Платформын харьцаа (9:16, 16:9, 1:1) болон бүтээгдэхүүний лого, ирмэг таслагдахгүй байх зайг шалга.
  4. Скрипт, сошиал стратеги эсвэл зар сурталчилгааны хувилбартай хослуулах бол `social`, `ad-creative`, `copywriting`, `marketing-psychology` ур чадваруудтай уялдуул.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Branding & Design]]
- [[Visual UI Auditor]]
- [[Copywriting]]
- [[Social]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\video\SKILL.md`
