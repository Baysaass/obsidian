---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/global-a11y-i18n-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Global a11y i18n Expert

## Гол санаа
**Global a11y i18n Expert** нь веб аппликейшнийг **WCAG 2.2 Level AA** хүртээмжийн стандарт болон орчин үеийн олон хэлний (**i18n**) архитектурт нийцүүлэн бүтээх үйлдвэрлэлийн стандарт юм. Энэ нь семантик HTML элемент ашиглах, гар болон дэлгэц уншигчийн бүрэн дэмжлэг, төрөлжсөн орчуулгын схем (`next-intl`), хоёр чиглэлтэй (LTR болон RTL) дэлгэцийн байршлын **CSS Logical Properties**, мөн цагийн бүсээс хамааралгүй орон нутгийн форматлалтыг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. Хүртээмжийн үндсэн хуулиуд ба Семантик HTML (WCAG 2.2 AA)
1. **Mandatory Semantic Interactive Elements (Zero Div-As-Button)**:
   - Интерактив үйлдэл бүр `<button>`, `<a>`, `<dialog>`, `<nav>` зэрэг уугуул семантик таг эсвэл гарны удирдлагатай (`Tab`, `Enter`, `Space`) + ARIA үүрэг бүхий headless primitive ашиглана. `<div onClick>` эсвэл `<span onClick>` ашиглахыг хатуу хориглоно.
2. **Text Contrast & Focus Visibility**:
   - Энгийн текстийн өнгөний ялгарал (contrast ratio) $\ge 4.5:1$, том текстийнх $\ge 3:1$ байна.
   - Ил харагдах орлуулах `:focus-visible` индикаторгүйгээр `outline: none` эсвэл `outline-none` тавихыг хориглоно.
3. **HTML5 Native `<dialog>` ашигласан Accessible Modal**:
   - `dialog.showModal()` нь браузерын уугуул focus-trap болон backdrop удирдлагыг автоматаар хангадаг.

```tsx
'use client';
import { useEffect, useRef } from 'react';

interface ModalProps {
  isOpen: boolean;
  onClose: () => void;
  title: string;
  children: React.ReactNode;
}

export function AccessibleModal({ isOpen, onClose, title, children }: ModalProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (isOpen && !dialog.open) dialog.showModal();
    else if (!isOpen && dialog.open) dialog.close();
  }, [isOpen]);

  return (
    <dialog
      ref={dialogRef}
      onClose={onClose}
      aria-labelledby="modal-title"
      className="rounded-xl border border-slate-200 bg-white p-6 shadow-xl backdrop:bg-slate-950/50 max-w-lg w-full outline-none"
    >
      <div className="flex items-center justify-between border-b border-slate-100 pb-3">
        <h2 id="modal-title" className="text-lg font-bold text-slate-900">{title}</h2>
        <button
          onClick={onClose}
          aria-label="Close dialog"
          className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-100 hover:text-slate-700 focus-visible:ring-2 focus-visible:ring-slate-950"
        >
          ✕
        </button>
      </div>
      <div className="mt-4">{children}</div>
    </dialog>
  );
}
```

### 2. Type-Safe i18n (`next-intl`) ба Орон нутгийн форматлалт
- UI бүрэлдэхүүн хэсэгт хэрэглэгчид харагдах текстийг шууд хатуу бичих (hardcode) эсвэл түлхүүр дутуу үед хоосон/түүхий түлхүүр харуулахыг хориглоно; заавал `useTranslations()` / `t('key')` ашиглана.

```typescript
// src/i18n/request.ts (Next.js 16)
import { getRequestConfig } from 'next-intl/server';
import { notFound } from 'next/navigation';

export const locales = ['en', 'id', 'ar'] as const;

export default getRequestConfig(async ({ locale }) => {
  if (!locales.includes(locale as any)) notFound();
  return {
    messages: (await import(`../../messages/${locale}.json`)).default,
  };
});
```

- Валют ба огноог уугуул `Intl.NumberFormat` болон `Intl.DateTimeFormat` API-аар форматлана (UTC өгөгдлийг тодорхой `timeZone`-оор хөрвүүлнэ):

```typescript
export function formatCurrency(amountCents: number, locale = 'id-ID', currency = 'IDR') {
  return new Intl.NumberFormat(locale, {
    style: 'currency',
    currency,
    minimumFractionDigits: 0,
  }).format(amountCents / (currency === 'IDR' ? 1 : 100));
}

export function formatLocalizedDate(date: Date | string, locale = 'id-ID') {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: 'long',
    timeStyle: 'short',
    timeZone: 'Asia/Jakarta',
  }).format(new Date(date));
}
```

### 3. RTL дэмжлэг ба CSS Logical Properties
Араб, Еврей зэрэг баруунаас зүүн тийш (RTL) уншдаг хэлийг дэмжихийн тулд физик чиглэлийн (`left`, `right`) шинж чанарын оронд логик шинж чанарыг заавал ашиглана:

```css
/* Буруу: RTL горимд эвдэрнэ */
.card-bad {
  margin-left: 16px;
  text-align: left;
  border-left: 2px solid #0f172a;
}

/* Зөв: LTR болон RTL горимд автоматаар эргэнэ */
.card-good {
  margin-inline-start: 1rem;
  text-align: start;
  border-inline-start: 2px solid #0f172a;
}
```

### 4. Чанарын шаардлага, CLI ба Интеграци
- **NFR Зорилт**: WCAG 2.2 AA 100% нийцэл (0 `axe-core` ноцтой зөрчил), 100% type-safe i18n түлхүүрийн хамралт, бүх интерактив элементэд `aria-label` бүрэн байх, RTL-д CSS logical properties мөрдөх.
- **UI Гар урлалын шаардлага**: 5-төлөвт интерактив контракт, `tabular-nums`, нарийн `1px` хүрээ ба диск рүү бичихээс өмнөх `vibes visual-audit` шалгалт.
- **SaaT CLI & MCP**: `vibes skill exec global-a11y-i18n-expert <audit|eval|verify|generate|blueprint>` | MCP: `vibes_skill_dispatch`, `vibes_visual_audit`, `vibes_ast_query`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**:
  - Энтерпрайз болон төрийн байгууллагын системд хуулийн дагуу WCAG 2.2 AA шаардлага хангах үед.
  - Next.js 16 App Router дээр олон хэлний чиглүүлэлт (`/en`, `/id`, `/ja`, `/ar`) болон RTL дэмжлэг нэмэх үед.
  - Гарны навигацийн focus trap, screen reader-ийн алдааг засах, эсвэл олон орны валют/огноог форматлах үед.
- **Хэрэгжүүлэх зөвлөмж**: `accessibility-testing-expert`-ээр CI/CD дотор `axe-core` болон `Pa11y` тестийг автоматжуулж, `visual-ui-auditor`-оор өнгөний ялгарал ба focus хүрээний харагдацыг давхар баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Accessibility Testing Expert]]
- [[Design System Architect]]
- [[Next.js App Router Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\global-a11y-i18n-expert\SKILL.md`
