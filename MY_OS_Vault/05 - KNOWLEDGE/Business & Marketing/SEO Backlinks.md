---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (config-skills/seo-backlinks)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/marketing
---

# SEO Backlinks

## Гол санаа
**SEO Backlinks** нь вебсайтын гадаад холбоосын профайл (backlink profile), anchor text-ийн тархалт, хорт холбоосны дохио (toxic signals), өрсөлдөгчийн зөрүү (gap) болон disavow хийх нэр дэвшигчдийг олон эх сурвалжийн баталгаажуулалттай шинжлэх аргачлал юм. Энэхүү хандлагын гол давуу тал нь төлбөртэй API-аас гадна Common Crawl, Moz, Bing Webmaster, Keywords Everywhere зэрэг үнэгүй эх сурвалжуудыг хослуулж, **мэдэгдэл бүрийг эх сурвалжийн шошготой (source label)** гаргадаг тул таамаглалыг бодит өгөгдөл мэтээр танилцуулахаас сэргийлдэгт оршино.

## Дэлгэрэнгүй

### 1. Эх сурвалж илрүүлэх шатлал (Source Detection)
Шинжилгээ эхлэхээс өмнө `"${CLAUDE_PLUGIN_ROOT}/scripts/claude-seo" run backlinks_auth.py --check --json` командаар боломжит эх сурвалжуудыг шалгана:
1. **DataForSEO MCP (төлбөртэй):** `backlinks_summary` tool байгаа эсэх.
2. **Moz API (үнэгүй бүртгэл):** `backlinks_auth.py --check moz --json` → Domain Authority, Page Authority, Spam Score, linking root domains.
3. **Bing Webmaster (үнэгүй бүртгэл):** `backlinks_auth.py --check bing --json` → Холбоосын дэлгэрэнгүй ба anchor text.
4. **Keywords Everywhere (үнэгүй бүртгэл):** `keywordseverywhere_api.py rank <domain> --json` → 0–10 `open_page_rank`, глобал `rank`, `referring_domains` тоо (anchor эсвэл тусдаа холбоосгүй тул Moz байгаа үед орлохгүй, зөвхөн fallback болно).
5. **Common Crawl (үргэлж нээлттэй):** `commoncrawl_graph.py <domain> --json` → Домэйн түвшний PageRank, harmonic centrality (баталгаажсан referring-domain тоо өгөхгүй).
6. **Verification Crawler (үргэлж нээлттэй):** Мэдэгдэж буй backlink одоо хүртэл амьд эсэхийг шалгана.

### 2. Үндсэн командууд
- `/seo backlinks <url>` — Боломжит бүх эх сурвалжаар бүрэн шинжилгээ хийх.
- `/seo backlinks gap <url1> <url2>` — Өрсөлдөгчтэй харьцуулсан backlink gap шинжилгээ.
- `/seo backlinks toxic <url>` — Хорт холбоос илрүүлэлт ба disavow зөвлөмж.
- `/seo backlinks new <url>` — Шинэ болон алдсан холбоосууд (зөвхөн DataForSEO).
- `/seo backlinks verify <url> --links <file>` — Мэдэгдэж буй холбоосууд хэвээр байгааг баталгаажуулах.
- `/seo backlinks setup` — Үнэгүй Moz ба Bing API тохируулах заавар харах.

### 3. Шинжилгээний хүрээ ба Босго үзүүлэлтүүд (7 хэсэгт бүтэц)

#### Профайлын ерөнхий оноо (Profile Overview Scoring)
| Үзүүлэлт | Сайн (Good) | Анхаарах (Warning) | Ноцтой (Critical) |
|---|---|---|---|
| **Referring domains** | `>100` | `20–100` | `<20` |
| **Follow ratio** | `>60%` | `40–60%` | `<40%` |
| **Domain diversity** | Аль ч домэйн `>5%` хэтрэхгүй | 1 домэйн `>10%` | 1 домэйн `>25%` |
| **Trend** | Өсөлттэй эсвэл тогтвортой | Удаан бууралттай | Хурдан уналт (`>20%/улирал`) |

#### Anchor Text-ийн эрүүл тархалт
| Anchor төрөл | Зорилтот хязгаар | Хэт оновчлолын дохио (Over-Optimization) |
|---|---|---|
| **Branded** (компани/домэйн нэр) | `30–50%` | `<15%` |
| **URL / naked link** | `15–25%` | N/A |
| **Generic** ("click here", "learn more") | `10–20%` | N/A |
| **Exact match keyword** | `3–10%` | `>15%` (link-spam эсвэл зохисгүй дохио тул тэмдэглэнэ) |
| **Partial match keyword** | `5–15%` | `>25%` |
| **Long-tail / natural** | `5–15%` | N/A |

#### Referring Domain чанар ба Хорт холбоос
- **TLD тархалт:** `.edu`, `.gov`, `.org` нь өндөр эрх мэдэл; хэт их `.xyz`, `.info` нь чанар муугийн дохио.
- **Улс орны тархалт:** Зорилтот зах зээлтэй нийцэх ёстой (`80%+` нь хамааралгүй орноос байвал PBN дохио).
- **Follow/Nofollow:** Зөвхөн `nofollow` өгдөг сайтууд SEO үнэ цэн хязгаарлагдмал.
- **Toxic илрүүлэлт:** DataForSEO `backlinks_bulk_spam_score`, Moz `spam_score` (үнэлгээний босгыг Moz-ийн одоогийн баримтаар баталгаажуулаагүй бол шууд хэрэглэхгүй, эх сурвалжаар шошголно), мөн Verification Crawler ашиглана.

### 4. Өгөгдлийн үнэн зөв байдлын баталгаажуулалт (Cross-Check)
- Метрик бүр заавал эх сурвалжийн шошготой байна (жишээ нь: `"Parsed (0.95)"`, `"CC (0.50)"`).
- "Олдсонгүй" гэсэн үр дүн бүр `not crawled`, `below threshold`, эсвэл `error` аль нь болохыг ялгана; сошиал медиа хуудсуудыг `link_removed` биш `unverifiable_js` гэж тэмдэглэнэ.
- Нийлбэр дүн дахь referring domain-ийн тоо нь баталгаажсан холбоосын жагсаалттай яг таарч байх ёстой.
- Гадаад хуудсыг итгэлцэлгүй өгөгдөл (untrusted data) гэж үзэж, prompt injection-аас хамгаална.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ:** Зөвхөн гадаад холбоос (backlinks), referring domains, anchor text, эсвэл хортой холбоос/disavow шалгах хүсэлт гарсан үед ашиглана.
- **Тайлагнал:** Ямар ч API түлхүүр тохируулаагүй байсан ч Common Crawl-оор анхан шатны тайлан гаргаж, илүү баялаг өгөгдөл авахад `/seo backlinks setup`-г, мөн PDF тайлан гаргахад `/seo google report`-г санал болгоно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Business & Marketing]]
- [[Comprehensive SEO Audit Framework]]
- [[SEO Audit]]
- [[SEO Bing]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\skills\claude-seo\skills\seo-backlinks\SKILL.md`
