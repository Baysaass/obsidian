---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/post-quantum-crypto-migrator)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Post Quantum Crypto Migrator

## Гол санаа
Халдагчид өнөөдөр шифрлэгдсэн санхүүгийн webhook, урт хугацааны JWT, TLS handshake болон өгөгдлийн сангийн нууц мэдээллийг цуглуулан хадгалж, криптографын хувьд ашиглах боломжтой квант компьютер (CRQC) гарч ирэх үед Shor-ийн алгоритмаар тайлах **“Harvest Now, Decrypt Later” (HNDL)** халдлагыг аль хэдийн хэрэгжүүлж байна. Сонгодог тэгш бус криптограф (RSA, ECDSA, ECDH, `secp256k1`) нь квант компьютерийн эсрэг олон гишүүнтийн хугацаанд эвдэгдэх эрсдэлтэй. Тиймээс **Post-Quantum Cryptography (PQC) Migrator** нь кодын сан дахь криптограф примитивүүдийг аудит хийж, **NIST-ийн баталсан FIPS стандартууд** (FIPS 203 ML-KEM, FIPS 204 ML-DSA, FIPS 205 SLH-DSA) болон **Hybrid Post-Quantum Schemes** (сонгодог + PQC хослол) руу шилжүүлснээр квант болон сонгодог аль ч халдлагаас хамгаалах баталгааг бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. NIST-ийн баталсан PQC стандартуудын матриц (FIPS 203, 204, 205)

| Стандарт | Алгоритм | Примитив (Primitive) | Public Key хэмжээ | Ciphertext / Signature | Гол хэрэглээ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **FIPS 203** | **ML-KEM-768** (Kyber) | Key Encapsulation (KEM) | 1,184 bytes | 1,088 bytes | TLS 1.3, өгөгдлийн сангийн талбарын шифрлэлт, Webhooks |
| **FIPS 204** | **ML-DSA-65** (Dilithium) | Digital Signature | 1,952 bytes | 3,309 bytes | Санхүүгийн API хүсэлт гарын үсэг зурах, төлбөрийн баримт |
| **FIPS 205** | **SLH-DSA-128s** (SPHINCS+) | Stateless Hash Signature | 32 bytes | 7,856 bytes | Урт хугацааны Root CA, Firmware гарын үсэг зурах |

### 2. Hybrid X25519 + ML-KEM-768 түлхүүр нэгтгэх (Key Encapsulation Combiner)
**Hybrid Post-Quantum Scheme** нь сонгодог (X25519 ECDH) болон пост-квант (FIPS 203 ML-KEM-768) нууц түлхүүрүүдийг **NIST SP 800-56C Dual Combiner** (HKDF) ашиглан нэгтгэдэг. Ингэснээр lattice дээр суурилсан шинэ алгебрийн халдлага гарч ML-KEM эвдэгдсэн ч X25519 хамгаална; эсрэгээр квант компьютер X25519-ийг эвдсэн ч ML-KEM хамгаалах тул аюулгүй байдал нь сонгодог стандартаас үргэлж их буюу тэнцүү ($\ge$) байна.

```typescript
import { createHash, hkdfSync } from 'node:crypto';

export function deriveHybridQuantumSharedSecret(
  classicalEcdhSecret: Buffer,
  pqcMlKemSecret: Buffer,
  contextInfo: string
): Buffer {
  const combinedInput = Buffer.concat([classicalEcdhSecret, pqcMlKemSecret]);
  const salt = createHash('sha3-256').update(contextInfo).digest();
  return Buffer.from(hkdfSync('sha3-256', combinedInput, salt, Buffer.from('HYBRID-KEM-2026'), 32));
}
```

### 3. Дэд бүтэц ба өгөгдлийн санд тавигдах шаардлагууд
- **Өгөгдлийн сангийн багана (Database Columns)**: PQC нийтийн түлхүүр (1,184 bytes) болон гарын үсэг (3,309 bytes) нь стандарт `VARCHAR(255)`-аас хэтэрдэг тул PostgreSQL дээр `BYTEA`, MySQL дээр `BLOB` төрөл ашиглах шаардлагатай.
- **HTTP Header хязгаар**: Base64 форматтай гарын үсэг $\sim 4.4\text{ KB}$ хүрдэг тул reverse proxy (NGINX/Caddy) дээр толгой хэсгийн буферийг өргөтгөж тохируулна:
  `large_client_header_buffers 4 16k;`
- **mTLS & Сертификатууд**: Пост-квант X.509 сертификатын гинжин хэлхээнд (certificate chains) илүү том payload төсөв хуваарилах шаардлагатай.

### 4. Чанарын инвариант ба CLI/MCP удирдлага
- **CLI командаар ажиллуулах**: `vibes skill exec post-quantum-crypto-migrator <audit|eval|verify|generate|blueprint>`
- **MCP хэрэгслүүд**: `vibes_skill_dispatch`, `vibes_critic_validate`, `vibes_self_heal`, `vibes_eval_sandbox`, `vibes_verify_invariants`
- **Аюулгүй байдал ба чанарын шаардлага**: OWASP Top 10 вектор тэг, код дотор хатуу бичсэн нууц түлхүүр (hardcoded secrets) тэг, домэйн логик дээр $\ge 90\%$ branch coverage, Anti-Slop зөрчилгүй бүрэн гаралтыг `node scripts/check-anti-slop.js --strict` командаар баталгаажуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**:
  - Урт хугацаанд нууцлал хадгалах шаардлагатай санхүүгийн API, төлбөрийн баримт, webhook болон нууц мэдээлэл хадгалдаг системүүдийг HNDL халдлагаас хамгаалах үед.
  - Кодын сан дахь хуучирсан RSA, ECDSA, ECDH, `secp256k1` зэрэг сонгодог тэгш бус криптограф примитивүүдийг аудит хийж FIPS 203/204/205 стандарт руу шилжүүлэх үед.
  - Өгөгдлийн сангийн схем болон NGINX/Caddy зэрэг reverse proxy-г том хэмжээтэй PQC түлхүүр, гарын үсэгт нийцүүлэн шинэчлэх үед.
- **Хэрэгжүүлэх дараалал**: Эхлээд кодын сан дахь криптограф ашиглалтыг аудит хийж, дараа нь `X25519 + ML-KEM-768` эсвэл `ML-DSA-65` гибрид давхаргыг нэвтрүүлэн, төгсгөлд нь өгөгдлийн сангийн `BYTEA`/`BLOB` багана болон HTTP header буферийг тохируулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Zero Trust Secret Vault]]
- [[Authentication & Identity]]
- [[API Design]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\post-quantum-crypto-migrator\SKILL.md`
