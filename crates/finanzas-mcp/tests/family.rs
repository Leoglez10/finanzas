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

#[test]
fn a_shared_expense_can_be_written_and_read() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    let mut run = |name: &str, args: serde_json::Value| call(&mut db, name, &args, today);
    let mom = run("save_family_member", json!({"name": "Mamá"})).unwrap()["id"].clone();
    let brother = run("save_family_member", json!({"name": "Hermano"})).unwrap()["id"].clone();
    let group = run("save_category_group", json!({"name": "Salud"})).unwrap()["id"].clone();
    let gym = run("create_category", json!({"groupId": group, "name": "Gym"})).unwrap()["id"].clone();
    assert!(run("save_family_card", json!({"memberId": mom, "alias": "Cartera", "cash": true, "lastFour": "0042"})).is_err());
    let cash = run("save_family_card", json!({"memberId": mom, "alias": "Cartera Mamá", "cash": true})).unwrap();
    assert_eq!(cash["cash"], true);

    let shares = json!([{"memberId": null, "amount": 550}, {"memberId": brother, "amount": 550}]);
    let draft = json!({"memberId": mom, "name": "Gym", "amount": 1100, "cardId": cash["id"], "start": "2026-12-15", "shares": shares, "categoryId": gym});
    let sub = run("save_family_subscription", draft.clone()).unwrap();
    assert_eq!((sub["shares"].to_string(), &sub["categoryId"]), (json!([{"amount":550.0,"memberId":null},{"amount":550.0,"memberId":brother}]).to_string(), &gym));
    let mut edit = draft; edit["id"] = sub["id"].clone();
    edit.as_object_mut().unwrap().remove("shares"); edit.as_object_mut().unwrap().remove("categoryId");
    assert_eq!(run("save_family_subscription", edit).unwrap()["shares"], sub["shares"], "omitting the split keeps it");

    let charge = run("post_family_subscription", json!({"memberId": mom, "id": sub["id"]})).unwrap();
    assert_eq!((&charge["shares"], &charge["categoryId"], &charge["ownMoney"]), (&sub["shares"], &gym, &json!(false)));
    let subs = run("get_subscriptions", json!({})).unwrap();
    assert_eq!((&subs["monthly"], &subs["coveredMonthly"], &subs["subscriptions"][0]["covered"]), (&json!(0.0), &json!(550.0), &json!(550.0)));
    let report = run("get_report", json!({})).unwrap();
    assert_eq!((&report["months"][11]["spending"], &report["months"][11]["covered"], &report["categories"][0]["covered"]), (&json!(0.0), &json!(550.0), &json!(550.0)));
    let family = run("list_family", json!({})).unwrap();
    assert_eq!((&family[0]["owes"], family[1]["covered"].as_array().unwrap().len()), (&json!(0.0), 2));

    let edit = |shares| json!({"memberId": mom, "id": charge["id"], "name": "Gym", "amount": 1100, "shares": shares});
    assert!(run("save_family_charge", edit(json!([{"amount": 5}]))).is_err());
    let cleared = run("save_family_charge", edit(json!([]))).unwrap();
    assert_eq!((&cleared["shares"], &cleared["categoryId"]), (&json!([]), &gym), "only the key given changes");
}

#[test]
fn save_schedule_cannot_touch_a_family_subscription_nor_stop_automatic_payments() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 21).unwrap();
    let bank = format!("Account/p{}", service::create_account(&mut db, "Banco", false, Some(100_000), today, None).unwrap().id);
    let mut run = |name: &str, args: serde_json::Value| call(&mut db, name, &args, today);
    let mom = run("save_family_member", json!({"name": "Mamá"})).unwrap()["id"].clone();
    let card = run("save_family_card", json!({"memberId": mom, "alias": "Visa"})).unwrap()["id"].clone();
    let sub = run("save_family_subscription", json!({"memberId": mom, "cardId": card, "name": "Gym", "amount": 1100, "start": "2026-12-21", "shares": [{"memberId": null, "amount": 700}]})).unwrap();
    assert_eq!(run("get_calendar", json!({"month": "2027-01"})).unwrap(), json!([{"date": "2027-01-21", "kind": "family", "name": "Gym", "amount": 1100.0, "payer": "Mamá"}]));
    let before = run("list_family", json!({})).unwrap();

    let error = run("save_schedule", json!({"id": sub["id"], "name": "Gym", "amount": -500, "accountId": bank, "start": "2026-12-21", "autoPost": true})).unwrap_err();
    assert_eq!(error.0, "id: not found");
    assert_eq!(run("list_family", json!({})).unwrap(), before);
    run("save_schedule", json!({"name": "Renta", "amount": -10, "accountId": bank, "start": "2026-12-01", "autoPost": true})).unwrap();
    assert_eq!(run("list_accounts", json!({})).unwrap()[0]["balance"], 990.0);
}

#[test]
fn what_you_buy_for_someone_is_recorded_like_any_purchase() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
    let nu = format!("Account/p{}", service::create_account(&mut db, "Nu", false, Some(100_000), today, None).unwrap().id);
    let group = service::save_category_group(&mut db, None, "Gustitos").unwrap().id;
    let family = format!("Category/p{}", service::create_category(&mut db, group, "Familia").unwrap().id);
    let mut run = |tool: &str, args: serde_json::Value| call(&mut db, tool, &args, today);
    let bruno = run("save_family_member", json!({"name": "Bruno"})).unwrap()["id"].clone();
    let card = run("save_family_card", json!({"memberId": bruno, "alias": "Visa"})).unwrap()["id"].clone();

    let shirt = json!({"memberId": bruno, "name": "H&M", "amount": 699, "accountId": nu, "product": "Playera", "shop": "physical", "categoryId": family, "notes": "Cobro de $948"});
    let charge = run("save_family_charge", shirt.clone()).unwrap();
    assert_eq!((charge["name"].as_str(), charge["product"].as_str()), (Some("H&M"), Some("Playera")));
    let moved = |list: &serde_json::Value| { let t = &list["transactions"][0]; ["payee", "product", "shop", "category", "notes"].map(|k| t[k].as_str().unwrap_or("").to_owned()) };
    let day = json!({"startDate": "2026-12-27", "endDate": "2026-12-27", "search": "H&M"});
    let list = run("get_transactions", day.clone()).unwrap();
    assert_eq!(moved(&list), ["H&M", "Playera", "physical", "Familia", "Cobro de $948"]);
    assert_eq!(list["transactions"][0]["id"], charge["transactionId"]);

    // An edit changes only what it names.
    run("save_family_charge", json!({"memberId": bruno, "id": charge["id"], "name": "H&M", "amount": 749, "product": "Playera negra"})).unwrap();
    assert_eq!(moved(&run("get_transactions", day.clone()).unwrap()), ["H&M", "Playera negra", "physical", "Familia", "Cobro de $948"]);
    // A wrong value saves nothing, and what a relative pays has no movement of yours to describe.
    let mut wrong = shirt.clone(); wrong["shop"] = json!("mall");
    assert!(run("save_family_charge", wrong).is_err());
    let refused = run("save_family_charge", json!({"memberId": bruno, "name": "H&M", "amount": 5, "cardId": card, "product": "Playera"})).unwrap_err().0;
    assert!(refused.contains("accountId"), "{refused}");
    assert_eq!(run("list_family", json!({})).unwrap()[0]["charges"].as_array().unwrap().len(), 1);
}
