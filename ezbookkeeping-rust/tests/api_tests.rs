use rusqlite::Connection;
use serde_json::json;

#[path = "../src/db.rs"]
mod db;
#[path = "../src/models.rs"]
mod models;

use models::{CreateMemberReq, CreateTransactionReq, DepositGoalReq, ReceiptLineItem};

#[test]
fn test_init_and_transaction_flow() {
    let conn = Connection::open_in_memory().expect("open in-memory db");
    db::init_db(&conn).expect("init db");

    let initial = db::get_full_state(&conn).expect("get state");
    assert_eq!(initial.members.len(), 2);
    assert_eq!(initial.accounts.len(), 4);
    assert_eq!(initial.goals.len(), 4);
    assert_eq!(initial.recurring_items.len(), 9);

    let living_before = initial
        .accounts
        .iter()
        .find(|a| a.id == "living")
        .expect("living account")
        .balance;

    let req = CreateTransactionReq {
        date: "2026-12-01".to_string(),
        member_id: "anujin".to_string(),
        tx_type: "expense".to_string(),
        amount: 25000,
        merchant: "Номин".to_string(),
        category: "Хүнс".to_string(),
        account_id: "living".to_string(),
        source: "QR".to_string(),
        reimbursable: false,
        ndsh: false,
        items: vec![ReceiptLineItem {
            name: "Сүү 1л".to_string(),
            qty: 2,
            price: 4500,
            category: "Хүнс".to_string(),
            low_conf: false,
        }],
    };

    let tx_id = db::insert_transaction(&conn, &req).expect("insert tx");
    assert!(tx_id > 0);

    let after = db::get_full_state(&conn).expect("get state after");
    let living_after = after
        .accounts
        .iter()
        .find(|a| a.id == "living")
        .expect("living account")
        .balance;

    assert_eq!(living_after, living_before - 25000);
    assert_eq!(after.transactions.len(), 1);
    assert_eq!(after.transactions[0].items.len(), 1);
    assert_eq!(json!(after.transactions[0].merchant), json!("Номин"));

    let dep: DepositGoalReq = serde_json::from_str(r#"{"amount": 200000}"#).expect("parse deposit");
    db::deposit_goal(&conn, 1, dep.amount).expect("deposit goal");
    let after_goal = db::get_full_state(&conn).expect("get state after goal");
    assert_eq!(after_goal.goals[0].current, 8700000);

    let mem_req: CreateMemberReq =
        serde_json::from_str(r#"{"name": "Болд", "role": "member"}"#).expect("parse member");
    let mem_id = db::insert_member(&conn, &mem_req.name, &mem_req.role).expect("insert member");
    assert!(mem_id.starts_with("m_"));
    let after_mem = db::get_full_state(&conn).expect("get state after member");
    assert_eq!(after_mem.members.len(), 3);
}

#[test]
fn test_custom_category_and_similar_merge() {
    let conn = Connection::open_in_memory().expect("open in-memory db");
    db::init_db(&conn).expect("init db");

    // 1. Add custom expense category "coffee"
    let coffee_cat = db::insert_category(&conn, 2, "200", "coffee", "1", "ff9800", "")
        .expect("insert coffee category");
    assert_eq!(coffee_cat.name, "coffee");
    assert_eq!(db::category_name_by_id_db(&conn, &coffee_cat.id), "coffee");
    assert_eq!(
        db::category_id_by_name_db(&conn, "coffee", "expense"),
        coffee_cat.id
    );

    // 2. Insert 2 older coffee transactions categorized as "Хүнс" and 1 unrelated transaction
    let tx1 = db::insert_transaction(
        &conn,
        &CreateTransactionReq {
            date: "2026-11-28 09:15".to_string(),
            member_id: "baysaa".to_string(),
            tx_type: "expense".to_string(),
            amount: 2500,
            merchant: "qpay 596159143908309 Улаанбаатар Кофе Калчур 2500 [Данс: 5111821335]"
                .to_string(),
            category: "Хүнс".to_string(),
            account_id: "living".to_string(),
            source: "PDF Import".to_string(),
            reimbursable: false,
            ndsh: false,
            items: vec![],
        },
    )
    .expect("insert tx1");

    let tx2 = db::insert_transaction(
        &conn,
        &CreateTransactionReq {
            date: "2026-11-29 14:20".to_string(),
            member_id: "baysaa".to_string(),
            tx_type: "expense".to_string(),
            amount: 4500,
            merchant: "qpay 888777666555444 Улаанбаатар Кофе Калчур 4500 [Данс: 5111821335]"
                .to_string(),
            category: "Хүнс".to_string(),
            account_id: "living".to_string(),
            source: "PDF Import".to_string(),
            reimbursable: false,
            ndsh: false,
            items: vec![],
        },
    )
    .expect("insert tx2");

    let _other = db::insert_transaction(
        &conn,
        &CreateTransactionReq {
            date: "2026-11-29 18:00".to_string(),
            member_id: "baysaa".to_string(),
            tx_type: "expense".to_string(),
            amount: 35000,
            merchant: "Номин Супермаркет".to_string(),
            category: "Хүнс".to_string(),
            account_id: "living".to_string(),
            source: "PDF Import".to_string(),
            reimbursable: false,
            ndsh: false,
            items: vec![],
        },
    )
    .expect("insert other");

    // 3. Update tx1 to "coffee"
    let updated = db::update_transaction(
        &conn,
        tx1,
        &CreateTransactionReq {
            date: "2026-11-28 09:15".to_string(),
            member_id: "baysaa".to_string(),
            tx_type: "expense".to_string(),
            amount: 2500,
            merchant: "qpay 596159143908309 Улаанбаатар Кофе Калчур 2500 [Данс: 5111821335]"
                .to_string(),
            category: "coffee".to_string(),
            account_id: "living".to_string(),
            source: "ezBookkeeping".to_string(),
            reimbursable: false,
            ndsh: false,
            items: vec![],
        },
    )
    .expect("update tx1");
    assert!(updated);

    // 4. Find similar transactions (should find tx2, not tx1 and not Номин)
    let (kw, ids, _sample) = db::find_similar_transactions(
        &conn,
        "qpay 596159143908309 Улаанбаатар Кофе Калчур 2500 [Данс: 5111821335]",
        "coffee",
        Some(tx1),
    )
    .expect("find similar");
    assert_eq!(kw, "улаанбаатар кофе калчур");
    assert_eq!(ids, vec![tx2]);

    // 5. Merge similar transactions & save merchant rule
    let (merged_kw, count) = db::merge_similar_transactions_category(
        &conn,
        "qpay 596159143908309 Улаанбаатар Кофе Калчур 2500 [Данс: 5111821335]",
        "coffee",
        "expense",
    )
    .expect("merge similar");
    assert_eq!(merged_kw, "улаанбаатар кофе калчур");
    assert_eq!(count, 1);

    let state = db::get_full_state(&conn).expect("state after merge");
    let tx2_row = state
        .transactions
        .iter()
        .find(|t| t.id == tx2)
        .expect("tx2 present");
    assert_eq!(tx2_row.category, "coffee");

    // 6. Future merchant rule lookup matches new qpay ref
    let rule = db::lookup_merchant_rule(
        &conn,
        "qpay 111222333444555 Улаанбаатар Кофе Калчур 6000 [Данс: 5111821335]",
    );
    assert_eq!(rule, Some(("coffee".to_string(), "expense".to_string())));
}
