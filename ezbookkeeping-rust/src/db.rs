use crate::models::{
    CreateTransactionReq, FamilyAccount, FamilyMember, FamilyState, FamilyTransaction,
    ReceiptLineItem, RecurringBill, SafetyCondition, SavingsGoal,
};
use rusqlite::{params, Connection, Result};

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
        ",
    )?;

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM members", [], |r| r.get(0))?;
    if count == 0 {
        seed_defaults(conn)?;
    }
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
