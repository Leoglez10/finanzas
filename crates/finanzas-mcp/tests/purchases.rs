//! Products, shops and what the app could do with a movement that these tools could not.
use chrono::NaiveDate;
use finanzas_core::{service, store::Store};
use finanzas_mcp::tools::call;
use serde_json::{json, Value};

fn today() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 26).unwrap() }
fn seed() -> (Store, String) {
    let mut db = Store::open_in_memory().unwrap();
    let card = service::create_account(&mut db, "Nu", false, None, today(), None).unwrap().id;
    (db, format!("Account/p{card}"))
}
fn ok(db: &mut Store, name: &str, args: Value) -> Value { call(db, name, &args, today()).unwrap_or_else(|e| panic!("{name}: {}", e.0)) }

#[test]
fn a_purchase_takes_a_product_and_a_shop() {
    let (mut db, card) = seed();
    let row = ok(&mut db, "add_transaction", json!({"accountId":card,"date":"2026-12-25","amount":-319,"payee":"Philips","product":"OneBlade","shop":"mercadolibre"}));
    assert_eq!((&row["product"], &row["shop"]), (&json!("OneBlade"), &json!("mercadolibre")));
    let row = ok(&mut db, "update_transaction", json!({"id":row["id"],"shop":"online"}));
    assert_eq!((&row["product"], &row["shop"]), (&json!("OneBlade"), &json!("online")));
    let row = ok(&mut db, "update_transaction", json!({"id":row["id"],"shop":null,"product":""}));
    assert_eq!((&row["product"], &row["shop"]), (&json!(""), &json!(null)));
    let many = ok(&mut db, "add_transactions", json!({"transactions":[{"accountId":card,"date":"2026-12-25","amount":-1,"payee":"Amazon","product":"Cable"}]}));
    assert_eq!((&many["transactions"][0]["product"], &many["transactions"][0]["shop"]), (&json!("Cable"), &json!("amazon")));
    assert!(call(&mut db, "add_transaction", &json!({"accountId":card,"date":"2026-12-25","amount":-1,"shop":"ebay"}), today()).unwrap_err().0.contains("shop: expected one of"));
}

#[test]
fn transactions_are_searched_moved_and_uncategorized() {
    let (mut db, card) = seed();
    let bank = ok(&mut db, "create_account", json!({"name":"Banco"}))["id"].clone();
    let group = ok(&mut db, "save_category_group", json!({"name":"Gastos"}))["id"].clone();
    let food = ok(&mut db, "create_category", json!({"groupId":group,"name":"Comida"}))["id"].clone();
    let row = ok(&mut db, "add_transaction", json!({"accountId":card,"date":"2026-12-25","amount":-319,"payee":"Amazon","product":"Café molido","categoryId":food}));
    ok(&mut db, "add_transaction", json!({"accountId":card,"date":"2026-12-25","amount":-5,"payee":"Oxxo"}));
    let found = ok(&mut db, "get_transactions", json!({"startDate":"2026-12-01","endDate":"2026-12-31","search":"cafe"}));
    assert_eq!((&found["total"], &found["transactions"][0]["id"], &found["transactions"][0]["product"]), (&json!(1), &row["id"], &json!("Café molido")));
    let moved = ok(&mut db, "update_transaction", json!({"id":row["id"],"accountId":bank}));
    assert_eq!((&moved["accountId"], &moved["categoryId"]), (&bank, &food));
    let bare = ok(&mut db, "update_transaction", json!({"id":row["id"],"categoryId":null}));
    assert_eq!((&bare["categoryId"], &bare["accountId"]), (&json!(null), &bank));
    assert!(call(&mut db, "update_transaction", &json!({"id":row["id"],"accountId":"Account/p999"}), today()).unwrap_err().0.contains("accountId: not found"));
}

#[test]
fn reads_show_what_the_app_shows() {
    let (mut db, card) = seed();
    ok(&mut db, "add_transaction", json!({"accountId":card,"date":"2026-12-25","amount":-100,"payee":"Oxxo"}));
    ok(&mut db, "add_transaction", json!({"accountId":card,"date":"2026-12-25","amount":40,"payee":"Ana"}));
    let days = ok(&mut db, "get_report", json!({"month":"2026-12"}))["days"].as_array().unwrap().clone();
    assert_eq!(days.len(), 31);
    assert_eq!((&days[23], &days[24]), (&json!({"date":"2026-12-24","netWorth":0.0}), &json!({"date":"2026-12-25","netWorth":-60.0})));
    assert_eq!(ok(&mut db, "get_budget_month", json!({"month":"2026-12"}))["uncategorizedIncome"], json!(40.0));
    ok(&mut db, "save_schedule", json!({"name":"Luz","amount":-10,"accountId":card,"start":"2026-12-28","autoPost":true}));
    assert_eq!(ok(&mut db, "get_upcoming", json!({}))[0]["autoPost"], json!(true));
    let ana = ok(&mut db, "save_family_member", json!({"name":"Ana"}))["id"].clone();
    ok(&mut db, "save_family_card", json!({"memberId":ana,"alias":"BBVA","lastFour":"1234"}));
    assert!(!ok(&mut db, "list_family", json!({})).to_string().contains("1234"), "card digits stay out of answers");
    ok(&mut db, "set_card_terms", json!({"accountId":card}));
    ok(&mut db, "update_account", json!({"accountId":card,"lastFour":"9876"}));
    assert!(!ok(&mut db, "get_debts", json!({})).to_string().contains("9876"), "card digits stay out of answers");
}

#[test]
fn a_merchant_gets_its_own_image() {
    let mut db = Store::open_in_memory().unwrap();
    let file = std::env::temp_dir().join(format!("finanzas-logo-{}.svg", std::process::id()));
    std::fs::write(&file, "<svg xmlns='http://www.w3.org/2000/svg'/>").unwrap();
    assert_eq!(ok(&mut db, "set_logo", json!({"name":"HBO Máx","imagePath":file})), json!({"name":"HBO Máx","hasLogo":true}));
    assert_eq!(ok(&mut db, "list_logos", json!({})), json!(["hbo max"]));
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
    for bad in [json!({"name":"X"}), json!({"name":"X","imageUrl":"http://a.b/c.png"}), json!({"name":"X","imageUrl":"https://a.b","remove":true})] {
        assert!(call(&mut db, "set_logo", &bad, today).is_err(), "{bad}");
    }
    ok(&mut db, "set_logo", json!({"name":"hbo max","remove":true}));
    assert_eq!(ok(&mut db, "list_logos", json!({})), json!([]));
    std::fs::remove_file(file).unwrap();
}
