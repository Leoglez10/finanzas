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

#[test]
fn the_category_of_a_transfer_is_kept_when_omitted_and_removed_with_null() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let account = |db: &mut Store, name: &str, off: bool| format!("Account/p{}", service::create_account(db, name, off, None, today, None).unwrap().id);
    let (bank, cash, fund) = (account(&mut db, "Banco", false), account(&mut db, "Cartera", false), account(&mut db, "Fondo", true));
    let group = service::save_category_group(&mut db, None, "Metas").unwrap().id;
    let category = format!("Category/p{}", service::create_category(&mut db, group, "Ahorro").unwrap().id);
    let mut args = json!({"fromAccountId": bank, "toAccountId": fund, "amount": 50, "date": "2026-12-10", "categoryId": category});
    args["id"] = call(&mut db, "save_transfer", &args, today).unwrap()["from"]["id"].clone();
    let mut save = |args: &serde_json::Value| call(&mut db, "save_transfer", args, today).unwrap()["from"]["categoryId"].clone();

    args.as_object_mut().unwrap().remove("categoryId");
    assert_eq!(save(&args), json!(category));
    args["categoryId"] = json!(null);
    assert_eq!(save(&args), json!(null));
    args["categoryId"] = json!(category);
    save(&args);
    args.as_object_mut().unwrap().remove("categoryId");
    args["toAccountId"] = json!(cash);
    assert_eq!(save(&args), json!(null));
}

#[test]
fn an_unknown_category_is_reported_as_the_category() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let bank = service::create_account(&mut db, "Banco", false, None, today, None).unwrap().id;
    let fund = service::create_account(&mut db, "Fondo", true, None, today, None).unwrap().id;
    let args = json!({"fromAccountId": format!("Account/p{bank}"), "toAccountId": format!("Account/p{fund}"), "amount": 1, "date": "2026-12-10", "categoryId": "Category/p999"});
    let error = call(&mut db, "save_transfer", &args, today).unwrap_err();
    assert!(error.0.contains("La categoría no existe"), "{}", error.0);
}
