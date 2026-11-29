---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/e2e-testing-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# E2E Testing Expert

## Гол санаа
**Playwright 1.50+** болон **Vitest 3+** дээр суурилсан орчин үеийн End-to-End (E2E) тестчлэл нь тогтворгүй `waitForTimeout` хүлээлт болон хэврэг CSS/XPath сонгогчдоос татгалзаж, детерминист гүйцэтгэлийг хангадаг. Виртуал цагийн удирдлага (`page.clock`), хүртээмжийн модны семантик шалгалт (`toMatchAriaSnapshot`), динамик баннер таслагч (`page.addLocatorHandler`), дахин ашиглах нэвтрэлтийн төлөв (`storageState`), болон CI sharding зэрэг нь Next.js 16, React 19, Svelte 5 програмуудыг хурдан бөгөөд найдвартай шалгах үйлдвэрлэлийн стандартыг бүрдүүлдэг.

## Дэлгэрэнгүй

### 1. Playwright 1.50+ үндсэн архитектурын загварууд

1. **Виртуал цагаар детерминист тест хийх (`page.clock`)**:
   - `page.waitForTimeout(...)` ашиглахын оронд `await page.clock.install({ time: new Date('...') })`-оор системийн цагийг түгжиж, `await page.clock.fastForward('06:00:00')` командаар хэдэн цагийг 1 миллисекундэд урагшлуулж countdown timer болон хугацаа дуусалтыг (session expiry) шалгана.
2. **Семантик хүртээмжийн шалгалт (`toMatchAriaSnapshot`)**:
   - Хэврэг DOM class-уудын оронд `await expect(header).toMatchAriaSnapshot(...)` ашиглан rendered accessible role бүтцийг (`banner`, `navigation`, `link`, `button`) WCAG шаардлагын дагуу YAML бүтцээр баталгаажуулна.
3. **Автомат баннер/модал дарах (`page.addLocatorHandler`)**:
   - Cookie зөвшөөрлийн цонх эсвэл гэнэтийн popup гарч ирэх бүрд автоматаар дарж хаах handler-ийг `base.extend` fixture дотор бүртгэнэ.
4. **Нэвтрэлтийн төлөв дахин ашиглах (`storageState`)**:
   - Setup төсөлд нэг удаа нэвтэрч `await page.context().storageState({ path: 'playwright/.auth/admin.json' })`-д cookie/localStorage хадгалаад, бусад тестэд `test.use({ storageState: ... })`-ээр шууд дамжуулна.
5. **Runtime алдааны автомат хаалт ба Route Mocking**:
   - `base.extend` авто-fixture дотор `page.on('pageerror', ...)` болон `page.on('console', msg => msg.type() === 'error')` сонсогч холбож, тест төгсөхөд алдааны жагсаалт хоосон байхыг (`toEqual([])`) шалгана.
   - Гадаад HTTP API болон төлбөрийн гарцын хариуг `page.route('**/api/checkout/session', route => route.fulfill(...))` ашиглан детерминистээр орлуулна (mock).
6. **GitHub Actions CI Test Sharding**:
   - `strategy.matrix` дээр `shardIndex: [1, 2, 3, 4]`, `shardTotal: [4]` тохируулж, `pnpm exec playwright test --shard=${{ matrix.shardIndex }}/${{ matrix.shardTotal }}` командаар зэрэгцүүлэн ажиллуулж, унасан үед `blob-report/` artifact-ийг upload хийнэ.

### 2. Хатуу хязгаарлалтууд (Hard Guardrails)
- **Дурын хүлээлт хориглоно**: `page.waitForTimeout(...)` ашиглахыг хатуу хориглоно; зөвхөн web-first assertions (`await expect(locator).toBeVisible()`) эсвэл `page.clock` хэрэглэнэ.
- **Role ба Accessible-Name сонгогч тэргүүн ээлжинд**: `page.getByRole()`, `page.getByLabel()`, болон `toMatchAriaSnapshot()`-ийг CSS class болон XPath сонгогчоос илүүд үзнэ.
- **Тэг Uncaught Page/Console алдаа**: Бүх E2E тест дундын fixture-ээр дамжин `pageerror` болон `console.error` гарвал шууд унана.
- **Тусгаарлагдсан төлөв**: Зэрэгцээ CI worker-үүд хоорондоо мөргөлдөхгүйн тулд `storageState` болон өгөгдлийн сангийн fixture-ийг worker тус бүрээр тусгаарлана.
- **Гадаад хилийн детерминист mock**: CI орчинд тогтворгүй 3-р талын webhook болон гадаад API-г `page.route()` / HAR replay-ээр заавал тасална.

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Next.js 16, React 19, эсвэл Svelte 5 вэб аппликейшнд E2E тест бичих; хугацаанаас хамааралтай UI (timer, debounce, session timeout) шалгах; WCAG хүртээмжийн бүтцийг CI дээр автоматаар хянах; GitHub Actions дээр тестийн хугацааг sharding-ээр багасгах үед.
- **Ажлын урсгал**:
  1. Дундын `fixtures.ts` үүсгэж `pageerror`/`console.error` хаалт болон `addLocatorHandler`-ийг автоматаар идэвхжүүлнэ.
  2. `auth.setup.ts` ашиглан эрхийн төлөвийг (`storageState`) тусгаарлаж бэлдэнэ.
  3. Хэрэглэгчийн гол урсгалыг `getByRole`/`getByLabel` болон `toMatchAriaSnapshot`-аар бичиж, гадаад API-г `page.route`-оор тогтворжуулна.
  4. CI pipeline-д `--shard` болон `blob-report` тохируулна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/Software Engineering/Domain Driven Design Expert]]
- [[05 - KNOWLEDGE/AI & Automation/Durable Agent Execution Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\e2e-testing-expert\SKILL.md`
