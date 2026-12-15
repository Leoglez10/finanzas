use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::json;

#[test]
fn family_can_be_managed_end_to_end() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let bank = format!("Account/p{}", service::create_account(&mut db, "Banco", false, Some(100_000), today, None).unwrap().id);

    let mom = call(&mut db, "save_family_member", &json!({"name": "Mama"}), today).unwrap()["id"].clone();
    call(&mut db, "save_family_member", &json!({"id": mom, "name": "Mamá"}), today).unwrap();
    let card = call(&mut db, "save_family_card", &json!({"memberId": mom, "alias": "Visa", "lastFour": "0042"}), today).unwrap()["id"].clone();
    let charge = call(&mut db, "save_family_charge", &json!({"memberId": mom, "name": "Súper", "amount": 5, "accountId": bank}), today).unwrap()["id"].clone();
    call(&mut db, "save_family_charge", &json!({"memberId": mom, "id": charge, "name": "Mercado", "amount": 7}), today).unwrap();

    let list = call(&mut db, "list_family", &json!({}), today).unwrap();
    assert_eq!((list[0]["name"].as_str(), list[0]["owes"].as_f64(), list[0]["charges"][0]["name"].as_str()), (Some("Mamá"), Some(7.0), Some("Mercado")));
    assert!(!list.to_string().contains("0042"), "card digits stay out of responses");

    call(&mut db, "set_family_reimbursed", &json!({"memberId": mom, "id": charge, "accountId": bank}), today).unwrap();
    assert_eq!(call(&mut db, "list_family", &json!({}), today).unwrap()[0]["owes"].as_f64(), Some(0.0));
    assert!(call(&mut db, "delete_family_member", &json!({"id": mom}), today).is_err());
    call(&mut db, "delete_family_charge", &json!({"memberId": mom, "id": charge}), today).unwrap();
    call(&mut db, "delete_family_card", &json!({"memberId": mom, "id": card}), today).unwrap();
    call(&mut db, "delete_family_member", &json!({"id": mom}), today).unwrap();
    assert_eq!(call(&mut db, "list_family", &json!({}), today).unwrap(), json!([]));
}
