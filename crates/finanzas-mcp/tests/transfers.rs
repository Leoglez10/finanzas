use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::json;

#[test]
fn save_transfer_creates_and_rewrites_both_sides() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let a = service::create_account(&mut db, "Banco", false, None, today, None).unwrap().id;
    let b = service::create_account(&mut db, "Nu", false, None, today, None).unwrap().id;
    let (a, b) = (format!("Account/p{a}"), format!("Account/p{b}"));

    let made = call(&mut db, "save_transfer", &json!({"fromAccountId": a, "toAccountId": b, "amount": 50, "date": "2026-12-10"}), today).unwrap();
    assert_eq!((made["from"]["amount"].as_f64(), made["to"]["amount"].as_f64()), (Some(-50.0), Some(50.0)));
    assert_eq!(made["from"]["transferAccountId"], json!(b));

    let again = call(&mut db, "save_transfer", &json!({"id": made["to"]["id"], "fromAccountId": b, "toAccountId": a, "amount": 20, "date": "2026-12-11"}), today).unwrap();
    assert_eq!(again["from"]["accountId"], json!(b));
    assert_eq!(again["from"]["amount"].as_f64(), Some(-20.0));
}
