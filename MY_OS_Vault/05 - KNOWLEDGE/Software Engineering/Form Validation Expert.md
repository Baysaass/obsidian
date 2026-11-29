---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/form-validation-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Form Validation Expert

## Гол санаа
Орчин үеийн вэб системд форм баталгаажуулалт нь зөвхөн клиент талын алдаа шалгах үйлдэл биш, харин гүйцэтгэл (`uncontrolled` төлөв), хүртээмж (`ARIA`), болон сервер талын хатуу гэрээний (`End-to-End Schema Contract Parity`) нэгдмэл архитектур юм. **React Hook Form v7+**, **Zod/Valibot**, болон **React 19 `useActionState` / Server Actions**-ийг хослуулснаар хэрэглэгчийн оруулсан өгөгдлийг алдалгүй хадгалах, давхар илгээлтээс (`double-submission`) сэргийлэх, мөн аюулгүй байдлыг сервер дээр баталгаажуулах боломж бүрдэнэ.

## Дэлгэрэнгүй

### 1. Формын сан сонгох удирдамж (`Form Library Selection Guide`)

| Сан / Хослол | Тохиромжтой тохиолдол | Гол давуу тал |
| :--- | :--- | :--- |
| **React Hook Form + Zod** | Ихэнх React апп | Өндөр гүйцэтгэл (`uncontrolled`), өргөн экосистем |
| **Conform** | Progressive enhancement, RSC | JS-гүй үед ажиллана, native validation дэмжинэ |
| **Formik** | Хуучин (`legacy`) төслүүд | Тогтвортой, том нийгэмлэгтэй (хэрэглээ буурч буй) |
| **TanStack Form** | Нарийн төвөгтэй, headless форм | Framework-аас үл хамаарна, `type-safe` |

### 2. Гол архитектурын хэв маягууд (`Patterns`)
- **Client-Side Validation (RHF + Zod)**: `zodResolver(schema)` болон UX сайжруулах `mode: 'onBlur'` ашиглана. Форм дээр `noValidate` тавьж браузерийн өөрийн мессежийг дараад, талбар бүрд `aria-invalid`, `aria-describedby`, алдааны текстэд `role="alert"` болон зөв `autoComplete` (`name`, `email`, `new-password`) онооно.
- **Server Actions + `useActionState` (React 19 / Next.js 16)**: `'use server'` функц дотор `FormData`-г ижил `Zod` схемээр `safeParse` хийж, талбарын алдааг `parsed.error.flatten().fieldErrors`-оор буцаана. Клиент дээр `const [state, formAction, isPending] = useActionState(...)` ашиглан илгээж байх үед товчийг `disabled={isPending}` болгоно.
- **Multi-Step Wizard**: `FormProvider` болон алхам тус бүрийн дэд схем (`STEP_SCHEMAS`) ашиглан алхам солигдох үед `methods.trigger(fields)`-ээр зөвхөн тухайн алхмын талбаруудыг шалгана.
- **Полиморф форм ба Идемпотент байдал**: Ялгаатай төрлийн (жишээ нь `individual` ба `corporate` KYC) формыг `z.discriminatedUnion('accountType', [...])` болон `idempotencyKey: z.string().uuid()` ашиглан загварчилснаар буруу талбарын хослолыг хөрвүүлэлтийн болон ажиллах үед бүрэн хориглоно.
- **Material Design 3 (M3) Text Field**: `Outlined` ба `Filled` хувилбар дээр `placeholder=" "` + Tailwind `peer` ашиглан хөвөгч шошго (`floating label`), `leadingIcon`/`trailingIcon`, болон `aria-describedby`-ээр холбогдсон туслах/алдааны мөрийг бүтээнэ.

### 3. Хүртээмж ба Anti-Slop шалгах жагсаалт
1. **Тодорхой алдааны тайлбар**: "Invalid field" зэрэг бүрхэг текст хориотой; юу буруу, яаж засахыг тодорхой бичнэ.
2. **Давхар илгээлтийн түгжээ**: Илгээж байх үед `disabled={isSubmitting || isPending}`, spinner болон `aria-busy="true"` ашиглана.
3. **ARIA холболт**: Бүх оролтод `<label htmlFor>`, алдаатай үед `aria-invalid="true"`, `aria-describedby="{field}-error"`, алдааны хэсэгт `role="alert"`.
4. **Оролтыг хамгаалах хууль (`Input Preservation Law`)**: Баталгаажуулалт эсвэл серверийн алдаа гарсан үед хэрэглэгчийн бичсэн өгөгдлийг хэзээ ч устгахгүй/цэвэрлэхгүй.
5. **Схемийн хоёр талын ижилсэл (`End-to-End Parity`)**: Зөвхөн клиент талын шалгалтад найдахгүй, сервер дээр ижил Zod/Valibot схемээр заавал шалгана.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** React Hook Form + Zod/Valibot ашиглан клиент талын форм бүтээх, React 19 `useActionState` + Server Actions-оор сервер талын баталгаажуулалт хийх, олон алхамт wizard, эсвэл ARIA/autofill шаардлага хангасан хүртээмжтэй форм хийх үед.
- **Хэрэгжүүлэх зөвлөмж:**
  - Хэлбэржүүлэлтийн (`onSubmit` дээр л шалгах) алдаанаас зайлсхийж `mode: 'onBlur'` эсвэл `onChange` горим сонгох.
  - Бүртгэл/нэвтрэх/төлбөрийн формууд дээр `autoComplete` атрибутуудыг зөв өгч мобайл болон браузерийн autofill ажиллагааг дэмжих.
  - Next.js Server Actions дээр JS идэвхгүй үед ч ажиллах `progressive enhancement` шаардлагатай бол `Conform` ашиглах.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Senior Frontend]]
- [[Design System Architect]]
- [[Anti-Slop]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\form-validation-expert\SKILL.md`
