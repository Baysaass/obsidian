# ezbookkeeping-rust

Family finance backend (Rust · Axum · Postgres) that serves the ezbookkeeping Vue UI.
Runs locally with `cargo run` (no Docker) and deploys to Vercel as one Rust function plus static files.

```
api/axum.rs        Vercel function entry (all /api/* is rewritten here)
src/main.rs        local server: API + UI from ./public, and the create-user command
src/lib.rs         routes and handlers
src/auth.rs        argon2id passwords, JWT sessions
src/db.rs          Postgres queries
migrations/        SQL migrations, applied automatically on startup
public/            built UI (copied from the ezbookkeeping repo's dist/)
```

## Run locally

Needs Rust and a Postgres database (Homebrew Postgres or a Neon dev branch).

```bash
brew install postgresql@17 && brew services start postgresql@17
createdb ezbookkeeping
cp .env.example .env          # then set JWT_SECRET (openssl rand -base64 48)
cargo run                     # http://127.0.0.1:8080/desktop
```

Migrations run on startup and create the schema, the default categories and the two family admin logins
(`osokhbayar`, `amgalan`).

### Users

Self-registration is off. Add a login or reset a password:

```bash
cargo run -- create-user <username> "<Нэр>"                  # prints a generated password
echo 'new-password' | cargo run -- create-user <username> "<Нэр>"
```

Run it with `DATABASE_URL` pointing at production to manage production users.
Users can also change their own password in Settings → Profile.

## Deploy to Vercel

1. Create a Postgres database (Vercel → Storage → Neon, or neon.tech). Copy the **pooled** connection string.
2. Import this repository in Vercel. Framework preset: **Other**. No build command; output directory is `public`.
3. Set environment variables (Production and Preview):
   - `DATABASE_URL` — the pooled Neon URL with `?sslmode=require`
   - `JWT_SECRET` — `openssl rand -base64 48`
   - `OCR_SERVICE_URL` — optional, only if the OCR service is hosted somewhere
4. Deploy. The first request applies migrations.

The Rust runtime on Vercel is in beta. Routing is in `vercel.json`: `/api/*` and `/server_settings.js` go to the
function, everything else is served from `public/`.

## Updating the UI

```bash
cd ../ezbookkeeping && npm run build
rsync -a --delete dist/ ../ezbookkeeping-rust/public/
```

## OCR

`ocr-service/` (Python, RapidOCR) is optional and is not deployed to Vercel. Locally, `./start.sh` starts it together
with the server; receipt and PDF statement parsing return an error when `OCR_SERVICE_URL` is empty or unreachable.
