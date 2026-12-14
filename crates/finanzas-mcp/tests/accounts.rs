use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::json;

#[test]
fn update_and_delete_account_and_list_their_type() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let id = format!("Account/p{}", service::create_account(&mut db, "Banco", false, None, today, None).unwrap().id);

    let edited = call(&mut db, "update_account", &json!({"accountId": id, "name": "Efectivo", "type": "cash"}), today).unwrap();
    assert_eq!((edited["name"].as_str(), edited["type"].as_str()), (Some("Efectivo"), Some("cash")));
    assert_eq!(call(&mut db, "list_accounts", &json!({}), today).unwrap()[0]["type"], json!("cash"));
    assert!(call(&mut db, "update_account", &json!({"accountId": id, "type": "nope"}), today).is_err());

    // A rejected edit changes nothing.
    assert!(call(&mut db, "update_account", &json!({"accountId": id, "name": "Otro", "type": "debit", "lastFour": "12"}), today).is_err());
    let kept = call(&mut db, "list_accounts", &json!({}), today).unwrap();
    assert_eq!((kept[0]["name"].as_str(), kept[0]["type"].as_str()), (Some("Efectivo"), Some("cash")));

    call(&mut db, "delete_account", &json!({"accountId": id}), today).unwrap();
    assert_eq!(call(&mut db, "list_accounts", &json!({}), today).unwrap(), json!([]));
}
