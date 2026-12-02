pub mod db;
pub mod models;

use axum::{
    extract::{Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use models::{CreateMemberReq, CreateTransactionReq, DepositGoalReq};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub ocr_url: String,
    pub client: reqwest::Client,
}

async fn server_settings_js() -> impl IntoResponse {
    let body =
        "window.EZBOOKKEEPING_SERVER_SETTINGS={a:1,r:1,t:1,p:1,s:1,e:1,i:1,llmtr:1,llmir:1};";
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        body,
    )
}

// --- Core ezBookkeeping v1 Pure Rust Endpoints ---

async fn v1_authorize() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "token": "rust-local-session-token",
            "need2FA": false,
            "user": {
                "username": "baysaa",
                "nickname": "Байсаа",
                "email": "baysaa@family.local",
                "defaultAccountId": "1",
                "defaultCurrency": "MNT",
                "firstDayOfWeek": 1,
                "fiscalYearStart": 101,
                "language": "mn"
            }
        }
    }))
}

async fn v1_register() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "token": "rust-local-session-token",
            "needVerifyEmail": false
        }
    }))
}

async fn v1_logout() -> impl IntoResponse {
    Json(json!({ "success": true, "result": true }))
}

async fn v1_profile() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "username": "baysaa",
            "nickname": "Байсаа",
            "email": "baysaa@family.local",
            "defaultAccountId": "1",
            "defaultCurrency": "MNT",
            "firstDayOfWeek": 1,
            "fiscalYearStart": 101,
            "language": "en"
        }
    }))
}

async fn v1_accounts_list(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let list = match db::get_full_state(&conn) {
        Ok(s) => s
            .accounts
            .into_iter()
            .enumerate()
            .map(|(i, a)| {
                let id_str = (i + 1).to_string();
                json!({
                    "id": id_str,
                    "name": a.name,
                    "parentId": "0",
                    "category": 1,
                    "type": 1,
                    "icon": "1",
                    "color": "2196f3",
                    "currency": "MNT",
                    "balance": a.balance * 100,
                    "comment": a.desc,
                    "displayOrder": i + 1,
                    "visible": true,
                    "subAccounts": []
                })
            })
            .collect::<Vec<_>>(),
        Err(_) => vec![],
    };
    Json(json!({ "success": true, "result": list })).into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct V1AccountAddReq {
    name: String,
    #[serde(default)]
    balance: i64,
    #[serde(default)]
    comment: String,
}

async fn v1_accounts_add(
    State(state): State<AppState>,
    Json(req): Json<V1AccountAddReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let id = format!(
        "acc_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    let _ = conn.execute(
        "INSERT INTO accounts (id, name, cls, desc, balance, visibility) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![id, req.name, "living", req.comment, req.balance / 100, "Shared"],
    );
    Json(json!({
        "success": true,
        "result": {
            "id": id,
            "name": req.name,
            "parentId": "0",
            "category": 1,
            "type": 1,
            "icon": "1",
            "color": "2196f3",
            "currency": "MNT",
            "balance": req.balance,
            "comment": req.comment,
            "displayOrder": 99,
            "visible": true,
            "subAccounts": []
        }
    }))
    .into_response()
}

fn cat_to_json(c: &models::CategoryItem, subs: Vec<Value>) -> Value {
    let mut obj = json!({
        "id": c.id,
        "name": c.name,
        "parentId": c.parent_id,
        "type": c.cat_type,
        "icon": c.icon,
        "iconType": c.icon_type,
        "color": c.color,
        "comment": c.comment,
        "displayOrder": c.display_order,
        "visible": c.visible,
        "hidden": !c.visible
    });
    if c.parent_id == "0" {
        obj.as_object_mut()
            .unwrap()
            .insert("subCategories".to_string(), Value::Array(subs));
    }
    obj
}

async fn v1_categories_list(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let all = db::list_categories(&conn).unwrap_or_default();
    let mut grouped = serde_json::Map::new();
    for cat_type in [1_i64, 2, 3] {
        let parents: Vec<&models::CategoryItem> = all
            .iter()
            .filter(|c| c.cat_type == cat_type && c.parent_id == "0")
            .collect();
        let arr: Vec<Value> = parents
            .into_iter()
            .map(|p| {
                let subs: Vec<Value> = all
                    .iter()
                    .filter(|c| c.cat_type == cat_type && c.parent_id == p.id)
                    .map(|s| cat_to_json(s, vec![]))
                    .collect();
                cat_to_json(p, subs)
            })
            .collect();
        grouped.insert(cat_type.to_string(), Value::Array(arr));
    }
    Json(json!({
        "success": true,
        "result": Value::Object(grouped)
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct V1CategoryAddReq {
    #[serde(rename = "type")]
    cat_type: i64,
    #[serde(default)]
    parent_id: String,
    name: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    comment: String,
}

async fn v1_categories_add(
    State(state): State<AppState>,
    Json(req): Json<V1CategoryAddReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::insert_category(
        &conn,
        req.cat_type,
        &req.parent_id,
        req.name.trim(),
        &req.icon,
        &req.color,
        &req.comment,
    ) {
        Ok(cat) => {
            Json(json!({ "success": true, "result": cat_to_json(&cat, vec![]) })).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "errorMessage": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct V1CategoryModifyReq {
    id: String,
    name: String,
    #[serde(default)]
    icon: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    comment: String,
    #[serde(default)]
    hidden: bool,
}

async fn v1_categories_modify(
    State(state): State<AppState>,
    Json(req): Json<V1CategoryModifyReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::update_category(
        &conn,
        &req.id,
        req.name.trim(),
        &req.icon,
        &req.color,
        &req.comment,
        !req.hidden,
    ) {
        Ok(Some(cat)) => {
            Json(json!({ "success": true, "result": cat_to_json(&cat, vec![]) })).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "errorMessage": "Category not found" })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "errorMessage": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct V1CategoryDeleteReq {
    id: String,
}

async fn v1_categories_delete(
    State(state): State<AppState>,
    Json(req): Json<V1CategoryDeleteReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::delete_category(&conn, &req.id) {
        Ok(ok) => Json(json!({ "success": true, "result": ok })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "errorMessage": e.to_string() })),
        )
            .into_response(),
    }
}

async fn v1_tags_list() -> impl IntoResponse {
    Json(json!({ "success": true, "result": [] }))
}

async fn v1_tag_groups_list() -> impl IntoResponse {
    Json(json!({ "success": true, "result": [] }))
}

async fn v1_templates_list() -> impl IntoResponse {
    Json(json!({ "success": true, "result": [] }))
}

fn account_id_from_v1(v1_id: &str) -> &'static str {
    match v1_id {
        "2" | "vault" => "vault",
        "3" | "studio" => "studio",
        "4" | "growth" => "growth",
        _ => "living",
    }
}

fn v1_id_from_account(acc_id: &str) -> &'static str {
    match acc_id {
        "vault" => "2",
        "studio" => "3",
        "growth" => "4",
        _ => "1",
    }
}

fn tx_unix_ts(t: &models::FamilyTransaction) -> i64 {
    let parts: Vec<&str> = t.date.split(' ').collect();
    let d_part = parts.first().copied().unwrap_or("2026-12-01");
    let t_part = parts.get(1).copied().unwrap_or("12:00");
    parse_ymd_hm_to_unix(d_part, t_part)
}

fn tx_ymd(t: &models::FamilyTransaction) -> &str {
    t.date.split(' ').next().unwrap_or("2026-12-01")
}

fn month_unix_bounds(year: i64, month: i64) -> (i64, i64) {
    let start_str = format!("{year:04}-{month:02}-01");
    let (next_y, next_m) = if month >= 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let end_str = format!("{next_y:04}-{next_m:02}-01");
    (
        parse_ymd_hm_to_unix(&start_str, "00:00"),
        parse_ymd_hm_to_unix(&end_str, "00:00") - 1,
    )
}

fn tx_to_v1_json(conn: &rusqlite::Connection, t: &models::FamilyTransaction) -> Value {
    let v1_type = if t.tx_type == "income" { 2 } else { 3 };
    let cat_id = db::category_id_by_name_db(conn, &t.category, &t.tx_type);
    let acc_id = v1_id_from_account(&t.account_id);
    let unix_ts = tx_unix_ts(t);
    json!({
        "id": t.id.to_string(),
        "timeSequenceId": (unix_ts * 1000 + (t.id % 1000)).to_string(),
        "type": v1_type,
        "categoryId": cat_id,
        "time": unix_ts,
        "utcOffset": 480,
        "sourceAccountId": acc_id,
        "destinationAccountId": "0",
        "sourceAmount": t.amount * 100,
        "destinationAmount": 0,
        "hideAmount": false,
        "tagIds": [],
        "comment": if t.merchant.is_empty() { t.category.clone() } else { t.merchant.clone() },
        "editable": true
    })
}

#[derive(Debug, Default, Deserialize)]
struct TxListQuery {
    #[serde(default)]
    min_time: i64,
    #[serde(default)]
    max_time: i64,
    #[serde(default)]
    start_time: i64,
    #[serde(default)]
    end_time: i64,
    #[serde(default)]
    year: i64,
    #[serde(default)]
    month: i64,
    #[serde(default, rename = "type")]
    tx_type: i32,
    #[serde(default)]
    category_ids: String,
    #[serde(default)]
    account_ids: String,
    #[serde(default)]
    keyword: String,
    #[serde(default)]
    count: usize,
    #[serde(default)]
    page: usize,
}

async fn v1_transactions_list(
    State(state): State<AppState>,
    Query(q): Query<TxListQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let merge_qpay = db::get_qpay_merge(&conn);
    let (min_bound, max_bound) = if q.year > 0 && q.month > 0 {
        month_unix_bounds(q.year, q.month)
    } else {
        // The web UI sends millisecond timestamps; stored transactions use seconds.
        let to_secs = |v: i64| if v > 100_000_000_000 { v / 1000 } else { v };
        let lo = to_secs(q.min_time).max(to_secs(q.start_time));
        let hi = if q.max_time > 0 {
            to_secs(q.max_time)
        } else {
            to_secs(q.end_time)
        };
        (lo, hi)
    };
    let cat_filter: Vec<&str> = q
        .category_ids
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "0")
        .collect();
    let acc_filter: Vec<&str> = q
        .account_ids
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "0")
        .collect();
    let kw_low = q.keyword.trim().to_lowercase();

    let (items, total_count) = match db::get_full_state(&conn) {
        Ok(s) => {
            let txs = if merge_qpay {
                db::merge_qpay_transactions(s.transactions)
            } else {
                s.transactions
            };
            let filtered: Vec<Value> = txs
                .iter()
                .filter(|t| {
                    let ts = tx_unix_ts(t);
                    if min_bound > 0 && ts < min_bound {
                        return false;
                    }
                    if max_bound > 0 && ts > max_bound {
                        return false;
                    }
                    if q.tx_type > 0 {
                        let v1_t = if t.tx_type == "income" { 2 } else { 3 };
                        if v1_t != q.tx_type {
                            return false;
                        }
                    }
                    if !cat_filter.is_empty() {
                        let cid = db::category_id_by_name_db(&conn, &t.category, &t.tx_type);
                        if !cat_filter.contains(&cid.as_str()) {
                            return false;
                        }
                    }
                    if !acc_filter.is_empty() {
                        let aid = v1_id_from_account(&t.account_id);
                        if !acc_filter.contains(&aid) {
                            return false;
                        }
                    }
                    !(!kw_low.is_empty()
                        && !t.merchant.to_lowercase().contains(&kw_low)
                        && !t.category.to_lowercase().contains(&kw_low))
                })
                .map(|t| tx_to_v1_json(&conn, t))
                .collect();

            let total = filtered.len();
            let paged = if q.count > 0 && q.page > 0 {
                let start = (q.page - 1).saturating_mul(q.count);
                if start >= total {
                    Vec::new()
                } else {
                    let end = (start + q.count).min(total);
                    filtered[start..end].to_vec()
                }
            } else {
                filtered
            };
            (paged, total)
        }
        Err(_) => (vec![], 0),
    };
    Json(json!({
        "success": true,
        "result": {
            "items": items,
            "nextTimeSequenceId": "0",
            "totalCount": total_count
        }
    }))
    .into_response()
}

async fn v1_transactions_list_all(
    State(state): State<AppState>,
    Query(q): Query<TxListQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let merge_qpay = db::get_qpay_merge(&conn);
    let items = match db::get_full_state(&conn) {
        Ok(s) => {
            let txs = if merge_qpay {
                db::merge_qpay_transactions(s.transactions)
            } else {
                s.transactions
            };
            txs.iter()
                .filter(|t| {
                    let ts = tx_unix_ts(t);
                    (q.start_time == 0 || ts >= q.start_time)
                        && (q.end_time == 0 || ts <= q.end_time)
                })
                .map(|t| tx_to_v1_json(&conn, t))
                .collect::<Vec<_>>()
        }
        Err(_) => vec![],
    };
    Json(json!({ "success": true, "result": items })).into_response()
}

#[derive(Debug, Deserialize)]
struct GetTxQuery {
    id: String,
}

async fn v1_transactions_get(
    State(state): State<AppState>,
    Query(q): Query<GetTxQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let target_id: i64 = q.id.parse().unwrap_or(0);
    if let Ok(s) = db::get_full_state(&conn) {
        if let Some(tx) = s.transactions.iter().find(|t| t.id == target_id) {
            return Json(json!({ "success": true, "result": tx_to_v1_json(&conn, tx) }))
                .into_response();
        }
    }
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "success": false, "errorMessage": "Transaction not found" })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct V1TransactionCreateReq {
    #[serde(default)]
    id: String,
    #[serde(rename = "type")]
    tx_type: i32,
    #[serde(default)]
    category_id: String,
    #[serde(default)]
    time: i64,
    #[serde(default)]
    source_account_id: String,
    #[serde(default)]
    source_amount: i64,
    #[serde(default)]
    comment: String,
}

fn unix_to_ymd_hm(unix_ts: i64) -> String {
    if unix_ts <= 0 {
        return "2026-12-01 12:00".to_string();
    }
    let local = unix_ts + 8 * 3600;
    let days = local.div_euclid(86400);
    let secs = local.rem_euclid(86400);
    let hh = secs / 3600;
    let mm = (secs % 3600) / 60;
    // Howard Hinnant civil_from_days
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y_final = y + i64::from(m <= 2);
    format!("{y_final:04}-{m:02}-{d:02} {hh:02}:{mm:02}")
}

async fn v1_transactions_add(
    State(state): State<AppState>,
    Json(req): Json<V1TransactionCreateReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };

    let tx_type_str = if req.tx_type == 2 {
        "income".to_string()
    } else {
        "expense".to_string()
    };
    let amount = (req.source_amount / 100).max(0);
    let category = db::category_name_by_id_db(&conn, &req.category_id);
    let account_id = account_id_from_v1(&req.source_account_id).to_string();
    let merchant = if req.comment.trim().is_empty() {
        category.clone()
    } else {
        req.comment.trim().to_string()
    };

    let create_req = CreateTransactionReq {
        date: unix_to_ymd_hm(req.time),
        member_id: "baysaa".to_string(),
        tx_type: tx_type_str.clone(),
        amount,
        merchant: merchant.clone(),
        category: category.clone(),
        account_id: account_id.clone(),
        source: "ezBookkeeping".to_string(),
        reimbursable: false,
        ndsh: category == "Үндсэн цалин",
        items: vec![],
    };

    match db::insert_transaction(&conn, &create_req) {
        Ok(id) => {
            let tx = models::FamilyTransaction {
                id,
                date: create_req.date,
                member_id: create_req.member_id,
                tx_type: tx_type_str,
                amount,
                merchant,
                category,
                account_id,
                source: "ezBookkeeping".to_string(),
                reimbursable: false,
                ndsh: false,
                items: vec![],
            };
            Json(json!({ "success": true, "result": tx_to_v1_json(&conn, &tx) })).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "errorMessage": e.to_string() })),
        )
            .into_response(),
    }
}

async fn v1_transactions_modify(
    State(state): State<AppState>,
    Json(req): Json<V1TransactionCreateReq>,
) -> impl IntoResponse {
    let tx_id: i64 = match req.id.parse() {
        Ok(v) if v > 0 => v,
        _ => {
            return v1_transactions_add(State(state), Json(req))
                .await
                .into_response()
        }
    };
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let tx_type_str = if req.tx_type == 2 {
        "income".to_string()
    } else {
        "expense".to_string()
    };
    let amount = (req.source_amount / 100).max(0);
    let category = db::category_name_by_id_db(&conn, &req.category_id);
    let account_id = account_id_from_v1(&req.source_account_id).to_string();
    let merchant = if req.comment.trim().is_empty() {
        category.clone()
    } else {
        req.comment.trim().to_string()
    };
    let update_req = CreateTransactionReq {
        date: unix_to_ymd_hm(req.time),
        member_id: "baysaa".to_string(),
        tx_type: tx_type_str.clone(),
        amount,
        merchant: merchant.clone(),
        category: category.clone(),
        account_id: account_id.clone(),
        source: "ezBookkeeping".to_string(),
        reimbursable: false,
        ndsh: category == "Үндсэн цалин",
        items: vec![],
    };
    match db::update_transaction(&conn, tx_id, &update_req) {
        Ok(true) => {
            let tx = models::FamilyTransaction {
                id: tx_id,
                date: update_req.date,
                member_id: update_req.member_id,
                tx_type: tx_type_str,
                amount,
                merchant,
                category,
                account_id,
                source: "ezBookkeeping".to_string(),
                reimbursable: false,
                ndsh: false,
                items: vec![],
            };
            Json(json!({ "success": true, "result": tx_to_v1_json(&conn, &tx) })).into_response()
        }
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "errorMessage": "Transaction not found" })),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "errorMessage": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct V1TransactionDeleteReq {
    id: String,
}

async fn v1_transactions_delete(
    State(state): State<AppState>,
    Json(req): Json<V1TransactionDeleteReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let target_id: i64 = req.id.parse().unwrap_or(0);
    let _ = conn.execute(
        "DELETE FROM transactions WHERE id = ?1",
        rusqlite::params![target_id],
    );
    Json(json!({ "success": true, "result": true })).into_response()
}

#[derive(Debug, Default, Deserialize)]
struct AmountsQuery {
    #[serde(default)]
    query: String,
    #[serde(default)]
    exclude_account_ids: String,
    #[serde(default)]
    exclude_category_ids: String,
}

async fn v1_amounts(
    State(state): State<AppState>,
    Query(q): Query<AmountsQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let excl_accs: Vec<&str> = q
        .exclude_account_ids
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let excl_cats: Vec<&str> = q
        .exclude_category_ids
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    let txs = db::get_full_state(&conn)
        .map(|s| s.transactions)
        .unwrap_or_default();
    let mut result_map = serde_json::Map::new();

    for entry in q.query.split('|').filter(|s| !s.is_empty()) {
        let parts: Vec<&str> = entry.rsplitn(3, '_').collect();
        if parts.len() != 3 {
            continue;
        }
        let end_ts: i64 = parts[0].parse().unwrap_or(0);
        let start_ts: i64 = parts[1].parse().unwrap_or(0);
        let key = parts[2];

        let mut inc_cents: i64 = 0;
        let mut exp_cents: i64 = 0;
        for t in &txs {
            let aid = v1_id_from_account(&t.account_id);
            if excl_accs.contains(&aid) {
                continue;
            }
            let cid = db::category_id_by_name_db(&conn, &t.category, &t.tx_type);
            if excl_cats.contains(&cid.as_str()) {
                continue;
            }
            let ts = tx_unix_ts(t);
            if (start_ts == 0 || ts >= start_ts) && (end_ts == 0 || ts <= end_ts) {
                if t.tx_type == "income" {
                    inc_cents += t.amount * 100;
                } else {
                    exp_cents += t.amount * 100;
                }
            }
        }

        result_map.insert(
            key.to_string(),
            json!({
                "startTime": start_ts,
                "endTime": end_ts,
                "amounts": [
                    {
                        "currency": "MNT",
                        "incomeAmount": inc_cents,
                        "expenseAmount": exp_cents
                    }
                ]
            }),
        );
    }

    Json(json!({ "success": true, "result": Value::Object(result_map) })).into_response()
}

#[derive(Debug, Default, Deserialize)]
struct DailyAmountsQuery {
    #[serde(default)]
    start_time: i64,
    #[serde(default)]
    end_time: i64,
    #[serde(default)]
    exclude_account_ids: String,
    #[serde(default)]
    exclude_category_ids: String,
}

async fn v1_amounts_daily(
    State(state): State<AppState>,
    Query(q): Query<DailyAmountsQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let excl_accs: Vec<&str> = q
        .exclude_account_ids
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let excl_cats: Vec<&str> = q
        .exclude_category_ids
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    let txs = db::get_full_state(&conn)
        .map(|s| s.transactions)
        .unwrap_or_default();
    let mut by_day: std::collections::BTreeMap<String, (i64, i64)> =
        std::collections::BTreeMap::new();

    for t in &txs {
        let aid = v1_id_from_account(&t.account_id);
        if excl_accs.contains(&aid) {
            continue;
        }
        let cid = db::category_id_by_name_db(&conn, &t.category, &t.tx_type);
        if excl_cats.contains(&cid.as_str()) {
            continue;
        }
        let ts = tx_unix_ts(t);
        if (q.start_time == 0 || ts >= q.start_time) && (q.end_time == 0 || ts <= q.end_time) {
            let ymd = tx_ymd(t).to_string();
            let entry = by_day.entry(ymd).or_insert((0, 0));
            if t.tx_type == "income" {
                entry.0 += t.amount * 100;
            } else {
                entry.1 += t.amount * 100;
            }
        }
    }

    let items: Vec<Value> = by_day
        .into_iter()
        .map(|(date, (inc, exp))| {
            json!({
                "date": date,
                "amounts": [{
                    "currency": "MNT",
                    "incomeAmount": inc,
                    "expenseAmount": exp
                }]
            })
        })
        .collect();

    Json(json!({ "success": true, "result": items })).into_response()
}

async fn v1_exchange_rates() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "baseCurrency": "MNT",
            "exchangeRates": [
                { "currency": "USD", "rate": "0.00029" },
                { "currency": "MNT", "rate": "1" }
            ]
        }
    }))
}

async fn v1_version() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "version": "2.3.0-rust",
            "commitHash": "rust-axum-sqlite"
        }
    }))
}

#[derive(Debug, Deserialize)]
struct RecognizeTextReq {
    text: String,
}

fn detect_category_id_from_text(lower: &str, is_income: bool) -> &'static str {
    if is_income {
        if lower.contains("beautytech") || lower.contains("sanaa") || lower.contains("гэрээ") {
            return "102";
        }
        return "101";
    }
    if lower.contains("монос") || lower.contains("эм") || lower.contains("витамин") {
        "203"
    } else if lower.contains("живх") || lower.contains("хүүхэд") || lower.contains("оо")
    {
        "202"
    } else if lower.contains("петровис")
        || lower.contains("шатахуун")
        || lower.contains("бензин")
        || lower.contains("такси")
    {
        "205"
    } else if lower.contains("байр")
        || lower.contains("сөх")
        || lower.contains("тог")
        || lower.contains("ус")
        || lower.contains("дулаан")
        || lower.contains("интернет")
    {
        "204"
    } else if lower.contains("claude") || lower.contains("vercel") || lower.contains("ai") {
        "206"
    } else {
        "201"
    }
}

async fn v1_recognize_text(Json(req): Json<RecognizeTextReq>) -> impl IntoResponse {
    let raw = req.text.trim();
    let lower = raw.to_lowercase();
    let is_income = raw.contains('+')
        || lower.contains("орлого")
        || lower.contains("цалин")
        || lower.contains("шилжүүлэн авсан");

    let cleaned = raw.replace(',', "");
    let mut amount: i64 = 0;
    let mut digits = String::new();
    for ch in cleaned.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !digits.is_empty() {
            if let Ok(v) = digits.parse::<i64>() {
                if (100..=100_000_000).contains(&v) {
                    amount = v;
                    break;
                }
            }
            digits.clear();
        }
    }
    if amount == 0 && !digits.is_empty() {
        amount = digits.parse::<i64>().unwrap_or(0);
    }

    let cat_id = detect_category_id_from_text(&lower, is_income);
    let tx_type = if is_income { 2 } else { 3 };

    Json(json!({
        "success": true,
        "result": {
            "type": tx_type,
            "categoryId": cat_id,
            "sourceAccountId": "1",
            "sourceAmount": amount * 100,
            "comment": raw.chars().take(80).collect::<String>()
        }
    }))
}

async fn v1_recognize_receipt_image(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_bytes: Vec<u8> = Vec::new();
    let mut file_name = "receipt.jpg".to_string();

    while let Ok(Some(field)) = multipart.next_field().await {
        if let Some(name) = field.file_name() {
            file_name = name.to_string();
        }
        if let Ok(bytes) = field.bytes().await {
            if !bytes.is_empty() {
                file_bytes = bytes.to_vec();
                break;
            }
        }
    }

    if file_bytes.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "errorMessage": "Зураг эсвэл PDF олдсонгүй" })),
        )
            .into_response();
    }

    let part = reqwest::multipart::Part::bytes(file_bytes).file_name(file_name);
    let form = reqwest::multipart::Form::new().part("file", part);

    match state
        .client
        .post(format!("{}/parse", state.ocr_url))
        .multipart(form)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            let parsed: Value = resp.json().await.unwrap_or_else(|_| json!({}));
            let total = parsed["total"].as_i64().unwrap_or(0);
            let merchant = parsed["merchant"].as_str().unwrap_or("Баримт");
            let source = parsed["source"].as_str().unwrap_or("OCR");
            let lower = merchant.to_lowercase();
            let cat_id = detect_category_id_from_text(&lower, false);

            let items_summary = parsed["items"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .take(3)
                        .filter_map(|it| it["name"].as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();

            let comment = if items_summary.is_empty() {
                format!("{merchant} [{source}]")
            } else {
                format!("{merchant} ({items_summary}) [{source}]")
            };

            let mut result_obj = json!({
                "type": 3,
                "categoryId": cat_id,
                "sourceAccountId": "1",
                "sourceAmount": total * 100,
                "comment": comment,
                "storeName": merchant,
                "items": parsed["items"]
            });
            if let Some(rd) = parsed["receipt_date"].as_str() {
                let parts: Vec<&str> = rd.split(' ').collect();
                if parts.len() == 2 {
                    let ts = parse_ymd_hm_to_unix(parts[0], parts[1]);
                    result_obj
                        .as_object_mut()
                        .unwrap()
                        .insert("time".to_string(), json!(ts));
                }
            }

            Json(json!({
                "success": true,
                "result": result_obj
            }))
            .into_response()
        }
        _ => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "success": false,
                "errorMessage": "OCR сервис (port 8001) ажиллахгүй байна"
            })),
        )
            .into_response(),
    }
}

fn parse_ymd_hm_to_unix(date: &str, time: &str) -> i64 {
    // Simple UTC+8 (480 min) conversion for 2026-MM-DD HH:MM
    let dp: Vec<i64> = date.split('-').filter_map(|s| s.parse().ok()).collect();
    let tp: Vec<i64> = time.split(':').filter_map(|s| s.parse().ok()).collect();
    if dp.len() != 3 || tp.len() != 2 {
        return 1796112000;
    }
    let (y, m, d) = (dp[0], dp[1], dp[2]);
    let (hh, mm) = (tp[0], tp[1]);
    // Days from 1970-01-01 using Howard Hinnant's civil-from-days formula
    let y_adj = y - i64::from(m <= 2);
    let era = y_adj.div_euclid(400);
    let yoe = y_adj.rem_euclid(400);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    days * 86400 + hh * 3600 + mm * 60 - 8 * 3600
}

async fn v1_parse_import(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_bytes: Vec<u8> = Vec::new();
    let mut file_name = "statement.pdf".to_string();

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") || field.file_name().is_some() {
            if let Some(name) = field.file_name() {
                file_name = name.to_string();
            }
            if let Ok(bytes) = field.bytes().await {
                if !bytes.is_empty() {
                    file_bytes = bytes.to_vec();
                    break;
                }
            }
        }
    }

    if file_bytes.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "errorMessage": "PDF файл олдсонгүй" })),
        )
            .into_response();
    }

    let part = reqwest::multipart::Part::bytes(file_bytes).file_name(file_name);
    let form = reqwest::multipart::Form::new().part("file", part);

    match state
        .client
        .post(format!("{}/parse_statement", state.ocr_url))
        .multipart(form)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            let parsed: Value = resp.json().await.unwrap_or_else(|_| json!({}));
            let items_arr = parsed["items"].as_array().cloned().unwrap_or_default();
            let conn = state.db.lock().ok();
            let mapped = items_arr
                .into_iter()
                .map(|it| {
                    let tx_type_str = it["tx_type"].as_str().unwrap_or("expense");
                    let mut v1_type = if tx_type_str == "income" { 2 } else { 3 };
                    let date = it["date"].as_str().unwrap_or("2026-12-01");
                    let time_str = it["time"].as_str().unwrap_or("12:00");
                    let unix_ts = parse_ymd_hm_to_unix(date, time_str);
                    let mut cat_id = it["category_id"].as_str().unwrap_or("201").to_string();
                    let mut cat_name = it["category_name"].as_str().unwrap_or("Хүнс").to_string();
                    let acc_id = it["account_id"].as_str().unwrap_or("1");
                    let acc_name = it["account_name"]
                        .as_str()
                        .unwrap_or("1. Living (Өрхийн Суурь)");
                    let cp_acct = it["counterparty_account"].as_str().unwrap_or("");
                    let amount_cents = it["amount_cents"].as_i64().unwrap_or(0);
                    let raw_comment = it["comment"].as_str().unwrap_or("");
                    let comment = if cp_acct.is_empty() {
                        raw_comment.to_string()
                    } else {
                        format!("{raw_comment} [Данс: {cp_acct}]")
                    };
                    if let Some(ref c) = conn {
                        if let Some((rule_cat, rule_type)) = db::lookup_merchant_rule(c, &comment) {
                            cat_name = rule_cat.clone();
                            cat_id = db::category_id_by_name_db(c, &rule_cat, &rule_type);
                            v1_type = if rule_type == "income" { 2 } else { 3 };
                        }
                    }
                    json!({
                        "type": v1_type,
                        "categoryId": cat_id,
                        "originalCategoryName": cat_name,
                        "time": unix_ts,
                        "utcOffset": 480,
                        "sourceAccountId": acc_id,
                        "originalSourceAccountName": acc_name,
                        "originalSourceAccountCurrency": "MNT",
                        "destinationAccountId": "0",
                        "sourceAmount": amount_cents,
                        "destinationAmount": 0,
                        "tagIds": [],
                        "originalTagNames": [],
                        "comment": comment.chars().take(250).collect::<String>()
                    })
                })
                .collect::<Vec<_>>();

            let count = mapped.len();
            Json(json!({
                "success": true,
                "result": {
                    "items": mapped,
                    "totalCount": count
                }
            }))
            .into_response()
        }
        _ => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "success": false,
                "errorMessage": "PDF задлагч сервис (port 8001) ажиллахгүй байна"
            })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BulkImportReq {
    transactions: Vec<V1TransactionCreateReq>,
}

async fn v1_import_transactions(
    State(state): State<AppState>,
    Json(req): Json<BulkImportReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };

    let total = req.transactions.len();
    let _ = conn.execute_batch("BEGIN IMMEDIATE;");
    let mut imported = 0usize;
    for t in &req.transactions {
        let tx_type_str = if t.tx_type == 2 {
            "income".to_string()
        } else {
            "expense".to_string()
        };
        let amount = (t.source_amount / 100).max(0);
        let category = db::category_name_by_id_db(&conn, &t.category_id);
        let account_id = account_id_from_v1(&t.source_account_id).to_string();
        let merchant = if t.comment.trim().is_empty() {
            category.clone()
        } else {
            t.comment.trim().to_string()
        };

        let date_str = unix_to_ymd_hm(t.time);
        // Skip duplicates if already imported
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM transactions WHERE date = ?1 AND amount = ?2 AND merchant = ?3",
                rusqlite::params![date_str, amount, merchant],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if exists > 0 {
            continue;
        }

        let create_req = CreateTransactionReq {
            date: date_str,
            member_id: "baysaa".to_string(),
            tx_type: tx_type_str,
            amount,
            merchant,
            category: category.clone(),
            account_id,
            source: "PDF Import".to_string(),
            reimbursable: false,
            ndsh: category == "Үндсэн цалин",
            items: vec![],
        };
        if db::insert_transaction(&conn, &create_req).is_ok() {
            imported += 1;
        }
    }
    let _ = conn.execute_batch("COMMIT;");

    Json(json!({
        "success": true,
        "result": {
            "importedCount": imported,
            "totalCount": total,
            "finished": true
        }
    }))
    .into_response()
}

async fn v1_upload_picture(mut multipart: Multipart) -> impl IntoResponse {
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.file_name().is_some() || field.name() == Some("picture") {
            let _ = field.bytes().await;
            break;
        }
    }
    let pic_id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(1);
    Json(json!({
        "success": true,
        "result": {
            "pictureId": pic_id.to_string(),
            "originalUrl": "/img/ezbookkeeping.png"
        }
    }))
}

async fn v1_import_process() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "importedCount": 0,
            "totalCount": 0,
            "finished": true
        }
    }))
}

async fn v1_import_presets_list() -> impl IntoResponse {
    Json(json!({ "success": true, "result": [] }))
}

#[derive(Debug, Default, Deserialize)]
struct StatisticsQuery {
    #[serde(default)]
    start_time: i64,
    #[serde(default)]
    end_time: i64,
    #[serde(default)]
    keyword: String,
    #[serde(default)]
    start_year_month: String,
    #[serde(default)]
    end_year_month: String,
}

async fn v1_statistics(
    State(state): State<AppState>,
    Query(q): Query<StatisticsQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let kw_low = q.keyword.trim().to_lowercase();
    let mut agg: std::collections::BTreeMap<(String, String), i64> =
        std::collections::BTreeMap::new();
    if let Ok(s) = db::get_full_state(&conn) {
        for t in s.transactions {
            let ts = tx_unix_ts(&t);
            if q.start_time > 0 && ts < q.start_time {
                continue;
            }
            if q.end_time > 0 && ts > q.end_time {
                continue;
            }
            if !kw_low.is_empty()
                && !t.merchant.to_lowercase().contains(&kw_low)
                && !t.category.to_lowercase().contains(&kw_low)
            {
                continue;
            }
            let cid = db::category_id_by_name_db(&conn, &t.category, &t.tx_type);
            let aid = v1_id_from_account(&t.account_id).to_string();
            *agg.entry((cid, aid)).or_insert(0) += t.amount * 100;
        }
    }
    let items: Vec<Value> = agg
        .into_iter()
        .map(|((cid, aid), amt)| {
            json!({
                "categoryId": cid,
                "accountId": aid,
                "amount": amt
            })
        })
        .collect();
    Json(json!({
        "success": true,
        "result": {
            "startTime": q.start_time,
            "endTime": q.end_time,
            "items": items
        }
    }))
    .into_response()
}

async fn v1_statistics_trends(
    State(state): State<AppState>,
    Query(q): Query<StatisticsQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let kw_low = q.keyword.trim().to_lowercase();
    let mut by_ym: std::collections::BTreeMap<
        (i64, i64),
        std::collections::BTreeMap<(String, String), i64>,
    > = std::collections::BTreeMap::new();

    if let Ok(s) = db::get_full_state(&conn) {
        for t in s.transactions {
            if !kw_low.is_empty()
                && !t.merchant.to_lowercase().contains(&kw_low)
                && !t.category.to_lowercase().contains(&kw_low)
            {
                continue;
            }
            let ymd = tx_ymd(&t);
            let ym = ymd.get(0..7).unwrap_or("2026-12");
            if !q.start_year_month.is_empty() && ym < q.start_year_month.as_str() {
                continue;
            }
            if !q.end_year_month.is_empty() && ym > q.end_year_month.as_str() {
                continue;
            }
            let y: i64 = ym.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(2026);
            let m: i64 = ym.get(5..7).and_then(|s| s.parse().ok()).unwrap_or(12);
            let cid = db::category_id_by_name_db(&conn, &t.category, &t.tx_type);
            let aid = v1_id_from_account(&t.account_id).to_string();
            *by_ym
                .entry((y, m))
                .or_default()
                .entry((cid, aid))
                .or_insert(0) += t.amount * 100;
        }
    }

    let items: Vec<Value> = by_ym
        .into_iter()
        .map(|((y, m), map)| {
            let arr: Vec<Value> = map
                .into_iter()
                .map(|((cid, aid), amt)| {
                    json!({
                        "categoryId": cid,
                        "accountId": aid,
                        "amount": amt
                    })
                })
                .collect();
            json!({
                "year": y,
                "month": m,
                "items": arr
            })
        })
        .collect();

    Json(json!({ "success": true, "result": items })).into_response()
}

async fn v1_data_statistics(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let (acc_cnt, tx_cnt) = match db::get_full_state(&conn) {
        Ok(s) => (s.accounts.len(), s.transactions.len()),
        Err(_) => (0, 0),
    };
    Json(json!({
        "success": true,
        "result": {
            "totalAccountCount": acc_cnt,
            "totalTransactionCategoryCount": 10,
            "totalTransactionTagCount": 0,
            "totalTransactionCount": tx_cnt,
            "totalTransactionPictureCount": 0,
            "totalTransactionTemplateCount": 0,
            "totalScheduledTransactionCount": 0
        }
    }))
    .into_response()
}

async fn v1_fallback(uri: axum::http::Uri) -> impl IntoResponse {
    let path = uri.path();
    if path.ends_with("/2fa/status.json") {
        return Json(json!({ "success": true, "result": { "enable": false } }));
    }
    if path.ends_with("list.json")
        || path.ends_with("trends.json")
        || path.ends_with("asset_trends.json")
        || path.ends_with("daily.json")
        || path.ends_with("cloud/get.json")
    {
        return Json(json!({ "success": true, "result": [] }));
    }
    Json(json!({ "success": true, "result": true }))
}

// --- Family Finance & RapidOCR Endpoints ---

async fn get_state(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::get_full_state(&conn) {
        Ok(data) => Json(data).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn create_member_handler(
    State(state): State<AppState>,
    Json(req): Json<CreateMemberReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::insert_member(&conn, &req.name, &req.role) {
        Ok(id) => (StatusCode::CREATED, Json(json!({ "id": id }))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn create_transaction(
    State(state): State<AppState>,
    Json(req): Json<CreateTransactionReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::insert_transaction(&conn, &req) {
        Ok(id) => (StatusCode::CREATED, Json(json!({ "id": id }))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn deposit_goal_handler(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(req): Json<DepositGoalReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::deposit_goal(&conn, id, req.amount) {
        Ok(_) => StatusCode::OK.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn ocr_parse_handler(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let mut file_bytes: Vec<u8> = Vec::new();
    let mut file_name = "receipt.jpg".to_string();

    while let Ok(Some(field)) = multipart.next_field().await {
        if let Some(name) = field.file_name() {
            file_name = name.to_string();
        }
        if let Ok(bytes) = field.bytes().await {
            file_bytes = bytes.to_vec();
            break;
        }
    }

    if file_bytes.is_empty() {
        return (StatusCode::BAD_REQUEST, "No image file provided").into_response();
    }

    let part = reqwest::multipart::Part::bytes(file_bytes).file_name(file_name);
    let form = reqwest::multipart::Form::new().part("file", part);

    match state
        .client
        .post(format!("{}/parse", state.ocr_url))
        .multipart(form)
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            (status, [(header::CONTENT_TYPE, "application/json")], text).into_response()
        }
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "error": "RapidOCR service is not running on port 8001",
                "hint": "Start ocr-service with: uvicorn main:app --host 127.0.0.1 --port 8001"
            })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SimilarTransactionsReq {
    merchant: String,
    category_id: String,
    #[serde(default)]
    exclude_id: String,
}

async fn family_similar_transactions(
    State(state): State<AppState>,
    Json(req): Json<SimilarTransactionsReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let category_name = db::category_name_by_id_db(&conn, &req.category_id);
    let exclude_id = req.exclude_id.parse::<i64>().ok();
    match db::find_similar_transactions(&conn, &req.merchant, &category_name, exclude_id) {
        Ok((keyword, ids, sample)) => Json(json!({
            "count": ids.len(),
            "keyword": keyword,
            "categoryName": category_name,
            "sampleMerchant": sample
        }))
        .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MergeCategoryReq {
    merchant: String,
    category_id: String,
    #[serde(default)]
    tx_type: i32,
}

async fn family_merge_category(
    State(state): State<AppState>,
    Json(req): Json<MergeCategoryReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let category_name = db::category_name_by_id_db(&conn, &req.category_id);
    let tx_type_str = if req.tx_type == 2 {
        "income"
    } else {
        "expense"
    };
    match db::merge_similar_transactions_category(&conn, &req.merchant, &category_name, tx_type_str)
    {
        Ok((keyword, updated_count)) => Json(json!({
            "updatedCount": updated_count,
            "keyword": keyword,
            "categoryName": category_name
        }))
        .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct QpayMergeReq {
    merge: bool,
}

async fn family_get_qpay_merge(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    Json(json!({ "merge": db::get_qpay_merge(&conn) })).into_response()
}

async fn family_set_qpay_merge(
    State(state): State<AppState>,
    Json(req): Json<QpayMergeReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::set_qpay_merge(&conn, req.merge) {
        Ok(()) => Json(json!({ "merge": req.merge })).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SplitReceiptReq {
    store_name: String,
    #[serde(default)]
    time: i64,
    #[serde(default)]
    source_account_id: String,
    #[serde(default)]
    member_id: String,
    items: Vec<models::ReceiptLineItem>,
}

async fn family_split_receipt(
    State(state): State<AppState>,
    Json(req): Json<SplitReceiptReq>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let now_ts = if req.time > 0 {
        req.time
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(1796112000)
    };
    let date_str = unix_to_ymd_hm(now_ts);
    let account_id = account_id_from_v1(&req.source_account_id).to_string();
    let member_id = if req.member_id.trim().is_empty() {
        "baysaa".to_string()
    } else {
        req.member_id.clone()
    };
    let store = if req.store_name.trim().is_empty() {
        "Дэлгүүр".to_string()
    } else {
        req.store_name.trim().to_string()
    };

    let catalog_count = db::record_catalog_items(&conn, &store, &date_str, &req.items).unwrap_or(0);

    let mut by_cat: std::collections::BTreeMap<String, Vec<models::ReceiptLineItem>> =
        std::collections::BTreeMap::new();
    for it in &req.items {
        if it.price <= 0 {
            continue;
        }
        let cat = if it.category.trim().is_empty() {
            "Хүнс".to_string()
        } else {
            it.category.clone()
        };
        by_cat.entry(cat).or_default().push(it.clone());
    }

    let mut created_count = 0usize;
    for (cat, group_items) in by_cat {
        let group_amount: i64 = group_items.iter().map(|i| i.qty.max(1) * i.price).sum();
        if group_amount <= 0 {
            continue;
        }
        let names = group_items
            .iter()
            .map(|i| i.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let tx_req = CreateTransactionReq {
            date: date_str.clone(),
            member_id: member_id.clone(),
            tx_type: "expense".to_string(),
            amount: group_amount,
            merchant: format!("{store} ({names})"),
            category: cat,
            account_id: account_id.clone(),
            source: "Receipt Split".to_string(),
            reimbursable: false,
            ndsh: false,
            items: group_items,
        };
        if db::insert_transaction(&conn, &tx_req).is_ok() {
            created_count += 1;
        }
    }

    Json(json!({
        "createdCount": created_count,
        "catalogCount": catalog_count
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
struct CatalogQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    store: String,
}

async fn family_catalog(
    State(state): State<AppState>,
    Query(q): Query<CatalogQuery>,
) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    match db::query_product_catalog(&conn, &q.q, &q.store) {
        Ok((items, summary)) => Json(json!({
            "items": items,
            "summary": summary
        }))
        .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

async fn family_insights(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let now_ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(1796112000);
    let ymd_hm = unix_to_ymd_hm(now_ts);
    let today_ymd = ymd_hm.get(0..10).unwrap_or("2026-12-01");
    match db::analyze_insights(&conn, today_ymd) {
        Ok(res) => Json(res).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub fn build_router(state: AppState, dist_dir: &str) -> Router {
    let desktop_html = ServeFile::new(format!("{dist_dir}/desktop.html"));
    let mobile_html = ServeFile::new(format!("{dist_dir}/mobile.html"));

    Router::new()
        .route("/server_settings.js", get(server_settings_js))
        .route_service("/desktop", desktop_html.clone())
        .route_service("/desktop/", desktop_html)
        .route_service("/mobile", mobile_html.clone())
        .route_service("/mobile/", mobile_html)
        // Core ezBookkeeping v1 Pure Rust routes
        .route("/api/authorize.json", post(v1_authorize))
        .route("/api/register.json", post(v1_register))
        .route("/api/v1/logout.json", get(v1_logout))
        .route("/api/v1/users/profile/get.json", get(v1_profile))
        .route("/api/v1/accounts/list.json", get(v1_accounts_list))
        .route("/api/v1/accounts/add.json", post(v1_accounts_add))
        .route(
            "/api/v1/transaction/categories/list.json",
            get(v1_categories_list),
        )
        .route(
            "/api/v1/transaction/categories/add.json",
            post(v1_categories_add),
        )
        .route(
            "/api/v1/transaction/categories/modify.json",
            post(v1_categories_modify),
        )
        .route(
            "/api/v1/transaction/categories/delete.json",
            post(v1_categories_delete),
        )
        .route("/api/v1/transaction/tags/list.json", get(v1_tags_list))
        .route(
            "/api/v1/transaction/tags/groups/list.json",
            get(v1_tag_groups_list),
        )
        .route(
            "/api/v1/transaction/templates/list.json",
            get(v1_templates_list),
        )
        .route("/api/v1/transactions/list.json", get(v1_transactions_list))
        .route(
            "/api/v1/transactions/list/by_month.json",
            get(v1_transactions_list),
        )
        .route(
            "/api/v1/transactions/list/all.json",
            get(v1_transactions_list_all),
        )
        .route("/api/v1/transactions/get.json", get(v1_transactions_get))
        .route("/api/v1/transactions/add.json", post(v1_transactions_add))
        .route(
            "/api/v1/transactions/modify.json",
            post(v1_transactions_modify),
        )
        .route(
            "/api/v1/transactions/delete.json",
            post(v1_transactions_delete),
        )
        .route("/api/v1/transactions/amounts.json", get(v1_amounts))
        .route(
            "/api/v1/transactions/amounts/daily.json",
            get(v1_amounts_daily),
        )
        .route("/api/v1/exchange_rates/latest.json", get(v1_exchange_rates))
        .route("/api/v1/systems/version.json", get(v1_version))
        .route(
            "/api/v1/llm/transactions/recognize_text.json",
            post(v1_recognize_text),
        )
        .route(
            "/api/v1/llm/transactions/recognize_receipt_image.json",
            post(v1_recognize_receipt_image),
        )
        .route(
            "/api/v1/transactions/parse_import.json",
            post(v1_parse_import),
        )
        .route(
            "/api/v1/transactions/import.json",
            post(v1_import_transactions),
        )
        .route(
            "/api/v1/transactions/import/process.json",
            get(v1_import_process),
        )
        .route(
            "/api/v1/import_presets/list.json",
            get(v1_import_presets_list),
        )
        .route("/api/v1/transactions/statistics.json", get(v1_statistics))
        .route(
            "/api/v1/transactions/statistics/trends.json",
            get(v1_statistics_trends),
        )
        .route("/api/v1/data/statistics.json", get(v1_data_statistics))
        .route("/api/v1/*rest", get(v1_fallback).post(v1_fallback))
        .route(
            "/api/v1/transaction/pictures/upload.json",
            post(v1_upload_picture),
        )
        // Family Finance + RapidOCR routes
        .route("/api/family/state", get(get_state))
        .route("/api/family/members", post(create_member_handler))
        .route("/api/family/transactions", post(create_transaction))
        .route(
            "/api/family/transactions/similar",
            post(family_similar_transactions),
        )
        .route(
            "/api/family/transactions/merge_category",
            post(family_merge_category),
        )
        .route("/api/family/goals/:id/deposit", post(deposit_goal_handler))
        .route("/api/family/ocr", post(ocr_parse_handler))
        .route(
            "/api/family/qpay_merge",
            get(family_get_qpay_merge).post(family_set_qpay_merge),
        )
        .route(
            "/api/family/transactions/split_receipt",
            post(family_split_receipt),
        )
        .route("/api/family/catalog", get(family_catalog))
        .route("/api/family/insights", get(family_insights))
        // Bundled Vue 3 UI
        .nest_service("/", ServeDir::new(dist_dir))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let db_path =
        std::env::var("FAMILY_DB_PATH").unwrap_or_else(|_| "family_finance.db".to_string());
    let conn = Connection::open(&db_path).expect("Failed to open SQLite database");
    db::init_db(&conn).expect("Failed to initialize database");

    let dist_dir = std::env::var("EZB_DIST_DIR").unwrap_or_else(|_| "./public".to_string());
    let ocr_url =
        std::env::var("OCR_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8001".to_string());

    let state = AppState {
        db: Arc::new(Mutex::new(conn)),
        ocr_url,
        client: reqwest::Client::new(),
    };

    let app = build_router(state, &dist_dir);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    println!("ezbookkeeping-rust (Pure Rust + UI + RapidOCR bridge) listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");
    axum::serve(listener, app).await.expect("Server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_dashboard_amounts_daily_trends_and_month_filter() {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        db::init_db(&conn).expect("init db");

        db::insert_transaction(
            &conn,
            &CreateTransactionReq {
                date: "2026-11-30 15:55".to_string(),
                member_id: "baysaa".to_string(),
                tx_type: "expense".to_string(),
                amount: 10000,
                merchant: "Номин 11-р сар".to_string(),
                category: "Хүнс".to_string(),
                account_id: "living".to_string(),
                source: "PDF Import".to_string(),
                reimbursable: false,
                ndsh: false,
                items: vec![],
            },
        )
        .expect("insert nov tx");

        db::insert_transaction(
            &conn,
            &CreateTransactionReq {
                date: "2026-12-01 12:00".to_string(),
                member_id: "baysaa".to_string(),
                tx_type: "expense".to_string(),
                amount: 5000,
                merchant: "GS25".to_string(),
                category: "Хүнс".to_string(),
                account_id: "living".to_string(),
                source: "OCR".to_string(),
                reimbursable: false,
                ndsh: false,
                items: vec![],
            },
        )
        .expect("insert dec exp");

        db::insert_transaction(
            &conn,
            &CreateTransactionReq {
                date: "2026-12-01 13:00".to_string(),
                member_id: "baysaa".to_string(),
                tx_type: "income".to_string(),
                amount: 25000,
                merchant: "Цалин".to_string(),
                category: "Үндсэн цалин".to_string(),
                account_id: "living".to_string(),
                source: "ezBookkeeping".to_string(),
                reimbursable: false,
                ndsh: true,
                items: vec![],
            },
        )
        .expect("insert dec inc");

        let state = AppState {
            db: Arc::new(Mutex::new(conn)),
            ocr_url: "http://127.0.0.1:8001".to_string(),
            client: reqwest::Client::new(),
        };
        let app = build_router(state, "./public");
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let base = format!("http://127.0.0.1:{port}");
        let client = reqwest::Client::new();

        // 1. by_month filter must isolate December vs November
        let dec_resp: Value = client
            .get(format!(
                "{base}/api/v1/transactions/list/by_month.json?year=2026&month=12"
            ))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(dec_resp["result"]["items"].as_array().unwrap().len(), 2);

        let nov_resp: Value = client
            .get(format!(
                "{base}/api/v1/transactions/list/by_month.json?year=2026&month=11"
            ))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(nov_resp["result"]["items"].as_array().unwrap().len(), 1);

        // 2. amounts.json must return exact income & expense for December range
        let (dec_s, dec_e) = month_unix_bounds(2026, 12);
        let amt_resp: Value = client
            .get(format!(
                "{base}/api/v1/transactions/amounts.json?query=thisMonth_{dec_s}_{dec_e}"
            ))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(
            amt_resp["result"]["thisMonth"]["amounts"][0]["incomeAmount"],
            2500000
        );
        assert_eq!(
            amt_resp["result"]["thisMonth"]["amounts"][0]["expenseAmount"],
            500000
        );

        // 3. daily.json must return daily totals for heatmap
        let (nov_s, _) = month_unix_bounds(2026, 11);
        let daily_resp: Value = client
            .get(format!(
                "{base}/api/v1/transactions/amounts/daily.json?start_time={nov_s}&end_time={dec_e}"
            ))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(daily_resp["result"].as_array().unwrap().len(), 2);

        // 4. trends.json must return November and December buckets
        let trends_resp: Value = client
            .get(format!(
                "{base}/api/v1/transactions/statistics/trends.json?start_year_month=2026-11&end_year_month=2026-12"
            ))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(trends_resp["result"].as_array().unwrap().len(), 2);
    }
}
