---
type: knowledge
created: 2026-11-28
source: "Telegram Automation Multi-SDK Architecture Guide (Telethon, python-telegram-bot, PyAutoGUI)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Telegram Bot & Client Automation SDK (Telethon & python-telegram-bot)

## Гол санаа
Telegram дээрх цогц контент унших, боловсруулах болон нийтлэх автоматжуулалтад нэг SDK дангаараа хангалтгүй байдаг тул үүрэг хариуцлагаар салгасан олон SDK бүхий архитектур ашигладаг. Хэрэглэгчийн эрхээр суваг ажиглаж файл татахад **MTProto Client API (`Telethon`)**, суваг руу интерактив товчтой пост нийтлэхэд **Bot API (`python-telegram-bot`)**, харин API-аар боломжгүй desktop үйлдэлд нөөц хувилбараар **GUI Automation (`PyAutoGUI`)**-ийг SQLite төлөвийн сангаар холбон ашиглана.

## Дэлгэрэнгүй

### 1. Ерөнхий Архитектур ба SDK-уудын Үүрэг

```mermaid
flowchart LR
    API["my.telegram.org (api_id + api_hash)"] --> Telethon["SDK #1: Telethon (MTProto Client)"]
    Source["Source File Channel"] <-->|"Event watch / iter_messages / download_media"| Telethon
    Telethon -->|"pending_posts"| DB[("SQLite Database")]
    DB --> BotAPI["SDK #2: python-telegram-bot (Bot API)"]
    BotAPI -->|"send_photo / send_document + InlineKeyboard"| Target["Target Main Channel"]
    PyAutoGUI["SDK #3: PyAutoGUI (Desktop Fallback)"] -.->|"Window & hotkey automation"| Desktop["Telegram Desktop"]
```

| SDK | Протокол / Механизм | Гол зориулалт | Баталгаажуулалт ба Шаардлага |
|---|---|---|---|
| **Telethon** (`>=1.36.0`) | MTProto (Client API) | Хэрэглэгчийн нэрийн өмнөөс суваг унших, шинэ мессеж ажиглах, том файл татах/илгээх | `api_id`, `api_hash`, утасны дугаар + OTP, локал `.session` файл |
| **python-telegram-bot** (`>=21.0`) | HTTP Bot API | Зорилтот сувагт HTML форматтай зураг/файл/мессеж + Inline товч нийтлэх | Bot Token; сувгийн Admin эрх ("Post Messages") |
| **PyAutoGUI** (`>=0.9.54`) + `pygetwindow` | OS Mouse & Keyboard | Telegram Desktop-ийг UI түвшинд удирдах (fallback арга) | Дэлгэцийн цонх ба зурган элемент; `FAILSAFE = True` |

### 2. SDK #1 — Telethon (Telegram Client API)
Bot API нь бусад сувгийн түүхийг унших болон хэрэглэгчийн аккаунт шиг ажиллах эрхгүй тул эх сурвалж сувгаас уншихад `Telethon` ашиглана:

- **Нэвтрэлт ба Event Listener**:
  ```python
  from telethon import TelegramClient, events

  client = TelegramClient("data/tg_session", api_id=12345678, api_hash="...")
  await client.start()

  @client.on(events.NewMessage(chats=["@source_channel"]))
  async def handler(event):
      msg = event.message
      chat = await event.get_chat()
  ```
- **Түүх татах ба Медиа боловсруулах**:
  - `client.iter_messages("@channel", limit=20)` ашиглан сүүлийн мессежүүдийг уншина.
  - `MessageMediaPhoto` болон `MessageMediaDocument` төрлүүдийг ялгаж, `DocumentAttributeFilename` атрибутаас эх файлын нэрийг авч `client.download_media(msg, file=...)`-аар татна.
  - Файл илгээхдээ `force_document=True` дамжуулбал шахагдахгүйгээр документ хэлбэрээр илгээгдэнэ.
- **`t.me` Шууд Холбоос Үүсгэх Дүрэм**:
  - Public суваг: `https://t.me/{username}/{message_id}`
  - Private суваг: `https://t.me/c/{channel_id}/{message_id}`

### 3. SDK #2 — `python-telegram-bot` (Bot API)
Нийтлэл хийх үед хэрэглэгчийн хувийн аккаунтыг эрсдэлд оруулахгүйгээр албан ёсны Bot API ашиглана:

- **Inline товч ба HTML формат**:
  ```python
  from telegram import Bot, InlineKeyboardButton, InlineKeyboardMarkup

  bot = Bot(token="BOT_TOKEN")
  keyboard = InlineKeyboardMarkup([[
      InlineKeyboardButton("Татах", url="https://t.me/files/42")
  ]])

  with open("thumb.jpg", "rb") as photo:
      await bot.send_photo(
          chat_id="@target_channel",
          photo=photo,
          caption="<b>filename.zip</b>\n#tag",
          parse_mode="HTML",
          reply_markup=keyboard,
      )
  ```
- Зураггүй тохиолдолд `bot.send_message`, харин файл болон видео шууд нийтлэх бол `bot.send_document`, `bot.send_video` ашиглана.

### 4. SDK #3 — `PyAutoGUI` (Desktop UI Automation Fallback)
API хязгаарлалт эсвэл desktop клиент дээрх тусгай үйлдлийг гүйцэтгэх нөөц давхарга:

- **Аюулгүйн хамгаалалт**: `pyautogui.FAILSAFE = True` (хулганыг дэлгэцийн `(0, 0)` зүүн дээд буланд аваачихад `pyautogui.FailSafeException` шидэж яаралтай зогсооно), `pyautogui.PAUSE = 0.4`.
- **Цонх идэвхжүүлэх ба Хянах**: `pygetwindow.getWindowsWithTitle("Telegram")` ашиглан цонхыг `restore()` / `activate()` хийж, `hotkey("ctrl", "k")` (хайлт), `hotkey("ctrl", "shift", "u")` (файл хавсаргах), болон `pyautogui.locateOnScreen("btn.png", confidence=0.9)`-аар дэлгэц дээрх товчийг таньж дарна.

### 5. Нэмэлт Туслах SDK ба Хосолсон Pipeline
- **AI Caption & Hashtag (`google-generativeai`)**: `gemini-1.5-flash` гэх мэт мультимодаль загварт thumbnail зураг илгээж тайлбар ба hashtag автоматаар үүсгэх.
- **Зураг боловсруулах (`Pillow >= 10.0`)**: `Image.thumbnail((200, 150))` ашиглан жижигрүүлэх, `ImageDraw` ашиглан watermark дарах.
- **Асинхрон нэгдсэн урсгал**: Нэг `asyncio` процесс дотор `Telethon` (унших, thumbnail татах) → боловсруулалт / SQLite queue → `python-telegram-bot` (зорилтот сувагт нийтлэх) дарааллаар ажиллана.

## Практикт хэрэглэх нь
- **Контент агрегатор ба Repost систем**: Олон эх сурвалж сувгаас шинэ файл, мэдээг автоматаар цуглуулж, AI тайлбар болон watermark нэмээд үндсэн суваг руу эмх цэгцтэй нийтлэхэд ашиглана.
- **Хязгаарлалтаас сэргийлэх**: Унших ба татах хэсгийг MTProto (`Telethon`)-оор, харин олон нийтийн сувагт нийтлэх хэсгийг Bot API-аар тусгаарласнаар хэрэглэгчийн аккаунт spam хязгаарлалтад орох эрсдэлийг бууруулдаг.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[05 - KNOWLEDGE/AI & Automation/Studio System Architecture Refactoring & Modularity]]
- [[05 - KNOWLEDGE/Software Engineering/ERPNext & Modern Modular ERP Patterns]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\antigravity\brain\0417b8df-ea8e-483d-95b1-e6ca0c80aea6\sdk_guide.md`
