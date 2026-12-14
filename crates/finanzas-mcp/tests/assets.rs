use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::json;

#[test]
fn loans_and_investments_round_trip() {
    let mut db = Store::open_in_memory().unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let car = format!("Account/p{}", service::create_account(&mut db, "Auto", false, None, today, None).unwrap().id);
    let fund = format!("Account/p{}", service::create_account(&mut db, "Cetes", true, Some(10_000), today, None).unwrap().id);
    call(&mut db, "update_account", &json!({"accountId": fund, "type": "investment"}), today).unwrap();

    call(&mut db, "update_account", &json!({"accountId": car, "type": "loan"}), today).unwrap();
    call(&mut db, "save_loan", &json!({"accountId": car, "principal": 1200, "annualRate": 12, "monthlyPayment": 100, "startDate": "2026-01-01"}), today).unwrap();
    call(&mut db, "save_investment_value", &json!({"accountId": fund, "value": 110}), today).unwrap();

    let all = call(&mut db, "get_assets", &json!({"extraPayment": 50}), today).unwrap();
    assert_eq!((all["loans"][0]["owed"].as_f64(), all["loans"][0]["principal"].as_f64(), all["loans"][0]["annualRate"].as_f64()), (Some(1200.0), Some(1200.0), Some(12.0)));
    assert!(all["loans"][0]["monthsLeft"].as_u64().unwrap() < 13);
    assert_eq!((all["investments"][0]["contributed"].as_f64(), all["investments"][0]["gain"].as_f64()), (Some(100.0), Some(10.0)));

    call(&mut db, "save_loan", &json!({"accountId": car, "remove": true}), today).unwrap();
    call(&mut db, "save_investment_value", &json!({"accountId": fund, "remove": true}), today).unwrap();
    let all = call(&mut db, "get_assets", &json!({}), today).unwrap();
    assert_eq!((all["loans"].as_array().unwrap().len(), all["investments"][0]["gain"].as_f64()), (0, Some(0.0)));
}
