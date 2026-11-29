---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (chrome-devtools/cookie-debugging)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Cookie Debugging

## Гол санаа
Cookie Debugging нь вэб аппликейшны session төлөв, баталгаажуулалтын алдаа (`401`/`403`), нэвтрэлтийн дахин чиглүүлэлт (`302`/`307`), болон cookie зөвшөөрлийн (consent) нийцлийг Chrome DevTools MCP хэрэгслүүдээр оношлох системчилсэн арга зүй юм. Хөтөч дээрх `HttpOnly` cookie-г клиент талын JavaScript-ээс унших эсвэл устгах боломжгүй байдаг тул сүлжээний хүсэлт (`Cookie` / `Set-Cookie` header) болон тусгаарлагдсан орчныг (`isolatedContext`) зөв ялгаж ашиглах нь алдааг зөв илрүүлэхэд чухал ач холбогдолтой. Мөн гуравдагч талын cookie, `SameSite`, `Secure`, CHIPS (`Partitioned`) зэрэг аюулгүй байдлын анхааруулгуудыг бодит хөтөчийн орчинд шалгаснаар нууцлал болон хэрэглэгчийн нэвтрэлтийн тогтвортой байдлыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Үндсэн ойлголт ба хязгаарлалт (`HttpOnly` vs Client-Side)
- **Page Targeting**: `list_network_requests`, `get_network_request`, `list_console_messages`, `evaluate_script`, `navigate_page`, `take_snapshot`, `click`, `lighthouse_audit`, `close_page` зэрэг page-scoped хэрэгслүүд нь `pageId` параметр шаардана (`list_pages` эсвэл `new_page`-ээр авна).
- **`HttpOnly` хамгаалалт**: `HttpOnly` тэмдэглэгээтэй cookie-г клиент талын JavaScript (`cookieStore`, `document.cookie`) унших, өөрчлөх, устгах боломжгүй (устгах оролдлого хийвэл **silent failure** буюу чимээгүй алдаа гарна). Харин хөтөч тэдгээрийг гадагш гарах HTTP хүсэлтийн `Cookie` header-т автоматаар хавсаргадаг.

| Үйлдэл | Клиент JavaScript (`cookieStore` / `document.cookie`) | DevTools Network & Context хэрэгслүүд |
| :--- | :--- | :--- |
| **Non-HttpOnly унших** | `async () => await cookieStore.getAll()` | `get_network_request` (Request `Cookie`) |
| **HttpOnly унших** | Боломжгүй (хөтөчийн хамгаалалтаар хаалттай) | `get_network_request` (Request `Cookie`) |
| **Атрибут шалгах** (`Domain`, `Path`, `SameSite`, `Expires`) | `async () => await cookieStore.getAll()` | `get_network_request` (Response `Set-Cookie`) |
| **Non-HttpOnly өөрчлөх/устгах** | `async () => await cookieStore.set(...)` / `delete(...)` | N/A |
| **HttpOnly өөрчлөх/устгах** | Silent failure (ажиллахгүй) | `new_page(isolatedContext: ...)` ашиглан цэвэр төлөв үүсгэнэ |

### 2. Сессийн стратеги: Live Tab vs Isolated Context
- **Live Tab (Active Page)**: Идэвхтэй хэрэглэгчийн сесс, амьд `401`/`403` алдааг оношлоход ашиглана (`list_pages`-ээр `pageId` авна).
- **Clean-Slate (`isolatedContext`)**: Cookie consent banner, анхны зочлолт, эсвэл тэг-cookie баталгааг шалгахад өмнөх үлдэгдэл төлөвөөс ангид байхын тулд `new_page` дээр өвөрмөц `isolatedContext` (жнь: `"consent-audit-1"`) нэрээр нээж, дуусаад `close_page` дуудна.

### 3. Оношилгоо ба шалгалтын 4 үндсэн урсгал
1. **Authentication Failures & Redirects (`401`/`403`, `302`/`307`)**:
   - `list_network_requests(includePreservedRequests: true)` ашиглан алдаатай эсвэл redirect хийсэн хүсэлтийг олно.
   - `get_network_request(reqid)` дуудаж гадагш илгээсэн `Cookie` header-т шаардлагатай токен (`SESSION_ID`, `auth_token`) орсон эсэхийг шалгана. Хэрэв сүүлийн хүсэлт байхгүй бол `navigate_page(type: "reload")` эсвэл `evaluate_script(() => fetch(window.location.href))`-ээр шинэ хүсэлт өдөөнө.
   - Cookie дутуу эсвэл татгалзагдсан бол өмнөх нэвтрэлтийн хариуны `Set-Cookie` доторх **Path mismatch** (`Path=/api` байхад `/` руу хандах), **Domain mismatch**, HTTP дээр **Secure flag** тавигдсан эсэх, **SameSite=Strict** хориг, мөн **Expires / Max-Age** дууссан эсэхийг шалгана.
2. **Cookie Banner & Consent Conformance**:
   - Шинэ `isolatedContext` нээж, ямар нэг товч дарахаас өмнө `cookieStore.getAll()` болон `list_network_requests`, `list_console_messages(types: ["issue"])`-ээр зөвшөөрөлгүй tracking beacon эсвэл non-essential cookie үүссэн эсэхийг шалгана.
   - `take_snapshot` $\rightarrow$ `click`-ээр "Decline" / "Reject All" эсвэл "Cookie Settings" / "Revoke All" сонгоод `cookieStore.getAll()` болон дараагийн сүлжээний хүсэлтүүдийг дахин баталгаажуулж, төгсгөлд нь `close_page` хийнэ.
3. **Аюулгүй байдал, SameSite ба CHIPS (Partitioned Cookies)**:
   - `list_console_messages(pageId, types: ["issue"], includePreservedMessages: true)` дуудаж `CookieIssue` анхааруулгуудыг шалгана: `SameSiteNoneInsecure` (`SameSite=None` мөртлөө `Secure` биш), `ThirdPartyCookiePhaseout`, `SchemefulSameSite`, `PartitionedCookies`.
   - Гүнзгий аудитын үед `lighthouse_audit(mode: "navigation")` ажиллуулж `report.json`-оос `r.audits['third-party-cookies']` хэсгийг ялгаж авна.
4. **Клиент талын non-HttpOnly cookie удирдах**:
   - `cookieStore` нь зөвхөн Secure Context (`https://`, `localhost`, `127.0.0.1`) дээр ажиллана; энгийн HTTP дээр `() => document.cookie` ашиглана. Мөн `cookieStore`-ийн методууд async тул заавал `async () => await cookieStore.getAll()` хэлбэрээр дуудна.

```js
// Non-HttpOnly cookie тохируулах ба устгах (evaluate_script)
async () =>
  await cookieStore.set({
    name: 'theme',
    value: 'dark',
    expires: Date.now() + 86400000,
    sameSite: 'lax',
  });

async () => await cookieStore.delete('theme');
```

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: Нэвтэрсний дараа `401`/`403` алдаа эсвэл login руу буцаж шидэх үед, `Set-Cookie` ажилласан хэрнээ дараагийн хүсэлт дээр cookie дамжихгүй байх үед, GDPR/cookie banner-ийн зөвшөөрөл ба цуцлалт (consent revocation) бодитоор tracking зогсоож буйг шалгах үед, мөн `SameSite`/`Partitioned` анхааруулга засах үед ашиглана.
- **Практик дүрэм**: Клиент скриптээр `HttpOnly` cookie устгах гэж бүү оролд — шинэ цэвэр сесс хэрэгтэй бол үргэлж `isolatedContext` нээж шалга, аудит дуусмагц `close_page`-ээр цэвэрлэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Chrome DevTools CLI]]
- [[Troubleshooting Chrome DevTools]]
- [[Authentication and Identity]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\chrome-devtools-plugin\skills\cookie-debugging\SKILL.md`
