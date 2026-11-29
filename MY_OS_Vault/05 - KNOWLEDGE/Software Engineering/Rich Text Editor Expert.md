---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/rich-text-editor-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Rich Text Editor Expert

## Гол санаа
Веб аппликейшнд бүтээгдэхүүний түвшний баялаг текст засварлагч (Rich Text / WYSIWYG editor) нэвтрүүлэхэд **Tiptap v2**, **Lexical**, болон **ProseMirror** гэсэн үндсэн шийдлүүдээс хэрэглээний зорилгод нийцүүлэн сонгох нь чухал байдаг. Зөв архитектур нь өргөтгөл бүтээх (custom nodes/marks, slash commands, mentions), бодит цагийн хамтын ажиллагаа (Yjs CRDT), сериалчлал (HTML, JSON, Markdown, Portable Text) болон XSS-ээс хамгаалсан аюулгүй байдлыг нэгэн зэрэг хангадаг.

## Дэлгэрэнгүй

### 1. Editor сонголтын харьцуулалт
| Шалгуур | Tiptap v2 | Lexical (Meta) | ProseMirror |
| :--- | :--- | :--- | :--- |
| **Abstraction Level** | High | Medium | Low |
| **Framework** | React, Vue, vanilla | React (үндсэн) | Vanilla JS |
| **Extension Ecosystem** | 50+ өргөтгөл (хамгийн баялаг) | Өсөж буй | Community-д суурилсан |
| **Collaboration** | Yjs суурилагдсан | Yjs plugin | `prosemirror-collab` + Yjs |
| **Performance** | Өндөр | Маш өндөр | Өндөр |
| **Learning Curve** | Бага–дунд | Дунд–өндөр | Өндөр |
| **Тохиромжтой тохиолдол** | Ихэнх апп, CMS | Өндөр ачаалалтай мессеж | Бүрэн тусгай засварлагч |

- **Ерөнхий зөвлөмж**: Нийт тохиолдлын ~90%-д **Tiptap v2**, өндөр хурдтай мессежийн апп-д **Lexical**, харин бүрэн доод түвшний хяналт шаардлагатай үед л **ProseMirror** ашиглана.

### 2. Гол хэрэгжүүлэлтийн загварууд
- **Tiptap v2 + Yjs Collaboration (React)**: Хамтран засварлах үед `StarterKit.configure({ history: false })` гэж локал undo/redo түүхийг унтрааж, `Collaboration.configure({ document: ydoc })` ашиглана. Мөн `Image.configure({ inline: true, allowBase64: false })` тохиргоогоор base64 зураг шууд хадгалахаас сэргийлнэ.

```tsx
import { useEditor, EditorContent } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import Placeholder from '@tiptap/extension-placeholder';
import Image from '@tiptap/extension-image';
import Link from '@tiptap/extension-link';
import Collaboration from '@tiptap/extension-collaboration';
import * as Y from 'yjs';

const ydoc = new Y.Doc();

const editor = useEditor({
  extensions: [
    StarterKit.configure({ history: false }),
    Placeholder.configure({ placeholder: 'Start writing...' }),
    Image.configure({ inline: true, allowBase64: false }),
    Link.configure({ openOnClick: false, autolink: true }),
    Collaboration.configure({ document: ydoc }),
  ],
  onUpdate: ({ editor }) => onUpdate(editor.getJSON()),
});
```

- **Custom Slash Commands (Tiptap)**: `@tiptap/core`-ийн `Extension.create` болон `@tiptap/suggestion`-ийг `char: '/'` тохиргоотой холбож команд шүүлт ба `editor.chain().focus()...run()` үйлдлийг гүйцэтгэнэ.
- **Lexical (React)**: `LexicalComposer`, `RichTextPlugin`, `ContentEditable`, `HistoryPlugin`, `AutoFocusPlugin` болон бүртгэсэн зангилаанууд (`HeadingNode`, `QuoteNode`, `ListNode`, `ListItemNode`, `CodeNode`) дээр суурилна.

### 3. Чанар, UI ба аюулгүй байдлын инвариантууд
- **Аюулгүй байдал ба хадгалалт**: Рендер хийгдсэн HTML гаралт дээр 100% **DOMPurify** ариутгал (`0 XSS vectors`), өгөгдлийн санд `0 inlined base64 images`, мөн `autosave debounce >= 300ms` байх ёстой.
- **UI & Anti-Slop стандарт**: Хоосон параграф хуримтлагдах, стильгүй placeholder анивчих, ажиллахгүй форматлах товчлуур үлдэхээс сэргийлнэ (`anti-slop`). 5-state interactive contract, `tabular-nums`, crisp 1px borders, уншигдахуйц өргөн (`max-w-prose`) баталгаажуулж `vibes verify-gate`, `node scripts/check-anti-slop.js --strict` шалгалтаар оруулна.
- **Системийн уялдаа**: `design-system-architect` (toolbar/bubble menu), `ui-ux-pro-max` (типографи), `realtime-collaboration-expert` (Yjs/Automerge CRDT), `form-validation-expert`, `headless-cms-expert`, `file-upload-media-expert` (зураг/видео байршуулалт).

## Практикт хэрэглэх нь
- Веб аппликейшнд WYSIWYG буюу баялаг текст засварлагч шинээр нэмэх үед.
- Олон хэрэглэгч зэрэг засварлах (collaborative document editing) боломж бүтээх үед.
- Mention (`@`), slash command (`/`), эсвэл медиа embed зэрэг тусгай өргөтгөл хөгжүүлэх үед.
- Tiptap, Lexical, ProseMirror-ийн хооронд технологийн сонголт хийх болон HTML/JSON/Markdown/Portable Text сериалчлал шийдэх үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Realtime Collaboration Expert]]
- [[Design System Architect]]
- [[Senior Frontend]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\rich-text-editor-expert\SKILL.md`
