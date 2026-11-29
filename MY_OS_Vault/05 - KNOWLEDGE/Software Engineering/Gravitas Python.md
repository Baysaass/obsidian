---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (agents-skills/gravitas-python)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# Gravitas Python

## Гол санаа
`GRAVITAS — Python Extension` нь үндсэн `GRAVITAS` найдвартай байдлын протоколыг Python төслүүдэд зориулан өргөтгөж, тандалт хийх (reconnaissance), `mypy --strict` болон `ruff`-аар төрөл ба стилийг шалгах, `pytest`-ийн бүтэцлэгдсэн загваруудыг ашиглах, мөн түгээмэл Python алдааны горимуудыг (failure modes) урьдчилан илрүүлэх дүрмүүдийг тогтоодог. Энэ нь `python`, `django`, `fastapi`, `flask`, `pytest`, `mypy` сэдвүүд дээр суурь `GRAVITAS`-ийн хамт ачаалагдаж, төрлийн аюулгүй байдал ба тестийн нотолгоог системтэй болгодог.

## Дэлгэрэнгүй

### 1. Python тандалтын шалгах хуудас (Python Recon Additions)
Засвар хийхийн өмнө дараах файлууд болон тохиргоонуудыг шалгана:
- `pyproject.toml`: `[tool.mypy]`, `[tool.ruff]`, `[tool.pytest.ini_options]` хэсгүүдийг уншиж төрөл шалгалтын хатуу зэргийг тодорхойлно (`cat pyproject.toml | grep -A 10 "\[tool.mypy\]"`).
- `setup.py` / `setup.cfg` (хуучин тохиргоо) ба `requirements.txt` / `requirements-dev.txt` (хамаарлын хувилбарууд).
- `conftest.py`: `pytest` fixture-үүдийг ойлгоход нэн чухал.
- `__init__.py` (багцын бүтэц) болон Type stubs (`py.typed` тэмдэглэгээ, суулгагдсан stub багцууд).

### 2. Python баталгаажуулалтын гинжин дараалал (Verification Chain)
Шалгалтыг үргэлж дараах дарааллаар ажиллуулна:
```bash
mypy . --strict                          # 1. Төрлийн зөв байдал
ruff check .                             # 2. Lint шалгалт (Rust-д суурилсан хурдан)
ruff format --check .                    # 3. Форматын шалгалт
pytest -v --tb=short                     # 4. Бүх тестүүд
# Хамрах хүрээтэй:
pytest --cov=src --cov-report=term-missing -v
```
Ганц файл эсвэл нэг тест шалгах: `mypy src/auth/session.py --strict`, `pytest src/auth/test_session.py::TestSession::test_timeout -v`, алдаа гарсан цэгт зогсоох `pytest --pdb`, хамгийн удаан 10 тестийг харах `pytest --durations=10`.

### 3. Python-д зайлсхийх эсрэг хэв маяг (Anti-Patterns)
- **Хоосон `except:` бүү ашигла:** `except ValueError as e:` эсвэл `except (TypeError, ValueError) as e:` гэж тодорхой барина.
- **Built-in нэрсийг бүү дар (shadowing):** `list = [...]`, `id = user.id` биш `items = [...]`, `user_id = user.id` гэнэ.
- **Хатуу төрөл заах (Type annotations required):** `def process(data):` биш `def process(data: dict[str, Any]) -> ProcessResult:` гэж тодорхойлно.
- **Бүтэцлэгдсэн өгөгдөлд dict бус `dataclass` эсвэл Pydantic ашиглах:** Төрлийн аюулгүй байдлыг хангахын тулд `{"user_id": 1}` биш `UserResponse(user_id=1, ...)` буцаана.

### 4. Түгээмэл алдааны горимууд (Common Failure Modes)

| Алдаа (Failure) | Үндсэн шалтгаан (Root Cause) | Засвар (Fix) |
| :--- | :--- | :--- |
| `Optional[X] has no attribute Y` | `None` тохиолдлыг шалгаагүй | `if x is not None:` хамгаалалт нэмэх |
| `Incompatible return value type` | Буцаах төрөл зөрсөн | Функцийн төрлийн гарын үсгийг (signature) шалгах |
| `Missing return statement` | Бүх салаа утга буцаагаагүй | Бүх замд тодорхой `return` нэмэх |
| `Module has no attribute X` | Буруу импорт | `dir(module)`-аар модулийг шалгах |
| `Cannot find implementation for X` | Type stub дутуу | `types-X` багцыг суулгах |
| Circular import | Модулийн түвшинд импорт хийсэн | Функц дотор шилжүүлэх эсвэл бүтцийг өөрчлөх |

### 5. Тест ба фреймворкийн хэв маяг (pytest, FastAPI, Django)
- **Fixture ба AAA (Arrange-Act-Assert):** `conftest.py` дотор `yield`-тэй `db` болон `client` fixture үүсгэж, тестийг `class Test...` дотор Arrange/Act/Assert бүтцээр бичнэ. Захын тохиолдлуудыг `@pytest.mark.parametrize` болон `pytest.raises` ашиглан шалгана.
- **FastAPI:** Функцийг шууд дуудах бус `TestClient(app)` ашиглаж тестлэнэ; path/query/body болон `response_model`-ийг бүрэн төрөлжүүлнэ.
- **Django:** `pytest-django` ба `@pytest.mark.django_db` декораторыг ашиглана.

## Практикт хэрэглэх нь
- Python, FastAPI, Django эсвэл Flask төсөл дээр код бичих, рефактор хийх, алдаа засах бүрд үндсэн `GRAVITAS` чадвартай хамт ашиглана.
- Код бичихээс өмнө `pyproject.toml` болон `conftest.py`-г уншиж, засварын дараа `mypy . --strict` -> `ruff check .` -> `ruff format --check .` -> `pytest -v --tb=short` дарааллыг алгасахгүй ажиллуулж нотолгоо гаргана.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[Gravitas]]
- [[Gravitas TypeScript]]

## Эх сурвалж
- `C:\Users\uskhu\.agents\skills\gravitas-python\SKILL.md`
