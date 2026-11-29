---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/feature-flag-analytics-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/product-management
---

# Feature Flag Analytics Expert

## Гол санаа
Орчин үеийн SaaS бүтээгдэхүүнд код deploy хийх (deployment) болон хэрэглэгчид боломжийг нээх (feature release) хоёрыг салгах нь эрсдэлийг бууруулж, хурдан туршилт хийх үндэс болдог. **Feature Flag Analytics Expert** нь PostHog, LaunchDarkly, GrowthBook зэрэг хэрэгслээр Next.js 16 Server Components дээр дэлгэцийн анивчилтгүй (zero-flicker, `CLS = 0`) сервер талын шалгалт хийх, SHA-256 дээр суурилсан детерминистик хуваарилалт (bucketing), A/B/n туршилт болон хуучирсан flag-ийг цэвэрлэх SLA-г нэгдсэн стандартаар тодорхойлдог. Үүний үр дүнд хэрэглэгч хуудас шинэчлэхэд өөр хувилбар руу үсрэхгүй, гаднын үйлчилгээ унасан ч аюулгүй `'control'` төлөв рүү автоматаар буудаг.

## Дэлгэрэнгүй
### 1. Zero-Flicker Server-Side үнэлгээ (Next.js 16 / PostHog)
UI-д нөлөөлдөг feature flag-ийг клиент дээр бус **сервер эсвэл edge middleware дээр HTML stream эхлэхээс өмнө** үнэлснээр `CLS = 0` болон layout shift-гүй гаргалгаа авна:
- `posthog-node` ашиглан singleton `PostHog` клиент (`flushAt: 1`, `flushInterval: 0`) үүсгэнэ.
- React Server Component дотор `await posthog.isFeatureEnabled('modern-dashboard-v2', user.id, { personProperties: { tier, region } })` дуудаж `<ModernDashboard />` эсвэл `<LegacyDashboard />`-ийг шууд рендерлэнэ.
- Клиент талд (`'use client'`) `useFeatureFlagVariantKey('checkout-cta-variant') || 'control'` болон `posthog.capture(...)` ашиглан хувилбарын хөрвүүлэлтийн эвентийг бүртгэнэ.

### 2. Детерминистик SHA-256 Bucketing ба Fallback хөдөлгүүр
`Math.random()` ашиглах нь хэрэглэгчийг хуудас сэргээх бүрт өөр хувилбар руу шиддэг тул `flagKey:distinctId` хослолыг SHA-256-аар хашлаж `0–99` хоорондох тогтвортой bucket гаргана:
```typescript
export function computeDeterministicBucket(flagKey: string, distinctId: string): number {
  const digest = crypto.createHash('sha256').update(`${flagKey}:${distinctId}`, 'utf8').digest();
  return digest.readUInt32BE(0) % 100;
}

export function evaluateRolloutFlag(config: RolloutFlagConfig, distinctId: string): boolean {
  if (!config.enabled) return false;
  if (config.allowlistUserIds?.has(distinctId)) return true;
  if (config.rolloutPercentage >= 100) return true;
  if (config.rolloutPercentage <= 0) return false;
  return computeDeterministicBucket(config.key, distinctId) < config.rolloutPercentage;
}
```

### 3. Хүчинтэй хугацаа ба Техникийн өрийн аудит (Flag Debt Auditor)
Байнгын бус rollout flag бүр (`temporary-experiment`, `canary-rollout`) бүртгэлийн системд `ownerTeam`, `createdAtIso`, `expiresAtIso` талбартай байх ба CI дотор `auditStaleFeatureFlags` функцээр шалгана (`permanent-killswitch`-ээс бусад хугацаа нь хэтэрсэн flag-ийг `expiredFlags` жагсаалтаар илрүүлнэ).

### 4. Хатуу инвариантууд ба Rollout Checklist
- **`Math.random()` хориглох**: Bucketing заавал `(flagKey, distinctId)` дээр криптограф эсвэл Murmur3 хаш ашиглана.
- **Zero-Flicker SSR**: UI-д нөлөөлөх flag-ийг сервер/edge дээр үнэлж `CLS = 0` хангана.
- **Bounded Timeout + Control Fallback**: Гаднын flag provider `> 100ms` саатвал хатуу timeout тавьж, аюулгүй `'control'` эсвэл `false` утга буцаана.
- **Expiration SLA ба Цэвэрлэгээ**: Түр туршилт/canary flag нь `<= 30` хоногийн `expiresAtIso` SLA-тай байх ба 100% rollout болсноос хойш **14 хоногийн дотор** кодоос устгах даалгавар (GitHub issue/calendar) үүсгэнэ.

## Практикт хэрэглэх нь
- Шинэ боломжийг дотоод баг → 5% beta → 25% canary → 100% GA шатлалаар аажмаар нээх болон яаралтай үед шууд унтраах kill-switch бэлдэхэд ашиглана.
- A/B/n туршилтын хувилбаруудыг хэрэглэгчийн тогтвортой ID (`distinct_id`) дээр хуваарилж, PostHog эсвэл аналитик руу хөрвүүлэлтийн эвент илгээх үед хэрэгжинэ.
- Next.js Server Components болон Bun/Node.js backend дээр layout shift-гүй flag шалгалт, CI дахь хуучирсан flag цэвэрлэгээний аудит хийхэд ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Product Management]]
- [[Error Resilience Expert]]
- [[Events]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\feature-flag-analytics-expert\SKILL.md`
