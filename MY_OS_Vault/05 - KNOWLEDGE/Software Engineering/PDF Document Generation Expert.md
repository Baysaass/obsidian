---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/pdf-document-generation-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# PDF Document Generation Expert

## Гол санаа
Орчин үеийн веб backend болон serverless орчинд нэхэмжлэх (invoice), татварын баримт, санхүүгийн тайлан болон гэрчилгээг өндөр нарийвчлалтай **PDF** хэлбэрээр үүсгэхдээ диск рүү түр файл бичихгүйгээр шууд санах ойн буфер (**in-memory streaming buffer**) ашиглах нь гүйцэтгэл ба аюулгүй байдлын үндэс юм. Puppeteer/Chromium (>50MB) хүнд байдаг serverless орчинд `@react-pdf/renderer`, хэт хурдан Typst/WASM хөрвүүлэлт эсвэл `pdf-lib` ашиглах нь санах ойг хэмнэж $< 600\text{ms}$ хоцрогдолтой ажиллах боломжийг олгодог. Мөн санхүүгийн баримт бичгийн найдвартай байдлыг **tabular numerals**, монохром/slate өнгөний палитр (Anti-Slop стандарт), SHA-256 бүрэн бүтэн байдлын лац болон tenant тусгаарлалтаар баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Хатуу хязгаарлалтууд (Hard Guardrails & Invariants)
1. **In-Memory Streaming Buffer (Zero Temporary Disk Spills)**:
   - Serverless PDF үүсгэлт нь заавал `renderToBuffer()` эсвэл HTTP response stream рүү шууд бичнэ. `/tmp/invoice.pdf` зэрэг локал диск рүү түр файл хадгалж санах ой/хадгалалт алдахыг хатуу хориглоно.
2. **Deterministic Font Registration & Embedding**:
   - `@react-pdf/renderer`-т ашиглах тусгай фонтуудыг (`TrueType`/`WOFF`) заавал локал статик файл эсвэл багцалсан эх сурвалжаас `Font.register()` хийж суулгана; хүсэлтийн үед гадаад HTTP-ээс баталгаагүй татахыг хориглоно.
3. **Tabular Numerals for Financial Alignment**:
   - Мөнгөн дүн, нэхэмжлэхийн мөрүүд, санхүүгийн хүснэгтэд тоонууд босоо тэнхлэгт яг давхцаж харагдахын тулд `tabular-nums` (`font-variant-numeric: tabular-nums`) хэв маягийг заавал зарлана.
4. **Strict Document Access Authorization Gate**:
   - Нэхэмжлэх, татварын баримт зэрэг эмзэг баримт олгох endpoint нь render хийхийн өмнө хэрэглэгчийн эрх болон **tenant isolation** (`WHERE tenant_id = current_tenant`) шалгалтыг заавал хийнэ.

### 2. Санхүүгийн баримтын 3 алтан дүрэм & Anti-Slop стандарт
- **Мэргэжлийн Slate/Monochrome палитр**: Банк, FinTech-ийн итгэл төрүүлэхүйц `#0f172a`, `#1e293b`, `#64748b`, `#e2e8f0` зэрэг цэвэр өнгө, хурц `1px` хүрээ ашиглана (ерөнхий нил ягаан градиент эсвэл илүү сүүдэр ашиглахгүй).
- **Жигд өргөнтэй тоо (Tabular Numerals)**: Үнэ болон нийлбэр дүнгийн арвантын бутархай яг нэг шугамд зөрөхгүй байрлана.
- **Түр файлгүй Buffer дамжуулалт**: Next.js App Router-ийн API route дээр `pdfBuffer`-ийг `Content-Type: application/pdf`, `Content-Disposition: inline; filename="..."`, `Cache-Control: private, max-age=3600` header-тэйгээр шууд буцаана.

### 3. Каноник загварууд

#### `@react-pdf/renderer` ашиглан санах ойд PDF бэлтгэх
```tsx
import { Document, Page, Text, View, StyleSheet, renderToBuffer } from '@react-pdf/renderer';

export async function generateInvoicePdfBuffer(invoice: InvoiceData): Promise<Buffer> {
  return await renderToBuffer(<InvoiceDocument invoice={invoice} />);
}
```
Хуудасны хэмжээг `size="A4"` (эсвэл Letter) болгож, `headerRow`, `table`, `tableHeader` (`#f8fafc`), `tableRow` (`borderBottomWidth: 1, borderColor: '#f1f5f9'`), `grandTotal` (`borderTopWidth: 1, borderColor: '#0f172a'`) бүтцээр зохион байгуулна.

#### Криптограф бүрэн бүтэн байдлын лац (Tamper-Seal & Hash Manifest)
Үүсгэсэн PDF буферийн өөрчлөгдөөгүй байдлыг баталгаажуулахын тулд SHA-256 digest үүсгэж хадгална:

```typescript
import { createHash } from 'node:crypto';

export function computePdfIntegritySeal(documentId: string, pdfBuffer: Buffer) {
  const sha256Digest = createHash('sha256').update(pdfBuffer).digest('hex');
  return {
    documentId,
    sha256Digest,
    byteLength: pdfBuffer.byteLength,
    issuedAtIso: new Date().toISOString(),
  };
}
```

### 4. NFR шаардлага ба Интеграцчилал
- **Гүйцэтгэлийн зорилт**: PDF үүсгэлтийн хоцрогдол $< 600\text{ms}$, диск рүү бичих үйлдэл $0$, баримтын endpoint дээр $100\%$ tenant зөвшөөрөл шалгалт.
- **Синерги**: Имэйл хавсралт явуулахад `email-notification-expert`, Cloudflare R2 / AWS S3 архивлалтад `file-upload-media-expert`, төлбөрийн баримтад [[Payment Gateway Expert]]-тэй хамтарч ажиллана. Хэрэв одоо байгаа PDF-ийг нэгтгэх (merge), тамгалах (watermark), эсвэл гарын үсэг зурах бол `pdf-lib` ашиглана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Төлбөрийн нэхэмжлэх, татварын баримт (receipt), экспорт хийх санхүүгийн тайлан, гэрчилгээ үүсгэх; HTML эсвэл React компонентийг A4/Letter PDF болгох; эсвэл serverless орчинд Puppeteer-ийн санах ойн хязгаарыг давахгүйгээр хурдан PDF гаргах шаардлагатай үед.
- **Хэрэглээний зөвлөмж**: Баримт татах API route-ийг нийтийн болгохоос сэргийлж session болон `tenant_id` шалгалтыг заавал хамгийн эхэнд тавина. Архивлах шаардлагатай баримтуудад `computePdfIntegritySeal` ашиглан SHA-256 hash-ийг өгөгдлийн санд тэмдэглэж авна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Payment Gateway Expert]]
- [[Performance Web Vitals]]
- [[Design System Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\pdf-document-generation-expert\SKILL.md`
