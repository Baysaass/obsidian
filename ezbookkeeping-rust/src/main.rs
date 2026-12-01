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

fn sub_cat(id: &str, parent_id: &str, name: &str, cat_type: i32, color: &str, order: i32) -> Value {
    json!({
        "id": id,
        "name": name,
        "parentId": parent_id,
        "type": cat_type,
        "icon": "1",
        "iconType": 1,
        "color": color,
        "comment": "",
        "displayOrder": order,
        "visible": true
    })
}

async fn v1_categories_list() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "1": [
                {
                    "id": "100", "name": "Орлого", "parentId": "0", "type": 1,
                    "icon": "1", "iconType": 1, "color": "4caf50", "comment": "",
                    "displayOrder": 1, "visible": true,
                    "subCategories": [
                        sub_cat("101", "100", "Үндсэн цалин", 1, "4caf50", 1),
                        sub_cat("102", "100", "Гэрээт & Бизнес", 1, "009688", 2),
                        sub_cat("103", "100", "Бусад орлого", 1, "8bc34a", 3)
                    ]
                }
            ],
            "2": [
                {
                    "id": "200", "name": "Өдөр тутмын зардал", "parentId": "0", "type": 2,
                    "icon": "1", "iconType": 1, "color": "ff9800", "comment": "",
                    "displayOrder": 1, "visible": true,
                    "subCategories": [
                        sub_cat("201", "200", "Хүнс", 2, "ff9800", 1),
                        sub_cat("202", "200", "Хүүхэд & Гэр", 2, "2196f3", 2),
                        sub_cat("203", "200", "Эрүүл мэнд", 2, "f44336", 3),
                        sub_cat("204", "200", "Байр & Коммунал", 2, "9c27b0", 4),
                        sub_cat("205", "200", "Тээвэр & Машин", 2, "607d8b", 5),
                        sub_cat("206", "200", "AI & Багаж", 2, "3f51b5", 6)
                    ]
                }
            ],
            "3": [
                {
                    "id": "300", "name": "Шилжүүлэг", "parentId": "0", "type": 3,
                    "icon": "1", "iconType": 1, "color": "607d8b", "comment": "",
                    "displayOrder": 1, "visible": true,
                    "subCategories": [
                        sub_cat("301", "300", "Данс хооронд", 3, "607d8b", 1)
                    ]
                }
            ]
        }
    }))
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

fn category_name_by_id(cat_id: &str) -> &'static str {
    match cat_id {
        "101" => "Үндсэн цалин",
        "102" => "Гэрээт & Бизнес",
        "103" => "Бусад орлого",
        "201" => "Хүнс",
        "202" => "Хүүхэд & Гэр",
        "203" => "Эрүүл мэнд",
        "204" => "Байр & Коммунал",
        "205" => "Тээвэр & Машин",
        "206" => "AI & Багаж",
        "301" => "Шилжүүлэг",
        _ => "Хүнс",
    }
}

fn category_id_by_name(name: &str, tx_type: &str) -> &'static str {
    match name {
        "Үндсэн цалин" => "101",
        "Гэрээт & Бизнес" => "102",
        "Хүнс" => "201",
        "Хүүхэд & Гэр" => "202",
        "Эрүүл мэнд" => "203",
        "Байр & Коммунал" => "204",
        "Тээвэр & Машин" => "205",
        "AI & Багаж" => "206",
        _ => {
            if tx_type == "income" {
                "101"
            } else {
                "201"
            }
        }
    }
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

fn tx_to_v1_json(t: &models::FamilyTransaction) -> Value {
    let v1_type = if t.tx_type == "income" { 2 } else { 3 };
    let cat_id = category_id_by_name(&t.category, &t.tx_type);
    let acc_id = v1_id_from_account(&t.account_id);
    let unix_ts = 1796112000 + t.id;
    json!({
        "id": t.id.to_string(),
        "timeSequenceId": (unix_ts * 1000).to_string(),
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

async fn v1_transactions_list(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let items = match db::get_full_state(&conn) {
        Ok(s) => s.transactions.iter().map(tx_to_v1_json).collect::<Vec<_>>(),
        Err(_) => vec![],
    };
    Json(json!({
        "success": true,
        "result": {
            "items": items,
            "nextTimeSequenceId": "0",
            "totalCount": items.len()
        }
    }))
    .into_response()
}

async fn v1_transactions_list_all(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let items = match db::get_full_state(&conn) {
        Ok(s) => s.transactions.iter().map(tx_to_v1_json).collect::<Vec<_>>(),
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
            return Json(json!({ "success": true, "result": tx_to_v1_json(tx) })).into_response();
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
    #[serde(rename = "type")]
    tx_type: i32,
    #[serde(default)]
    category_id: String,
    #[serde(default)]
    source_account_id: String,
    #[serde(default)]
    source_amount: i64,
    #[serde(default)]
    comment: String,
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
    let category = category_name_by_id(&req.category_id).to_string();
    let account_id = account_id_from_v1(&req.source_account_id).to_string();
    let merchant = if req.comment.trim().is_empty() {
        category.clone()
    } else {
        req.comment.trim().to_string()
    };

    let create_req = CreateTransactionReq {
        date: "2026-12-01".to_string(),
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
            Json(json!({ "success": true, "result": tx_to_v1_json(&tx) })).into_response()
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

async fn v1_amounts() -> impl IntoResponse {
    Json(json!({ "success": true, "result": {} }))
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

            Json(json!({
                "success": true,
                "result": {
                    "type": 3,
                    "categoryId": cat_id,
                    "sourceAccountId": "1",
                    "sourceAmount": total * 100,
                    "comment": comment
                }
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
            let mapped = items_arr
                .into_iter()
                .map(|it| {
                    let tx_type_str = it["tx_type"].as_str().unwrap_or("expense");
                    let v1_type = if tx_type_str == "income" { 2 } else { 3 };
                    let date = it["date"].as_str().unwrap_or("2026-12-01");
                    let time_str = it["time"].as_str().unwrap_or("12:00");
                    let unix_ts = parse_ymd_hm_to_unix(date, time_str);
                    let cat_id = it["category_id"].as_str().unwrap_or("201");
                    let cat_name = it["category_name"].as_str().unwrap_or("Хүнс");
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
        let category = category_name_by_id(&t.category_id).to_string();
        let account_id = account_id_from_v1(&t.source_account_id).to_string();
        let merchant = if t.comment.trim().is_empty() {
            category.clone()
        } else {
            t.comment.trim().to_string()
        };

        let create_req = CreateTransactionReq {
            date: "2026-12-01".to_string(),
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

async fn v1_statistics(State(state): State<AppState>) -> impl IntoResponse {
    let conn = match state.db.lock() {
        Ok(c) => c,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "DB lock failed").into_response(),
    };
    let items = match db::get_full_state(&conn) {
        Ok(s) => s
            .transactions
            .into_iter()
            .map(|t| {
                json!({
                    "categoryId": category_id_by_name(&t.category, &t.tx_type),
                    "accountId": v1_id_from_account(&t.account_id),
                    "amount": t.amount * 100
                })
            })
            .collect::<Vec<_>>(),
        Err(_) => vec![],
    };
    Json(json!({
        "success": true,
        "result": {
            "startTime": 1788220800,
            "endTime": 1796169599,
            "items": items
        }
    }))
    .into_response()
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
            post(v1_transactions_add),
        )
        .route(
            "/api/v1/transactions/delete.json",
            post(v1_transactions_delete),
        )
        .route("/api/v1/transactions/amounts.json", get(v1_amounts))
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
        .route("/api/family/goals/:id/deposit", post(deposit_goal_handler))
        .route("/api/family/ocr", post(ocr_parse_handler))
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
