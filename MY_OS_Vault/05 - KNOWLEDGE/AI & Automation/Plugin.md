---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (builtin/plugin)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Plugin

## Гол санаа
Antigravity орчинд `plugin` гэдэг нь skills, agents, rules, MCP servers болон hooks-ийг нэг нэршилтэй (namespaced) багц болгон нэгтгэж, нэгэн зэрэг суулгах, идэвхжүүлэх болон идэвхгүй болгох нэгж юм. Plugin-ийг удирдахдаа тохиргооны файлыг гараар засах эсвэл хязгаарлагдмал RPC дуудахаас зайлсхийж, Language Server-ийн аюулгүй бүртгэлийн шалгалт, UI холбоос (`customization://<dir>`) болон Marketplace картын урсгалыг ашигладаг.

## Дэлгэрэнгүй

### 1. Plugin-ий үндсэн шинж чанар ба хамрах хүрээ
- **Нэгдмэл амьдралын мөчлөг**: Plugin асаалттай үед доторх бүх бүрэлдэхүүн идэвхжинэ, унтраахад бүхэлдээ зогсоно.
- **Нэг зорилго (`One coherent purpose`)**: Хоорондоо хамааралгүй функцүүдийг нэг plugin-д шахахгүй; тодорхойлолтод нь тохирохгүй бол шинэ plugin үүсгэнэ.
- **Хилийн ялгаа**: Discovery roots, ачаалах дараалал болон бие даасан customization бичих заавар нь `customizations guide` skill-д хамаарна.

### 2. Үйлдлийн матриц ба хамгаалалтын дүрэм (`Quick Start`)
| Үйлдэл | Команд / Арга | Гол анхааруулга (`Key Guardrail`) |
| :--- | :--- | :--- |
| **Бүртгэл шалгах (Step 0)** | `source /tmp/lsrpc.sh && lsrpc GetAllPlugins '{"workspaceUris":["file:///path/to/workspace"]}' \| jq ...` | `GetAllPlugins`-ийг шүүлтүүргүй уншиж болохгүй (бүх `SKILL.md` текстийг оруулдаг тул маш том болдог). Заавал `jq`-ээр шүүнэ. |
| **Идэвхжүүлэх / Идэвхгүй болгох** | Хэрэглэгчид `[<name>](customization://<dir>)` холбоос өгнө | Шууд үйлчилнэ (restart хэрэггүй). `JetboxWriteState` дуудах эсвэл `~/.gemini/config/config.json`-г гараар засахыг хориглоно. |
| **Хэрэглэгчийн plugin устгах** | `[<name>](customization://<dir>)` холбоосоор Customizations хуудас руу чиглүүлнэ | Хэрэв `.path` дотор `/builtin/plugins/` байвал устгах боломжгүй, зөвхөн disable хийнэ. `DeletePlugin` RPC хориотой. |
| **Marketplace-ээс суулгах** | `search_marketplace` дуудаж `<plugin-card catalog-id="<marketplace-id>"></plugin-card>` гаргана | `InstallCustomization` дуудахгүй, мөн ID-г тааж болохгүй. |
| **Шинээр үүсгэх / Багцлах** | `~/.gemini/config/plugins/<name>/plugin.json` болон дэд хавтаснууд (`skills/`, `agents/`, `rules/AGENTS.md`, `mcp_config.json`, `hooks.json`, `assets/logo.svg`) үүсгэнэ | Step 0-оор нэрийн давхцал шалгана. Дараа нь дахин шалгаж `[<name>](customization://<dir>)` холбоос үүсгэнэ. |

### 3. Step 0: Preflight болон `lsrpc` туслах скрипт
Команд бүр шинэ shell дээр ажилладаг тул туслах функцээ `/tmp/lsrpc.sh` файлд нэг удаа бичээд дуудах бүртээ `source` хийнэ:

```bash
: "${ANTIGRAVITY_LS_ADDRESS:=localhost:5387}"
curl -sS "http://${ANTIGRAVITY_LS_ADDRESS}/healthz"

cat > /tmp/lsrpc.sh <<'EOF'
: "${ANTIGRAVITY_LS_ADDRESS:=localhost:5387}"
lsrpc() {  # usage: lsrpc <MethodName> <json-body>
  curl -sS -X POST \
    "http://${ANTIGRAVITY_LS_ADDRESS}/exa.language_server_pb.LanguageServerService/$1" \
    -H "Content-Type: application/json" \
    -H "x-codeium-csrf-token: ${ANTIGRAVITY_CSRF_TOKEN}" \
    -d "$2"
}
EOF
```

Суулгасан plugin-уудын товч жагсаалтыг авахдаа (`workspace` байхгүй бол `'{}'` дамжуулна):
```bash
source /tmp/lsrpc.sh && lsrpc GetAllPlugins '{"workspaceUris":["file:///path/to/workspace"]}' | jq '[.plugins[] | {
  name,
  dir: (.path | split("/") | last),
  disabled: (.disabled // false),
  isGlobal,
  skills: [.skills[]?.name],
  agents: [.agents[]?.agent.name],
  rules: [.rules[]?.absolutePath],
  hooks: ((.hooksJson // "") | length > 0),
  mcp: [.mcpServers[]?.name]
}]'
```

### 4. Чухал хязгаарлалт ба санамжууд
- **Холбоосын түлхүүр (`<dir>`)**: `customization://<dir>` холбоосыг заавал суулгалтын хавтасны нэр (`(.path | split("/") | last)`)-ээр үүсгэнэ, `plugin.json` доторх `name` талбарыг ашиглахгүй. Мөн `plugin://` болон `plugins://` схем ажиллахгүй.
- **`config.json`-г гараар засахгүй**: `config.json` нь `0600` горимтой бөгөөд `userSettings`, зөвшөөрлүүдийг хамт хадгалдаг тул эвдрэх эрсдэлтэй.
- **MCP серверийн нэрийн давхцал**: MCP серверийн нэр глобал түвшинд давхцдаг тул `search`, `db` гэх мэт ерөнхий нэрийн оронд заавал plugin-ий нэрийг угтвар болгож өгнө.
- **Ачаалах хугацаа**: Шинэ эсвэл өөрчлөгдсөн plugin өөрөө ачаалагдах ба түүний skill-үүд агентын дараагийн эргэлтээс (next turn) ашиглагдах боломжтой болно.

## Практикт хэрэглэх нь
- **Хэзээ хэрэглэх**: Хэрэглэгч `/plugin` команд өгөх, plugin асаах/унтраах/устгах/суулгахыг хүсэх, эсвэл тусдаа байсан skill, agent, hook, MCP серверийг нэг багц plugin болгон бүтээх үед хэрэглэнэ.
- **Хэрэглэх зарчим**: Эхлээд үргэлж `GetAllPlugins | jq` ашиглан одоо байгаа бүтцийг шалгаж, улмаар аюулгүй UI холбоос эсвэл Marketplace картаар хэрэглэгчид удирдах боломжийг олгоно.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Model Context Protocol (MCP)]]
- [[Agent Customizations]]
- [[Plugin Architecture]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\builtin\skills\plugin\SKILL.md`
