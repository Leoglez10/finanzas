use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::json;

#[test]
fn subscriptions_report_calendar_and_export() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let bank = format!("Account/p{}", service::create_account(&mut db, "Banco", false, Some(1_000), today, None).unwrap().id);
    call(&mut db, "save_schedule", &json!({"name": "Spotify", "amount": -10, "accountId": bank, "frequency": "monthly", "start": "2026-12-20"}), today).unwrap();
    call(&mut db, "add_transaction", &json!({"accountId": bank, "amount": -3, "payee": "Café", "date": "2026-12-10"}), today).unwrap();

    let subs = call(&mut db, "get_subscriptions", &json!({}), today).unwrap();
    assert_eq!((subs["monthly"].as_f64(), subs["yearly"].as_f64(), subs["subscriptions"][0]["name"].as_str()), (Some(10.0), Some(120.0), Some("Spotify")));
    let report = call(&mut db, "get_report", &json!({}), today).unwrap();
    assert_eq!(report["payees"][0]["name"], json!("Café"));
    let calendar = call(&mut db, "get_calendar", &json!({"month": "2026-12"}), today).unwrap();
    assert_eq!(calendar[0]["date"], json!("2026-12-20"));
    assert!(call(&mut db, "export_csv", &json!({}), today).unwrap()["csv"].as_str().unwrap().contains("Café"));
}
