---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/ai-media-generation-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# AI Media Generation Expert

## Гол санаа
AI Media Generation Expert нь веб болон мобайл аппликейшнд зураг (Flux 1.1 Pro, SDXL, DALL-E 3), видео (Sora, Runway Gen-3, MiniMax), дуу яриа үүсгэх TTS (ElevenLabs v3, OpenAI TTS) болон яриа таних STT (Whisper large-v3, Deepgram Nova-3) зэрэг мультимодаль AI медиа урсгалыг бүтээгдэхүүний түвшинд (production-grade) интеграц хийх цогц архитектур юм. Ийм медиа үүсгэх үйлдлүүд ихэвчлэн 2 секундээс удаан үргэлжилдэг, түр хугацааны URL үүсгэдэг мөн API зардал өндөртэй байдаг тул асинхрон дараалал, хоёр давхаргат агуулгын аюулгүй байдал болон байнгын объект хадгалалтын дүрмийг хатуу баримтлах шаардлагатай. Зөв загварчилснаар хэрэглэгчийн интерфэйсийг гацаахгүйгээр өндөр чанартай медиаг найдвартай түгээж, зардлыг хянах боломжтой болдог.

## Дэлгэрэнгүй

### 1. Медиа төрөл ба загвар сонголтын матриц

#### Зураг үүсгэх (Image Generation)
| Provider | Model | Хурд (Speed) | Чанар | Зардал | Тохиромжтой хэрэглээ |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Replicate | `Flux 1.1 Pro` | ~3s | ★★★★★ | $0.04/зураг | Photorealism, зураг дээрх текст буулгалт |
| Replicate | `Flux Schnell` | ~1s | ★★★★ | $0.003/зураг | Их хэмжээний эсвэл урьдчилсан харалт (previews/drafts) |
| OpenAI | `DALL-E 3` | ~5s | ★★★★ | $0.04/зураг | Бүтээлч зураг, prompt дагах чадвар |
| Stability | `SDXL Turbo` | ~2s | ★★★★ | $0.002/зураг | Self-hosted болон өөрчлөн тохируулах (customization) |

- **Зөвлөмж**: Production чанарт `Flux 1.1 Pro` (`num_inference_steps: 28`), урьдчилсан ноорогт `Flux Schnell` (`num_inference_steps: 4`) ашиглана.

#### Текстийг яриа болгох (Text-to-Speech — TTS)
| Provider | Model | Latency | Илэрхийлэх чадвар | Зардал |
| :--- | :--- | :--- | :--- | :--- |
| ElevenLabs | `eleven_v3` | ~500ms | ★★★★★ | $0.30/1K тэмдэгт |
| ElevenLabs | `eleven_flash_v2_5` | ~200ms | ★★★★ | $0.15/1K тэмдэгт |
| OpenAI | `tts-1-hd` | ~300ms | ★★★ | $0.030/1K тэмдэгт |

- **Зөвлөмж**: Илэрхийлэл сайтай контентод `eleven_v3`, бодит хугацааны чатботод `eleven_flash_v2_5` ашиглана.

#### Яриаг текст болгох (Speech-to-Text — STT) ба Видео (Video Generation)
- **STT**: OpenAI `whisper-1` (`Whisper large-v3`, Deepgram Nova-3) ашиглаж `response_format: 'verbose_json'`, `timestamp_granularities: ['word', 'segment']` бүтэцтэй буулгалт авна.
- **Видео**: Sora, Runway Gen-3 эсвэл Replicate дээрх `minimax/video-01`-ийг ашиглахдаа polling хийхийн оронд `webhook` болон `webhook_events_filter: ['completed']` бүхий асинхрон `predictions.create` загварыг ашиглана.

### 2. Үндсэн кодын загвар (Canonical TypeScript Patterns)

```typescript
// Replicate Flux зураг үүсгэх
import Replicate from 'replicate';
const replicate = new Replicate({ auth: process.env.REPLICATE_API_TOKEN });

const output = await replicate.run('black-forest-labs/flux-1.1-pro', {
  input: { prompt, width: 1024, height: 1024, num_inference_steps: 28 }
});

// ElevenLabs TTS Streaming
const response = await fetch(`https://api.elevenlabs.io/v1/text-to-speech/${voiceId}/stream`, {
  method: 'POST',
  headers: { 'xi-api-key': process.env.ELEVENLABS_API_KEY!, 'Content-Type': 'application/json' },
  body: JSON.stringify({
    text,
    model_id: 'eleven_v3',
    voice_settings: { stability: 0.5, similarity_boost: 0.75 }
  })
});
```

### 3. Production архитектур ба Хатуу хязгаарлалтууд (Hard Guardrails)
1. **Asynchronous Queue Processing Invariant**: 2 секундээс удаан үргэлжлэх бүх медиа үүсгэх үйлдлийг (зураг синтез, видео, урт TTS) синхрон HTTP handler дотор гацаахгүйгээр заавал **BullMQ, Inngest эсвэл Temporal** зэрэг асинхрон durable queue болон webhook-ээр ажиллуулна.
2. **Dual-Layer Content Safety Gate**: Prompt бүр загвар руу илгээгдэхээс өмнө автомат аюулгүй байдал/NSFW шүүлтээр (OpenAI Moderation API, Replicate safety checker) орох бөгөөд үүссэн медиа URL-ийг хэрэглэгчид харуулахаас өмнө дахин баталгаажуулна.
3. **Permanent Object Storage Invariant**: Replicate эсвэл OpenAI-ийн түр хугацааны (expiring) татах холбоос дээр найдахыг хориглоно. Урсгал нь заавал `Generate → Upload to S3/R2 → Serve via Authenticated CDN → Store URL in DB` байх ёстой.
4. **Rate-Limiting & Quota Throttling Guard**: Гадаад загварын API дуудахаас өмнө Redis token bucket эсвэл өгөгдлийн сангийн үлдэгдэл хасалтаар хэрэглэгчийн өдрийн хязгаарыг (atomic quota check) шалгаж, ижил prompt-уудыг кэшлэнэ.

### 4. Non-Functional Requirements (NFR)
- **Async Dispatch Response**: Анхны job хүлээн авсан хариу $\le 100\text{ms}$.
- **Storage Compression**: WebP/AVIF шахалтын чанар $\ge 85$.
- **CDN Distribution TTL**: Кэшлэгдсэн медиагийн CDN хадгалах хугацаа $\ge 7\text{ өдөр}$.
- **CLI & MCP**: `vibes skill exec ai-media-generation-expert <audit|eval|verify|generate|blueprint>` болон `vibes_skill_dispatch`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах вэ**: AI зураг үүсгэх (`Flux`, `DALL-E 3`, `SDXL`), Text-to-Speech / Speech-to-Text (`ElevenLabs`, `Whisper`), дуу хоолой хуулбарлах (voice cloning), эсвэл AI видео боловсруулах (`Sora`, `Runway Gen-3`, `minimax/video-01`) функц хөгжүүлэх үед.
- **Хэрэгжүүлэх дараалал**: Эхлээд хэрэглэгчийн хурд ба зардлын шаардлагаас хамааруулан draft (`Flux Schnell`, `eleven_flash_v2_5`) болон production (`Flux 1.1 Pro`, `eleven_v3`) загвараа ялгаж тохируулна. Дараа нь BullMQ/Inngest асинхрон дараалал, webhook хүлээн авагч, moderation шүүлт болон S3/R2 + CDN хадгалалтын урсгалыг угсарна.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[AI Prompt Engineering Expert]]
- [[AI Safety Governance Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\ai-media-generation-expert\SKILL.md`
