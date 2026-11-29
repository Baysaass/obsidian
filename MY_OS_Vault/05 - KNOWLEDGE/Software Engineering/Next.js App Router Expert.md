---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/nextjs-app-router-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Next.js App Router Expert

## Гол санаа
Энэхүү мэдлэг нь **Next.js 16+ (`next@latest`) App Router** болон **React 19.2+** дээр суурилсан орчин үеийн вэб аппликейшны архитектурын стандартыг тодорхойлдог. Хуучирсан Next.js 14/15 эсвэл `pages/` загвараас татгалзаж, Turbopack, `next.config.ts` доторх `cacheComponents` ба `reactCompiler`, `middleware.ts`-ийг орлох `proxy.ts` сүлжээний зааг, асинхрон request API (`await params`, `await cookies()`) болон `'use cache'` удирдамжийг мөрдсөнөөр Core Web Vitals болон хөгжүүлэлтийн хурдыг дээд түвшинд байлгадаг.

## Дэлгэрэнгүй

### 1. Заавал баримтлах суулгалт ба Тохиргооны стандарт
Шинэ төсөл үүсгэхэд хэзээ ч хуучин хувилбар pin хийхгүй, үргэлж `@latest` ашиглана:
```bash
npx create-next-app@latest my-app --typescript --tailwind --eslint --app --src-dir --turbopack
# Хуучин төслийг шинэчлэх:
npm install next@latest react@latest react-dom@latest
```

**`next.config.ts` (Next.js 16+ стандарт)**:
```typescript
import type { NextConfig } from 'next';

const nextConfig: NextConfig = {
  cacheComponents: true,
  reactCompiler: true,
  images: {
    formats: ['image/avif', 'image/webp'],
  },
  experimental: {
    optimizePackageImports: ['lucide-react'],
  },
};

export default nextConfig;
```

**`proxy.ts` (Хуучин `middleware.ts`-ийг орлох сүлжээний зааг)**:
```typescript
import { NextResponse, type NextRequest } from 'next/server';

export function proxy(request: NextRequest) {
  const sessionCookie = request.cookies.get('session_token');
  if (request.nextUrl.pathname.startsWith('/dashboard') && !sessionCookie) {
    return NextResponse.redirect(new URL('/login', request.url));
  }
  return NextResponse.next();
}

export const config = {
  matcher: ['/dashboard/:path*'],
};
```

### 2. Асинхрон Request APIs (Next.js 16+ шаардлага)
Runtime streaming болон static preloading-ийг дэмжихийн тулд `params`, `searchParams`, `cookies()`, `headers()` бүгд Promise хэлбэрээр ашиглагдана:

```typescript
import { cookies, headers } from 'next/headers';
import { notFound } from 'next/navigation';
import { db } from '@/lib/db';

interface PageProps {
  params: Promise<{ slug: string }>;
  searchParams: Promise<{ preview?: string }>;
}

export default async function BlogPostPage({ params, searchParams }: PageProps) {
  const [{ slug }, { preview }] = await Promise.all([params, searchParams]);
  const cookieStore = await cookies();
  const headerStore = await headers();

  const isPreview = preview === 'true' && cookieStore.get('preview_token')?.value === process.env.PREVIEW_SECRET;
  const post = await db.posts.findUnique({ where: { slug } });

  if (!post || (!post.published && !isPreview)) {
    notFound();
  }

  return (
    <article className="max-w-3xl mx-auto py-12 px-4">
      <h1 className="text-4xl font-extrabold tracking-tight">{post.title}</h1>
      <p className="mt-2 text-sm text-muted-foreground">User-Agent: {headerStore.get('user-agent')}</p>
      <div className="mt-6 prose dark:prose-invert">{post.content}</div>
    </article>
  );
}
```

### 3. Гол боломжууд ба Гүйцэтгэлийн Инвариантууд
- **Нарийн кэшлэлт ба Удирдлага**: Тогтворжсон `'use cache'` директив, `cacheLife()`, `cacheTag()` ашиглан функц болон компонент түвшинд кэш удирдах.
- **Server Actions ба Streaming**: Тусдаа REST endpoint бичилгүй `useActionState`, `useOptimistic` ашиглан атомик өөрчлөлт хийх; `<Suspense>`, Parallel болон Intercepting Routes-оор бүтэцлэх.
- **NFR ба Anti-Slop шаардлагууд**:
  - **Core Web Vitals**: `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`.
  - **UI стандарт**: `1px` тод хүрээ (crisp borders), 3 шатлалт радиус (`6px`/`8px`/`12px`), `tabular-nums`, 5 төлөвт интерактив гэрээ.
  - **Шалгалт**: `node scripts/check-anti-slop.js --strict`, `vibes verify-gate` болон `vibes visual-audit`-аар баталгаажуулах.

## Практикт хэрэглэх нь
- Шинэ Next.js төсөл эхлүүлэх эсвэл хуучин `pages/` / Next.js 14–15 кодыг шинэчлэх үед заавал `create-next-app@latest` болон `next.config.ts` (`cacheComponents: true`, `reactCompiler: true`) загварт шилжүүлнэ.
- Динамик маршрут болон cookie/header унших бүрд `Promise.all([params, searchParams])` ашиглан зэрэгцүүлж await хийнэ.
- Нэвтрэх эрх шалгах сүлжээний заагийг `middleware.ts`-ийн оронд `proxy.ts` дотор хэрэгжүүлж, гүйцэтгэлийн хэмжүүрийг `performance-web-vitals`, `tailwind-expert`, `tanstack-query-expert` ур чадваруудтай уялдуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Core Web Vitals Optimization]]
- [[Tailwind CSS v4 Design System]]
- [[React Server Components & Actions]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\nextjs-app-router-expert\SKILL.md`
