---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/zero-trust-secret-vault)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Zero Trust Secret Vault

## Гол санаа
**Zero-Trust Secret Vault** нь микросервис, edge worker болон CI/CD дамжлагад нууц түлхүүр, өгөгдлийн сангийн холболт, төлбөрийн гарын үсгийн түлхүүр зэрэг өндөр эрхтэй мэдээллийг (`credentials`) ямар ч plain-text `.env` файлгүйгээр, хамгийн бага эрхийн зарчмаар (`least-privilege`) удирдах аюулгүй байдлын инженерчлэлийн загвар юм. **Infisical**, **HashiCorp Vault**, **Doppler** зэрэг системээр динамик түр зөвшөөрөл (`dynamic lease`) түгээж, програм асах үед `Zod` схемээр хатуу шалгах нь тохиргооны алдаа болон нууц алдагдах эрсдэлийг асаалтын мөчид таслан зогсоодог. Түүнчлэн **Envelope Encryption (`AES-256-GCM`)**, хос түлхүүрийн эргэлт (`dual-key rotation`), санах ой тэглэх (`buffer zeroization`) болон `Gitleaks` pre-commit шүүлтүүр нь нууцлалын алдагдлаас давхар хамгаалалт үүсгэдэг.

## Дэлгэрэнгүй

### 1. Нууцлалын удирдлагын архитектурын матриц (Secret Management Architecture Matrix)

| Давхарга (`Layer`) | Механизм (`Mechanism`) | Хэрэгсэл / Стандарт (`Tool / Standard`) | Эргэлтийн бодлого (`Rotation Policy`) |
| :--- | :--- | :--- | :--- |
| **Build / CI Pipeline** | Federated OIDC Short-Lived Token | GitHub Actions OIDC $\rightarrow$ AWS/GCP/Vault | Жоб бүрт түр хугацаатай (`15 min TTL`) |
| **Runtime Config Injection** | Machine Identity Universal Auth | Infisical SDK / Doppler / Vault Agent | Динамик түр зөвшөөрөл (`1–24 hr TTL`) |
| **Boot-Time Contract** | Strict Runtime Schema Validation | `Zod` + `@t3-oss/env-core` | Процесс асах бүрт баталгаажуулна |
| **Tenant BYOK Secrets** | Envelope Encryption (`KEK` + `DEK`) | Node `crypto` `aes-256-gcm` + Cloud KMS | Жил бүрийн KEK / Бичлэг бүрийн DEK |

### 2. Гол хэрэгжүүлэлтийн загварууд (Core Implementation Patterns)

#### А. Асаалтын үеийн орчны хувьсагчийн хатуу гэрээ (Fail-Fast Boot-Time Contract)
Бизнес логик дотор `process.env.SOME_KEY`-г тархай бутархай дуудах болон серверийн нууцыг браузерын bundle рүү алдахыг хориглоно:

```typescript
// src/config/env.ts
import { z } from 'zod';

const serverEnvSchema = z.object({
  NODE_ENV: z.enum(['development', 'test', 'production']).default('development'),
  DATABASE_URL: z.string().url().startsWith('postgres'),
  DOKU_CLIENT_ID: z.string().min(8),
  DOKU_SECRET_KEY_CURRENT: z.string().min(32),
  DOKU_SECRET_KEY_PREVIOUS: z.string().min(32).optional(),
  ENVELOPE_MASTER_KEY_HEX: z.string().regex(/^[0-9a-fA-F]{64}$/, 'Must be 32-byte hex key (64 chars)'),
  UPSTASH_REDIS_REST_URL: z.string().url(),
});

function validateServerEnv() {
  if (typeof window !== 'undefined') {
    throw new Error('[Zero-Trust] Server environment module imported inside browser client bundle!');
  }
  const parsed = serverEnvSchema.safeParse(process.env);
  if (!parsed.success) {
    const missing = parsed.error.issues.map((i) => `${i.path.join('.')}: ${i.message}`).join('; ');
    throw new Error(`[Zero-Trust] Invalid or missing environment variables: ${missing}`);
  }
  return Object.freeze(parsed.data);
}

export const env = validateServerEnv();
```

#### Б. Tenant-ийн API түлхүүрийг Envelope Encryption (`AES-256-GCM`) ашиглан шифрлэх
Хэрэглэгчийн гуравдагч API түлхүүр эсвэл OAuth token (`BYOK`) хадгалахдаа энгийн текст болон баталгаажуулалтгүй `AES-CBC` хэзээ ч ашиглахгүй. 12 байт давтагдашгүй IV үүсгэж, `tenantId`-г Additional Authenticated Data (`AAD`) болгон уяж, 16 байт `authTag`-аар бүрэн бүтэн байдлыг баталгаажуулна:

```typescript
// src/lib/vault/envelope-crypto.ts
import crypto from 'node:crypto';

const ALGORITHM = 'aes-256-gcm';
const IV_LENGTH = 12;

export interface EncryptedSecretRecord {
  ciphertextB64: string;
  ivB64: string;
  authTagB64: string;
  keyVersion: number;
}

export function encryptTenantSecret(
  plaintext: string,
  masterKeyHex: string,
  tenantId: string,
  keyVersion = 1
): EncryptedSecretRecord {
  const key = Buffer.from(masterKeyHex, 'hex');
  if (key.byteLength !== 32) {
    throw new Error('Master key must be exactly 32 bytes (256 bits)');
  }

  const iv = crypto.randomBytes(IV_LENGTH);
  const cipher = crypto.createCipheriv(ALGORITHM, key, iv);
  cipher.setAAD(Buffer.from(tenantId, 'utf8'));

  const encrypted = Buffer.concat([cipher.update(plaintext, 'utf8'), cipher.final()]);
  const authTag = cipher.getAuthTag();

  return {
    ciphertextB64: encrypted.toString('base64'),
    ivB64: iv.toString('base64'),
    authTagB64: authTag.toString('base64'),
    keyVersion,
  };
}

export function decryptTenantSecret(
  record: EncryptedSecretRecord,
  masterKeyHex: string,
  tenantId: string
): string {
  const key = Buffer.from(masterKeyHex, 'hex');
  const iv = Buffer.from(record.ivB64, 'base64');
  const authTag = Buffer.from(record.authTagB64, 'base64');
  const ciphertext = Buffer.from(record.ciphertextB64, 'base64');

  const decipher = crypto.createDecipheriv(ALGORITHM, key, iv);
  decipher.setAAD(Buffer.from(tenantId, 'utf8'));
  decipher.setAuthTag(authTag);

  const decrypted = Buffer.concat([decipher.update(ciphertext), decipher.final()]);
  return decrypted.toString('utf8');
}
```

#### В. Тасалдалгүй хос түлхүүрийн Webhook эргэлт (Zero-Downtime Dual-Key Rotation)
Түлхүүр солих шилжилтийн хугацаанд `CURRENT` болон `PREVIOUS` түлхүүрийн аль алинаар баталгаажуулсан гарын үсгийг тогтмол хугацааны харьцуулалт (`crypto.timingSafeEqual`) ашиглан шалгана:

```typescript
// src/lib/vault/dual-key-verifier.ts
import crypto from 'node:crypto';

export function verifyWebhookHmacDualKey(
  rawBody: string,
  providedSignatureHex: string,
  activeSecrets: readonly string[]
): { verified: boolean; matchedKeyIndex: number } {
  const providedBuf = Buffer.from(providedSignatureHex, 'hex');

  for (let i = 0; i < activeSecrets.length; i++) {
    const secret = activeSecrets[i];
    if (!secret) continue;

    const expectedHex = crypto.createHmac('sha256', secret).update(rawBody, 'utf8').digest('hex');
    const expectedBuf = Buffer.from(expectedHex, 'hex');

    if (
      providedBuf.byteLength === expectedBuf.byteLength &&
      crypto.timingSafeEqual(providedBuf, expectedBuf)
    ) {
      return { verified: true, matchedKeyIndex: i };
    }
  }

  return { verified: false, matchedKeyIndex: -1 };
}
```

#### Г. Динамик Lease шинэчлэгч ба санах ой тэглэх (Buffer Zeroization)
Vault/Infisical-аас богино хугацааны нууц татаж, хугацаа дуусахаас өмнө (`ttlSeconds * 0.75`) арын горимд шинэчилж, зогсох үед `Buffer.fill(0)`-ээр санах ойг цэвэрлэнэ:

```typescript
// src/lib/vault/lease-secret-manager.ts
export interface DynamicSecretLease {
  readonly secretValue: string;
  readonly leaseDurationSeconds: number;
  readonly renewable: boolean;
}

export class ZeroTrustLeaseManager {
  private secretBuffer: Buffer | null = null;
  private refreshTimer: ReturnType<typeof setTimeout> | null = null;

  constructor(private readonly fetchLease: () => Promise<DynamicSecretLease>) {}

  public async initialize(): Promise<void> {
    const lease = await this.fetchLease();
    this.writeToBuffer(lease.secretValue);
    this.scheduleRenewal(lease.leaseDurationSeconds);
  }

  public getSecret(): string {
    if (!this.secretBuffer) {
      throw new Error('VAULT_LEASE_UNINITIALIZED: Secret buffer has not been initialized or was zeroized.');
    }
    return this.secretBuffer.toString('utf8');
  }

  public zeroizeAndStop(): void {
    if (this.refreshTimer) {
      clearTimeout(this.refreshTimer);
      this.refreshTimer = null;
    }
    if (this.secretBuffer) {
      this.secretBuffer.fill(0);
      this.secretBuffer = null;
    }
  }

  private writeToBuffer(nextSecret: string): void {
    if (this.secretBuffer) {
      this.secretBuffer.fill(0);
    }
    this.secretBuffer = Buffer.from(nextSecret, 'utf8');
  }

  private scheduleRenewal(ttlSeconds: number): void {
    const renewAfterMs = Math.max(5_000, Math.floor(ttlSeconds * 0.75 * 1000));
    this.refreshTimer = setTimeout(async () => {
      const nextLease = await this.fetchLease();
      this.writeToBuffer(nextLease.secretValue);
      this.scheduleRenewal(nextLease.leaseDurationSeconds);
    }, renewAfterMs);
    this.refreshTimer.unref();
  }
}
```

#### Д. `.gitleaks.toml` Pre-Commit шүүлтүүр
```toml
# .gitleaks.toml
title = "Vibes-Plug Zero-Trust Gitleaks Configuration"

[extend]
useDefault = true

[[rules]]
id = "vibes-private-key-pem"
description = "Detect PEM-encoded Private Keys"
regex = '''-----BEGIN (?:RSA |EC |OPENSSH |PRIVATE )?PRIVATE KEY-----'''
tags = ["key", "pem", "zero-trust"]

[[rules]]
id = "vibes-doku-stripe-live-secret"
description = "Detect Live Payment Gateway Secret Keys"
regex = '''(?i)(?:sk_live_[0-9a-zA-Z]{24,}|SK-[0-9a-zA-Z]{20,})'''
tags = ["fintech", "payment", "secret"]

[allowlist]
description = "Allow template example files only"
paths = [
  '''^\.env\.example$''',
  '''^\.env\.template$'''
]
```

### 3. Баталгаажуулалтын шалгах хуудас ба NFR гэрээ
- `.env*` файлууд (`.env.example`-аас бусад) `.gitignore`, `.dockerignore`, `.gitleaks.toml`-оор хаагдсан байх.
- Програм асахдаа бүх шаардлагатай орчны хувьсагчийг `Zod` схемээр шалгаж, буруу бол шууд алдаа өгч зогсох.
- Tenant-ийн нууцууд давтагдашгүй 12-байт IV болон `cipher.setAAD(tenantId)` бүхий `aes-256-gcm`-ээр шифрлэгдсэн байх.
- Webhook болон API түлхүүрийн эргэлт нь `CURRENT` + `PREVIOUS` хос түлхүүрийг `crypto.timingSafeEqual`-ээр шалгадаг байх.
- Бүтэцлэгдсэн лог (`structured loggers`) нь `authorization`, `cookie`, `secret`, `password`, `apiKey` талбаруудыг нууцлан далдалдаг (`redact`) байх.
- **CLI / MCP:** `vibes skill exec zero-trust-secret-vault <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_critic_validate`, `vibes_self_heal`, `vibes_eval_sandbox`, `vibes_verify_invariants`.
- **NFR Invariants:** OWASP Top 10 зөрчилгүй (`0 vectors`), код дотор бичигдсэн нууцгүй (`0 hardcoded secrets`), домэйн логикийн branch coverage `>= 90%`, Anti-Slop зөрчилгүй (`node scripts/check-anti-slop.js --strict`).

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:**
  1. Өгөгдлийн сангийн URL, DOKU/Stripe гарын үсгийн түлхүүр, хувийн JWT түлхүүр, LLM API түлхүүр зэрэг өндөр эрхтэй нууц хадгалах үед.
  2. Програм асах мөчид орчны хувьсагчийг баталгаажуулж буруу тохиргоог эрт илрүүлэх (`fail fast`) үед.
  3. Үйлчилгээ зогсоолгүйгээр (`zero-downtime`) webhook эсвэл API түлхүүр солих үед.
  4. PostgreSQL дотор tenant тус бүрийн API түлхүүр эсвэл PII баганыг Envelope Encryption ашиглан шифрлэх үед.
- **Хэрэгжүүлэх зөвлөмж:**
  - Төслийн эхнээс `.gitleaks.toml` болон `.gitignore`/`.dockerignore` дүрмийг идэвхжүүлж, CI/CD дээр OIDC түр токен (`15 min TTL`) ашиглана.
  - Бүх нууц уншилтыг `src/config/env.ts` мэт ганц баталгаажсан цэгт төвлөрүүлж, унтрах үед `ZeroTrustLeaseManager.zeroizeAndStop()` дуудна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Product Management/Zero To Prod Orchestrator]]
- [[05 - KNOWLEDGE/Security/Authentication Identity Expert]]
- [[05 - KNOWLEDGE/DevOps/CI CD DevOps Architect]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\zero-trust-secret-vault\SKILL.md`
