---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/go-programming-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Go Programming Expert

## Гол санаа
**Go 1.24 / 1.25** хувилбаруудад суурилсан өндөр бүтээмжтэй microservice, зэрэгцээ (concurrent) pipeline болон production CLI хэрэгслүүд нь хэлний шинэ стандарт боломжууд ба хатуу аюулгүй байдлын дүрмүүдийг хослуулдаг. `go.mod` дахь албан ёсны `tool` заавар, санах ой түгжихгүй `weak.Pointer`, виртуаль цагтай детерминистик `testing/synctest`, мөн `net/http` ServeMux-ийн метод/параметрийн чиглүүлэлт нь гуравдагч талын илүүц хамаарлыг багасгадаг. Алдааг орхигдуулахгүй боож дамжуулах, `http.Server` timeout тохируулах, `errgroup.SetLimit`-ээр goroutine хязгаарлах, болон `sqlc` + `pgx/v5` ашиглах нь production системийн найдвартай байдлыг баталгаажуулдаг.

## Дэлгэрэнгүй

### 1. Go 1.24 / 1.25 Архитектурын Гол Боломжууд

| Боломж | Зориулалт | Гол механизм / CLI ба Пакет |
| :--- | :--- | :--- |
| **Tool Dependencies in `go.mod`** | Хөгжүүлэлтийн CLI хэрэгслийг `tools.go`-гүйгээр удирдах | `go get -tool <pkg>@latest`, `go tool <name>`, `go.mod` доторх `tool (...)` блок |
| **Weak Pointers (`weak.Pointer`)** | GC санах ой чөлөөлөхөд саад болохгүй in-memory cache | `weak.Make(ptr)` ба `ptr.Value()` (`nil` буцаавал GC цэвэрлэсэн) |
| **Deterministic Concurrency (`testing/synctest`)** | `time.Sleep`-гүйгээр timeout, retry, worker pool шалгах | `GOEXPERIMENT=synctest`, `synctest.Run(func() { ... })` виртуаль цагийн бөмбөлөг |
| **Range-Over-Func Iterators (`iter`)** | Slice хуваарилалтгүйгээр дараалал шүүж дамжуулах | `iter.Seq[T]` буцаах ба `yield(item)` буцаах утга `false` бол зогсох |
| **Enhanced `net/http` ServeMux + `log/slog`** | Гадаад router-гүй HTTP сервис ба бүтэцлэгдсэн JSON лог | `"GET /api/v1/users/{id}"`, `r.PathValue("id")`, `slog.NewJSONHandler` |
| **Type-Safe SQL (`sqlc` + `pgx/v5`)** | Compile-time шалгагдсан SQL болон connection pooling | `-- name: GetUser :one`, `pgxpool.Pool`, позицын параметр `$1`, `$2` |

### 2. Гол Кодын Загварууд (Canonical Patterns)

* **`go.mod` Tool Заавар**:
  ```bash
  go get -tool github.com/sqlc-dev/sqlc/cmd/sqlc@latest
  go tool sqlc generate
  ```
* **`weak.Pointer` Cache**: `sync.RWMutex` дор `map[string]weak.Pointer[Session]` хадгалж, `Get` үед `ptr.Value()` нь `nil` эсэхийг шалгана.
* **Виртуал цагаар тест хийх (`testing/synctest`)**: `synctest.Run` доторх бүх goroutine сул зогсоход (idle) виртуаль цаг шууд урагшилж, 5 секундийн `context.WithTimeout` тестийг бодит хүлээлтгүйгээр ажиллуулна.
* **Slowloris-оос хамгаалсан `http.Server`**:
  ```go
  srv := &http.Server{
      Addr:              ":8080",
      Handler:           mux,
      ReadHeaderTimeout: 5 * time.Second,
      ReadTimeout:       15 * time.Second,
      WriteTimeout:      30 * time.Second,
      IdleTimeout:       60 * time.Second,
  }
  ```
* **Хязгаарлагдмал Fan-Out (`errgroup.WithContext`)**:
  ```go
  g, ctx := errgroup.WithContext(parentCtx)
  g.SetLimit(maxConcurrency)
  for _, job := range jobs {
      job := job
      g.Go(func() error {
          select {
          case <-ctx.Done():
              return ctx.Err()
          default:
              if err := processor(ctx, job); err != nil {
                  return fmt.Errorf("process invoice %s: %w", job.ID, err)
              }
              return nil
          }
      })
  }
  return g.Wait()
  ```

### 3. Хатуу Хамгаалалт ба Инвариантууд (Hard Guardrails)
1. **Timeout заавал тохируулах**: Энгийн `http.ListenAndServe(addr, mux)` дуудахыг хориглоно; `ReadHeaderTimeout`, `ReadTimeout`, `WriteTimeout`, `IdleTimeout` заавал өгнө.
2. **Алдаа залгихыг хориглох (`_ = err` хориотой)**: Буцаагдсан бүх `err != nil` утгыг шалгаж `fmt.Errorf("operation: %w", err)` хэлбэрээр боож `errors.Is` / `errors.As` гинжийг хадгална.
3. **Context-той Goroutine ба `g.SetLimit`**: Background goroutine бүр `ctx.Done()` сонсох ёстой бөгөөд зэрэгцээ fan-out-ийг `errgroup.WithContext` + `g.SetLimit(n)`-ээр хязгаарлана.
4. **Детерминистик Concurrency Тест**: Timeout болон retry тестэд тогтворгүй `time.Sleep` ашиглахын оронд `testing/synctest` ашиглана.
5. **Параметрчилсэн SQL**: SQL-ийг `fmt.Sprintf`-ээр угсрахгүй, зөвхөн `sqlc`-ийн үүсгэсэн метод эсвэл `pgx/v5`-ийн `$1`, `$2` параметр ашиглана.

### 4. Blue-Ocean Синерги ба NFR Стандарт
* **Хослох ур чадварууд**: `api-design-expert`, `openapi-swagger-codegen-expert`, `spec-driven-development-expert`, `database-orm-expert`, `sse-websocket-streaming-expert`, `autonomous-tdd-debugger`, `htmx-hypermedia-expert`, `autonomous-api-drift-healer`, `formal-spec-z3-verifier`, `post-quantum-crypto-migrator`.
* **NFR & Anti-Slop**: API Gateway P99 latency < 85ms, OpenAPI 3.1 / TypeSpec схемийн хатуу нийцэл, RFC 9457 Problem Details алдааны бүтэц, `Idempotency-Key` хэрэгжилт, `go test -v ./...` болон `node scripts/check-anti-slop.js --strict` шалгалт.

## Практикт хэрэглэх нь
* Go 1.24+ / 1.25+ дээр өндөр ачаалалтай microservice, REST/gRPC API, эсвэл distributed worker бичихэд.
* Swiss Table map оновчлол, `weak.Pointer`, generic type alias, эсвэл `iter.Seq` iterator ашиглах үед.
* `testing/synctest` ашиглан хугацаанаас хамаарах concurrency логикийг найдвартай тестлэхэд.
* `go.mod` дотор `tool` заавраар `sqlc`, `golangci-lint` зэрэг хөгжүүлэлтийн хэрэгслийг удирдахад.
* `sqlc` болон `pgx/v5` pool ашиглан PostgreSQL-тэй type-safe өгөгдлийн давхарга бүтээх болон стандарт `net/http` ServeMux сервер угсрахад.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design & OpenAPI Contracts]]
- [[Database ORM & Type-Safe SQL]]
- [[SSE & WebSocket Streaming]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\go-programming-expert\SKILL.md`
