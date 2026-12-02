//! Password hashing (argon2id) and stateless session tokens (HS256 JWT).
//!
//! Tokens carry the user's `token_version`; changing a password bumps it,
//! which invalidates every token issued before.

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{db, AppState};

const TOKEN_TTL_SECS: u64 = 30 * 24 * 3600;

/// The signed-in user, inserted into request extensions by [`require_auth`].
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: i64,
    pub member_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    ver: i64,
    exp: u64,
    iat: u64,
}

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn issue_token(secret: &str, user: &db::UserRecord) -> Result<String, String> {
    let now = now_secs();
    let claims = Claims {
        sub: user.id.to_string(),
        ver: user.token_version,
        iat: now,
        exp: now + TOKEN_TTL_SECS,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| e.to_string())
}

/// Error body the web UI recognises as "sign in again" (202001 = unauthorized access).
pub fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({
            "success": false,
            "errorCode": 202001,
            "errorMessage": "unauthorized access"
        })),
    )
        .into_response()
}

/// Middleware for every API route except sign-in.
pub async fn require_auth(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let token = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .unwrap_or("");
    if token.is_empty() {
        return unauthorized();
    }
    let Ok(data) = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    ) else {
        return unauthorized();
    };
    let Ok(user_id) = data.claims.sub.parse::<i64>() else {
        return unauthorized();
    };
    match db::find_user_by_id(&state.db, user_id).await {
        Ok(Some(user)) if user.token_version == data.claims.ver => {
            req.extensions_mut().insert(CurrentUser {
                id: user.id,
                member_id: user.member_id,
            });
            next.run(req).await
        }
        Ok(_) => unauthorized(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "success": false, "errorMessage": "database unavailable" })),
        )
            .into_response(),
    }
}
