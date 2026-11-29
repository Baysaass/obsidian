---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/rate-limit-abuse-prevention)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Rate Limit Abuse Prevention

## Гол санаа
**Rate Limit & Abuse Prevention** нь API болон веб аппликейшнийг хэтрүүлсэн ачаалал, автомат бот, DDoS халдлага болон нэвтрэх нууц үг таах (**brute-force**) оролдлогоос хамгаалах цогц инженерчлэлийн стандарт юм. Энэ нь **Sliding Window**, **Token Bucket** зэрэг хурд хязгаарлах алгоритмуудыг тархсан Redis/Upstash систем дээр атомик байдлаар хэрэгжүүлж, **Cloudflare Turnstile** бот хамгаалалт, шаталсан SaaS квот болон найдвартай **API Key** удирдлагыг нэгтгэдэг. Ингэснээр үйлчилгээний тогтвортой байдлыг хадгалж, хэрэглэгчийн хэвийн урсгалыг тасалдуулахгүйгээр аюулгүй байдлыг хангана.

## Дэлгэрэнгүй

### 1. Хурд хязгаарлах алгоритмуудын харьцуулалт
| Алгоритм | Ажиллах зарчим | Тохиромжтой хэрэглээ | Огцом урсгал (Burst) |
| :--- | :--- | :--- | :--- |
| **Fixed Window** | Тодорхой хугацааны зааг дээр тоолуурыг тэглэнэ | Энгийн endpoint-ууд | Цонхны зааг дээр 2 дахин их ачаалал (double burst) зөвшөөрч эрсдэл үүсгэнэ |
| **Sliding Window** | Өнхрөх цонхоор жигд хуваарилна | Ихэнх API endpoint | Жигд, заагийн огцом үсрэлтгүй |
| **Token Bucket** | Тогтмол хурдаар токен цэнэглэгдэнэ | Өндөр урсгалтай (High-throughput) API | Хяналттай burst урсгалыг зөвшөөрнө |
| **Leaky Bucket** | Тогтмол хурдаар боловсруулж илүүг дарааллуулна | Stream processing | Burst огт зөвшөөрөхгүй, тогтмол хурд |

> **Зөвлөмж:** Ихэнх API endpoint-д **Sliding Window**, харин түр зуурын огцом хүсэлт зөвшөөрөх шаардлагатай үед **Token Bucket** ашиглана.

### 2. Edge Rate Limiting (`@upstash/ratelimit`) ба SaaS шатлал
- Тархсан орчинд (`middleware.ts`) Upstash Redis ашиглан endpoint-оос хамаарсан хязгаар тогтооно:
  - Public API: 10 хүсэлт / 10с (`rl:public`)
  - Authenticated API: 100 хүсэлт / 1м (`rl:auth`)
  - Login: 5 оролдлого / 15м (`rl:login`)
  - Password reset: 3 хүсэлт / 1ц (`rl:pwreset`)
- **Tiered SaaS Limits:** `free` (100/1ц), `pro` (5,000/1ц), `enterprise` (50,000/1ц) гэх мэт багцын түвшнээр `user.id` дээр тулгуурлан хязгаарлана.

### 3. Атомик Redis Lua Token-Bucket (LLM & Variable Cost Quotas)
Нэг хүсэлт нь харилцан адилгүй тооцооллын нэгж (`costUnits` / `costTokens`) зарцуулдаг AI/LLM болон багц GraphQL үйлдэлд race condition-оос сэргийлж **атомик Redis Lua скрипт** ашиглана:
- `HMGET` ашиглан `tokens` болон `lastRefillMs`-ийг уншиж, өнгөрсөн хугацаагаар цэнэглэнэ.
- Хэрэв `tokens < requestedCost` бол `{ 0, floor(tokens), ceil((requestedCost - tokens) / refillRatePerSec) }` буцааж, `Retry-After` хугацааг яг тооцоолно.
- Амжилттай үед үлдэгдлийг хасаж `HMSET` + `EXPIRE` хийнэ.

### 4. Бот хамгаалалт, Brute-Force ба API Key аюулгүй байдал
- **Cloudflare Turnstile:** Маягт дээр `@marsidev/react-turnstile` ашиглаж, сервер талд `https://challenges.cloudflare.com/turnstile/v0/siteverify` хаягаар токеныг баталгаажуулна. Бүх хүсэлт дээр бус сэжигтэй үйлдэл илэрсэн үед идэвхжүүлнэ.
- **Brute-Force хамгаалалт:** `login-attempts:${email}:${ip}` түлхүүр дээр `MAX_ATTEMPTS = 5`, `LOCKOUT_DURATION = 15 * 60` (15 мин) болон шаталсан саатал (`[0, 1000, 2000, 4000, 8000]` мс) хэрэгжүүлж, амжилттай нэвтэрмэгц `redis.del` хийнэ.
- **API Key удирдлага:** `sk_live_${nanoid(32)}` хэлбэрээр үүсгээд эхний 12 тэмдэгтийг (`prefix`) танихад зориулж хадгалж, түлхүүрийг бүхэлд нь **`@node-rs/argon2`** (Argon2id)-оор хэшлэж хадгална. Энгийн текстээр хэзээ ч хадгалахгүй бөгөөд зөвхөн үүсгэх мөчид ганц удаа буцаана.

### 5. HTTP 429 хариуны толгой (Response Headers) ба Хориглох алдаанууд
| Header | Зорилго | Жишээ |
| :--- | :--- | :--- |
| `X-RateLimit-Limit` | Зөвшөөрөгдөх дээд хязгаар | `100` |
| `X-RateLimit-Remaining` | Цонхонд үлдсэн хүсэлтийн тоо | `87` |
| `X-RateLimit-Reset` | Цонх шинэчлэгдэх Unix timestamp | `1723382400` |
| `Retry-After` | Дахин оролдох хүртэл хүлээх секунд (429 үед заавал) | `60` |

**Hard Guardrails:**
1. Олон инстанцтай системд `new Map()` зэрэг санах ойн дотоод тоолуур ашиглахыг хориглоно (deploy хийхэд тэглэгдэнэ).
2. Нэвтэрсэн хэрэглэгчийг зөвхөн IP-ээр бус `tenantId:userId` эсвэл `apiKeyPrefix` хослолоор хязгаарлана (NAT / CGNAT хэрэглэгчдийг буруу хаахаас сэргийлнэ).
3. `429 Too Many Requests` хариу бүрд `Retry-After` болон `X-RateLimit-Reset` заавал багтаана.
4. Edge түвшний хамгаалалтыг (Cloudflare WAF) аппликейшний түвшинтэй хослуулна.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах:** Нийтийн болон баталгаажсан API endpoint хамгаалах, нэвтрэх/нууц үг сэргээх хэсгийг brute-force халдлагаас сэргийлэх, SaaS багцын квот ба API түлхүүр олголт хийх, эсвэл LLM токен зарцуулалт дээр суурилсан жинлэсэн хязгаарлалт тавих үед ашиглана.
- **Синерги ба шалгалт:** Edge инфра бүтцэд `cloudflare-workers-expert`, төлбөрийн багцын квотод `saas-billing`, аюулгүй байдлын туршилт ба fuzzing-д `autonomous-red-teamer` болон `production-ready-hardener`-тэй хамтран ашиглана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design Best Practices]]
- [[Authentication & Identity]]
- [[Cloudflare Workers & Edge]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\rate-limit-abuse-prevention\SKILL.md`
