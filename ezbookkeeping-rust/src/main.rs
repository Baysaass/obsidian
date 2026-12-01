pub mod db;
pub mod models;

use axum::{
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use models::{CreateTransactionReq, DepositGoalReq};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use tower_http::{cors::CorsLayer, services::ServeDir};

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
    pub go_backend_url: String,
    pub client: reqwest::Client,
}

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
        Ok(id) => (StatusCode::CREATED, Json(serde_json::json!({ "id": id }))).into_response(),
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

async fn proxy_to_go(State(state): State<AppState>, headers: HeaderMap, req: Request) -> Response {
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");
    let target = format!("{}{}", state.go_backend_url, path_and_query);
    let method = req.method().clone();
    let body_bytes = match axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => return (StatusCode::BAD_REQUEST, "Body read error").into_response(),
    };

    let mut builder = state.client.request(method, target).body(body_bytes);
    for (k, v) in headers.iter() {
        if k != "host" {
            builder = builder.header(k, v);
        }
    }

    match builder.send().await {
        Ok(resp) => {
            let status = resp.status();
            let resp_headers = resp.headers().clone();
            let bytes = resp.bytes().await.unwrap_or_default();
            let mut out = Response::new(Body::from(bytes));
            *out.status_mut() = status;
            *out.headers_mut() = resp_headers;
            out
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            "Original ezbookkeeping Go backend is not running on port 8081",
        )
            .into_response(),
    }
}

pub fn build_router(state: AppState, dist_dir: &str) -> Router {
    Router::new()
        .route("/api/family/state", get(get_state))
        .route("/api/family/transactions", post(create_transaction))
        .route("/api/family/goals/:id/deposit", post(deposit_goal_handler))
        .route("/api/v1/*rest", get(proxy_to_go).post(proxy_to_go))
        .route("/server_settings.js", get(proxy_to_go))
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

    let dist_dir =
        std::env::var("EZB_DIST_DIR").unwrap_or_else(|_| "../ezbookkeeping/dist".to_string());
    let go_backend_url =
        std::env::var("EZB_GO_BACKEND").unwrap_or_else(|_| "http://127.0.0.1:8081".to_string());

    let state = AppState {
        db: Arc::new(Mutex::new(conn)),
        go_backend_url,
        client: reqwest::Client::new(),
    };

    let app = build_router(state, &dist_dir);
    let addr = "0.0.0.0:8080";
    println!("ezbookkeeping-rust listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind port 8080");
    axum::serve(listener, app).await.expect("Server error");
}
