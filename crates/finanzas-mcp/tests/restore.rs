//! Tools that undo or finish what the app also lets you undo: wishes, schedules, family subscriptions, debit-card marks.
use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::{json, Value};

fn today() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 14).unwrap() }
fn run(db: &mut Store, name: &str, args: Value) -> Value { call(db, name, &args, today()).unwrap() }
fn bank(db: &mut Store) -> String { format!("Account/p{}", service::create_account(db, "Banco", false, Some(100_000), today(), None).unwrap().id) }

#[test]
fn restore_wish_unarchives_but_never_a_completed_goal() {
    let mut db = Store::open_in_memory().unwrap();
    let account = bank(&mut db);
    let wish = run(&mut db, "save_wish", json!({"name": "Bici", "price": 100}))["id"].clone();
    assert_eq!(run(&mut db, "archive_wish", json!({"id": wish}))["archived"], json!(true));
    assert_eq!(run(&mut db, "restore_wish", json!({"id": wish}))["archived"], json!(false));
    assert!(call(&mut db, "restore_wish", &json!({"id": "Wish/p999"}), today()).is_err());

    run(&mut db, "complete_wish", json!({"id": wish, "accountId": account}));
    let error = call(&mut db, "restore_wish", &json!({"id": wish}), today()).unwrap_err().to_string();
    assert!(error.contains("completada"), "{error}");
}

#[test]
fn restore_schedule_undoes_a_skip_and_refuses_a_missing_one() {
    let mut db = Store::open_in_memory().unwrap();
    let account = bank(&mut db);
    let schedule = run(&mut db, "save_schedule", json!({"name": "Gym", "amount": -550, "accountId": account, "start": "2026-12-20"}))["id"].clone();
    let skipped = run(&mut db, "skip_schedule", json!({"id": schedule}));
    assert_eq!(skipped["previousNextDate"], json!("2026-12-20"));
    assert_eq!(run(&mut db, "list_schedules", json!({}))[0]["nextDate"], json!("2027-01-20"));

    let restored = run(&mut db, "restore_schedule", json!({"id": schedule, "nextDate": skipped["previousNextDate"]}));
    assert_eq!((restored["nextDate"].as_str(), restored["completed"].as_bool()), (Some("2026-12-20"), Some(false)));
    assert_eq!(run(&mut db, "list_schedules", json!({}))[0]["nextDate"], json!("2026-12-20"));
    assert!(call(&mut db, "restore_schedule", &json!({"id": "Schedule/p999", "nextDate": "2026-12-20"}), today()).is_err());
    assert!(call(&mut db, "restore_schedule", &json!({"id": schedule}), today()).is_err(), "nextDate is required");
}

#[test]
fn family_subscription_can_be_posted_and_stopped() {
    let mut db = Store::open_in_memory().unwrap();
    let account = bank(&mut db);
    let member = run(&mut db, "save_family_member", json!({"name": "Mamá"}))["id"].clone();
    let sub = run(&mut db, "save_family_subscription", json!({"memberId": member, "name": "HBO", "amount": 199, "accountId": account, "start": "2026-12-20"}))["id"].clone();

    let charge = run(&mut db, "post_family_subscription", json!({"memberId": member, "id": sub}));
    assert_eq!((charge["name"].as_str(), charge["amount"].as_f64(), charge["ownMoney"].as_bool()), (Some("HBO"), Some(199.0), Some(true)));
    assert_eq!(run(&mut db, "get_transactions", json!({"accountId": account, "startDate": "2026-01-01", "endDate": "2026-12-31"}))["total"], json!(2), "opening balance plus the charge");

    run(&mut db, "stop_family_subscription", json!({"memberId": member, "id": sub}));
    assert!(call(&mut db, "post_family_subscription", &json!({"memberId": member, "id": sub}), today()).is_err(), "a stopped subscription stays stopped");
    let other = run(&mut db, "save_family_member", json!({"name": "Papá"}))["id"].clone();
    assert!(call(&mut db, "stop_family_subscription", &json!({"memberId": other, "id": sub}), today()).is_err(), "only its own member");
}

#[test]
fn debit_cards_are_marked_listed_hidden_and_cleared() {
    let mut db = Store::open_in_memory().unwrap();
    let account = bank(&mut db);
    assert_eq!(run(&mut db, "get_debit_cards", json!({})), json!([]));
    run(&mut db, "set_debit_card", json!({"accountId": account, "value": "1234"}));
    assert_eq!(run(&mut db, "get_debit_cards", json!({})), json!([{"accountId": account, "value": "1234"}]));
    run(&mut db, "set_debit_card", json!({"accountId": account, "value": "hidden"}));
    assert_eq!(run(&mut db, "get_debit_cards", json!({}))[0]["value"], json!("hidden"));
    assert!(call(&mut db, "set_debit_card", &json!({"accountId": account, "value": "12"}), today()).is_err());
    assert!(call(&mut db, "set_debit_card", &json!({"accountId": "Account/p999", "value": "1234"}), today()).is_err());
    run(&mut db, "set_debit_card", json!({"accountId": account, "value": null}));
    assert_eq!(run(&mut db, "get_debit_cards", json!({})), json!([]));
}
