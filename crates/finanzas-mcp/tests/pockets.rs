use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::{json, Value};

fn today() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 22).unwrap() }
fn run(db: &mut Store, name: &str, args: Value) -> Value { call(db, name, &args, today()).unwrap() }

#[test]
fn a_pocket_is_created_filled_and_listed_from_tools() {
    let mut db = Store::open_in_memory().unwrap();
    let nu = format!("Account/p{}", service::create_account(&mut db, "Nu", false, Some(100_000), today(), None).unwrap().id);
    let pocket = run(&mut db, "create_pocket", json!({"accountId": nu, "name": "Ahorro"}));
    assert_eq!((&pocket["pocketOf"], &pocket["offBudget"]), (&json!(nu), &json!(true)));
    run(&mut db, "save_transfer", json!({"fromAccountId": nu, "toAccountId": pocket["id"], "amount": 900, "date": "2026-12-22"}));
    let rows = run(&mut db, "list_accounts", json!({}));
    assert_eq!((&rows[0]["pocketOf"], &rows[1]["pocketOf"], &rows[1]["balance"]), (&Value::Null, &json!(nu), &json!(900.0)));
    assert!(call(&mut db, "create_pocket", &json!({"accountId": pocket["id"], "name": "X"}), today()).is_err());
}
