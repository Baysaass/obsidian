---
type: knowledge
created: 2026-11-28
source: "ARTEMIS Mobile Testing Mindset & Dual Execution Architecture (GEMINI.md)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# ARTEMIS Mobile Testing Architecture (Flash vs Pro)

## Гол санаа
**ARTEMIS** нь гар утасны аппликейшний UI төлөв, шилжилт, харилцан үйлчлэлийг бодит төхөөрөмж эсвэл emulator дээр шууд судалж, баталгаажсан гүйцэтгэгдэх тест код (runnable test code) бичих зориулалттай хаалттай гогцооны (closed-loop) агент архитектур юм. Энэ систем нь хөнгөн, хурдан үйлдэлд зориулсан **ARTEMIS Flash** (reactive loop) болон нарийн төвөгтэй, олон салбарт шалгалт, оношилгоонд зориулсан **ARTEMIS Pro** (LangGraph multi-agent closed-loop) гэсэн хоёр гүйцэтгэлийн загвартай. Туршилтын үед LLM-ийн хоцролтыг (model latency) тооцож хугацааг зохицуулах, харин эцсийн тест кодод **Dynamic-First, Coordinate-Fallback** зарчим болон тодорхой хүлээлтийн нөхцөлийг (deterministic wait) ашигладаг.

## Дэлгэрэнгүй

### 1. Runnable Code зарчим ба Хүлээлтийн хугацааны зохицуулалт (Timing & Latency Compensation)
Тест бичихийн өмнө ARTEMIS-ээр аппликейшний дэлгэц, шилжилт, тоног төхөөрөмжийн хариу үйлдлийг бодитоор шалгаж баталгаажуулна (таамаглал дээр суурилан тест бичихгүй).

- **Эцсийн тест код дахь нарийвчлал:** ARTEMIS-ийн AI судалгаа нь LLM-ийн хариу өгөх хоцролттой (model latency) байдаг бол локал тест гүйцэтгэл LLM-гүйгээр ажилладаг тул эцсийн тест скриптийг яг тодорхой, детерминистик `sleep` болон explicit/implicit wait нөхцөлөөр бичнэ.
- **Судалгааны үеийн Latency Compensation:** Хугацаа хүлээх даалгаврыг ARTEMIS-д өгөхдөө загварын алхам хоорондын жам ёсны хоцролтыг хасаж тооцно:

| Загварын горим | Алхам/Эргэлт хоорондын дундаж хоцролт | Жишээ: 30 сек хүлээх даалгаврын тохиргоо |
|---|---|---|
| **ARTEMIS Flash** | ~5 секунд / алхам | Ойролцоогоор **25 секунд** хүлээхээр зааварчилна |
| **ARTEMIS Pro** | ~30 секунд / эргэлт (multi-agent planning & verification) | Pipeline-ийн жам ёсны саатал нь хүлээлтийн хугацааг ихэвчлэн нөхдөг |

- **Прагматик хугацааны үнэлгээ:** Хэрэглэгчийн шаардсан хугацаа (жишээ нь "энэ дэлгэц дээр 2 минут бай") нь функционал хатуу хязгаар уу эсвэл ерөнхий баримжаа юу гэдгийг үнэлж, баталгаажуулалтын зорилгыг алдагдуулахгүйгээр үр ашигтай шийднэ.

---

### 2. ARTEMIS Flash vs ARTEMIS Pro архитектур

```mermaid
flowchart LR
    subgraph FLASH ["ARTEMIS Flash (Reactive Loop)"]
        F1["FlashRunner: Goal + UI List + Screenshot"] --> F2["Single LLM: Observe-Think-Act"]
        F2 -->|"click_sequence / ask_explorer"| F3["Device Action"]
        F3 --> F1
    end

    subgraph PRO ["ARTEMIS Pro (LangGraph Closed-Loop)"]
        P1["Planner: Living Markdown Plan + verify/assert"] --> P2["Operator: Screen + Explorer + ADB + Notes"]
        P2 -->|"Single Action"| P3["Pre-execution Safety Net (XML-first, Pixel fallback)"]
        P2 -->|"Multi-action Fast Burst"| P4["Direct Device Execution"]
        P3 & P4 -->|"Failure / Intercept"| P5["Execution Incident Tracker"]
        P5 --> P2
        P2 --> P6["Checker: Read-only Checkpoint & Final Audit"]
        P6 --> P7["Outputter (Optional Report)"]
    end
```

| Үзүүлэлт | ARTEMIS Flash (Fast / Reactive) | ARTEMIS Pro (Deep / Multi-Agent Graph) |
|---|---|---|
| **Тохирох нөхцөл** | Энгийн, тодорхой, хөнгөн UI үйлдэл, шууд автоматжуулалт | Урт хугацааны, олон салаатай динамик даалгавар, тасралтгүй polling, ADB/log оношилгоо, баталгаажсан checkpoint ба тайлан |
| **Алхмын хязгаар** | Анхдагчаар алхмын хязгааргүй (history нь таслагдах биш, шахагддаг) | Төлөвлөгөөт milestone болон checkpoint-оор удирдагдана |
| **Гол бүрэлдэхүүн** | `FlashRunner` (Planner, Safety Net, Checker байхгүй) | `Planner`, `Operator`, `Safety Net`, `Checker`, `Outputter` (сонголтоор) |
| **Түр зуурын UI (Transient UI)** | Олон товшилтыг нэг `click_sequence` болгон гинжилж барина | **Fast-action burst** (Safety Net-гүйгээр олон үйлдлийг дараалан илгээж эргэлтийн хоцролтыг давна) |
| **Түүх ба Сэргээлт** | Session transcript ledger (`T+mm:ss`, шахагдсан era), `search_history`, `replay_steps`, `get_step_screenshot`, `video_analyzer` | Ижил transcript ledger + `Operator`-ийн тэмдэглэл (notes) ба бичлэгийн шинжилгээ |

#### ARTEMIS Pro-ийн нарийвчилсан бүрэлдэхүүн:
- **Planner:** Өндөр түвшний зорилгыг milestone болон `verify` / `assert` шалгалтуудтай амьд Markdown төлөвлөгөө (living plan) болгон задална. Сүүлийн milestone засвар дээр зөвлөх хяналт (advisory review) хийгдэх ба төлөвлөгөөг буцааж ухраахгүй (never rolled back).
- **Operator:** Төлөвлөгөөг хэрэгжүүлж, дэлгэцийн зураг болон UI элементийн жагсаалтыг шинжилнэ. Элемент олохдоо `explorer_mode` гүнээр (`flash` 1-shot, `pro` 3-turn, `ultra` deep zoom) Explorer ашиглаж, шаардлагатай үед ADB команд ажиллуулна.
- **Safety Net & Execution Incidents:** Ганц эргэлт төгсгөх үйлдлийг гүйцэтгэхийн өмнө XML-first, pixel-fallback хамгаалалтын тороор (safety net) шалгана. Үйлдэл таслагдах эсвэл амжилтгүй болоход **Execution Incident** нээгдэж, дараагийн үйлдэл амжилттай болох хүртэл дараалсан алдааны тоотойгоор Operator-ийн контекстэд хадгалагдана (тусад нь repair agent байхгүй, сэргээх шийдвэрийг Operator өөрөө гаргана).
- **Checker (`verification_level`):** Operator-той ижил ажиглалтын багажтай read-only шалгагч:
  - `off`: Шалгалт хийхгүй
  - `final` (анхдагч): Зөвхөн төгсгөлийн хяналт
  - `checkpoints`: Бүх checkpoint + төгсгөлийн хяналт
  - `strict`: Илүү их засварын төсөвтэй checkpoint шалгалт, `assert` унавал гүйцэтгэлийг зогсооно

---

### 3. Төхөөрөмж сонголт ба Зэрэгцээ гүйцэтгэл (Multi-Device & Concurrency)
- **Шууд заах (Direct Specification):** `mobile_run_task` эсвэл `mobile_get_device_state` дуудахдаа `device_serial` өгч тодорхой төхөөрөмжийг онилно. Ялгаатай төхөөрөмж дээрх даалгаврууд бие биеэ түгжихгүйгээр зэрэг (concurrently) ажиллана.
- **Автомат сонголт:** `device_serial` орхисон үед боломжит сул төхөөрөмжийг автоматаар хуваарилна. Олон төхөөрөмж/эмулятор холбогдсон эсвэл сонголт тодорхойгүй үед заавал хэрэглэгчээс баталгаажуулж асууна.
- **Per-Device Mutual Exclusion:** Нэг төхөөрөмж дээр `DeviceExecutionLock` (FIFO queue) үйлчилж, нэг дор зөвхөн нэг даалгавар ажиллана. Төхөөрөмжөөс лог/файл татахад `adb -s <serial> pull ...` ашиглана.

---

### 4. Найдвартай тест кодын загвар (Dynamic-First, Coordinate-Fallback)
Тестийн фрэймворкийн боломжид тулгуурлан UI өөрчлөлт болон дэлгэцийн нягтаршлын зөрүүг даах тест бичнэ:
1. **Dual-Capable Frameworks (Try-Catch Fallback Pattern):**
   - **Try:** Эхлээд динамик байршил тогтоогч (`resource-id`, `XPath`, `text`, `OCR`) ашиглана.
   - **Catch:** Динамик хайлт амжилтгүй болбол ARTEMIS судалгаагаар баталгаажсан яг таг абсолют координат руу шилжинэ.
2. **Coordinate-Only Frameworks:** Координатыг дэлгэцийн хэмжээнд харьцангуй (relative) байдлаар параметрчилж, баримтжуулна.
3. **Dynamic-Only Frameworks:** Элементийн тайлбар болон XML модны шинжилгээн дээр тулгуурласан бат бөх динамик locator ашиглана.

---

### 5. Орчны өөрийн оношилгоо (`mobile_diagnose`)
ARTEMIS алдаа заах, төхөөрөмж олдохгүй байх, эсвэл даалгавар татгалзагдах бүрт дахин туршиж таахын оронд эхлээд `mobile_diagnose` дуудна:
- **Өөрөө сэргээх (Self-heal):** `mobile_diagnose(attempt_fix=true)` нь гэмтсэн ADB RSA түлхүүрийг дахин үүсгэж, аюулгүй үед ADB серверийг дахин эхлүүлж, гацсан device lock болон queue ticket-үүдийг цэвэрлэнэ.
- **Гүн шалгалтууд:**
  - `verify_credentials=true` (~12 сек): API түлхүүрүүдийг бодитоор шалгана (`credentials` талбарт гарна).
  - `probe_device=true` (~20 сек): Screenshot + UIAutomator UI hierarchy end-to-end шалгана (`device_probe`).
  - `launch_avd="<name>"`: Суулгасан Android Virtual Device-ийг цаана нь (background) асаана (1–3 минут болдог тул ~60 сек дараа дахин `mobile_diagnose` дуудна; shell дээр `emulator -avd` шууд бүү ажиллуул).
- **Тохиргоо ба Нууцлал:** LLM түлхүүрийг чатаар дамжуулахгүй (`host.env_file` дахь `.env` эсвэл MCP `env` блок руу нэмж MCP серверийг reload хийнэ). Алдаа гарсан даалгаврын мэдээллийг `logs.last_failed_task` (`trace_id`, `stderr_log`, `recent_errors`)-аас уншина. `verdict` нь `ready` эсвэл `degraded` болох хүртэл даалгавар дахин илгээхгүй.

## Практикт хэрэглэх нь
- **Шинэ UI автоматжуулсан тест бичихэд:** Эхлээд ARTEMIS Flash-ээр энгийн урсгалыг, ARTEMIS Pro-оор олон шатлалт болон баталгаажуулалт шаардлагатай урсгалыг ажиллуулж дэлгэцийн төлөв, locator болон нөөц координатыг баталгаажуулсны дараа детерминистик тест код болгоно.
- **CI/CD эсвэл төхөөрөмжийн гацаа оношлоход:** Шууд гараар олон `adb` команд бичихээс өмнө `mobile_diagnose(attempt_fix=true)` болон шаардлагатай бол `probe_device=true` ашиглан орчны бэлэн байдлыг хурдан сэргээнэ.
- **Заврлагддаг (flaky) UI компонентууд дээр:** Auto-hide болдог товч, toast мэдэгдэл дээр Flash-ийн `click_sequence` эсвэл Pro-ийн fast-action burst ашиглан хоцролтын улмаас UI алга болохоос сэргийлнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[System 1 Decision Engine (ModernBERT & Laya)]]
- [[AI Brief Assistant & Token Protection Guardrails]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\GEMINI.md`
