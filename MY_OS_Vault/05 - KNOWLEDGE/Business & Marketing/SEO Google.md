---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-google)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Google

## Гол санаа
`seo-google` нь вэбсайтын мөлхөлтөд суурилсан (crawl-based) таамаглалын шинжилгээг Google-ийн бодит талбарын өгөгдөлтэй (`field data`) холбох нэгдсэн API гарц юм. Энэ нь Google Search Console, PageSpeed Insights v5, CrUX (25 долоо хоногийн түүх), Indexing API v3, GA4 болон Google NLP/Knowledge Graph/Ads зэрэг үнэ төлбөргүй API-уудаас бодит хайлтын гүйцэтгэл, индексжүүлэлт, Chrome хэрэглэгчийн Core Web Vitals хэмжүүрийг шууд татаж шинжлэх боломжийг олгодог.

## Дэлгэрэнгүй

### Нэвтрэлтийн шатлал (`Credential Tiers`)
Эхлээд `"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run google_auth.py --check --json` командаар тохиргоог (`~/.config/claude-seo/google-api.json` эсвэл `CLAUDE_SEO_PROFILE_DIR`) шалгаж, аль түвшинд байгааг заавал мэдээлнэ:

| Түвшин | Илрүүлэх нөхцөл | Боломжит командууд |
|--------|----------------|-------------------|
| **Tier 0** (API Key) | `api_key` байгаа | `pagespeed`, `crux`, `crux-history`, `youtube`, `youtube-video`, `nlp`, `entities`, `entity`, `safety` |
| **Tier 1** (OAuth / Service Account) | + OAuth токен эсвэл Service Account | Tier 0 + `gsc`, `inspect`, `inspect-batch`, `sitemaps`, `index`, `index-batch` |
| **Tier 2** (Full) | + `ga4_property_id` тохируулсан | Tier 1 + `ga4`, `ga4-pages` |
| **Tier 3** (Ads) | + `ads_developer_token` + `ads_customer_id` | Tier 2 + `keywords`, `volume` |

### Гол командууд ба Скриптүүд
- **PageSpeed + CrUX**: `/seo google pagespeed <url>` (`pagespeed_check.py <url> --json`) — Mobile + Desktop лабораторийн (Lighthouse; хувилбарыг `lighthouse_version` талбараас харна) болон 28 хоногийн Chrome хэрэглэгчийн өгөгдлийг нэгтгэнэ. CrUX эхлээд URL түвшинд, олдохгүй бол origin түвшинд унадаг.
- **Зөвхөн CrUX ба 25 долоо хоногийн түүх**: `/seo google crux <url>` (`--crux-only`) болон `/seo google crux-history <url>` (`crux_history.py <url> --json`) — долоо хоног бүрийн `p75` утга болон өөрчлөлтийн чиг хандлагыг харуулна.
- **Search Console**: `/seo google gsc <property>` (`gsc_query.py`), `/seo google inspect <url>`, `/seo google sitemaps <property>`, `/seo google index <url>` (болон `index-batch` — өдөрт 200 URL хязгаартай).
- **GA4 ба Бусад**: `/seo google ga4`, `/seo google nlp` (E-E-A-T entity шинжилгээ), `/seo google quotas` (API хязгаар шалгах).

### Чухал техникийн тэмдэглэл ба Алдаа засах
- **INP нь FID-ийг 2024 оны 3-р сарын 12-нд орлосон** тул хэзээ ч FID-ийг бүү дурд.
- **CrUX дахь CLS утга** string хэлбэртэй (`"0.05"`) ирдэг; 2025 оны 2-р сард `round_trip_time` нь `effectiveConnectionType`-ийг орлосон.
- **CrUX 404 алдаа** нь эрхийн алдаа биш, тухайн хуудасны Chrome урсгал хангалтгүй байгаагийн дохио тул PSI lab өгөгдлөөр орлуулна.
- **Search Analytics** өгөгдөл 2–3 хоногийн хоцрогдолтой; **Custom Search JSON API** 2025 оноос шинэ хэрэглэгчдэд хаагдсан.
- Service account GSC эрхгүй бол `client_email`-ийг `GSC > Settings > Users > Add`-аар нэмнэ; `429` rate limit гарвал exponential backoff-оор дахин оролдоно.
- Тайлангийн загвар (`assets/templates/`): `cwv-audit-report.md`, `gsc-performance-report.md`, `indexation-status-report.md` болон `GOOGLE-API-REPORT-{domain}.md`.

## Практикт хэрэглэх нь
- **Бодит CWV гүйцэтгэл шалгах**: Лабораторийн онооноос илүү бодит хэрэглэгчийн сүүлийн 28 хоног болон 25 долоо хоногийн чиг хандлагыг `crux` / `crux-history`-оор баталгаажуулах.
- **Индексжүүлэлт ба урсгал оношлох**: Хуудас яагаад Google-д орохгүй байгааг `inspect` команд, canonical төлөв болон GSC Search Analytics өгөгдлөөр тулгаж шалгах.
- **Шуурхай индексжүүлэх**: Шинэ эсвэл чухал өөрчлөлттэй хуудсыг (өдрийн 200 URL хязгаарын дотор) Indexing API-аар илгээх.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[05 - KNOWLEDGE/Business & Marketing/SEO Drift]]
- [[05 - KNOWLEDGE/Business & Marketing/Generative Engine Optimization (GEO)]]
- [[05 - KNOWLEDGE/Business & Marketing/SEO Ecommerce]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-google\SKILL.md`
