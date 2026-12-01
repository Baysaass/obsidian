use crate::models::{
    CashflowForecast, CategoryItem, CreateTransactionReq, FamilyAccount, FamilyMember, FamilyState,
    FamilyTransaction, InsightAlert, InsightsResponse, ProductCatalogEntry, ProductSummary,
    ReceiptLineItem, RecurringBill, SafetyCondition, SavingsGoal, UpcomingBillInfo,
};
use rusqlite::{params, Connection, Result};
use std::collections::{BTreeMap, HashMap};

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS members (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            role TEXT NOT NULL,
            role_label TEXT NOT NULL,
            color TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS accounts (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            cls TEXT NOT NULL,
            desc TEXT NOT NULL,
            balance INTEGER NOT NULL,
            visibility TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS goals (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            current INTEGER NOT NULL,
            target INTEGER NOT NULL,
            color TEXT NOT NULL,
            target_date TEXT
        );
        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            member_id TEXT NOT NULL,
            tx_type TEXT NOT NULL,
            amount INTEGER NOT NULL,
            merchant TEXT NOT NULL,
            category TEXT NOT NULL,
            account_id TEXT NOT NULL,
            source TEXT NOT NULL,
            reimbursable INTEGER NOT NULL DEFAULT 0,
            ndsh INTEGER NOT NULL DEFAULT 0,
            items_json TEXT NOT NULL DEFAULT '[]'
        );
        CREATE TABLE IF NOT EXISTS recurring_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            kind TEXT NOT NULL,
            name TEXT NOT NULL,
            amount INTEGER NOT NULL,
            day INTEGER NOT NULL,
            account_id TEXT NOT NULL,
            category TEXT NOT NULL,
            paid INTEGER NOT NULL DEFAULT 0,
            paused INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS safety_conditions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            label TEXT NOT NULL,
            done INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS categories (
            id TEXT PRIMARY KEY,
            parent_id TEXT NOT NULL,
            name TEXT NOT NULL,
            cat_type INTEGER NOT NULL,
            icon TEXT NOT NULL DEFAULT '1',
            icon_type INTEGER NOT NULL DEFAULT 1,
            color TEXT NOT NULL DEFAULT 'ff9800',
            comment TEXT NOT NULL DEFAULT '',
            display_order INTEGER NOT NULL DEFAULT 1,
            visible INTEGER NOT NULL DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS merchant_rules (
            keyword TEXT PRIMARY KEY,
            category_name TEXT NOT NULL,
            tx_type TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS product_catalog (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            item_name TEXT NOT NULL,
            normalized_name TEXT NOT NULL,
            category TEXT NOT NULL,
            store_name TEXT NOT NULL,
            price INTEGER NOT NULL,
            qty INTEGER NOT NULL DEFAULT 1,
            purchased_at TEXT NOT NULL
        );
        ",
    )?;

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM members", [], |r| r.get(0))?;
    if count == 0 {
        seed_defaults(conn)?;
    }
    let cat_count: i64 = conn.query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))?;
    if cat_count == 0 {
        seed_default_categories(conn)?;
    }
    conn.execute(
        "INSERT OR IGNORE INTO categories (id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible)
         VALUES ('207', '200', 'Банкны шимтгэл & Хураамж', 2, '1', 1, '795548', '', 7, 1)",
        [],
    )?;
    Ok(())
}

fn seed_defaults(conn: &Connection) -> Result<()> {
    conn.execute(
        "INSERT INTO members (id, name, role, role_label, color) VALUES (?1, ?2, ?3, ?4, ?5)",
        params!["baysaa", "Байсаа", "owner", "Админ", "primary"],
    )?;
    conn.execute(
        "INSERT INTO members (id, name, role, role_label, color) VALUES (?1, ?2, ?3, ?4, ?5)",
        params!["anujin", "Анужин", "member", "Гишүүн", "success"],
    )?;

    let default_accounts = [
        (
            "living",
            "1. Living (Өрхийн Суурь)",
            "living",
            "Цалин → Хүнс, Хүүхэд, Байр",
            2450000,
            "Shared",
        ),
        (
            "vault",
            "2. Vault (Хөрөнгө & Хамгаалалт)",
            "vault",
            "Эрсдэлийн сан → Машин → Байр",
            14800000,
            "Shared",
        ),
        (
            "studio",
            "3. Contract & Studio",
            "studio",
            "BeautyTech, Sanaa Agency",
            3200000,
            "Private",
        ),
        (
            "growth",
            "4. Growth (Өсөлт & Багаж)",
            "growth",
            "AI, Сервер, Сургалт",
            680000,
            "Private",
        ),
    ];
    for (id, name, cls, desc, bal, vis) in default_accounts {
        conn.execute(
            "INSERT INTO accounts (id, name, cls, desc, balance, visibility) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, name, cls, desc, bal, vis],
        )?;
    }

    let default_goals = [
        (
            "Эрсдэлийн сан (6 сар)",
            8500000,
            15000000,
            "success",
            "2027-06-01",
        ),
        (
            "Гэр бүлийн Машин (2027)",
            4200000,
            18000000,
            "primary",
            "2027-09-01",
        ),
        (
            "Байрны урьдчилгаа (2028)",
            2100000,
            45000000,
            "secondary",
            "2028-10-01",
        ),
        (
            "Эхнэрийн Магистер сан",
            1200000,
            8000000,
            "warning",
            "2027-09-01",
        ),
    ];
    for (name, cur, target, color, dt) in default_goals {
        conn.execute(
            "INSERT INTO goals (name, current, target, color, target_date) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name, cur, target, color, dt],
        )?;
    }

    let default_recurring = [
        (
            "utility",
            "Байрны түрээс",
            1400000,
            1,
            "living",
            "Байр & Коммунал",
            1,
            0,
        ),
        (
            "utility",
            "СӨХ & Орцны хураамж",
            55000,
            10,
            "living",
            "Байр & Коммунал",
            0,
            0,
        ),
        (
            "utility",
            "УБЦТС (Цахилгаан / Тог)",
            48500,
            15,
            "living",
            "Байр & Коммунал",
            0,
            0,
        ),
        (
            "utility",
            "ОСНААУГ (Ус & Дулаан)",
            62000,
            20,
            "living",
            "Байр & Коммунал",
            0,
            0,
        ),
        (
            "utility",
            "Univision (Интернет & ТВ)",
            59000,
            25,
            "living",
            "Байр & Коммунал",
            0,
            0,
        ),
        (
            "subscription",
            "Anthropic Claude Pro ($20)",
            68500,
            5,
            "growth",
            "AI & Багаж",
            1,
            0,
        ),
        (
            "subscription",
            "Vercel Pro ($20)",
            68500,
            12,
            "growth",
            "AI & Багаж",
            0,
            0,
        ),
        (
            "subscription",
            "Unitel Гар утас (Гэр бүл)",
            45000,
            18,
            "living",
            "Байр & Коммунал",
            0,
            0,
        ),
        (
            "subscription",
            "iCloud+ 200GB",
            10500,
            22,
            "living",
            "AI & Багаж",
            0,
            0,
        ),
    ];
    for (kind, name, amt, day, acc, cat, paid, paused) in default_recurring {
        conn.execute(
            "INSERT INTO recurring_items (kind, name, amount, day, account_id, category, paid, paused) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![kind, name, amt, day, acc, cat, paid, paused],
        )?;
    }

    let safety = [
        ("Байрны зээлийн шийдэл гарсан байх", 0),
        ("6 сарын Эрсдэлийн сан бэлэн байх", 0),
        ("Давтагдах орлого (3–6 сар) > Үндсэн цалингийн 100%", 0),
        ("Эхнэрийн сургалт / хүүхдийн хуваарь тогтворжсон", 1),
    ];
    for (label, done) in safety {
        conn.execute(
            "INSERT INTO safety_conditions (label, done) VALUES (?1, ?2)",
            params![label, done],
        )?;
    }

    Ok(())
}

pub fn get_full_state(conn: &Connection) -> Result<FamilyState> {
    let mut stmt = conn.prepare("SELECT id, name, role, role_label, color FROM members")?;
    let members = stmt
        .query_map([], |r| {
            Ok(FamilyMember {
                id: r.get(0)?,
                name: r.get(1)?,
                role: r.get(2)?,
                role_label: r.get(3)?,
                color: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut stmt = conn.prepare("SELECT id, name, cls, desc, balance, visibility FROM accounts")?;
    let accounts = stmt
        .query_map([], |r| {
            Ok(FamilyAccount {
                id: r.get(0)?,
                name: r.get(1)?,
                cls: r.get(2)?,
                desc: r.get(3)?,
                balance: r.get(4)?,
                visibility: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut stmt =
        conn.prepare("SELECT id, name, current, target, color, target_date FROM goals")?;
    let goals = stmt
        .query_map([], |r| {
            Ok(SavingsGoal {
                id: r.get(0)?,
                name: r.get(1)?,
                current: r.get(2)?,
                target: r.get(3)?,
                color: r.get(4)?,
                target_date: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, date, member_id, tx_type, amount, merchant, category, account_id, source, reimbursable, ndsh, items_json FROM transactions ORDER BY id DESC",
    )?;
    let transactions = stmt
        .query_map([], |r| {
            let items_str: String = r.get(11)?;
            let items: Vec<ReceiptLineItem> = serde_json::from_str(&items_str).unwrap_or_default();
            Ok(FamilyTransaction {
                id: r.get(0)?,
                date: r.get(1)?,
                member_id: r.get(2)?,
                tx_type: r.get(3)?,
                amount: r.get(4)?,
                merchant: r.get(5)?,
                category: r.get(6)?,
                account_id: r.get(7)?,
                source: r.get(8)?,
                reimbursable: r.get::<_, i64>(9)? != 0,
                ndsh: r.get::<_, i64>(10)? != 0,
                items,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, kind, name, amount, day, account_id, category, paid, paused FROM recurring_items ORDER BY day ASC",
    )?;
    let recurring_items = stmt
        .query_map([], |r| {
            Ok(RecurringBill {
                id: r.get(0)?,
                kind: r.get(1)?,
                name: r.get(2)?,
                amount: r.get(3)?,
                day: r.get(4)?,
                account_id: r.get(5)?,
                category: r.get(6)?,
                paid: r.get::<_, i64>(7)? != 0,
                paused: r.get::<_, i64>(8)? != 0,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut stmt = conn.prepare("SELECT id, label, done FROM safety_conditions ORDER BY id ASC")?;
    let safety_conditions = stmt
        .query_map([], |r| {
            Ok(SafetyCondition {
                id: r.get(0)?,
                label: r.get(1)?,
                done: r.get::<_, i64>(2)? != 0,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(FamilyState {
        members,
        accounts,
        goals,
        transactions,
        recurring_items,
        safety_conditions,
    })
}

pub fn insert_transaction(conn: &Connection, req: &CreateTransactionReq) -> Result<i64> {
    let items_json = serde_json::to_string(&req.items).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "INSERT INTO transactions (date, member_id, tx_type, amount, merchant, category, account_id, source, reimbursable, ndsh, items_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            req.date,
            req.member_id,
            req.tx_type,
            req.amount,
            req.merchant,
            req.category,
            req.account_id,
            req.source,
            i64::from(req.reimbursable),
            i64::from(req.ndsh),
            items_json
        ],
    )?;
    let id = conn.last_insert_rowid();
    let delta = if req.tx_type == "income" {
        req.amount
    } else {
        -req.amount
    };
    conn.execute(
        "UPDATE accounts SET balance = balance + ?1 WHERE id = ?2",
        params![delta, req.account_id],
    )?;
    if !req.items.is_empty() {
        let _ = record_catalog_items(conn, &req.merchant, &req.date, &req.items);
    }
    Ok(id)
}

pub fn deposit_goal(conn: &Connection, goal_id: i64, amount: i64) -> Result<()> {
    conn.execute(
        "UPDATE goals SET current = current + ?1 WHERE id = ?2",
        params![amount, goal_id],
    )?;
    Ok(())
}

pub fn insert_member(conn: &Connection, name: &str, role: &str) -> Result<String> {
    let id = format!(
        "m_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    let role_label = if role == "member" {
        "Гишүүн"
    } else {
        "Хязгаарлагдмал"
    };
    conn.execute(
        "INSERT INTO members (id, name, role, role_label, color) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, name, role, role_label, "info"],
    )?;
    Ok(id)
}

fn seed_default_categories(conn: &Connection) -> Result<()> {
    let defaults = [
        ("100", "0", "Орлого", 1_i64, "1", "4caf50", 1_i64),
        ("101", "100", "Үндсэн цалин", 1, "1", "4caf50", 1),
        ("102", "100", "Гэрээт & Бизнес", 1, "1", "009688", 2),
        ("103", "100", "Бусад орлого", 1, "1", "8bc34a", 3),
        ("200", "0", "Өдөр тутмын зардал", 2, "1", "ff9800", 1),
        ("201", "200", "Хүнс", 2, "1", "ff9800", 1),
        ("202", "200", "Хүүхэд & Гэр", 2, "1", "2196f3", 2),
        ("203", "200", "Эрүүл мэнд", 2, "1", "f44336", 3),
        ("204", "200", "Байр & Коммунал", 2, "1", "9c27b0", 4),
        ("205", "200", "Тээвэр & Машин", 2, "1", "607d8b", 5),
        ("206", "200", "AI & Багаж", 2, "1", "3f51b5", 6),
        ("300", "0", "Шилжүүлэг", 3, "1", "607d8b", 1),
        ("301", "300", "Данс хооронд", 3, "1", "607d8b", 1),
    ];
    for (id, parent_id, name, cat_type, icon, color, display_order) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO categories (id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible)
             VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, '', ?7, 1)",
            params![id, parent_id, name, cat_type, icon, color, display_order],
        )?;
    }
    Ok(())
}

pub fn list_categories(conn: &Connection) -> Result<Vec<CategoryItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible
         FROM categories ORDER BY cat_type ASC, display_order ASC, CAST(id AS INTEGER) ASC",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(CategoryItem {
                id: r.get(0)?,
                parent_id: r.get(1)?,
                name: r.get(2)?,
                cat_type: r.get(3)?,
                icon: r.get(4)?,
                icon_type: r.get(5)?,
                color: r.get(6)?,
                comment: r.get(7)?,
                display_order: r.get(8)?,
                visible: r.get::<_, i64>(9)? != 0,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn insert_category(
    conn: &Connection,
    cat_type: i64,
    parent_id: &str,
    name: &str,
    icon: &str,
    color: &str,
    comment: &str,
) -> Result<CategoryItem> {
    let resolved_parent = if parent_id.is_empty() || parent_id == "0" {
        "0".to_string()
    } else {
        parent_id.to_string()
    };
    let max_id: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(CAST(id AS INTEGER)), 1000) FROM categories",
            [],
            |r| r.get(0),
        )
        .unwrap_or(1000);
    let next_id = (max_id.max(1000) + 1).to_string();
    let max_order: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(display_order), 0) FROM categories WHERE cat_type = ?1 AND parent_id = ?2",
            params![cat_type, resolved_parent],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let order = max_order + 1;
    let icon_val = if icon.is_empty() { "1" } else { icon };
    let color_val = if color.is_empty() { "ff9800" } else { color };

    conn.execute(
        "INSERT INTO categories (id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible)
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, ?8, 1)",
        params![next_id, resolved_parent, name, cat_type, icon_val, color_val, comment, order],
    )?;

    Ok(CategoryItem {
        id: next_id,
        parent_id: resolved_parent,
        name: name.to_string(),
        cat_type,
        icon: icon_val.to_string(),
        icon_type: 1,
        color: color_val.to_string(),
        comment: comment.to_string(),
        display_order: order,
        visible: true,
    })
}

pub fn update_category(
    conn: &Connection,
    id: &str,
    name: &str,
    icon: &str,
    color: &str,
    comment: &str,
    visible: bool,
) -> Result<Option<CategoryItem>> {
    let old_name: Option<String> = conn
        .query_row(
            "SELECT name FROM categories WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .ok();
    let Some(old_name) = old_name else {
        return Ok(None);
    };

    conn.execute(
        "UPDATE categories SET name = ?1, icon = ?2, color = ?3, comment = ?4, visible = ?5 WHERE id = ?6",
        params![name, icon, color, comment, i64::from(visible), id],
    )?;

    if old_name != name {
        conn.execute(
            "UPDATE transactions SET category = ?1 WHERE category = ?2",
            params![name, old_name],
        )?;
        conn.execute(
            "UPDATE merchant_rules SET category_name = ?1 WHERE category_name = ?2",
            params![name, old_name],
        )?;
    }

    let item = conn.query_row(
        "SELECT id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible
         FROM categories WHERE id = ?1",
        params![id],
        |r| {
            Ok(CategoryItem {
                id: r.get(0)?,
                parent_id: r.get(1)?,
                name: r.get(2)?,
                cat_type: r.get(3)?,
                icon: r.get(4)?,
                icon_type: r.get(5)?,
                color: r.get(6)?,
                comment: r.get(7)?,
                display_order: r.get(8)?,
                visible: r.get::<_, i64>(9)? != 0,
            })
        },
    )?;
    Ok(Some(item))
}

pub fn delete_category(conn: &Connection, id: &str) -> Result<bool> {
    let affected = conn.execute("DELETE FROM categories WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

pub fn category_name_by_id_db(conn: &Connection, cat_id: &str) -> String {
    conn.query_row(
        "SELECT name FROM categories WHERE id = ?1",
        params![cat_id],
        |r| r.get::<_, String>(0),
    )
    .unwrap_or_else(|_| "Хүнс".to_string())
}

pub fn category_id_by_name_db(conn: &Connection, name: &str, tx_type: &str) -> String {
    if let Ok(id) = conn.query_row(
        "SELECT id FROM categories WHERE name = ?1 ORDER BY CASE WHEN parent_id = '0' THEN 1 ELSE 0 END ASC LIMIT 1",
        params![name],
        |r| r.get::<_, String>(0),
    ) {
        return id;
    }
    if tx_type == "income" {
        "101".to_string()
    } else {
        "201".to_string()
    }
}

pub fn update_transaction(conn: &Connection, id: i64, req: &CreateTransactionReq) -> Result<bool> {
    let old: Option<(String, i64, String)> = conn
        .query_row(
            "SELECT tx_type, amount, account_id FROM transactions WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok();
    let Some((old_type, old_amount, old_acc)) = old else {
        return Ok(false);
    };

    let old_delta = if old_type == "income" {
        old_amount
    } else {
        -old_amount
    };
    conn.execute(
        "UPDATE accounts SET balance = balance - ?1 WHERE id = ?2",
        params![old_delta, old_acc],
    )?;

    let items_json = serde_json::to_string(&req.items).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "UPDATE transactions
         SET date = ?1, member_id = ?2, tx_type = ?3, amount = ?4, merchant = ?5, category = ?6, account_id = ?7, source = ?8, reimbursable = ?9, ndsh = ?10, items_json = ?11
         WHERE id = ?12",
        params![
            req.date,
            req.member_id,
            req.tx_type,
            req.amount,
            req.merchant,
            req.category,
            req.account_id,
            req.source,
            i64::from(req.reimbursable),
            i64::from(req.ndsh),
            items_json,
            id
        ],
    )?;

    let new_delta = if req.tx_type == "income" {
        req.amount
    } else {
        -req.amount
    };
    conn.execute(
        "UPDATE accounts SET balance = balance + ?1 WHERE id = ?2",
        params![new_delta, req.account_id],
    )?;
    Ok(true)
}

pub fn normalize_merchant_keyword(merchant: &str) -> String {
    let mut cleaned = merchant.to_string();
    for tag in ["[Сар бүр]", "[сар бүр]"] {
        cleaned = cleaned.replace(tag, " ");
    }
    if let Some(idx) = cleaned.find("[Данс:") {
        cleaned.truncate(idx);
    }

    let noise = [
        "qpay",
        "pos",
        "atm",
        "eb",
        "internet",
        "khanbank",
        "хаан",
        "шилжүүлэг",
        "төлбөр",
    ];

    let words: Vec<String> = cleaned
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| {
            if w.is_empty() || w.chars().count() < 2 {
                return false;
            }
            if noise.contains(&w.as_str()) {
                return false;
            }
            let digit_count = w.chars().filter(|c| c.is_ascii_digit()).count();
            !(digit_count == w.chars().count() || digit_count >= 4)
        })
        .collect();

    if words.is_empty() {
        cleaned.trim().to_lowercase()
    } else {
        words.join(" ")
    }
}

fn merchant_matches_keyword(merchant: &str, keyword: &str) -> bool {
    if keyword.is_empty() {
        return false;
    }
    let norm = normalize_merchant_keyword(merchant);
    norm == keyword || merchant.to_lowercase().contains(keyword)
}

pub fn find_similar_transactions(
    conn: &Connection,
    merchant: &str,
    target_category: &str,
    exclude_id: Option<i64>,
) -> Result<(String, Vec<i64>, String)> {
    let keyword = normalize_merchant_keyword(merchant);
    if keyword.chars().count() < 3 {
        return Ok((keyword, Vec::new(), String::new()));
    }

    let mut stmt = conn.prepare("SELECT id, merchant, category FROM transactions")?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut ids = Vec::new();
    let mut sample = String::new();
    for (id, m, cat) in rows {
        if Some(id) == exclude_id {
            continue;
        }
        if cat == target_category {
            continue;
        }
        if merchant_matches_keyword(&m, &keyword) {
            if sample.is_empty() {
                sample = m;
            }
            ids.push(id);
        }
    }
    Ok((keyword, ids, sample))
}

pub fn merge_similar_transactions_category(
    conn: &Connection,
    merchant: &str,
    target_category: &str,
    tx_type: &str,
) -> Result<(String, usize)> {
    let keyword = normalize_merchant_keyword(merchant);
    if keyword.chars().count() < 3 {
        return Ok((keyword, 0));
    }

    let mut stmt = conn.prepare("SELECT id, merchant, category FROM transactions")?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut updated = 0usize;
    for (id, m, cat) in rows {
        if cat != target_category && merchant_matches_keyword(&m, &keyword) {
            conn.execute(
                "UPDATE transactions SET category = ?1 WHERE id = ?2",
                params![target_category, id],
            )?;
            updated += 1;
        }
    }

    conn.execute(
        "INSERT INTO merchant_rules (keyword, category_name, tx_type)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(keyword) DO UPDATE SET category_name = excluded.category_name, tx_type = excluded.tx_type",
        params![keyword, target_category, tx_type],
    )?;

    Ok((keyword, updated))
}

pub fn lookup_merchant_rule(conn: &Connection, merchant: &str) -> Option<(String, String)> {
    let mut stmt = conn
        .prepare("SELECT keyword, category_name, tx_type FROM merchant_rules")
        .ok()?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .ok()?;
    for row in rows.flatten() {
        let (kw, cat_name, tx_type) = row;
        if merchant_matches_keyword(merchant, &kw) {
            return Some((cat_name, tx_type));
        }
    }
    None
}

pub fn get_qpay_merge(conn: &Connection) -> bool {
    conn.query_row(
        "SELECT value FROM app_settings WHERE key = 'qpay_merge'",
        [],
        |r| r.get::<_, String>(0),
    )
    .map(|v| v == "1" || v == "true")
    .unwrap_or(false)
}

pub fn set_qpay_merge(conn: &Connection, merge: bool) -> Result<()> {
    let val = if merge { "1" } else { "0" };
    conn.execute(
        "INSERT INTO app_settings (key, value) VALUES ('qpay_merge', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![val],
    )?;
    Ok(())
}

fn is_qpay_fee_pair(a: &FamilyTransaction, b: &FamilyTransaction) -> bool {
    if a.tx_type != "expense" || b.tx_type != "expense" {
        return false;
    }
    if a.date != b.date || a.account_id != b.account_id {
        return false;
    }
    let a_low = a.merchant.to_lowercase();
    let b_low = b.merchant.to_lowercase();
    if !a_low.contains("qpay") || !b_low.contains("qpay") {
        return false;
    }
    let (small, large) = if a.amount <= b.amount {
        (a.amount, b.amount)
    } else {
        (b.amount, a.amount)
    };
    if small <= 0 || large <= small {
        return false;
    }
    let total = large + small;
    ((total as f64) * 0.01 - (small as f64)).abs() <= 2.0
}

pub fn merge_qpay_transactions(txs: Vec<FamilyTransaction>) -> Vec<FamilyTransaction> {
    let mut used = vec![false; txs.len()];
    let mut out = Vec::with_capacity(txs.len());

    for i in 0..txs.len() {
        if used[i] {
            continue;
        }
        let mut matched_idx = None;
        for j in (i + 1)..txs.len() {
            if !used[j] && is_qpay_fee_pair(&txs[i], &txs[j]) {
                matched_idx = Some(j);
                break;
            }
        }
        if let Some(j) = matched_idx {
            used[i] = true;
            used[j] = true;
            let (large, small) = if txs[i].amount >= txs[j].amount {
                (&txs[i], &txs[j])
            } else {
                (&txs[j], &txs[i])
            };
            let large_has_charge = large.merchant.to_lowercase().contains("charge:");
            let small_has_charge = small.merchant.to_lowercase().contains("charge:");
            let desc_src = if large_has_charge && !small_has_charge {
                small
            } else {
                large
            };
            let category = if small.category != "Хүнс"
                && small.category != "Банкны шимтгэл & Хураамж"
            {
                small.category.clone()
            } else if large.category != "Хүнс" && large.category != "Банкны шимтгэл & Хураамж"
            {
                large.category.clone()
            } else {
                desc_src.category.clone()
            };
            let mut merged = large.clone();
            merged.amount = large.amount + small.amount;
            merged.category = category;
            merged.merchant = format!(
                "{} [QPay нийлбэр: {}₮ + хураамж {}₮]",
                desc_src.merchant, large.amount, small.amount
            );
            out.push(merged);
        } else {
            used[i] = true;
            out.push(txs[i].clone());
        }
    }
    out
}

pub fn normalize_product_name(name: &str) -> String {
    name.split_whitespace()
        .map(|w| w.trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn record_catalog_items(
    conn: &Connection,
    store_name: &str,
    purchased_at: &str,
    items: &[ReceiptLineItem],
) -> Result<usize> {
    let store = if store_name.trim().is_empty() {
        "Дэлгүүр"
    } else {
        store_name.trim()
    };
    let mut inserted = 0usize;
    for it in items {
        let name = it.name.trim();
        if name.is_empty() || it.price <= 0 {
            continue;
        }
        let norm = normalize_product_name(name);
        conn.execute(
            "INSERT INTO product_catalog (item_name, normalized_name, category, store_name, price, qty, purchased_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                name,
                norm,
                it.category,
                store,
                it.price,
                it.qty.max(1),
                purchased_at
            ],
        )?;
        inserted += 1;
    }
    Ok(inserted)
}

pub fn query_product_catalog(
    conn: &Connection,
    q: &str,
    store_filter: &str,
) -> Result<(Vec<ProductCatalogEntry>, Vec<ProductSummary>)> {
    let mut stmt = conn.prepare(
        "SELECT id, item_name, normalized_name, category, store_name, price, qty, purchased_at
         FROM product_catalog ORDER BY purchased_at DESC, id DESC",
    )?;
    let q_low = q.trim().to_lowercase();
    let store_low = store_filter.trim().to_lowercase();

    let all_rows = stmt
        .query_map([], |r| {
            Ok(ProductCatalogEntry {
                id: r.get(0)?,
                item_name: r.get(1)?,
                normalized_name: r.get(2)?,
                category: r.get(3)?,
                store_name: r.get(4)?,
                price: r.get(5)?,
                qty: r.get(6)?,
                purchased_at: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let filtered: Vec<ProductCatalogEntry> = all_rows
        .into_iter()
        .filter(|e| {
            let match_q = q_low.is_empty()
                || e.item_name.to_lowercase().contains(&q_low)
                || e.category.to_lowercase().contains(&q_low);
            let match_s = store_low.is_empty() || e.store_name.to_lowercase().contains(&store_low);
            match_q && match_s
        })
        .collect();

    let mut groups: BTreeMap<String, Vec<&ProductCatalogEntry>> = BTreeMap::new();
    for entry in &filtered {
        groups
            .entry(entry.normalized_name.clone())
            .or_default()
            .push(entry);
    }

    let mut summaries = Vec::with_capacity(groups.len());
    for (_norm, entries) in groups {
        let first = entries[0];
        let mut min_p = first.price;
        let mut max_p = first.price;
        let mut sum_p: i64 = 0;
        for e in &entries {
            if e.price < min_p {
                min_p = e.price;
            }
            if e.price > max_p {
                max_p = e.price;
            }
            sum_p += e.price;
        }
        let avg_p = sum_p / (entries.len() as i64);
        summaries.push(ProductSummary {
            item_name: first.item_name.clone(),
            category: first.category.clone(),
            latest_price: first.price,
            min_price: min_p,
            max_price: max_p,
            avg_price: avg_p,
            last_store: first.store_name.clone(),
            last_date: first.purchased_at.clone(),
            purchase_count: entries.len(),
        });
    }

    Ok((filtered, summaries))
}

pub fn analyze_insights(conn: &Connection, today_ymd: &str) -> Result<InsightsResponse> {
    let state = get_full_state(conn)?;
    let mut alerts: Vec<InsightAlert> = Vec::new();

    // Determine target month (either today's YYYY-MM or latest transaction's YYYY-MM)
    let today_ym = today_ymd.get(0..7).unwrap_or("2026-12").to_string();
    let mut months: Vec<String> = state
        .transactions
        .iter()
        .filter_map(|t| t.date.get(0..7).map(|s| s.to_string()))
        .collect();
    months.sort();
    months.dedup();
    let current_ym = if months.contains(&today_ym) {
        today_ym
    } else {
        months.last().cloned().unwrap_or(today_ym)
    };

    // 1. Recurring / Utility / Subscription Spike Detection (current month vs prior 3 months avg)
    // Group expenses by normalized merchant keyword -> (month -> sum)
    let mut by_merchant_month: HashMap<String, BTreeMap<String, i64>> = HashMap::new();
    let mut display_name_map: HashMap<String, String> = HashMap::new();
    // Also track duplicate charges in current_ym: (normalized_merchant, amount) -> count
    let mut dup_counts: HashMap<(String, i64), (String, usize)> = HashMap::new();

    for t in &state.transactions {
        if t.tx_type != "expense" || t.amount <= 0 {
            continue;
        }
        let ym = match t.date.get(0..7) {
            Some(v) => v.to_string(),
            None => continue,
        };
        let kw = normalize_merchant_keyword(&t.merchant);
        if kw.chars().count() < 2 {
            continue;
        }
        display_name_map
            .entry(kw.clone())
            .or_insert_with(|| t.merchant.clone());
        *by_merchant_month
            .entry(kw.clone())
            .or_default()
            .entry(ym.clone())
            .or_insert(0) += t.amount;

        if ym == current_ym {
            let entry = dup_counts
                .entry((kw.clone(), t.amount))
                .or_insert_with(|| (t.merchant.clone(), 0));
            entry.1 += 1;
        }
    }

    for (kw, month_map) in &by_merchant_month {
        let Some(&cur_amt) = month_map.get(&current_ym) else {
            continue;
        };
        let prior: Vec<i64> = month_map
            .iter()
            .filter(|(m, _)| *m < &current_ym)
            .rev()
            .take(3)
            .map(|(_, v)| *v)
            .collect();
        if prior.is_empty() {
            continue;
        }
        let avg: i64 = prior.iter().sum::<i64>() / (prior.len() as i64);
        if avg >= 1000 && cur_amt > avg {
            let pct = ((cur_amt - avg) * 100) / avg;
            if pct >= 20 {
                let label = display_name_map
                    .get(kw)
                    .cloned()
                    .unwrap_or_else(|| kw.clone());
                alerts.push(InsightAlert {
                    kind: "spike".to_string(),
                    severity: "warning".to_string(),
                    title: format!("{label} зардал өссөн"),
                    message: format!(
                        "Энэ сарын ({current_ym}) {label} төлбөр өмнөх {} сарын дунджаас +{pct}% өндөр гарлаа ({cur_amt}₮ vs дундаж {avg}₮)",
                        prior.len()
                    ),
                });
            }
        }
    }

    // 2. Duplicate Charge Detection in current_ym
    for ((kw, amount), (label, cnt)) in dup_counts {
        if cnt >= 2 && !kw.contains("кофе") {
            let low = label.to_lowercase();
            // Highlight SaaS / subscription / utility / recurring-like duplicates
            let is_sub_or_bill = state.recurring_items.iter().any(|r| {
                let r_kw = normalize_merchant_keyword(&r.name);
                !r_kw.is_empty() && (kw.contains(&r_kw) || r_kw.contains(&kw))
            }) || [
                "netflix",
                "chatgpt",
                "openai",
                "claude",
                "spotify",
                "mobbin",
                "юнивишн",
                "univision",
                "сөх",
                "цахилгаан",
                "дулаан",
                "интернет",
                "saas",
            ]
            .iter()
            .any(|k| low.contains(k));

            if is_sub_or_bill || amount >= 5000 {
                alerts.push(InsightAlert {
                    kind: "duplicate".to_string(),
                    severity: "error".to_string(),
                    title: "Давхар татагдсан сэжигтэй гүйлгээ".to_string(),
                    message: format!(
                        "«{label}» ({amount}₮) {current_ym} сард {cnt} удаа татагдлаа (Duplicate charge)"
                    ),
                });
            }
        }
    }

    // 3. 7-Day Cashflow Forecast
    let today_day: i64 = today_ymd
        .get(8..10)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(1)
        .clamp(1, 31);

    let mut upcoming_bills: Vec<UpcomingBillInfo> = Vec::new();
    let mut upcoming_total: i64 = 0;

    for b in &state.recurring_items {
        if b.paused || b.paid || b.kind == "income" {
            continue;
        }
        let in_window = if today_day + 7 <= 31 {
            b.day >= today_day && b.day <= today_day + 7
        } else {
            b.day >= today_day || b.day <= (today_day + 7 - 31)
        };
        if in_window {
            upcoming_total += b.amount;
            upcoming_bills.push(UpcomingBillInfo {
                name: b.name.clone(),
                amount: b.amount,
                day: b.day,
            });
        }
    }

    let living_balance = state
        .accounts
        .iter()
        .find(|a| a.id == "living")
        .map(|a| a.balance)
        .unwrap_or(0);
    let shortfall = (upcoming_total - living_balance).max(0);
    let message = if shortfall > 0 {
        format!(
            "Ирэх 7 хоногт нийт {upcoming_total}₮ тогтмол төлбөр татагдах төлөвтэй байна, Living дансны үлдэгдэл ({living_balance}₮) хүрэлцэхгүй тул {shortfall}₮ шилжүүлэг хийнэ үү"
        )
    } else if upcoming_total > 0 {
        format!(
            "Ирэх 7 хоногт {upcoming_total}₮ тогтмол төлбөр татагдана. Living дансны үлдэгдэл ({living_balance}₮) хүрэлцээтэй байна."
        )
    } else {
        format!(
            "Ирэх 7 хоногт төлөх тогтмол төлбөр алга. Living дансны үлдэгдэл: {living_balance}₮."
        )
    };

    Ok(InsightsResponse {
        alerts,
        cashflow_forecast: CashflowForecast {
            upcoming_total,
            living_balance,
            shortfall,
            upcoming_bills,
            message,
        },
    })
}
