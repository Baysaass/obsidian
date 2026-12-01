pub mod db;
pub mod models;

use axum::{
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use models::{CreateMemberReq, CreateTransactionReq, DepositGoalReq};
use rusqlite::Connection;
use serde_json::json;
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

// --- Core ezBookkeeping v1 Pure Rust Endpoints (Zero Go Dependency) ---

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
                "language": "en"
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
                json!({
                    "id": (i + 1).to_string(),
                    "name": a.name,
                    "type": 1,
                    "category": 1,
                    "currency": "MNT",
                    "balance": a.balance * 100,
                    "visible": true
                })
            })
            .collect::<Vec<_>>(),
        Err(_) => vec![],
    };
    Json(json!({ "success": true, "result": list })).into_response()
}

async fn v1_categories_list() -> impl IntoResponse {
    Json(json!({
        "success": true,
        "result": {
            "1": [{ "id": "101", "name": "Үндсэн цалин", "type": 1, "color": "4caf50", "icon": "1" }],
            "2": [
                { "id": "201", "name": "Хүнс", "type": 2, "color": "ff9800", "icon": "1" },
                { "id": "202", "name": "Хүүхэд & Гэр", "type": 2, "color": "2196f3", "icon": "1" },
                { "id": "203", "name": "Эрүүл мэнд", "type": 2, "color": "f44336", "icon": "1" },
                { "id": "204", "name": "Байр & Коммунал", "type": 2, "color": "9c27b0", "icon": "1" }
            ]
        }
    }))
}

async fn v1_tags_list() -> impl IntoResponse {
    Json(json!({ "success": true, "result": [] }))
}

async fn v1_transactions_list(State(state): State<AppState>) -> impl IntoResponse {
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
                    "id": t.id.to_string(),
                    "type": if t.tx_type == "income" { 2 } else { 3 },
                    "categoryId": "201",
                    "sourceAccountId": "1",
                    "sourceAmount": t.amount * 100,
                    "comment": format!("{} ({})", t.merchant, t.category),
                    "time": 1796112000
                })
            })
            .collect::<Vec<_>>(),
        Err(_) => vec![],
    };
    Json(json!({
        "success": true,
        "result": {
            "items": items,
            "totalCount": items.len()
        }
    }))
    .into_response()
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
        .route("/api/v1/users/profile/get.json", get(v1_profile))
        .route("/api/v1/accounts/list.json", get(v1_accounts_list))
        .route(
            "/api/v1/transaction/categories/list.json",
            get(v1_categories_list),
        )
        .route("/api/v1/transaction/tags/list.json", get(v1_tags_list))
        .route("/api/v1/transactions/list.json", get(v1_transactions_list))
        .route("/api/v1/transactions/amounts.json", get(v1_amounts))
        .route("/api/v1/exchange_rates/latest.json", get(v1_exchange_rates))
        .route("/api/v1/systems/version.json", get(v1_version))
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
