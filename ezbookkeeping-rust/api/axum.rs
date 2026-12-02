//! Vercel function entry point. vercel.json rewrites /api/* and /server_settings.js here;
//! the UI itself is served from public/ by Vercel's CDN.

use tower::ServiceBuilder;
use vercel_runtime::axum::VercelLayer;
use vercel_runtime::Error;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let cfg = ezb::Config::from_env().map_err(|e| -> Error { e.into() })?;
    let state = ezb::init_state(&cfg).await.map_err(|e| -> Error { e.into() })?;
    let app = ServiceBuilder::new()
        .layer(VercelLayer::new())
        .service(ezb::api_router(state));
    vercel_runtime::run(app).await
}
