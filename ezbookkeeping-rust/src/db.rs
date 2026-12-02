//! Postgres data access. All money values are whole MNT.

use crate::models::{
    CashflowForecast, CategoryItem, CreateTransactionReq, FamilyAccount, FamilyMember, FamilyState,
    FamilyTransaction, InsightAlert, InsightsResponse, ProductCatalogEntry, ProductSummary,
    ReceiptLineItem, RecurringBill, SafetyCondition, SavingsGoal, UpcomingBillInfo,
};
use sqlx::postgres::{PgConnection, PgPool, PgPoolOptions, PgRow};
use sqlx::{Result, Row};
use std::collections::{BTreeMap, HashMap};

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// Opens a small pool (serverless-friendly) and applies pending migrations.
pub async fn connect(database_url: &str, run_migrations: bool) -> anyhow_like::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(database_url)
        .await
        .map_err(|e| anyhow_like::Error(format!("database connect failed: {e}")))?;
    if run_migrations {
        MIGRATOR
            .run(&pool)
            .await
            .map_err(|e| anyhow_like::Error(format!("migrations failed: {e}")))?;
    }
    Ok(pool)
}

pub mod anyhow_like {
    #[derive(Debug)]
    pub struct Error(pub String);
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(&self.0)
        }
    }
    impl std::error::Error for Error {}
    pub type Result<T> = std::result::Result<T, Error>;
}

fn now_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

// ---------------------------------------------------------------- users

#[derive(Debug, Clone)]
pub struct UserRecord {
    pub id: i64,
    pub username: String,
    pub nickname: String,
    pub email: String,
    pub password_hash: String,
    pub member_id: String,
    pub role: String,
    pub token_version: i64,
}

fn user_from_row(r: &PgRow) -> Result<UserRecord> {
    Ok(UserRecord {
        id: r.try_get("id")?,
        username: r.try_get("username")?,
        nickname: r.try_get("nickname")?,
        email: r.try_get("email")?,
        password_hash: r.try_get("password_hash")?,
        member_id: r.try_get("member_id")?,
        role: r.try_get("role")?,
        token_version: r.try_get("token_version")?,
    })
}

const USER_COLS: &str =
    "id, username, nickname, email, password_hash, member_id, role, token_version";

pub async fn find_user_by_login(pool: &PgPool, login: &str) -> Result<Option<UserRecord>> {
    let sql = format!(
        "SELECT {USER_COLS} FROM users WHERE lower(username) = lower($1) OR (email <> '' AND lower(email) = lower($1))"
    );
    let row = sqlx::query(&sql).bind(login.trim()).fetch_optional(pool).await?;
    row.as_ref().map(user_from_row).transpose()
}

pub async fn find_user_by_id(pool: &PgPool, id: i64) -> Result<Option<UserRecord>> {
    let sql = format!("SELECT {USER_COLS} FROM users WHERE id = $1");
    let row = sqlx::query(&sql).bind(id).fetch_optional(pool).await?;
    row.as_ref().map(user_from_row).transpose()
}

pub async fn update_user_password(pool: &PgPool, id: i64, password_hash: &str) -> Result<i64> {
    let row = sqlx::query(
        "UPDATE users SET password_hash = $1, token_version = token_version + 1 WHERE id = $2 RETURNING token_version",
    )
    .bind(password_hash)
    .bind(id)
    .fetch_one(pool)
    .await?;
    row.try_get(0)
}

pub async fn update_user_nickname(pool: &PgPool, id: i64, nickname: &str) -> Result<()> {
    sqlx::query("UPDATE users SET nickname = $1 WHERE id = $2")
        .bind(nickname)
        .bind(id)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE members SET name = $1 WHERE id = (SELECT member_id FROM users WHERE id = $2)")
        .bind(nickname)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Creates the member row (if missing) and the login for it, or resets the password if the user exists.
pub async fn upsert_user(
    pool: &PgPool,
    username: &str,
    nickname: &str,
    role: &str,
    password_hash: &str,
) -> Result<()> {
    let member_id = username.to_lowercase();
    let role_label = if role == "owner" { "Админ" } else { "Гишүүн" };
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO members (id, name, role, role_label, color) VALUES ($1, $2, $3, $4, 'primary')
         ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, role = EXCLUDED.role, role_label = EXCLUDED.role_label",
    )
    .bind(&member_id)
    .bind(nickname)
    .bind(role)
    .bind(role_label)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO users (username, nickname, password_hash, member_id, role) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (username) DO UPDATE SET nickname = EXCLUDED.nickname, password_hash = EXCLUDED.password_hash,
             role = EXCLUDED.role, token_version = users.token_version + 1",
    )
    .bind(&member_id)
    .bind(nickname)
    .bind(password_hash)
    .bind(&member_id)
    .bind(role)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

// ---------------------------------------------------------------- family state

fn tx_from_row(r: &PgRow) -> Result<FamilyTransaction> {
    let items_str: String = r.try_get("items_json")?;
    Ok(FamilyTransaction {
        id: r.try_get("id")?,
        date: r.try_get("date")?,
        member_id: r.try_get("member_id")?,
        tx_type: r.try_get("tx_type")?,
        amount: r.try_get("amount")?,
        merchant: r.try_get("merchant")?,
        category: r.try_get("category")?,
        account_id: r.try_get("account_id")?,
        source: r.try_get("source")?,
        reimbursable: r.try_get("reimbursable")?,
        ndsh: r.try_get("ndsh")?,
        items: serde_json::from_str::<Vec<ReceiptLineItem>>(&items_str).unwrap_or_default(),
    })
}

pub async fn list_accounts(pool: &PgPool) -> Result<Vec<FamilyAccount>> {
    sqlx::query(
        r#"SELECT id, name, cls, "desc", balance, visibility FROM accounts ORDER BY created_at ASC, id ASC"#,
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(|r| {
        Ok(FamilyAccount {
            id: r.try_get("id")?,
            name: r.try_get("name")?,
            cls: r.try_get("cls")?,
            desc: r.try_get("desc")?,
            balance: r.try_get("balance")?,
            visibility: r.try_get("visibility")?,
        })
    })
    .collect()
}

pub async fn insert_account(pool: &PgPool, name: &str, comment: &str, balance: i64) -> Result<String> {
    let id = now_millis().to_string();
    sqlx::query(
        r#"INSERT INTO accounts (id, name, cls, "desc", balance, visibility) VALUES ($1, $2, 'living', $3, $4, 'Shared')"#,
    )
    .bind(&id)
    .bind(name)
    .bind(comment)
    .bind(balance)
    .execute(pool)
    .await?;
    Ok(id)
}

pub async fn list_transactions(pool: &PgPool) -> Result<Vec<FamilyTransaction>> {
    sqlx::query(
        "SELECT id, date, member_id, tx_type, amount, merchant, category, account_id, source, reimbursable, ndsh, items_json
         FROM transactions ORDER BY id DESC",
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(tx_from_row)
    .collect()
}

pub async fn get_full_state(pool: &PgPool) -> Result<FamilyState> {
    let members = sqlx::query("SELECT id, name, role, role_label, color FROM members ORDER BY id")
        .fetch_all(pool)
        .await?
        .iter()
        .map(|r| {
            Ok(FamilyMember {
                id: r.try_get("id")?,
                name: r.try_get("name")?,
                role: r.try_get("role")?,
                role_label: r.try_get("role_label")?,
                color: r.try_get("color")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let accounts = list_accounts(pool).await?;

    let goals = sqlx::query("SELECT id, name, current, target, color, target_date FROM goals ORDER BY id")
        .fetch_all(pool)
        .await?
        .iter()
        .map(|r| {
            Ok(SavingsGoal {
                id: r.try_get("id")?,
                name: r.try_get("name")?,
                current: r.try_get("current")?,
                target: r.try_get("target")?,
                color: r.try_get("color")?,
                target_date: r.try_get("target_date")?,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    let transactions = list_transactions(pool).await?;

    let recurring_items = sqlx::query(
        "SELECT id, kind, name, amount, day, account_id, category, paid, paused FROM recurring_items ORDER BY day ASC",
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(|r| {
        Ok(RecurringBill {
            id: r.try_get("id")?,
            kind: r.try_get("kind")?,
            name: r.try_get("name")?,
            amount: r.try_get("amount")?,
            day: r.try_get("day")?,
            account_id: r.try_get("account_id")?,
            category: r.try_get("category")?,
            paid: r.try_get("paid")?,
            paused: r.try_get("paused")?,
        })
    })
    .collect::<Result<Vec<_>>>()?;

    let safety_conditions = sqlx::query("SELECT id, label, done FROM safety_conditions ORDER BY id ASC")
        .fetch_all(pool)
        .await?
        .iter()
        .map(|r| {
            Ok(SafetyCondition {
                id: r.try_get("id")?,
                label: r.try_get("label")?,
                done: r.try_get("done")?,
            })
        })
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

fn signed_delta(tx_type: &str, amount: i64) -> i64 {
    if tx_type == "income" {
        amount
    } else {
        -amount
    }
}

pub async fn insert_transaction(pool: &PgPool, req: &CreateTransactionReq) -> Result<i64> {
    let items_json = serde_json::to_string(&req.items).unwrap_or_else(|_| "[]".to_string());
    let mut tx = pool.begin().await?;
    let id: i64 = sqlx::query(
        "INSERT INTO transactions (date, member_id, tx_type, amount, merchant, category, account_id, source, reimbursable, ndsh, items_json)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING id",
    )
    .bind(&req.date)
    .bind(&req.member_id)
    .bind(&req.tx_type)
    .bind(req.amount)
    .bind(&req.merchant)
    .bind(&req.category)
    .bind(&req.account_id)
    .bind(&req.source)
    .bind(req.reimbursable)
    .bind(req.ndsh)
    .bind(items_json)
    .fetch_one(&mut *tx)
    .await?
    .try_get(0)?;
    sqlx::query("UPDATE accounts SET balance = balance + $1 WHERE id = $2")
        .bind(signed_delta(&req.tx_type, req.amount))
        .bind(&req.account_id)
        .execute(&mut *tx)
        .await?;
    if !req.items.is_empty() {
        record_catalog_items(&mut tx, &req.merchant, &req.date, &req.items).await?;
    }
    tx.commit().await?;
    Ok(id)
}

pub async fn transaction_exists(pool: &PgPool, date: &str, amount: i64, merchant: &str) -> Result<bool> {
    let n: i64 = sqlx::query("SELECT COUNT(*) FROM transactions WHERE date = $1 AND amount = $2 AND merchant = $3")
        .bind(date)
        .bind(amount)
        .bind(merchant)
        .fetch_one(pool)
        .await?
        .try_get(0)?;
    Ok(n > 0)
}

pub async fn delete_transaction(pool: &PgPool, id: i64) -> Result<bool> {
    let mut tx = pool.begin().await?;
    let old = sqlx::query("DELETE FROM transactions WHERE id = $1 RETURNING tx_type, amount, account_id")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(old) = old else {
        return Ok(false);
    };
    let tx_type: String = old.try_get(0)?;
    let amount: i64 = old.try_get(1)?;
    let account_id: String = old.try_get(2)?;
    sqlx::query("UPDATE accounts SET balance = balance - $1 WHERE id = $2")
        .bind(signed_delta(&tx_type, amount))
        .bind(account_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn deposit_goal(pool: &PgPool, goal_id: i64, amount: i64) -> Result<()> {
    sqlx::query("UPDATE goals SET current = current + $1 WHERE id = $2")
        .bind(amount)
        .bind(goal_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_member(pool: &PgPool, name: &str, role: &str) -> Result<String> {
    let id = format!("m_{}", now_millis());
    let role_label = if role == "member" {
        "Гишүүн"
    } else {
        "Хязгаарлагдмал"
    };
    sqlx::query("INSERT INTO members (id, name, role, role_label, color) VALUES ($1, $2, $3, $4, 'info')")
        .bind(&id)
        .bind(name)
        .bind(role)
        .bind(role_label)
        .execute(pool)
        .await?;
    Ok(id)
}

// ---------------------------------------------------------------- categories

const CAT_COLS: &str =
    "id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible";

fn cat_from_row(r: &PgRow) -> Result<CategoryItem> {
    Ok(CategoryItem {
        id: r.try_get("id")?,
        parent_id: r.try_get("parent_id")?,
        name: r.try_get("name")?,
        cat_type: r.try_get("cat_type")?,
        icon: r.try_get("icon")?,
        icon_type: r.try_get("icon_type")?,
        color: r.try_get("color")?,
        comment: r.try_get("comment")?,
        display_order: r.try_get("display_order")?,
        visible: r.try_get("visible")?,
    })
}

pub async fn list_categories(pool: &PgPool) -> Result<Vec<CategoryItem>> {
    let sql = format!(
        "SELECT {CAT_COLS} FROM categories ORDER BY cat_type ASC, display_order ASC, CAST(id AS BIGINT) ASC"
    );
    sqlx::query(&sql).fetch_all(pool).await?.iter().map(cat_from_row).collect()
}

pub async fn insert_category(
    pool: &PgPool,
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
    let mut tx = pool.begin().await?;
    let max_id: i64 = sqlx::query("SELECT COALESCE(MAX(CAST(id AS BIGINT)), 1000) FROM categories")
        .fetch_one(&mut *tx)
        .await?
        .try_get(0)?;
    let next_id = (max_id.max(1000) + 1).to_string();
    let max_order: i64 = sqlx::query(
        "SELECT COALESCE(MAX(display_order), 0) FROM categories WHERE cat_type = $1 AND parent_id = $2",
    )
    .bind(cat_type)
    .bind(&resolved_parent)
    .fetch_one(&mut *tx)
    .await?
    .try_get(0)?;
    let order = max_order + 1;
    let icon_val = if icon.is_empty() { "1" } else { icon };
    let color_val = if color.is_empty() { "ff9800" } else { color };

    sqlx::query(
        "INSERT INTO categories (id, parent_id, name, cat_type, icon, icon_type, color, comment, display_order, visible)
         VALUES ($1, $2, $3, $4, $5, 1, $6, $7, $8, TRUE)",
    )
    .bind(&next_id)
    .bind(&resolved_parent)
    .bind(name)
    .bind(cat_type)
    .bind(icon_val)
    .bind(color_val)
    .bind(comment)
    .bind(order)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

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

pub async fn update_category(
    pool: &PgPool,
    id: &str,
    name: &str,
    icon: &str,
    color: &str,
    comment: &str,
    visible: bool,
) -> Result<Option<CategoryItem>> {
    let mut tx = pool.begin().await?;
    let old_name: Option<String> = sqlx::query("SELECT name FROM categories WHERE id = $1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .map(|r| r.try_get(0))
        .transpose()?;
    let Some(old_name) = old_name else {
        return Ok(None);
    };

    sqlx::query("UPDATE categories SET name = $1, icon = $2, color = $3, comment = $4, visible = $5 WHERE id = $6")
        .bind(name)
        .bind(icon)
        .bind(color)
        .bind(comment)
        .bind(visible)
        .bind(id)
        .execute(&mut *tx)
        .await?;

    if old_name != name {
        sqlx::query("UPDATE transactions SET category = $1 WHERE category = $2")
            .bind(name)
            .bind(&old_name)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE merchant_rules SET category_name = $1 WHERE category_name = $2")
            .bind(name)
            .bind(&old_name)
            .execute(&mut *tx)
            .await?;
    }

    let sql = format!("SELECT {CAT_COLS} FROM categories WHERE id = $1");
    let item = cat_from_row(&sqlx::query(&sql).bind(id).fetch_one(&mut *tx).await?)?;
    tx.commit().await?;
    Ok(Some(item))
}

pub async fn delete_category(pool: &PgPool, id: &str) -> Result<bool> {
    let res = sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected() > 0)
}

/// Category name for an id, from an already-loaded list (avoids a query per row).
pub fn category_name_by_id(cats: &[CategoryItem], cat_id: &str) -> String {
    cats.iter()
        .find(|c| c.id == cat_id)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "Хүнс".to_string())
}

/// Category id for a name, preferring sub-categories, from an already-loaded list.
pub fn category_id_by_name(cats: &[CategoryItem], name: &str, tx_type: &str) -> String {
    if let Some(c) = cats
        .iter()
        .filter(|c| c.name == name)
        .min_by_key(|c| if c.parent_id == "0" { 1 } else { 0 })
    {
        return c.id.clone();
    }
    if tx_type == "income" {
        "101".to_string()
    } else {
        "201".to_string()
    }
}

pub async fn update_transaction(pool: &PgPool, id: i64, req: &CreateTransactionReq) -> Result<bool> {
    let mut tx = pool.begin().await?;
    let old = sqlx::query("SELECT tx_type, amount, account_id FROM transactions WHERE id = $1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(old) = old else {
        return Ok(false);
    };
    let old_type: String = old.try_get(0)?;
    let old_amount: i64 = old.try_get(1)?;
    let old_acc: String = old.try_get(2)?;

    sqlx::query("UPDATE accounts SET balance = balance - $1 WHERE id = $2")
        .bind(signed_delta(&old_type, old_amount))
        .bind(&old_acc)
        .execute(&mut *tx)
        .await?;

    let items_json = serde_json::to_string(&req.items).unwrap_or_else(|_| "[]".to_string());
    sqlx::query(
        "UPDATE transactions
         SET date = $1, member_id = $2, tx_type = $3, amount = $4, merchant = $5, category = $6, account_id = $7,
             source = $8, reimbursable = $9, ndsh = $10, items_json = $11
         WHERE id = $12",
    )
    .bind(&req.date)
    .bind(&req.member_id)
    .bind(&req.tx_type)
    .bind(req.amount)
    .bind(&req.merchant)
    .bind(&req.category)
    .bind(&req.account_id)
    .bind(&req.source)
    .bind(req.reimbursable)
    .bind(req.ndsh)
    .bind(items_json)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE accounts SET balance = balance + $1 WHERE id = $2")
        .bind(signed_delta(&req.tx_type, req.amount))
        .bind(&req.account_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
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

async fn merchant_rows(pool: &PgPool) -> Result<Vec<(i64, String, String)>> {
    sqlx::query("SELECT id, merchant, category FROM transactions")
        .fetch_all(pool)
        .await?
        .iter()
        .map(|r| Ok((r.try_get(0)?, r.try_get(1)?, r.try_get(2)?)))
        .collect()
}

pub async fn find_similar_transactions(
    pool: &PgPool,
    merchant: &str,
    target_category: &str,
    exclude_id: Option<i64>,
) -> Result<(String, Vec<i64>, String)> {
    let keyword = normalize_merchant_keyword(merchant);
    if keyword.chars().count() < 3 {
        return Ok((keyword, Vec::new(), String::new()));
    }

    let mut ids = Vec::new();
    let mut sample = String::new();
    for (id, m, cat) in merchant_rows(pool).await? {
        if Some(id) == exclude_id || cat == target_category {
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

pub async fn merge_similar_transactions_category(
    pool: &PgPool,
    merchant: &str,
    target_category: &str,
    tx_type: &str,
) -> Result<(String, usize)> {
    let keyword = normalize_merchant_keyword(merchant);
    if keyword.chars().count() < 3 {
        return Ok((keyword, 0));
    }

    let ids: Vec<i64> = merchant_rows(pool)
        .await?
        .into_iter()
        .filter(|(_, m, cat)| cat != target_category && merchant_matches_keyword(m, &keyword))
        .map(|(id, _, _)| id)
        .collect();

    let mut tx = pool.begin().await?;
    if !ids.is_empty() {
        sqlx::query("UPDATE transactions SET category = $1 WHERE id = ANY($2)")
            .bind(target_category)
            .bind(&ids)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query(
        "INSERT INTO merchant_rules (keyword, category_name, tx_type) VALUES ($1, $2, $3)
         ON CONFLICT (keyword) DO UPDATE SET category_name = EXCLUDED.category_name, tx_type = EXCLUDED.tx_type",
    )
    .bind(&keyword)
    .bind(target_category)
    .bind(tx_type)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok((keyword, ids.len()))
}

/// All learned merchant → category rules, loaded once per request.
pub async fn list_merchant_rules(pool: &PgPool) -> Result<Vec<(String, String, String)>> {
    sqlx::query("SELECT keyword, category_name, tx_type FROM merchant_rules")
        .fetch_all(pool)
        .await?
        .iter()
        .map(|r| Ok((r.try_get(0)?, r.try_get(1)?, r.try_get(2)?)))
        .collect()
}

pub fn lookup_merchant_rule(
    rules: &[(String, String, String)],
    merchant: &str,
) -> Option<(String, String)> {
    rules
        .iter()
        .find(|(kw, _, _)| merchant_matches_keyword(merchant, kw))
        .map(|(_, cat, t)| (cat.clone(), t.clone()))
}

pub async fn get_qpay_merge(pool: &PgPool) -> bool {
    sqlx::query("SELECT value FROM app_settings WHERE key = 'qpay_merge'")
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .and_then(|r| r.try_get::<String, _>(0).ok())
        .map(|v| v == "1" || v == "true")
        .unwrap_or(false)
}

pub async fn set_qpay_merge(pool: &PgPool, merge: bool) -> Result<()> {
    sqlx::query(
        "INSERT INTO app_settings (key, value) VALUES ('qpay_merge', $1)
         ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
    )
    .bind(if merge { "1" } else { "0" })
    .execute(pool)
    .await?;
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

pub async fn record_catalog_items(
    conn: &mut PgConnection,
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
        sqlx::query(
            "INSERT INTO product_catalog (item_name, normalized_name, category, store_name, price, qty, purchased_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(name)
        .bind(normalize_product_name(name))
        .bind(&it.category)
        .bind(store)
        .bind(it.price)
        .bind(it.qty.max(1))
        .bind(purchased_at)
        .execute(&mut *conn)
        .await?;
        inserted += 1;
    }
    Ok(inserted)
}

pub async fn query_product_catalog(
    pool: &PgPool,
    q: &str,
    store_filter: &str,
) -> Result<(Vec<ProductCatalogEntry>, Vec<ProductSummary>)> {
    let q_low = q.trim().to_lowercase();
    let store_low = store_filter.trim().to_lowercase();
    let all_rows = sqlx::query(
        "SELECT id, item_name, normalized_name, category, store_name, price, qty, purchased_at
         FROM product_catalog ORDER BY purchased_at DESC, id DESC",
    )
    .fetch_all(pool)
    .await?
    .iter()
    .map(|r| {
        Ok(ProductCatalogEntry {
            id: r.try_get("id")?,
            item_name: r.try_get("item_name")?,
            normalized_name: r.try_get("normalized_name")?,
            category: r.try_get("category")?,
            store_name: r.try_get("store_name")?,
            price: r.try_get("price")?,
            qty: r.try_get("qty")?,
            purchased_at: r.try_get("purchased_at")?,
        })
    })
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

pub async fn analyze_insights(pool: &PgPool, today_ymd: &str) -> Result<InsightsResponse> {
    let state = get_full_state(pool).await?;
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
