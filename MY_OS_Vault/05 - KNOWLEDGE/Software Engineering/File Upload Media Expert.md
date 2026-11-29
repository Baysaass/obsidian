---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/file-upload-media-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# File Upload Media Expert

## Гол санаа
`file-upload-media-expert` нь өндөр ачаалалтай, аюулгүй файл хуулалт (file upload) болон медиа боловсруулах дамжуулах хоолойг (media pipeline) продакшн түвшинд бүтээх цогц архитектурын гарын авлага юм. Файлыг хэрэглэгчийн хөтчөөс API серверээр дамжуулах нь санах ой дүүрэх (OOM), timeout болон зурвасын өргөний зардал үүсгэдэг тул орчин үеийн системүүд **Presigned URL (Server → Client → Storage)** шууд хуулалт, **magic bytes** агуулгын шалгалт, болон **асинхрон медиа хувиргалт** (Sharp, CDN) дээр тулгуурладаг. Энэхүү стандарт нь хадгалалтын зардал хэмнэх, өгөгдлийн аюулгүй байдлыг хангах болон Core Web Vitals хурдыг хадгалахад шийдвэрлэх үүрэгтэй.

## Дэлгэрэнгүй

### 1. Storage Provider сонгох матриц
| Provider | Тохиромжтой орчин | Гол давуу тал | Egress зардал |
|---|---|---|---|
| **Cloudflare R2** | Зардалд мэдрэмтгий, глобал апп | Egress шимтгэлгүй, S3-compatible API | **$0** |
| **AWS S3** | Enterprise, AWS экосистем | Хамгийн тогтвортой, өргөн боломжтой | $0.09/GB |
| **Supabase Storage** | Supabase суурьтай апп | RLS (Row-Level Security) + суурилагдсан transform | Багцад багтсан |
| **UploadThing** | Хурдан прототип | Бэлэн React компонент, тохиргоо багатай | Багцад багтсан |
| **Vercel Blob** | Vercel дээрх апп | Vercel-тэй шууд уялдсан | Багцад багтсан |

### 2. Presigned URL хуулалтын архитектур ба Hard Guardrails
Урсгал: `Client` → API-аас гарын үсэгтэй URL хүсэх (`POST /api/upload`) → `Server` төрөл/хэмжээг шалгаад богино хугацаатай URL буцаах → `Client` `XMLHttpRequest` (`PUT`) ашиглан явцын хувьтайгаар (`xhr.upload.onprogress`) шууд R2/S3 руу хуулах.

**Аюулгүй байдлын 4 хатуу хязгаарлалт (Hard Guardrails):**
1. **Magic Byte баталгаажуулалт**: Файлын өргөтгөл (`.png`, `.pdf`) эсвэл HTTP `Content-Type` header-т хэзээ ч бүрэн итгэхгүй; `file-type` (`fileTypeFromBuffer(buffer)`) ашиглан хоёртын (binary) magic bytes-ийг зарласан MIME төрөлтэй тулгаж 100% шалгана.
2. **Богино хугацааны Presigned URL**: `getSignedUrl(s3, command, { expiresIn: 600 })` буюу хүчинтэй хугацаа заавал **<= 15 минут (`900` секунд)** байна.
3. **Хувийн bucket тусгаарлалт**: Хэрэглэгчийн файл хадгалах bucket-д нийтийн унших бодлого (`"Principal": "*"`) тавихгүй; хандалтыг signed download URL, CDN authentication эсвэл RLS-ээр зохицуулна.
4. **Хоёр талын хэмжээний хязгаар**: Client UI болон сервер/signed URL (`ContentLength`) хоёулан дээр дээд хэмжээг хязгаарлаж (жишээ нь зураг 10MB, баримт 25MB, видео 500MB), дараа нь асинхрон ариутгал/хөрвүүлэлт хийнэ.

### 3. Зураг оновчлол ба UI бүрдэл
- **Sharp медиа боловсруулалт**: Зөвхөн эх файлыг хадгалахын оронд `fit: 'inside', withoutEnlargement: true`-оор WebP/AVIF руу хөрвүүлж, `[320, 640, 960, 1280, 1920]` өргөнтэй responsive багц үүсгэнэ. Аватар зурагт `resize(256, 256, { fit: 'cover', position: 'attention' })` ашиглан царай/гол объектод төвлөрүүлэн тайрна.
- **Drag-and-Drop Dropzone UI**: 5 төлөвийн гэрээг (`idle`, `dragover`, `uploading`, `success`, `error`) WCAG 2.2 AA шаардлагын дагуу (`role="button"`, `tabIndex={0}`, `aria-label`) хэрэгжүүлж, 1px тод хүрээтэй хийнэ.

### 4. Зайлсхийх түгээмэл алдаанууд (Anti-Patterns)
| Anti-Pattern | Үүсэх эрсдэл | Зөв шийдэл |
|---|---|---|
| API серверээр дамжуулж хуулах | Санах ой дүүрэх (OOM), timeout | Presigned URL-аар шууд storage руу хуулах |
| Зөвхөн файлын өргөтгөл шалгах | Хортой файл өөр өргөтгөлөөр нэвтрэх | `file-type` сан ашиглаж magic bytes шалгах |
| API дотор синхрон зураг боловсруулах | Хүсэлт гацах, timeout болох | Queue-аар асинхрон эсвэл Cloudflare Images ашиглах |
| Нийтийн S3 bucket нээх | Өгөгдөл алдагдах эрсдэл | Signed URL эсвэл RLS хандалт |

### 5. Гүйцэтгэл ба Баталгаажуулалтын хэмжүүр (NFRs)
- Presigned URL үүсгэх хугацаа `< 25ms`, 100% magic byte шалгалт, URL хүчинтэй хугацаа `<= 15 минут`.
- Кодын бүрэн байдал ба чанарыг `vibes verify-gate` болон `node scripts/check-anti-slop.js --strict`-ээр шалгана; мөн OpenAPI/TypeSpec drift, idempotency key, RFC 9457 Problem Details бүтэцтэй хослуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Веб болон SaaS апп-д зураг, баримт бичиг, видео, профайл аватар хуулах систем шинээр барих, AWS S3 / Cloudflare R2 / Supabase Storage тохируулах, эсвэл CDN, Sharp ашигласан responsive медиа дамжуулах хоолой угсрах үед.
- **Шат дараалал**:
  1. Зардал ба экосистемд тулгуурлан Storage сонгох (ихэнх продакшн апп-д Cloudflare R2).
  2. Server дээр өргөтгөл + хэмжээг шалган богино хугацаатай Presigned URL үүсгэх endpoint бичих.
  3. Client дээр XHR progress болон 5-төлөвтэй хүртээмжтэй Dropzone UI холбох.
  4. Асинхрон pipeline-аар `file-type` magic byte шалгалт + Sharp WebP/AVIF хувиргалт хийж CDN-ээр түгээх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Cloud Hosting & Edge Deployment]]
- [[Database & ORM Patterns]]
- [[Web Performance & Core Web Vitals]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\file-upload-media-expert\SKILL.md`
