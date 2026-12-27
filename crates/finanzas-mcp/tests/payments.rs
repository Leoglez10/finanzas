//! "I have to pay X before Friday" and "I already paid it", from the tools.
use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::{json, Value};

fn today() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 21).unwrap() }
fn run(db: &mut Store, name: &str, args: Value) -> Value { call(db, name, &args, today()).unwrap() }
fn fail(db: &mut Store, name: &str, args: Value) -> String { call(db, name, &args, today()).unwrap_err().to_string() }

#[test]
fn a_one_off_payment_without_account_is_paid_with_the_real_details() {
    let mut db = Store::open_in_memory().unwrap();
    let bank = format!("Account/p{}", service::create_account(&mut db, "BBVA", false, Some(100_000), today(), None).unwrap().id);
    let saved = run(&mut db, "save_schedule", json!({"name": "Camión", "amount": -600, "start": "2026-12-31", "once": true}));
    assert_eq!((&saved["once"], &saved["accountId"], &saved["nextDate"]), (&json!(true), &Value::Null, &json!("2026-12-31")));
    assert_eq!(fail(&mut db, "post_schedule", json!({"id": saved["id"]})), "Elige de dónde salió el dinero");
    assert_eq!(fail(&mut db, "post_schedule", json!({"id": saved["id"], "accountId": "Account/p99"})), "accountId: not found");
    assert_eq!(fail(&mut db, "post_schedule", json!({"id": saved["id"], "familyCardId": "FamilyCard/p99"})), "familyCardId: not found");
    let entry = run(&mut db, "post_schedule", json!({"id": saved["id"], "accountId": bank, "amount": 580, "date": "2026-12-28"}));
    assert_eq!((&entry["amount"], &entry["date"], &entry["accountId"]), (&json!(-580.0), &json!("2026-12-28"), &json!(bank)));
    assert_eq!(run(&mut db, "get_upcoming", json!({"days": 365})), json!([]));
}

#[test]
fn a_family_member_can_be_who_gave_the_money() {
    let mut db = Store::open_in_memory().unwrap();
    let mom = run(&mut db, "save_family_member", json!({"name": "Mama"}))["id"].clone();
    let cash = run(&mut db, "save_family_card", json!({"memberId": mom, "alias": "Cartera", "cash": true}))["id"].clone();
    let saved = run(&mut db, "save_schedule", json!({"name": "Boleto", "amount": -1802, "start": "2027-01-05", "once": true}));
    let charge = run(&mut db, "post_schedule", json!({"id": saved["id"], "familyCardId": cash}));
    assert_eq!((&charge["amount"], &charge["paidWith"], &charge["shares"]), (&json!(1802.0), &json!("Cartera"), &json!([{"memberId": null, "amount": 1802.0}])));
    assert_eq!(fail(&mut db, "save_schedule", json!({"name": "X", "amount": -1, "start": "2026-12-31", "autoPost": true})), "Elige una cuenta para registrarlo automáticamente");
}

#[test]
fn what_someone_else_pays_is_not_the_users_to_pay() {
    let mut db = Store::open_in_memory().unwrap();
    let mom = run(&mut db, "save_family_member", json!({"name": "Mamá"}))["id"].clone();
    let card = run(&mut db, "create_account", json!({"name": "Nu", "openingBalance": -2734.5}))["id"].clone();
    let debt = run(&mut db, "set_payer", json!({"accountId": card, "memberId": mom, "amount": 1500}));
    assert_eq!((&debt["debt"], &debt["myShare"], &debt["paidBy"]["name"], &debt["paidBy"]["amount"]), (&json!(2734.5), &json!(1234.5), &json!("Mamá"), &json!(1500.0)));
    assert_eq!(run(&mut db, "get_debts", json!({}))["myTotal"], json!(1234.5));
    let ticket = run(&mut db, "save_schedule", json!({"name": "Boleto NSQK", "amount": -1802, "start": "2027-01-05", "once": true}))["id"].clone();
    assert_eq!(run(&mut db, "get_upcoming", json!({}))[0]["myShare"], json!(-1802.0));
    // No amount: they pay everything.
    assert_eq!(run(&mut db, "set_payer", json!({"scheduleId": ticket, "memberId": mom}))["myShare"], json!(0.0));
    let next = run(&mut db, "get_upcoming", json!({}))[0].clone();
    assert_eq!((&next["amount"], &next["myShare"], &next["paidBy"]["name"]), (&json!(-1802.0), &json!(0.0), &json!("Mamá")));
    let goal = run(&mut db, "save_wish", json!({"name": "NSQK", "price": 1802}))["id"].clone();
    assert_eq!(run(&mut db, "set_payer", json!({"wishId": goal, "memberId": mom}))["myShare"], json!(0.0));
    assert_eq!(run(&mut db, "set_payer", json!({"wishId": goal, "remove": true}))["myShare"], json!(1802.0));
    assert_eq!(fail(&mut db, "set_payer", json!({"memberId": mom})), "Give exactly one of scheduleId, wishId or accountId");
    assert_eq!(fail(&mut db, "set_payer", json!({"wishId": goal, "scheduleId": ticket, "memberId": mom})), "Give exactly one of scheduleId, wishId or accountId");
    assert_eq!(fail(&mut db, "set_payer", json!({"wishId": goal})), "memberId: required");
}
