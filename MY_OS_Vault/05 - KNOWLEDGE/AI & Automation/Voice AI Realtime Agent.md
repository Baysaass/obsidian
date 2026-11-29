---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/voice-ai-realtime-agent)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/ai-automation
---

# Voice AI Realtime Agent

## Гол санаа
Энэхүү ур чадвар нь харилцан ярианы дуут AI агентийг хэт бага сааталтайгаар (**<300ms** TTFA) бүтээх бодит хугацааны архитектурыг тодорхойлдог. Уламжлалт дараалсан `STT ➔ LLM ➔ TTS` дамжуулалт нь 1,200–2,500ms буюу хэт удаан хариу өгдөг тул орчин үеийн системд WebRTC болон full-duplex WebSocket (PCM 24kHz) дээр суурилсан **Native Speech-to-Speech** эсвэл урсгалт хоолой ашиглах шаардлагатай. Мөн хэрэглэгч яриаг дундаас нь таслах үед (**barge-in**) аудио буферийг <50ms дотор шууд цэвэрлэж, байгалийн харилцан ярианы урсгалыг хадгалдаг.

## Дэлгэрэнгүй

### 1. Үндсэн архитектур: Full-Duplex Speech-to-Speech
Урсгалын бүтэц:
`User Mic ──► [WebRTC / WebSocket] ──► [VAD: Silero / WebRTC VAD] ──► [OpenAI Realtime / Gemini Live] ──► [Native Audio Stream / Cartesia] ──► Audio Output`
Хэрэглэгч яриа таслах үед (`Barge-in`) тэр даруй аудио буферийг хоосолж (Instant Buffer Flush), гарах аудио кадруудыг цуцална.

### 2. Хатуу хамгаалалтын дүрмүүд (Hard Guardrails)
- **Sub-300ms Native Full-Duplex Pipeline**: Нийт саатал $> 800\text{ ms}$ байдаг дараалсан `STT ➔ LLM ➔ TTS` гинжийг харилцан ярианы системд ашиглахыг хориглоно; заавал шууд speech-to-speech загвар эсвэл WebRTC full-duplex streaming (PCM 24kHz) ашиглана.
- **Mandatory Interruption (Barge-In) Cancellation**: Дуу хоолой илрүүлэгч (VAD) агент ярьж байх зуур хэрэглэгчийн дууг илрүүлбэл клиент аудио буферийг цэвэрлэж, доод урсгалын TTS үүсгэлтийг $< 50\text{ ms}$ дотор таслах ёстой.
- **Streaming Audio Frame Invariant**: Аудио багцуудыг WebRTC аудио зам эсвэл WebSocket-оор шууд урсгана; хязгааргүй raw audio массив хуримтлуулах, main event loop дээр синхрон `Buffer.concat` хийхийг хориглоно.
- **Hardware Echo Cancellation & Acoustic Safety**: Оролтын суваг дээр WebRTC Acoustic Echo Cancellation (AEC), Automatic Gain Control (AGC), болон клиент талын Silero VAD заавал идэвхтэй байна.

### 3. Аудио чанар ба Turn-Taking тохиргоо
- **TTFA (Time to First Audio Frame)**: Хэрэглэгч ярьж дууссанаас хойш эхний дууны байт гарах хүртэлх хугацаа $< 300\text{ ms}$ (p95).
- **Audio Sample Rates**:
  - Микрофон оролт: 16kHz эсвэл 24kHz 16-bit Linear PCM Mono.
  - Бот гаралт: 24kHz 16-bit mono PCM (buffer-underrun чичиргээ, тасралт 0).
- **Turn-Taking Jitter Prevention**: Хамгийн бага чимээгүй байдлын босгыг (`min_silence_duration`) `300ms`–`450ms` хооронд тохируулна. Үүнээс бага бол хэрэглэгч бодох зуур агент тасална, их бол харилцан яриа робот мэт удааширна.

### 4. LiveKit Agents + OpenAI Realtime / Deepgram загвар (Python)
```python
await ctx.connect(auto_subscribe=AutoSubscribe.AUDIO_ONLY)
agent = VoicePipelineAgent(
    vad=silero.VAD.load(
        min_speech_duration=0.1,
        min_silence_duration=0.3,
        prefix_padding_duration=0.2,
    ),
    stt=deepgram.STT(model="nova-2", language="id"),
    llm=openai.LLM(model="gpt-5-mini"),
    tts=openai.TTS(voice="alloy"),
    chat_ctx=initial_ctx,
)
```
*Жич*: Voice prompt дотор markdown, bullet point, emoji хэвлэхгүй байхыг зааж, 1–2 богино өгүүлбэрээр яриулна.

### 5. Sovereign Гүйцэтгэл, Fallback ба CLI/MCP
- **Загварууд**: OpenAI Realtime (`gpt-5-realtime-preview` / `gpt-5.6-realtime`), Gemini Multimodal Live API; каскад нь `Gemini 4`, `Grok 4.7 High Fast`, `Claude Sonnet/Opus 5.5`, `GPT-5.6 Sol` (Fallback: `Gemini 3.8 Flash`, `Claude Opus 4.6`).
- **KV-Cache**: Статик заавар, схемийг эхэнд бэхэлж (`kv-cache-prefix-optimizer`), Swarm Fan-Out үед `<250` token зүсмэл ашиглана.
- **CLI / MCP**: `vibes skill exec voice-ai-realtime-agent <audit|eval|verify|generate|blueprint>` / `vibes_skill_dispatch`, `vibes_ast_query`, `vibes_compile_cache`, `vibes_optimize_budget`, `vibes_verify_gate`.

## Практикт хэрэглэх нь
- **Хэзээ ашиглах**: Дуут харилцагчийн үйлчилгээний бот, хэлний багш, дуут copilot эсвэл WebRTC / LiveKit / OpenAI Realtime / Gemini Live ашиглан 1 секунд хүрэхгүй хариу үйлдэлтэй дуут агент хөгжүүлэх үед ашиглана.
- **Хэрэгжүүлэх дүрэм**:
  1. WebRTC дээр AEC, AGC болон Silero VAD идэвхжүүлж эхо өөрөө өдөөгдөхөөс сэргийл.
  2. `min_silence_duration`-ийг `0.3s`–`0.45s` орчимд тааруулж, barge-in үед <50ms дотор тоглуулалтыг зогсоо.
  3. Аудио оролтыг `AUDIO_ONLY` хэлбэрээр 24kHz PCM урсгалаар дамжуулж, LLM гаралтыг богино, текст тэмдэглэгээгүй (no markdown/emoji) байхаар хязгаарла.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/AI & Automation]]
- [[Vercel AI SDK Expert]]
- [[Vector DB RAG Expert]]
- [[SSE WebSocket Streaming Expert]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\voice-ai-realtime-agent\SKILL.md`
