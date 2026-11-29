---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (eden-mcp/eden-mcp)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Eden MCP Knowledge & Content Workspace

## Гол санаа
**Eden MCP** нь хэрэглэгчийн Eden Canvas бүртгэлийг (`https://mcp.eden.so/mcp` Streamable HTTP, OAuth) MCP клиентүүдтэй холбож, мэдлэгийн ажлын талбар (boards, notes, tables, tags), нийгмийн сүлжээний судалгаа (creator/ads/titles intelligence) болон нийтлэл төлөвлөгчийг (X, Threads, LinkedIn, Substack, Instagram, TikTok, Facebook, YouTube) нэгдсэн байдлаар удирдах боломжийг олгодог. Энэхүү протоколын хамгийн чухал дүрэм нь багажны буцаах бүтэцлэгдсэн хариуг (`{ ok, status, message }`) яг таг уншиж, нийтлэх зэрэг гадагш чиглэсэн үйлдлүүдийг хэрэглэгчээр баталгаажуулан, ямар ч тохиолдолд shell/subprocess тойруу замаар өгөгдөл гэмтээхгүй байх явдал юм.

## Дэлгэрэнгүй

### 1. Алдаа ба Баталгаажуулалтын гэрээ (Auth & Structured Error Contract)
- **Үндсэн дүрэм**: Eden-ийн `eden_*` багаж бүр бүтэцлэгдсэн JSON буцаадаг (`{ "ok": true, ... }` эсвэл `{ "ok": false, "status": "...", "message": "...", "errors"?: [...] }`).
- **Status-аар шийдвэр гаргах**:
  - `auth-expired` эсвэл transport давхаргын `"OAuth authorization required"` / `"Unauthorized"` / 404 → Серверийн in-memory OAuth сешн унтарсан байх магадлалтай тул кодын алдаа биш, **дахин холболт (reconnect)** хийнэ.
  - `invalid` → Оролтын өгөгдлийг засна (ижил payload-аар дахин retry хийхгүй).
  - `conflict` / `forbidden` / `not-found` → Хэрэглэгчид шууд мэдээлнэ (`eden_update_note` дээр `LINEAR_NOTE_CONFLICT` гарвал шинэ хувилбарыг дарахгүйгээр хоёр хувилбарыг хадгалан хэрэглэгчээс асууна).
  - `unreachable` → Нэг удаа дахин оролдоно.
  - `missing-workspace` → `eden_list_workspaces` дуудаж тодорхой `workspaceId` авч дамжуулна.
- **Гадагш чиглэсэн үйлдэл баталгаажуулах**: `eden_schedule_post`, `eden_publish_post_now`, `eden_cancel_scheduled_post` болон `eden_publish_custom_ai_product` (`confirm: true`) нь бодит нийтийн үйлдэл тул хэрэглэгчээс урьдчилан баталгаажуулалт авна. Харин `draft: true` ноорог, тэмдэглэл, board бичих нь аюулгүй бөгөөд буцаах боломжтой.

### 2. Гол багажны чиглүүлэлт (Tool Routing Matrix)
| Чиглэл | Гол MCP багажууд ба Дүрэм |
| :--- | :--- |
| **Workspace & Notes** | `eden_list_workspaces`, `eden_list_workspace_items`, `eden_read_board`, `eden_get_note_markdown`, `eden_create_note` (`presentation: "card"` нь Card үүсгэнэ), `eden_update_note`, `eden_create_board`, `eden_save_posts_to_board`, `eden_save_links_to_board`, `eden_save_items_to_board`. Тэмдэглэлийн блокууд хооронд хоосон мөр бичихгүй; `[Embedded ... — itemId <id>]` тэмдэглэгээг хэвээр нь авч явна. |
| **Tables (Өгөгдлийн хүснэгт)** | `eden_create_table`, `eden_read_table`, `eden_add_table_rows`, `eden_update_table_rows`, `eden_update_table`. Бүлэглэл (`groupBy`) нь зөвхөн `select`/`rating`/`checkbox`/`date` багана дээр ажиллана. Шинэчлэх үед `rev`-ийг `expectedRev` болгон дамжуулж мөргөлдөөнөөс сэргийлнэ. Select өнгөний 10 түлхүүр: `gray`, `amber`, `orange`, `red`, `pink`, `purple`, `indigo`, `blue`, `teal`, `green`. Давтагдах ажил нь `repeat` дүрэмтэй нэг мөр байна. |
| **Tags** | `eden_list_tags` → `eden_update_item_tags`. Хайлт хийхэд AI tag (`tags`) биш хэрэглэгчийн tag (`userTags`)-ийг ялгаж ашиглана. |
| **Social Intelligence** | `eden_search_creators` (`topic`, `similar-to-creators`, `similar-to-list`), `eden_analyze_creator`, `eden_resolve_creator`, `eden_search_social_content`, `eden_analyze_list`. |
| **Paid Ads Research** | `eden_search_ads`, `eden_get_brand_ads`, `eden_get_brand_list_ads`, `eden_save_brands_to_list`, `eden_save_ads_to_board`. Органик постын багажтай хэзээ ч холихгүй. Шинэ брэнд `status: "indexing"` буцаавал хэдэн минут хүлээхийг хэлнэ. Эшлэл хийхдээ `https://app.eden.so/ads/{platform}/{adId}` холбоос ашиглана. |
| **Titles & Headlines** | `eden_study_top_titles` (`youtube`, `substack`, `twitter`). Зөвхөн гарчигтай урт контент дээр бүтцийн араг яс (skeleton) гаргана; богино хэлбэрийн постуудын нээлтийг `eden_search_social_content` / `eden_read_social_post`-оор судална. |
| **Scheduler & Analytics** | `eden_list_schedules` → `eden_schedule_post` / `eden_publish_post_now` / `eden_update_scheduled_post` / `eden_cancel_scheduled_post`. Хэрэглэгчийн өөрийн аналитикт `eden_get_analytics`, `eden_list_analytics_posts` ашиглана. |
| **Custom AI, Routines, Store, Skills** | **Custom AI**: `eden_list_custom_ai`, `eden_get_custom_ai`, `eden_create_custom_ai`, `eden_manage_custom_ai_sources`. **Routines**: `eden_list_routines`, `eden_create_routine`, `eden_update_routine` (өдөрт дээд тал нь 1 удаа). **Store**: `eden_get_seller_overview`, `eden_save_custom_ai_product`, `eden_organize_custom_ai_knowledge`, `eden_publish_custom_ai_product`. **Skills**: `eden_list_skills`, `eden_get_skill`, `eden_export_skill`, `eden_import_skill`. |

### 3. Кредитийн зарцуулалт
Бүх бичих үйлдэл (save to board, tables, tags, notes, store writes) болон Custom AI list/get/knowledge search нь **0 кредит** зарцуулна. Зөвхөн судалгааны уншилт кредит зарцуулна: post read болон study багаж `0.5`, хайлт `0.3`, creator/list/brand анализ болон semantic search `0.1`.

## Практикт хэрэглэх нь
- MCP-ээр дамжуулан Eden ажлын талбар дахь тэмдэглэл, board, контент календарь (tables) болон хадгалсан эх сурвалжуудыг удирдах үед.
- Олон нийтийн сүлжээнд контент төлөвлөх, нийтлэх, аналитик шалгах эсвэл шилдэг creator, төлбөртэй сурталчилгаа (Meta/TikTok Ads) болон гарчгийн бүтцийг судлах үед.
- Eden доторх Custom AI туслах, өдөр тутмын автомат `routines`, Custom AI дэлгүүр (бүтээгдэхүүн, сургалтын модуль, хэрэглэгчийн хандалт) болон зөөврийн `SKILL.md` файлуудыг удирдах үед.
- `"OAuth authorization required"`, `"Unauthorized"`, эсвэл validation/conflict алдаа гарсан үед зөв сэргээх алхмыг тодорхойлоход.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[MCP Server Architect]]
- [[AI LLM Integration Expert]]
- [[Copywriting]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\eden-mcp\skills\eden-mcp\SKILL.md`
