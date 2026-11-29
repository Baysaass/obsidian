---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/coderabbit)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Coderabbit

## Гол санаа
CodeRabbit (2.x) нь GitHub болон GitLab дээрх pull request-ийг AI ашиглан автоматаар шалгаж, бүтэцлэгдсэн хураангуй гаргах, мөр тутамд засвар санал болгох, мөн олон файлыг хамарсан архитектурын дүн шинжилгээ (agentic review) хийдэг хөгжүүлэлтийн чанарын систем юм. Энэ нь хүний code review хийхээс өмнө аюулгүй байдал, логикийн алдаа, гүйцэтгэлийн асуудлыг шүүж, хүний анхаарлыг цэвэр бизнесийн логик болон бүтээгдэхүүний шийдвэрт төвлөрүүлэх боломжийг олгодог.

## Дэлгэрэнгүй
### CodeRabbit 2.x-ийн гол боломжууд

| Боломж | Тайлбар |
| :--- | :--- |
| **PR Summary** | Өөрчлөлтийн бүтэцлэгдсэн тайлбар болон walkthrough-ийг автоматаар үүсгэнэ |
| **Line-by-line Review** | Тодорхой засварын кодын санал бүхий inline комментууд бичнэ |
| **Agentic Review** | Олон файлыг зэрэг уншиж, tool ажиллуулан архитектурын гүнзгий асуудлыг илрүүлнэ |
| **Learnable Rules** | Татгалзсан болон зөвшөөрсөн шийдвэрүүдээс багийн хэв маягийг суралцана |
| **CI Integration** | Ноцтой (critical) алдаа илэрвэл PR merge хийхийг хаана |
| **Chat Mode** | PR thread дотор `@coderabbitai`-аас асуулт асуух интерактив горим |

### Тохиргоо (`.coderabbit.yaml`)
Репозиторийн үндсэн хавтсанд (root) байрлах `.coderabbit.yaml` нь хяналтын нарийвчлал ба хүрээг тодорхойлно:
- **`profile`**: `assertive` (хатуу), `chill` (зөөлөн), `default`.
- **`path_filters`**: Review контекстийг хэмнэхийн тулд lock файл (`!**/*.lock`), migration (`!**/migrations/**`), үүсгэгдсэн код (`!**/generated/**`), snapshot (`!**/__snapshots__/**`)-ийг хасна.
- **`path_instructions`**: Хавтас бүрээр stack-ийн тусгай дүрэм онооно:
  - `apps/api/**`: Zod input validation, RLS тооцоолол, async try/catch, N+1 query (`.include()` эсвэл DataLoader).
  - `apps/web/**`: `.map()` дахь `key` prop, `useEffect` cleanup, зургийн `alt` атрибут, Server Actions Zod шалгалт.
  - `apps/admin/**`: `isSuperAdmin === true` шалгалт, service role client ашиглалт, устгах үйлдлийн audit log.
- **`instructions` (Глобал эрэмбэ)**: 1) SECURITY (SQLi, XSS, auth bypass, нууц ил гарах), 2) CORRECTNESS, 3) PERFORMANCE, 4) MAINTAINABILITY, 5) STYLE, 6) SOVEREIGN ANTI-SLOP (`// TODO`, mock data, хоосон catch блок хориглох).

```yaml
# .github/workflows/pr-quality.yml дахь GitHub Actions шалгалт
- name: Wait for CodeRabbit Review
  uses: coderabbit-ai/wait-for-review@v1
  with:
    github-token: ${{ secrets.GITHUB_TOKEN }}
    min-approvals: 1
    block-on-critical: true
```

### Agentic Review болон Чат командууд
PR коммент дотор дараах командуудаар гүнзгий шинжилгээ дуудна:
- `@coderabbitai review` — Бүрэн agentic review эхлүүлнэ.
- `@coderabbitai What is the security impact of changes in ...?` — Аюулгүй байдлын нөлөөллийг асууна.
- `@coderabbitai Can you generate a test for ...?` — Тест бичүүлэх.
- `@coderabbitai Is there a N+1 query issue in this PR?` — Гүйцэтгэлийн асуудлыг шалгуулах.

### Хатуу хязгаарлалтууд ба Шилдэг туршлага (Hard Guardrails & Best Practices)
1. **Strict Block-on-Critical Merge Gate**: CI чанарын шалгалтад `block-on-critical: true` заавал идэвхжүүлж, шийдэгдээгүй ноцтой асуудалтай PR merge хийхийг хориглоно.
2. **Conventional Commits & Anti-Slop**: `feat/fix/chore/docs` форматыг мөрдүүлж, placeholder болон дутуу кодыг шаардлагаар илрүүлнэ.
3. **Mandatory Noise Filtering (`path_filters`)**: Lock файл, build artifact, migration-ийг шүүж review чанар болон контекстийг хамгаална.
4. **Actionable Inline Code Suggestions**: Алдаа заах коммент бүр ерөнхий тайлбар биш, шууд хуулж тавих боломжтой (drop-in replacement) хүчинтэй код санал болгоно.
5. **Хүн ба AI хуваарилалт**: Эхлээд CodeRabbit урсгаад илэрхий алдааг бариулж, дараа нь хүн архитектурын зорилго, бизнесийн логикийг шалгана; false positive-ийг тайлбартайгаар dismiss хийж сургана.

## Практикт хэрэглэх нь
- GitHub эсвэл GitLab репозиторид CodeRabbit 2.x суурилуулж `.coderabbit.yaml` үүсгэх үед.
- API, frontend, admin хэсгүүдэд тус тусын аюулгүй байдал, чанарын тусгай дүрэм (`path_instructions`) тохируулах үед.
- GitHub Actions дээр `coderabbit-ai/wait-for-review@v1` ашиглан автоматаар PR merge хамгаалалт (quality gate) барих үед.
- Том PR дээр олон файлын хамаарал, N+1 query, аюулгүй байдлын нөлөөллийг `@coderabbitai`-аар шалгуулах үед.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Anti Slop]]
- [[GitHub Actions Expert]]
- [[Scalability Clean Code]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\coderabbit\SKILL.md`
