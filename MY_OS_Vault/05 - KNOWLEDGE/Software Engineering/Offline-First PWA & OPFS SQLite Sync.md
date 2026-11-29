---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/pwa-offline-first-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Offline-First PWA & OPFS SQLite Sync

## Гол санаа
**Offline-First** болон **Local-First PWA (Progressive Web Application)** архитектур нь сүлжээний холболтоос үл хамааран аппликейшнийг 100% ажиллагаатай байлгаж, хэрэглэгчид **0ms** хоцрогдолтой унших/бичих туршлага олгох зорилготой. Энэ арга барилд UI нь эхлээд төхөөрөмжийн локал өгөгдлийн сан (**OPFS SQLite**, **RxDB**, **IndexedDB**)-тай шууд харьцдаг бөгөөд өөрчлөлтүүд нь ар талдаа **CRDTs**, **ElectricSQL**, эсвэл **PowerSync** ашиглан зөрчилгүй (conflict-free) репликаци хийгддэг. Мөн **Service Worker**, хадгалалтын квотын хамгаалалт болон **PWABuilder** ашиглан Google Play, Microsoft Store зэрэгт түгээх боломжийг бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. Local-First үндсэн 4 зарчим
1. **No Spinners for Local Data:** UI нь локал санах ой (OPFS / IndexedDB)-оос шууд уншиж бичих тул хоцрогдол 0ms байна.
2. **Multi-Device Conflict-Free Replication:** Өөрчлөлтүүд ар талд CRDT эсвэл төвлөрсөн event log (ElectricSQL / PowerSync)-оор автоматаар синхрончлогдоно.
3. **Network is an Enhancement:** Онгоц эсвэл метронд интернэтгүй үед ч апп бүрэн ажиллана.
4. **User Owns Their Data:** Өгөгдөл эхлээд хэрэглэгчийн төхөөрөмж дээр хадгалагдах ба үүлэн сервер нь нөөцлөлт болон синк дамжуулагч (sync relay) үүрэг гүйцэтгэнэ.

### 2. Service Worker Caching ба Offline Outbox загвар
`sw.ts` файлд **Stale-While-Revalidate** стратегийг GET хүсэлтэд ашиглаж, харин `POST`/`PUT`/`DELETE` мутацийг кэшлэхгүйгээр **Background Sync** outbox дараалалд хадгална:

```typescript
// Stale-While-Revalidate (зөвхөн GET хүсэлтэд)
if (request.method !== 'GET') return;

event.respondWith(
  caches.open(CACHE_NAME).then(async (cache) => {
    const cachedResponse = await cache.match(request);
    const fetchPromise = fetch(request)
      .then((networkResponse) => {
        if (networkResponse.status === 200) {
          cache.put(request, networkResponse.clone());
        }
        return networkResponse;
      })
      .catch(() => cachedResponse || Response.error());
    return cachedResponse || fetchPromise;
  })
);
```

Оффлайн мутацийн дарааллыг `sync` event-ээр дамжуулан **`Idempotency-Key`** толгойтойгоор илгээж, давхар бичилтээс сэргийлнэ (`response.ok` эсвэл `429`-өөс бусад `4xx` алдаа гарсан үед outbox-оос устгана).

### 3. Storage Quota Eviction Guard (`navigator.storage.persist`)
Мобайл хөтчүүд (ялангуяа iOS WebKit болон Android Chrome) дискний зай багасах үед IndexedDB/OPFS өгөгдлийг чимээгүй устгаж (evict) болдог тул хадгалалтын баталгаа ба квот хяналт заавал хийнэ:

```typescript
let persisted = await navigator.storage.persisted();
if (!persisted && typeof navigator.storage.persist === 'function') {
  persisted = await navigator.storage.persist();
}
const estimate = await navigator.storage.estimate();
const usageRatio = (estimate.quota ?? 1) > 0 ? (estimate.usage ?? 0) / (estimate.quota ?? 1) : 0;
// usageRatio >= 0.85 үед nearQuotaLimit анхааруулга өгнө
```

### 4. Reactive Local DB Sync (RxDB + Parameterized GraphQL)
RxDB (`getRxStorageDexie`) болон `replicateGraphQL` ашиглах үед `pull`/`push` query-г шууд тэмдэгт мөрөөр залгах бус, **parameterized GraphQL `variables`** (`$since`, `$task`) ашиглан сервер талын tenant эрхийн хяналттай холбоно (`live: true`, `retryTime: 5000`).

### 5. Заавал мөрдөх хамгаалалтын дүрэм (Hard Guardrails)
- **`POST`/`PUT`/`DELETE` мутацийг CacheStorage-д GET мэт кэшлэхгүй байх:** Мутаци нь `caches.match()`-ийг алгасаж, `Idempotency-Key` бүхий оффлайн outbox-д орно.
- **`activate` дээр хуучин кэшийг цэвэрлэх:** `keys.filter(k => k !== CACHE_NAME).map(k => caches.delete(k))` хийж хуучирсан бандл үлдэхээс сэргийлнэ.
- **Параметрчилсэн синхрончлол:** SQL/GraphQL sync query-д ариутгаагүй мөр залгахгүй.
- **Persistent Storage хүсэлт:** Орон нутгийн өгөгдлийн сан эхлүүлэхдээ `navigator.storage.persist()` ба `estimate()` ашиглана.

### 6. App Store түгээлт (PWABuilder Standard)
Google Play Store (TWA — Trusted Web Activity) болон Microsoft Store-д гаргахын тулд Web App Manifest-д дараах талбарууд шаардлагатай:
- `display: "standalone"`
- `id: "/?source=pwa"`
- `icons`: дор хаяж `192x192` болон `512x512` maskable PNG зураг
- `shortcuts`: шуурхай үйлдлийн холбоосууд
- Багц үүсгэх CLI: `npx @pwabuilder/cli https://myapp.com`

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Хээрийн ажиллагааны апп, мобайл хянах самбар, тээвэр/транзит апп зэрэг бүрэн оффлайн ажиллагаа шаардах үед; хэрэглэгчийн интерфейс нь loading spinner-гүй **0ms** хариу үйлдэл үзүүлэх шаардлагатай үед; олон төхөөрөмж хооронд зөрчилгүй синк хийх эсвэл веб аппыг Google Play / Microsoft Store руу савлах үед.
- **Синерги ба интеграц:** Локал төлөвийг `zustand` эсвэл TanStack Store-той (`state-management-expert`), бэкэнд PostgreSQL схемийг CRDT/ElectricSQL-тэй (`database-orm-expert`, `reactive-sync-engine-expert`), мөн төхөөрөмж дээрх SLM инференсийг (`local-slm-edge-ai-expert`) болон WebAuthn Passkeys (`passkeys-webauthn-identity-expert`) зэргийг хослуулан ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Reactive Sync Engines]]
- [[State Management]]
- [[WebAssembly & Edge Computing]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\pwa-offline-first-expert\SKILL.md`
