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
