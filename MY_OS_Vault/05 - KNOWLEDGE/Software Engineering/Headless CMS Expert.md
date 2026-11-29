---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/headless-cms-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Headless CMS Expert

## Гол санаа
`Headless CMS Expert` нь орчин үеийн вэб аппликейшнд зориулан агуулгын удирдлагын системийг (**Sanity v3**, **Payload CMS 3.x**, **Strapi 5**, **Contentful**, **Storyblok**) сонгох, нэгтгэх, агуулгын загварчлал (content modeling) хийх болон гүйцэтгэлийг оновчлох цогц арга зүй юм. Энэ нь агуулгын давхаргыг (Content Lake / DB) үзүүлэнгийн давхаргаас (Next.js App Router, Astro) салгаж, кодоор тодорхойлогдсон схем (schema-as-code), бодит цагийн урьдчилсан харагдац (draft/preview mode) болон криптограф гарын үсгээр баталгаажсан webhook кэш шинэчлэлтийг бий болгосноор өргөжих чадвар ба TypeScript аюулгүй байдлыг хангадаг.

## Дэлгэрэнгүй

### 1. Headless CMS сонголтын харьцуулалт

| Шалгуур | Sanity v3 | Payload 3.x | Strapi 5 | Contentful | Storyblok |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Hosting** | Cloud (үнэгүй шатлалтай) | Self-hosted / Cloud | Self-hosted | Cloud | Cloud |
| **Схем тодорхойлолт** | Code (JS/TS) | Code (TS) | Admin UI / Code | Web UI | Web UI |
| **Query хэл** | GROQ | REST / GraphQL | REST / GraphQL | GraphQL / REST | REST / GraphQL |
| **Rich Text** | Portable Text | Lexical / Slate | Blocks | Rich Text API | Rich Text |
| **TypeScript** | ★★★★★ | ★★★★★ | ★★★★ | ★★★ | ★★★ |
| **Real-time** | ★★★★★ | ★★★★ | ★★★ | ★★★ | ★★★★ |
| **Visual Editing** | Sanity Studio | Admin Panel | Admin Panel | Web App | Visual Editor |
| **Хамгийн тохиромжтой** | Хөгжүүлэгчид | Code-first багууд | Open-source сонирхогчид | Enterprise | Маркетингийн багууд |

*Зөвлөмж:* Хөгжүүлэгч давамгайлсан багт **Sanity v3**, бүрэн TypeScript хяналт ба өөрийн серверт байрлуулах (self-hosting) шаардлагатай бол **Payload CMS 3.x**, open-source шаардлагад **Strapi 5**-ийг сонгоно.

### 2. Гол интеграцын хэв маягууд (Core Patterns)
- **Sanity v3 (Schema-as-code + GROQ):** `sanity.config.ts` дотор `defineType`, `defineField` ашиглан схемийг кодоор тодорхойлно. Next.js App Router-ийн Server Component дотор `next-sanity`-ийн `createClient({ projectId, dataset: 'production', apiVersion: '2026-08-01', useCdn: true })` ашиглан GROQ query-ээр (`*[_type == "post"] | order(publishedAt desc)`) өгөгдөл татна.
- **Payload CMS 3.x (TypeScript-first):** `payload.config.ts` дотор `buildConfig` ашиглан `@payloadcms/db-postgres` (`postgresAdapter`) болон `@payloadcms/richtext-lexical` (`lexicalEditor`) холбож, `collections`-ийг TypeScript-ээр зарлана.
- **Webhook Revalidation (Next.js):** `app/api/revalidate/route.ts` дотор `x-webhook-secret` толгойг `process.env.REVALIDATION_SECRET`-тэй тулгаж (401 хамгаалалттай) `revalidateTag` дуудан агуулга шинэчлэгдэхэд кэшийг шууд сэргээнэ.

### 3. Системийн уялдаа ба чанарын инвариантууд
- **Домэйн уялдаа:** Frontend (`senior-frontend`, `design-system-architect`), дүрслэл шалгалт (`visual-ui-auditor` — iframe preview ба draft mode), фреймворк (`nextjs-app-router-expert` SSR/ISR tag revalidation, `astro-framework-expert` Content Collections), редактор ба SEO (`rich-text-editor-expert`, `wordpress-headless-expert` WPGraphQL/ACF шилжилт, `seo`), мөн `composable-mach-architect` ур чадваруудтай хамтран ажиллана.
- **Боловсронгуй байдлын шаардлага (Anti-Commodity & NFRs):**
  - OpenAPI/TypeSpec drift healing, idempotency keys, RFC 9457 Problem Details, Z3 state-transition invariants ашиглан хэврэг REST boilerplate-ээс зайлсхийнэ.
  - Webhook кэш шинэчлэлтийн хоцрогдол **< 200ms**, webhook-ийн криптограф гарын үсгийн шалгалт **100%**, оновчлоогүй түүхий CMS зураг **тэг** байх ба `node scripts/check-anti-slop.js --strict` болон `vibes verify-gate` шалгалтаар баталгаажуулна.

## Практикт хэрэглэх нь
- Блог, баримт бичгийн сайт (docs), маркетингийн сайт зэрэг агуулгад суурилсан вэб аппликейшн барих эсвэл WordPress / монолит CMS-ээс headless архитектур руу шилжих үед ашиглана.
- Next.js эсвэл Astro дээр CMS-ийн preview/draft горим, бүтэцлэгдсэн агуулгын схем (Portable Text, Lexical) болон webhook-ээр ажилладаг on-demand кэш шинэчлэлтийг хэрэгжүүлэхэд шууд хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Nextjs App Router Expert]]
- [[Composable MACH Architect]]
- [[Rich Text Editor Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\headless-cms-expert\SKILL.md`
