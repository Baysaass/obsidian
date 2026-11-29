---
type: knowledge
created: 2026-11-28
source: "Antigravity Skill (vibes-plug/mvc-expert)"
area: "Personal Development"
project:
confidence: "баталгаажсан"
review_date:
tags:
  - type/knowledge
  - topic/software-engineering
---

# MVC Expert

## Гол санаа
Энэхүү мэдлэг нь хуучин, эмх цэгцгүй бичигдсэн ("spaghetti") PHP кодыг орчин үеийн PHP 8.2+ стандарт болон PSR шаардлагад нийцсэн цэвэр, аюулгүй, өргөтгөх боломжтой Model-View-Controller (MVC) архитектур руу системтэйгээр рефактор хийх протоколыг тодорхойлдог. Холилдсон өгөгдлийн сангийн хандалт, бизнес логик, HTML дүрслэлийг тодорхой давхаргуудад салгаснаар SQL Injection, XSS зэрэг OWASP эмзэг байдлуудыг арилгаж, кодын засвар үйлчилгээг эрс хялбарчилдаг.

## Дэлгэрэнгүй

### 1. Хуучин PHP кодын аудит протокол (Legacy PHP Audit)
Шинэ бүтэц үүсгэхээс өмнө дараах 5 эрсдэлийн цэгийг зураглах шаардлагатай:
- **Routing & Entry Points**: Шууд endpoint болж буй `.php` файлуудыг илрүүлэх (`about.php`, `contact.php`, `process.php`).
- **Data Access & SQL**: Дотор нь шууд бичигдсэн SQL query, тэмдэгт мөр залгасан query (SQL Injection эрсдэл), мөн хуучин `mysqli` эсвэл `mysql_*` дуудалтуудыг олох.
- **Session & Global State**: `$_SESSION` хувьсагчийн шууд өөрчлөлт, түүхий cookie, шалгагдаагүй глобал хувьсагчууд (`$_GET`, `$_POST`, `$_REQUEST`)-ыг тодорхойлох.
- **Spaghetti Mixing**: Өгөгдлийн сангийн холболт, бизнес логик, session шалгалт, HTML дүрслэл бүгд нэг файлд холилдсон хэсгүүдийг ялгах.
- **Hardcoded Secrets**: Файл дотор шууд бичигдсэн өгөгдлийн сангийн нууц үг, API түлхүүр, тохиргоог илрүүлэх.

### 2. Орчин үеийн бүтэц ба Composer тохиргоо
- **PSR-4 Autoloading** (`composer.json`):
```json
{
  "autoload": {
    "psr-4": {
      "App\\": "src/"
    }
  }
}
```
- **Стандарт хавтасны бүтэц**:
  - `public/`: Ганц оролтын цэг болох `index.php` (Front Controller), CSS/JS asset-ууд болон upload хийгдсэн файлууд.
  - `src/`: MVC бүтцийн үндсэн namespace (`src/Models/`, `src/Controllers/`, `src/Views/`, `src/Core/`).
  - `config/`: Өгөгдлийн сан, router болон апп-ын тохиргоонууд.
  - `.env` ба `.env.example`: Орчны хувьсагч болон нууц тохиргоог тусгаарлаж хадгалах.

### 3. MVC давхаргуудын хэрэгжүүлэлт
- **Front Controller (`public/index.php`)**: Бүх хүсэлтийг `.htaccess` эсвэл серверийн redirect-ээр нэг цэгээр дамжуулж `Router` ашиглан чиглүүлнэ:
```php
require_once __DIR__ . '/../vendor/autoload.php';

$router = new App\Core\Router();
$router->add('GET', '/', 'HomeController@index');
$router->add('GET', '/users', 'UserController@index');
$router->dispatch($_SERVER['REQUEST_URI'], $_SERVER['REQUEST_METHOD']);
```
- **Models (`App\Models`)**: Өгөгдлийн сангийн бүх хандалтыг Model класс дотор тусгаарлаж, `PDO` prepared statements ашиглана:
```php
namespace App\Models;
use App\Core\Database;
use PDO;

class User {
    private PDO $db;
    public function __construct() {
        $this->db = Database::getInstance()->getConnection();
    }
    public function getAll(): array {
        $stmt = $this->db->prepare("SELECT id, name, email FROM users ORDER BY name ASC");
        $stmt->execute();
        return $stmt->fetchAll(PDO::FETCH_ASSOC);
    }
}
```
- **Controllers (`App\Controllers`)**: Хүсэлтийн параметрийг авч, Model дуудаад, View буцаана (Controller дотор HTML хэзээ ч шууд `echo` хийхгүй):
```php
namespace App\Controllers;
use App\Models\User;

class UserController {
    public function index(): void {
        $model = new User();
        $users = $model->getAll();
        render_view('users/index', ['users' => $users]);
    }
}
```
- **Views**: Цэвэр PHP template эсвэл Twig ашиглаж, бүх динамик гаралтыг escape хийнэ. Бүх орчин үеийн PHP класс нь файлын эхэнд `declare(strict_types=1);` зарлаж, typed properties болон constructor promotion ашиглах ёстой.

### 4. Аюулгүй байдал ба NFR шалгуурууд
| Шалгуур / Хамгаалалт | Техникийн шаардлага ба хязгаар |
| :--- | :--- |
| **SQL Injection-оос сэргийлэх** | Бүх SQL query-д параметржүүлсэн PDO prepared statements заавал ашиглах |
| **XSS-ээс сэргийлэх** | View-ийн бүх динамик гаралтад `htmlspecialchars($str, ENT_QUOTES, 'UTF-8')` хэрэглэх |
| **CSRF хамгаалалт** | Төлөв өөрчилдөг бүх хүсэлт (`POST`, `PUT`, `DELETE`) дээр CSRF token үүсгэж баталгаажуулах |
| **Routing Dispatch Overhead** | Front Controller чиглүүлэлтийн хугацаа $\le 15\text{ms}$ |
| **OWASP эмзэг байдал** | Бүх controller болон view дээр $0$ SQL injection болон reflected XSS |
| **Autoloading стандарт** | Composer-оор $100\%$ PSR-4 namespace мөрдөлт |

## Практикт хэрэглэх нь
- Шууд файл бүр нь endpoint болсон (`process.php`, `about.php` г.м.), `mysql_*` эсвэл шалгагдаагүй `$_POST`/`$_GET` ашигласан хуучин PHP төслийг шинэчлэх үед эхлээд Legacy PHP Audit хийж эрсдэлтэй цэгүүдийг бүртгэнэ.
- Кодыг шууд шинэ стек рүү зөөхийн оронд эхлээд `.env` тохиргоо, PSR-4 autoloader, `public/index.php` Front Controller бүтэц рүү шилжүүлснээр өгөгдлийн сан ба аюулгүй байдлыг шат дараатай хамгаална.
- Хатуу төрлийн шалгалт (`declare(strict_types=1);`), RESTful API руу хувиргах эсвэл Next.js/Node.js/Go/Laravel руу бүрэн шилжүүлэх бол `legacy-code-translator`, `api-design-expert`, `database-orm-expert`, `zero-trust-secret-vault` ур чадваруудтай хослуулж хэрэглэнэ.

## Холбогдох мэдлэг
- [[05 - KNOWLEDGE/Software Engineering]]
- [[API Design & Contract Architecture]]
- [[Database ORM & Schema Migrations]]
- [[Legacy Code Modernization]]

## Эх сурвалж
- `C:\Users\uskhu\.gemini\config\plugins\vibes-plug\skills\mvc-expert\SKILL.md`
