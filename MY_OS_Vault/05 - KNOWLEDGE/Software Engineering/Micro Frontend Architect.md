---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/micro-frontend-architect)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Micro Frontend Architect

## Гол санаа
**Micro Frontend Architect** нь том хэмжээний байгууллагын (enterprise) frontend монолит системийг бие даан хөгжүүлж, deploy хийх боломжтой **Micro-Frontends (MFE)** хэсгүүдэд хуваах архитектурын стандарт юм. Энэхүү арга барил нь **Module Federation 2.0 (`@module-federation/enhanced` ба Vite plugin)**, алдаа тусгаарлах `ErrorBoundary` болон `<Suspense>` бүтэц, мөн CSS Cascade Layers (`@layer`) ашиглан нэг дэд апп эвдэрсэн ч үндсэн Host Shell-ийг унагахгүй, тогтвортой ажиллуулах боломжийг олгодог.

## Дэлгэрэнгүй

### 1. Micro-Frontend Composition Matrix
Системийн бүтэц болон тусгаарлалтын шаардлагаас хамааран дараах нэгтгэлийн хэв маягуудыг ашиглана:

| Composition Pattern | Integration Layer | Framework Agnostic | Тохирох хэрэглээ (Best For) |
| :--- | :--- | :---: | :--- |
| **Module Federation 2.0** | Client/SSR Runtime (`mf-manifest.json`) | ✅ | Хамтын singleton сангуудтай (shared singleton libraries) динамик runtime нэгтгэл |
| **Astro Server Islands** | HTML Edge / Server Assembly | ✅ | React, Vue, Svelte island-уудыг хольж, client baseline JS-гүй угсрах |
| **Multi-Zone Routing** | Reverse Proxy / Edge Path Rewrite | ✅ | `/app/*`, `/docs/*`, `/checkout/*` замуудын хооронд хатуу тусгаарлалт хийх |
| **Web Components (Shadow DOM)** | Custom Elements (`customElements.define`) | ✅ | Embedded widget-үүдэд CSS болон DOM-ийг хатуу тусгаарлах |

### 2. Хатуу хязгаарлалт ба дүрмүүд (Hard Guardrails)
- **Strict Singleton Sharing for Stateful Runtimes**: `react`, `react-dom`, `react-router`, `vue`, `pinia`, `@tanstack/react-query` зэрэг төлөв хадгалдаг сангууд дээр заавал `singleton: true` тохируулж, хоёр хувилбар давхцаж hook эвдрэхээс сэргийлнэ.
- **Fault-Isolated Error & Suspense Boundary**: Remote micro-frontend бүрийн mount цэгийг тусдаа `ErrorBoundary` болон `<Suspense>` fallback-аар бүрхэж, нэг remote унахад host shell унахгүй байхаар тусгаарлана.
- **Zero Coupled Global Store**: Remote MFE дотроос host-ийн Redux эсвэл Zustand store-ийг шууд import хийх буюу өөрчлөхийг хориглоно; зөвхөн URL parameter эсвэл төрөлжсөн `CustomEvent` гэрээгээр харилцана.
- **CSS Cascade Layer (`@layer`) Encapsulation**: Remote бүрийн загварыг `@layer mfe-<name>` эсвэл CSS Module namespace-д хязгаарлаж, host shell-ийн layout token-ийг дарж эвдэхээс хамгаална.
- **Dynamic Runtime Manifest Versioning**: Статик bundle hash хатуу бичихийн оронд `mf-manifest.json` ашиглан эрүүл мэндийн шалгалттай (health-checked) fallback URL-аар remote-ийг ачаална.
- **Sub-App Cleanup on Unmount**: Host router remote-ийг unmount хийх үед `window` event listener, WebSocket subscription болон timer-үүдийг заавал цэвэрлэнэ.

### 3. Vite / Module Federation 2.0 Тохиргооны жишээ
```typescript
// apps/host-shell/vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { federation } from '@module-federation/vite';

export default defineConfig({
  plugins: [
    react(),
    federation({
      name: 'host_shell',
      remotes: {
        billing_remote: {
          type: 'module',
          name: 'billing_remote',
          entry: process.env.VITE_BILLING_REMOTE_URL ?? 'http://localhost:5001/mf-manifest.json',
        },
      },
      shared: {
        react: { singleton: true, requiredVersion: '^19.0.0' },
        'react-dom': { singleton: true, requiredVersion: '^19.0.0' },
        '@tanstack/react-query': { singleton: true, requiredVersion: '^5.0.0' },
      },
    }),
  ],
  build: {
    target: 'chrome115',
  },
});
```

### 4. NFR ба Anti-Slop шалгуур
- **Гүйцэтгэл**: `LCP < 1.8s`, `INP < 100ms`, `CLS < 0.05`.
- **Дизайн**: 1px хурц хүрээ, 3 түвшний radius (`6px`/`8px`/`12px`), `tabular-nums`, 5 төлөвт интерактив гэрээ.
- **Шалгалт**: `vibes skill exec micro-frontend-architect <audit|eval|verify|generate|blueprint>` болон `node scripts/check-anti-slop.js --strict` командаар баталгаажуулна.

## Практикт хэрэглэх нь
- Том хэмжээний frontend кодыг бие даасан домэйн босоо чиглэлүүд (жишээ нь Host Shell + Checkout/Analytics/Admin Remotes) болгон хуваах үед ашиглана.
- Vite, Rspack эсвэл Webpack дээр Module Federation 2.0 тохируулах, `react`/`vue` зэрэг сангуудын singleton хуваалтыг албажуулах үед мөрдөнө.
- Нэг remote micro-app эвдэрсэн ч үндсэн host аппликейшнийг хамгаалах, загварын мөргөлдөөн (style bleed)-ээс сэргийлэх шаардлагатай үед хэрэгжүүлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Design System Architect]]
- [[Composable MACH Architect]]
- [[Monorepo Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\micro-frontend-architect\SKILL.md`
