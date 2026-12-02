//! Local server: `cargo run` serves the API and the built UI from ./public.
//!
//! Admin commands:
//!   cargo run -- create-user <username> <nickname>   (password read from stdin, or generated)

use std::io::Read;

fn load_dotenv() {
    let Ok(text) = std::fs::read_to_string(".env") else {
        return;
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if std::env::var_os(k).is_none() {
                std::env::set_var(k, v.trim().trim_matches('"'));
            }
        }
    }
}

fn random_password() -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    let mut rng = rand::rngs::OsRng;
    (0..16)
        .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
        .collect()
}

async fn create_user(args: &[String]) -> Result<(), String> {
    let (Some(username), Some(nickname)) = (args.first(), args.get(1)) else {
        return Err("usage: create-user <username> <nickname>  (password on stdin, optional)".into());
    };
    let mut input = String::new();
    if !atty_stdin() {
        let _ = std::io::stdin().read_to_string(&mut input);
    }
    let password = match input.trim() {
        "" => random_password(),
        p => p.to_string(),
    };
    if password.chars().count() < 8 {
        return Err("password must be at least 8 characters".into());
    }
    let cfg = ezb::Config::from_env()?;
    let pool = ezb::db::connect(&cfg.database_url, true)
        .await
        .map_err(|e| e.to_string())?;
    let hash = ezb::auth::hash_password(&password)?;
    ezb::db::upsert_user(&pool, username, nickname, "owner", &hash)
        .await
        .map_err(|e| e.to_string())?;
    println!("{username}\t{password}");
    Ok(())
}

fn atty_stdin() -> bool {
    use std::io::IsTerminal;
    std::io::stdin().is_terminal()
}

#[tokio::main]
async fn main() {
    load_dotenv();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("create-user") {
        if let Err(e) = create_user(&args[1..]).await {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
        return;
    }

    let cfg = ezb::Config::from_env().unwrap_or_else(|e| {
        eprintln!("config error: {e} (copy .env.example to .env)");
        std::process::exit(1);
    });
    let state = ezb::init_state(&cfg).await.unwrap_or_else(|e| {
        eprintln!("startup error: {e}");
        std::process::exit(1);
    });
    let dist_dir = std::env::var("EZB_DIST_DIR").unwrap_or_else(|_| "./public".to_string());
    let app = ezb::build_router(state, &dist_dir);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    println!("ezbookkeeping-rust listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("failed to bind address");
    axum::serve(listener, app).await.expect("server error");
}
