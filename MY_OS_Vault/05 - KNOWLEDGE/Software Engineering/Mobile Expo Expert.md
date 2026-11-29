---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/mobile-expo-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Mobile Expo Expert

## Гол санаа
**Mobile Expo Expert** нь **React Native 0.79+** болон **Expo SDK 53+** ашиглан iOS, Android үйлдлийн системд зориулсан бүтээгдэхүүний түвшний (production-grade) хөндлөн платформын (cross-platform) гар утасны аппликейшн хөгжүүлэх архитектурын стандарт юм. Энэхүү гарын авлага нь тогтвортой болсон **New Architecture** (Fabric, JSI, TurboModules), файлд суурилсан **Expo Router v4**, OTA шинэчлэлт болон орчин үеийн төлөв удирдлагын (state management) шилдэг шийдлүүдийг нэгтгэдэг.

## Дэлгэрэнгүй

### 1. React Native 0.79 ба Expo SDK 53-ийн үндсэн шинэчлэлтүүд
- **New Architecture (Анхдагчаар идэвхтэй)**:
  - **Fabric**: Шинэ дүрслэлийн хөдөлгүүр (синхрон дүрслэл, илүү жигд анимаци).
  - **JSI (JavaScript Interface)**: Шууд C++ холболт (native дуудалтуудад async serialization шаардахгүй).
  - **TurboModules**: Шаардлагатай үед ачаалагддаг (lazy-loaded) native модулиуд, апп эхлэх хурдыг мэдэгдэхүйц нэмэгдүүлнэ.
  - **Concurrent React**: `useTransition`, `useDeferredValue`, `Suspense`-ийг гар утсан дээр бүрэн дэмжинэ.
- **Expo SDK 53**:
  - **Expo Router v4**: Төрөлжсөн зам (typed routes), API routes (Expo functions), universal links.
  - **Expo Camera v15**: iOS болон Android-д зориулсан нэгдсэн камерын API.
  - **Expo SQLite v15**: WAL горим болон `useSQLiteContext` hook бүхий бүрэн SQLite.
  - **Expo Modules API v2**: Swift/Kotlin дээр native модуль бичихэд илүү хялбар бүтэц.
  - **EAS Build**: M-series Mac runner-үүдээр илүү хурдан build хийх.

### 2. Архитектурын үндсэн хэв маягууд ба Кодын загвар

#### Төсөл үүсгэх ба Expo Router v4 бүтэц
```bash
npx create-expo-app@latest MyApp --template tabs
cd MyApp
```
```text
app/
  _layout.tsx          # Root layout (navigation + providers)
  (tabs)/
    _layout.tsx         # Tab navigator
    index.tsx           # Home tab
    profile.tsx         # Profile tab
  (auth)/
    login.tsx           # Login screen
    register.tsx
  modal.tsx             # Modal screen
```
Compile-time аюулгүй байдлын үүднээс typed routes болон API route (`app/api/user+api.ts`) ашиглана:
```typescript
import { Link, useRouter } from 'expo-router';

<Link href="/profile">Profile</Link>
const router = useRouter();
router.push('/modal');
```

#### Төлөв ба Өгөгдлийн удирдлага (State Management)
- **TanStack Query v5**: Серверийн төлөв (`useQuery`, `useMutation`) удирдах үндсэн сонголт.
- **Zustand**: Нарийн төвөгтэй төлөвт Context-ийг орлох хөнгөн client state удирдлага.
- **MMKV**: `AsyncStorage`-ийг орлох хэт хурдан синхрон хадгалалт.
- **Expo SQLite + Drizzle**: Бүрэн SQL дэмжлэгтэй local-first мэдээллийн сан.

#### Native Modules ба OTA Шинэчлэлт
```typescript
// modules/my-sensor/src/MyModule.ts
import { requireNativeModule } from 'expo-modules-core';
const MyModule = requireNativeModule('MyModule');
export function readSensor(): Promise<number> {
  return MyModule.readSensor();
}
```
```bash
# App Store-ийн шалгалтгүйгээр шуурхай OTA шинэчлэлт илгээх
eas update --branch production --message "Fix critical bug"
```
Хэрэглэгчдийн бүлгийг (`production`, `staging`, `beta`) тусгаарлахын тулд **channels** ашиглана.

### 3. NFR, Аюулгүй байдал ба Чанарын хяналт
- **Anti-Commodity Mandate**: Стандарт загварыг offline-first OPFS/SQLite синк, WebAuthn Passkeys, төхөөрөмж дээрх SLM inference болон 60/120fps Zero-GC төсөвтэй болгож ахиулна.
- **Хэмжүүр ба шалгалт**: P99 API Gateway Latency `< 85ms`, OpenAPI 3.1 / TypeSpec гэрээ, RFC 9457 Problem Details, `Idempotency-Key`. Гаралтыг `vibes verify-gate` болон `node scripts/check-anti-slop.js --strict` командаар баталгаажуулна.

## Практикт хэрэглэх нь
- Шинэ iOS болон Android cross-platform гар утасны апп эхлүүлэх, Expo SDK 53+ эсвэл React Native 0.79+ New Architecture ашиглах үед хэрэглэнэ.
- Expo Router v4-ээр файлд суурилсан чиглүүлэлт (file-based routing), EAS Update-ээр OTA шинэчлэлт тохируулах үед ашиглана.
- JSI эсвэл Expo Modules API ашиглан native модуль бичих, камер, биометрик, мэдэгдэл, байршил зэрэг төхөөрөмжийн функц холбох үед мөрдөнө.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Design System Architect]]
- [[Flutter Dart Expert]]
- [[PWA Offline First Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\mobile-expo-expert\SKILL.md`
