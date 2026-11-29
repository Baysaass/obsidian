---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/passkeys-webauthn-identity-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Passkeys WebAuthn Identity Expert

## Гол санаа
**FIDO2 / WebAuthn Level 3 Passkeys** нь нууц үггүй, фишингийн халдлагад тэсвэртэй криптограф танилт (passwordless authentication) хийх үйлдвэрлэлийн стандарт юм. Энэхүү хандлага нь `@simplewebauthn/server` ба `@simplewebauthn/browser`, **Conditional UI** автомат бөглөлт, олон домэйн хоорондын **Related Origin Requests (ROR)**, санхүүгийн өндөр эрсдэлтэй үйлдэлд зориулсан **Step-Up Authentication** болон **RFC 9449 DPoP** (Demonstrating Proof-of-Possession) токен хамгаалалтыг нэгтгэдэг. Нууц үг алдагдах, дахин ашиглах, MITM болон токен хулгайлах эрсдэлийг криптограф баталгаажуулалт, нэг удаагийн challenge болон гарын үсгийн тоолуур (signature counter)-аар бүрэн хаах нь энэ архитектурын гол ач холбогдол юм.

## Дэлгэрэнгүй

### 1. Аюулгүй байдлын үндсэн инвариантууд (Core Security Invariants & Guardrails)

| Инвариант (Invariant) | Сэргийлэх эмзэг байдал | Хэрэгжүүлэлтийн шаардлага |
| :--- | :--- | :--- |
| **Single-Use Challenge** | Replay халдлага | Сервер талд $\ge 32$-байт CSPRNG challenge үүсгэж, Redis-т $\le 300\text{s}$ TTL-тэй хадгалаад эхний баталгаажуулалт дээр атомик байдлаар устгах (`GETDEL` / `DELETE ... RETURNING` эсвэл шууд `del`). |
| **Strict `expectedOrigin` & `expectedRPID`** | Phishing / MITM | `verifyRegistrationResponse` ба `verifyAuthenticationResponse` дээр зөвшөөрөгдсөн production origin болон RP ID-г хатуу шалгах (wildcard `*` хэзээ ч ашиглахгүй). |
| **Mandatory User Verification (`uv`)** | Эзэнгүй төхөөрөмжийн урвуулан ашиглалт | Нэвтрэлт, санхүүгийн гүйлгээ, credential өөрчлөлт дээр `userVerification: 'required'` (`requireUserVerification: true`) заавал шаардах. |
| **Sign Count Anomaly Detection** | Хуулбарлагдсан техник түлхүүр (Cloned Authenticators) | Credential бүрийн `counter`-ийг хадгалж, `newCounter > 0 && newCounter <= storedCounter` нөхцөл илэрвэл клон хийгдсэн сэжигтэй тохиолдол гэж тэмдэглэх. |
| **Extension Feature-Detection** | API алдаа ба нийцтэй байдал | `prf` (түлхүүр үүсгэх) болон **Signal API** (`signalUnknownCredential`, `signalAllAcceptedCredentials`) ашиглахын өмнө заавал feature-detect хийх. |
| **Multi-Credential & Recovery** | Төхөөрөмж алдах эрсдэл | Хэрэглэгчид $\ge 2$ passkey бүртгүүлэхийг шаардах (эсвэл Argon2id-ээр hash хийсэн recovery code хадгалах), credential устгахын өмнө step-up passkey баталгаажуулалт авах. |

### 2. Бүртгэл ба баталгаажуулалт (`@simplewebauthn/server`)
Challenge-ийг Redis дээр 300 секундийн хугацаатай хадгалж, баталгаажуулалт хийх даруйд устгах загвар:

```typescript
const options = await generateRegistrationOptions({
  rpName: RP_NAME,
  rpID: RP_ID,
  userName: user.email,
  userID: new TextEncoder().encode(user.id),
  attestationType: 'none',
  excludeCredentials: user.existingCredentialIdsB64Url.map((id) => ({ id })),
  authenticatorSelection: {
    residentKey: 'preferred',
    userVerification: 'required',
  },
});
await redis.set(`webauthn:reg:${user.id}`, options.challenge, { ex: 300 });
```

Баталгаажуулалтын шатанд Redis-ээс авсан `expectedChallenge`-ийг шууд устгаж `verifyRegistrationResponse({ response, expectedChallenge, expectedOrigin, expectedRPID, requireUserVerification: true })` дуудна.

### 3. Conditional UI ба Клиент чадамж шалгах
- Хөтөч дээр `PublicKeyCredential.isConditionalMediationAvailable()` болон `PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable()`-г зэрэг шалгана.
- Нэвтрэх талбар дээр `autoComplete="username webauthn"` ашигласнаар autofill хэлбэрээр passkey сонгох боломжтой болно.

### 4. Step-Up Authentication ба RFC 9449 DPoP (Sender-Constrained Tokens)
Хулгайлагдсан OAuth/session токеныг өөр этгээд дахин ашиглахаас сэргийлж `dpop+jwt` proof шалгана:
- Header-ийн `typ` нь заавал `'dpop+jwt'` байна (`ES256` эсвэл `RS256`, дотор нь `jwk` байна).
- `claims.htm` нь HTTP method-тэй, `claims.htu` (query string-гүй) нь зорилтот URI-тай таарна.
- Цагийн зөрүү (`|now - claims.iat|`) $\le 60$ секунд байна.
- Access token холболт (`ath`): $\text{base64url}(\text{SHA256}(\text{accessToken}))$ утга `claims.ath`-тай тэнцүү байна.

### 5. PostgreSQL Schema (RLS) ба WebAuthn PRF E2EE
- `public.passkey_credentials` хүснэгтэд `credential_id` (PK), `user_id`, `tenant_id`, `public_key` (`BYTEA`), `counter` (`BIGINT`), `device_type` (`singleDevice` / `multiDevice`), `backed_up`, `transports` (`TEXT[]`), `aaguid` хадгалж **Row Level Security (RLS)** идэвхжүүлнэ.
- **WebAuthn PRF Extension**: Authenticator-ийн HMAC-Secret (`getClientExtensionResults().prf.results.first`)-ийг `crypto.subtle.importKey(..., 'HKDF')` болон `deriveKey` (SHA-256)-аар дамжуулж клиент талдаа 256-битийн `AES-GCM` түлхүүр гарган авснаар сервер хэрэглэгчийн шифрлэлтийн түлхүүрийг огт харахгүй.

### 6. Олон домэйн ROR ба Signal API
- Олон домэйн дээр нэг RP ID хуваалцахдаа `/.well-known/webauthn` файлд `{"origins": ["https://app...", "https://id...", "https://eu..."]}` байрлуулна (мөн iOS `apple-app-site-association`, Android `assetlinks.json`).
- Сервер дээр хүчингүй болсон passkey-г хөтчийн нууц үгийн менежерт мэдэгдэхдээ `PublicKeyCredential.signalAllAcceptedCredentials({ rpId, userId, allAcceptedCredentialIds })` ашиглана.

### Шалгах хуудас (Verification Checklist)
- [ ] WebAuthn challenge нь $\ge 32$ санамсаргүй байт, Redis-т $\le 300\text{s}$ TTL-тэй, эхний шалгалтаар устдаг.
- [ ] Login input нь `autoComplete="username webauthn"` атрибуттай.
- [ ] Олон домэйн орчинд `/.well-known/webauthn` болон мобайл холбоосын файлууд тохируулагдсан.
- [ ] Хэрэглэгч олон passkey бүртгүүлэх болон баталгаажсан account recovery урсгалтай.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: FaceID, TouchID, Windows Hello эсвэл техник YubiKey ашиглан нууц үггүй бүртгэл/нэвтрэлт хийх; API түлхүүр харуулах, мөнгөн шилжүүлэг хийх, эрх ахиулах зэрэг өндөр эрсдэлтэй үйлдэлд биометрийн step-up баталгаажуулалт шаардах үед.
- **Хэрхэн хэрэгжүүлэх**: Веб (`app.example.com`), бүсийн домэйн болон iOS/Android апп хооронд Passkey хуваалцах бол эхнээс нь ROR болон well-known файлуудыг төлөвлөнө. OAuth/session токеныг API рүү дамжуулахдаа хулгайд алдагдсан ч ашиглах боломжгүй болгохын тулд RFC 9449 DPoP баталгаажуулалтыг нэмнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Authentication Identity Expert]]
- [[Zero Trust Secret Vault]]
- [[Payment Gateway Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\passkeys-webauthn-identity-expert\SKILL.md`
