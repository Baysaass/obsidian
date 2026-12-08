-- Core schema for the family finance backend (Postgres).
-- Money amounts are whole MNT (BIGINT). Dates are stored as 'YYYY-MM-DD HH:MM' text in UTC+8.

CREATE TABLE IF NOT EXISTS members (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    role        TEXT NOT NULL,
    role_label  TEXT NOT NULL,
    color       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS users (
    id             BIGSERIAL PRIMARY KEY,
    username       TEXT NOT NULL UNIQUE,
    nickname       TEXT NOT NULL,
    email          TEXT NOT NULL DEFAULT '',
    password_hash  TEXT NOT NULL,
    member_id      TEXT NOT NULL REFERENCES members(id),
    role           TEXT NOT NULL DEFAULT 'member',
    token_version  BIGINT NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS accounts (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    cls         TEXT NOT NULL,
    "desc"      TEXT NOT NULL DEFAULT '',
    balance     BIGINT NOT NULL DEFAULT 0,
    visibility  TEXT NOT NULL DEFAULT 'Shared',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS goals (
    id           BIGSERIAL PRIMARY KEY,
    name         TEXT NOT NULL,
    current      BIGINT NOT NULL DEFAULT 0,
    target       BIGINT NOT NULL,
    color        TEXT NOT NULL,
    target_date  TEXT
);

CREATE TABLE IF NOT EXISTS transactions (
    id            BIGSERIAL PRIMARY KEY,
    date          TEXT NOT NULL,
    member_id     TEXT NOT NULL,
    tx_type       TEXT NOT NULL,
    amount        BIGINT NOT NULL,
    merchant      TEXT NOT NULL,
    category      TEXT NOT NULL,
    account_id    TEXT NOT NULL,
    source        TEXT NOT NULL,
    reimbursable  BOOLEAN NOT NULL DEFAULT FALSE,
    ndsh          BOOLEAN NOT NULL DEFAULT FALSE,
    items_json    TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS transactions_date_idx ON transactions (date);

CREATE TABLE IF NOT EXISTS recurring_items (
    id          BIGSERIAL PRIMARY KEY,
    kind        TEXT NOT NULL,
    name        TEXT NOT NULL,
    amount      BIGINT NOT NULL,
    day         BIGINT NOT NULL,
    account_id  TEXT NOT NULL,
    category    TEXT NOT NULL,
    paid        BOOLEAN NOT NULL DEFAULT FALSE,
    paused      BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS safety_conditions (
    id     BIGSERIAL PRIMARY KEY,
    label  TEXT NOT NULL,
    done   BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS categories (
    id             TEXT PRIMARY KEY,
    parent_id      TEXT NOT NULL,
    name           TEXT NOT NULL,
    cat_type       BIGINT NOT NULL,
    icon           TEXT NOT NULL DEFAULT '1',
    icon_type      BIGINT NOT NULL DEFAULT 1,
    color          TEXT NOT NULL DEFAULT 'ff9800',
    comment        TEXT NOT NULL DEFAULT '',
    display_order  BIGINT NOT NULL DEFAULT 1,
    visible        BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS merchant_rules (
    keyword        TEXT PRIMARY KEY,
    category_name  TEXT NOT NULL,
    tx_type        TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key    TEXT PRIMARY KEY,
    value  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS product_catalog (
    id               BIGSERIAL PRIMARY KEY,
    item_name        TEXT NOT NULL,
    normalized_name  TEXT NOT NULL,
    category         TEXT NOT NULL,
    store_name       TEXT NOT NULL,
    price            BIGINT NOT NULL,
    qty              BIGINT NOT NULL DEFAULT 1,
    purchased_at     TEXT NOT NULL
);
