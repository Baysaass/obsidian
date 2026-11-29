---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/firebase-security-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Firebase Security Expert

## Гол санаа
`Firebase Security Expert` нь Google Cloud Platform дээрх Firebase дэд бүтцийн өгөгдлийн алдагдал, зөвшөөрөлгүй хандалт болон API урвуулан ашиглалтаас сэргийлэх цогц аюулгүй байдлын аудитын стандарт юм. Firestore/Realtime Database-ийн хандалтын дүрэм, Cloud Storage-ийн хязгаарлалт, нууц түлхүүр ба Service Account-ийн хамгаалалт, App Check, мөн Cloud Functions-ийн баталгаажуулалтыг хатуу инвариантуудын дагуу шалгадаг. Ингэснээр клиент талын кодоос хамаарсан эмзэг байдлыг арилгаж, Zero-Trust зарчмыг продакшн орчинд мөрдүүлнэ.

## Дэлгэрэнгүй

### 1. Firestore & Realtime Database Security Rules
- **Secure by Default**: Бүх баримт бичгийг анхдагчаар хааж, нээлттэй `if true;` дүрмийг хориглоно:
```javascript
// АЮУЛТАЙ — Хориглоно
match /{document=**} {
  allow read, write: if true;
}

// ЗӨВ — Анхдагчаар хаах
match /{document=**} {
  allow read, write: if false;
}
```
- **Owner-Only Access**: Хэрэглэгчийн хувийн өгөгдөлд зөвхөн `request.auth.uid == userId` нөхцөлөөр хандуулна:
```javascript
match /users/{userId} {
  allow read, write: if request.auth != null && request.auth.uid == userId;
}
```
- **Schema & Type Validation**: Клиентээс ирэх өгөгдлийн төрөл, урт, тоон утгыг дүрмийн түвшинд шалгана:
```javascript
allow create, update: if request.resource.data.title is string
                      && request.resource.data.title.size() > 0
                      && request.resource.data.price is number;
```
- **Role-Based Access Control (RBAC)**: Custom claims (`request.auth.token.role`) эсвэл `get()` функцээр мэдээллийн сангаас эрх шалгана:
```javascript
function isAdmin() {
  return request.auth != null &&
    get(/databases/$(database)/documents/users/$(request.auth.uid)).data.role == 'admin';
}
```

### 2. Cloud Storage Security Rules
- Нээлттэй bucket үлдээхгүйгээр нэвтэрсэн статус болон эзэмшлийн эрхээр хязгаарлана.
- Файлын хэмжээ болон `contentType`-ийг шалгаж хортой файл байршуулахаас сэргийлнэ:
```javascript
allow write: if request.auth != null
              && request.resource.size < 5 * 1024 * 1024
              && request.resource.contentType.matches('image/.*');
```

### 3. API Keys, Service Account & Secrets
- **Firebase API Keys**: Клиентэд ил харагддаг тул GCP Console дээр зөвхөн шаардлагатай API-ууд (Identity Toolkit, Firestore гэх мэт) болон продакшн домайны `HTTP Referrer`-ээр хязгаарлана.
- **Service Account (`service-account.json`)**: Super-admin эрхтэй тул Git репозитор эсвэл фронтенд кодод хэзээ ч оруулахгүй; зөвхөн сервер талын environment variable эсвэл Cloud Run/Functions IAM role ашиглана.
- **Secrets Management**: Гуравдагч талын түлхүүрүүдийг (Stripe, SendGrid гэх мэт) **Google Cloud Secret Manager** (`defineSecret`) ашиглан хадгална.

### 4. Firebase Authentication, App Check & Cloud Functions
- **Authentication**: Эмзэг үйлдлийн өмнө имэйл баталгаажуулалт шаардана; Authorized Domains жагсаалтаас тест/локал домайныг цэвэрлэнэ.
- **Custom Claims Server-Only Mutation Invariant**: `auth.setCustomUserClaims` нь зөвхөн сервер талын Admin SDK-аас зөвшөөрөл шалгасны дараа шинэчлэгдэнэ; клиент талын өөрчлөлтийг хатуу хориглоно.
- **App Check**: Бот болон API урвуулан ашиглалтаас хамгаалахын тулд **Play Integrity** (Android), **DeviceCheck / App Attest** (iOS), **reCAPTCHA Enterprise** (Web) ашиглана.
- **Cloud Functions Auth Gate**: Бүх эмзэг `onCall` болон HTTPS функцэд `context.auth` шалгаж, байхгүй бол `HttpsError('unauthenticated', ...)` шидэнэ:
```typescript
if (!context.auth) {
  throw new HttpsError('unauthenticated', 'The function must be called while authenticated.');
}
```

### Зохицуулалт ба гүйцэтгэлийн хяналтын хүснэгт

| Хэмжээс | Стандарт ба гэрээ |
| :--- | :--- |
| **Холбогдох ур чадварууд** | `database-orm-expert`, `saas-multi-tenant`, `authentication-identity-expert`, `zero-trust-secret-vault`, `autonomous-red-teamer`, `rate-limit-abuse-prevention` |
| **Dispatch (CLI / MCP)** | `vibes skill exec firebase-security-expert <audit\|eval\|verify\|generate\|blueprint>` / `vibes_skill_dispatch`, `vibes_verify_invariants`, `vibes_verify_gate` |
| **NFR & Anti-Slop** | Хувийн баримт дээр 100% authenticated rule, wildcard public write rule тэг, бүх mutation endpoint дээр App Check идэвхтэй, `node scripts/check-anti-slop.js --strict` шалгалтаар баталгаажсан |

## Практикт хэрэглэх нь
- Firebase (Firestore, Realtime DB, Cloud Storage, Auth, Cloud Functions) ашигладаг веб болон мобайл аппыг продакшнд гаргахын өмнө аюулгүй байдлын аудит хийхэд ашиглана.
- Шинэ коллекц, bucket эсвэл Cloud Function нэмэх бүрд default deny дүрэм, өгөгдлийн схемийн шалгалт, App Check болон custom claims-ийн сервер талын тусгаарлалтыг баталгаажуулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Authentication Identity Expert]]
- [[Zero Trust Secret Vault]]
- [[Database Orm Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\firebase-security-expert\SKILL.md`
