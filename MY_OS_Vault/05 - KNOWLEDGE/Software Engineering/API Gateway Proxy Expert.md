---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/api-gateway-proxy-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# API Gateway Proxy Expert

## Гол санаа
**API Gateway Proxy Expert** нь микросервис болон serverless системүүдийн урд нэгдсэн орох цэг (Backend-for-Frontend / Service Perimeter) байгуулж, урсгалыг аюулгүй, тасалдалгүй чиглүүлэх продакшн архитектурын гарын авлага юм. Энэ нь **Caddy**, **NGINX**, **Traefik**, **Kong Gateway 3.8** ашиглан автомат SSL/TLS төгсгөл (Let's Encrypt, HTTP/2, HTTP/3 QUIC), буфергүй SSE/WebSocket болон AI токен стриминг, L7 түвшний rate limiting, canary урсгал хуваарилалт ба `X-Forwarded-For` хуурамч IP-аас хамгаалах аргачлалыг хамардаг. Ингэснээр дотоод сервисүүдийг DDoS, slowloris болон 502 алдаанаас хамгаалж, P99 хоцрогдлыг `< 85ms` түвшинд барихад тусалдаг.

## Дэлгэрэнгүй

### 1. Прокси ба Gateway-ийн үндсэн тохиргооны түвшнүүд
- **Level 1 — Caddyfile (Автомат TLS + Streaming)**: TLS 1.3 болон `zstd gzip` шахалтыг автоматаар идэвхжүүлж, аюулгүй байдлын толгойнууд (`Strict-Transport-Security`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy`) нэмнэ. SSE/WebSocket зам дээр `flush_interval -1` ашиглан буферлахыг унтрааж, `lb_policy round_robin`, `fail_duration 10s`, `max_fails 3` ачаалал тэнцвэржүүлэлт хийнэ.
- **Level 2 — NGINX (AI Streaming & SSE)**: LLM токен эсвэл SSE урсгал 4KB-16KB буферт гацаж TTFT (Time to First Token)-ийг эвдэхээс сэргийлж дараах тохиргоог заавал хийнэ:

```nginx
location /v1/stream {
    proxy_pass http://backend_nodes;
    proxy_http_version 1.1;
    proxy_set_header Connection "";
    proxy_buffering off;
    proxy_cache off;
    chunked_transfer_encoding on;
    proxy_read_timeout 600s;
    proxy_send_timeout 600s;
}
```

- **Level 3 — `X-Forwarded-For` Anti-Spoofing (TypeScript)**: Халдагчид IP rate limit тойрохын тулд хуурамч `X-Forwarded-For` илгээдэг тул эхний IP-г (`split(',')[0]`) хэзээ ч шууд уншиж болохгүй. Харин зөвхөн итгэмжлэгдсэн прокси IP (`trustedProxyIps`) жагсаалтыг баруунаас зүүн тийш шалгаж алгассаны дараа эхний итгэмжлэгдээгүй IP-г жинхэнэ харилцагчийн IP болгон авна:

```typescript
export function extractTrustedClientIp(
  xForwardedForHeader: string | null | undefined,
  directSocketIp: string,
  trustedProxyIps: ReadonlySet<string>
): string {
  if (!trustedProxyIps.has(directSocketIp) || !xForwardedForHeader) {
    return directSocketIp;
  }
  const hops = xForwardedForHeader.split(',').map((ip) => ip.trim()).filter(Boolean);
  for (let i = hops.length - 1; i >= 0; i--) {
    if (!trustedProxyIps.has(hops[i])) return hops[i];
  }
  return hops[0] || directSocketIp;
}
```

- **Level 4 — Kong Gateway 3.8 Declarative Config (`kong.yaml`)**: GitOps-т тохирсон DB-гүй (`_format_version: "3.0"`) тохиргоо ашиглан `x-tenant-id`-ээр `consistent-hashing` хийх, `/healthz` идэвхтэй шалгалт, Canary хуваарилалт (`weight: 90` stable vs `weight: 10` canary), Redis-д суурилсан `rate-limiting`, `correlation-id` (`x-request-id`), мөн `connect_timeout: 3000` (3s) хязгаар тогтооно.
- **Docker Compose + Traefik v3.1**: Docker label-аар (`traefik.enable=true`, `acme.tlschallenge=true`) сервисүүдийг автоматаар илрүүлж HTTPS сертификат олгоно.

### 2. Заавал мөрдөх периметрийн 5 дүрэм
1. **Стриминг дээр буфер унтраах**: `proxy_buffering off` (NGINX) эсвэл `flush_interval -1` (Caddy) ашиглах, урт унших хугацаа (`600s`) тавих.
2. **Forwarded толгой цэвэрлэх**: Итгэмжлэгдээгүй эх сурвалжийн `X-Forwarded-For` толгойг цэвэрлэж, баруунаас зүүн тийш баталгаажуулах.
3. **Идэвхтэй Health Check**: Унасан подыг шууд хасаж хэрэглэгчид 502 Bad Gateway буцаахгүй байх.
4. **Хатуу TLS 1.2/1.3 & HSTS**: TLS 1.0/1.1-ийг хориглож `Strict-Transport-Security: max-age=31536000; includeSubDomains; preload` илгээх.
5. **Хязгаарлагдмал Timeout ба Circuit Breaker**: `connect_timeout <= 3s` болон `max_fails` тохируулж slowloris болон thread-pool дүүрэлтээс сэргийлэх.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Микросервисүүдийн өмнө нэгдсэн API Gateway (BFF) тавих, AI моделын токен эсвэл SSE/WebSocket стриминг тасалдуулахгүй дамжуулах, L7 DDoS/rate-limit хамгаалалт болон автомат SSL/TLS (HTTP/2, HTTP/3) тохируулах үед ашиглана.
- **Хэрэгжүүлэх зөвлөмж**:
  - Жижиг/дунд системд автомат TLS-тэй Caddy эсвэл Docker орчинд Traefik, өндөр ачаалалтай стримингэд NGINX, олон түрээслэгчтэй (multi-tenant) canary болон бодлогын удирдлагад Kong `kong.yaml` сонгоно.
  - Бүх backend дээр `extractTrustedClientIp` маягийн баруун-зүүн хоп шалгалт ашиглаж IP хуурамчаар үйлдэх цоорхойг хаана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design Expert]]
- [[Server-Sent Events (SSE) & WebSockets]]
- [[Zero-Trust Perimeter Security]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\api-gateway-proxy-expert\SKILL.md`
