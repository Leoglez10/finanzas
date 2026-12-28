//! "Créame un widget de esto y esto": what an agent can do with Resumen.
use chrono::NaiveDate;
use finanzas_core::{service, store::Store, CategoryGroup};
use finanzas_mcp::tools::call;
use serde_json::{json, Value};

fn today() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 26).unwrap() }
fn seed() -> (Store, String) {
    let mut db = Store::open_in_memory().unwrap();
    let bank = service::create_account(&mut db, "Banco", false, Some(100_000), today(), None).unwrap().id;
    let group = db.insert_category_group(&CategoryGroup { id: 0, name: "Gastos".into(), is_income: false, sort_order: 0.0 }).unwrap();
    let food = service::create_category(&mut db, group, "Comida").unwrap().id;
    for (payee, amount) in [("Tacos", -12_050), ("Súper", -30_000)] {
        service::add_entry(&db, service::NewEntry { date: today(), amount, account_id: bank, payee: Some(payee.into()), category_id: Some(food), notes: String::new(), cleared: true, ..Default::default() }).unwrap();
    }
    (db, format!("Category/p{food}"))
}
fn ok(db: &mut Store, name: &str, args: Value) -> Value { call(db, name, &args, today()).unwrap_or_else(|e| panic!("{name}: {}", e.0)) }
fn fails(db: &mut Store, name: &str, args: Value) -> String { call(db, name, &args, today()).unwrap_err().0 }

#[test]
fn an_agent_makes_changes_and_deletes_a_widget() {
    let (mut db, food) = seed();
    let made = ok(&mut db, "save_widget", json!({"title":"Comida","component":"bars","group":"payee","categories":[food],"goal":500.5,"perfil":"personal"}));
    let id = made["id"].clone();
    assert_eq!(made["shows"]["value"], 420.5);
    assert_eq!(made["shows"]["rows"][0], json!({"label":"Súper","value":300.0,"target":null,"date":null,"detail":"Comida"}));
    assert_eq!((&made["definition"]["goal"], &made["definition"]["categories"], &made["definition"]["showTotal"]), (&json!(500.5), &json!([food]), &json!(true)));

    // Only what is given changes, and null puts a field back.
    let changed = ok(&mut db, "save_widget", json!({"id":id,"color":"violet","goal":null}));
    assert_eq!((&changed["definition"]["component"], &changed["definition"]["color"], &changed["definition"]["goal"], &changed["definition"]["categories"]), (&json!("bars"), &json!("violet"), &json!(null), &json!([food])));

    let shown = ok(&mut db, "get_dashboard", json!({}));
    let last = shown.as_array().unwrap().last().unwrap();
    assert_eq!((&last["id"], &last["definition"], last["shows"]["value"].as_f64()), (&id, &changed["definition"], Some(420.5)));
    // What it returns can be sent back as it is.
    let mut again = last["definition"].clone();
    again["id"] = id.clone();
    assert_eq!(ok(&mut db, "save_widget", again)["definition"], changed["definition"]);

    assert_eq!(ok(&mut db, "delete_widget", json!({"id":id}))["title"], "Comida");
    assert_eq!(ok(&mut db, "get_dashboard", json!({})).as_array().unwrap().len(), 14);
    assert!(call(&mut db, "delete_widget", &json!({"id":id}), today()).is_err());
}

#[test]
fn counting_returns_numbers_not_money() {
    let (mut db, _) = seed();
    assert_eq!(ok(&mut db, "save_widget", json!({"title":"Compras","measure":"count"}))["shows"]["value"], 2);
}

#[test]
fn mistakes_say_what_to_fix_and_save_nothing() {
    let (mut db, _) = seed();
    for (args, why) in [
        (json!({}), "title"), (json!({"title":"x","html":"<b>"}), "unknown field `html`"), (json!({"title":"x","component":"pie"}), "expected one of `figure`"),
        (json!({"title":"x","categories":["Comida"]}), "categories"), (json!({"title":"x","goal":"mucho"}), "goal"), (json!({"title":"x","id":"Widget/p9"}), ""), (json!({"title":"x","component":"line"}), "línea"),
    ] { let got = fails(&mut db, "save_widget", args.clone()); assert!(got.contains(why), "{args}: {got}"); }
    assert_eq!(ok(&mut db, "get_dashboard", json!({})).as_array().unwrap().len(), 14);
}

#[test]
fn an_agent_arranges_resumen() {
    let (mut db, _) = seed();
    let id = ok(&mut db, "save_widget", json!({"title":"Mío","width":2,"height":2}))["id"].clone();
    let after = ok(&mut db, "arrange_dashboard", json!({"widgets":[{"id":id,"width":4},{"id":"saldo","hidden":false},{"id":"hero","hidden":true}]}));
    assert_eq!(after[0], json!({"id":id,"title":"Mío","hidden":false,"width":4,"height":2}));
    assert_eq!((&after[1]["hidden"], &after[2]["hidden"], &after[3]["id"]), (&json!(false), &json!(true), &json!("pagos")));
    for (args, why) in [(json!({}), "widgets"), (json!({"widgets":[{"id":"nada"}]}), "no existe"), (json!({"widgets":[{"id":"hero","width":0}]}), "width")] {
        let got = fails(&mut db, "arrange_dashboard", args); assert!(got.contains(why), "{got}");
    }
}

#[test]
fn a_goal_of_a_count_is_a_number_of_movements_and_its_rows_are_money() {
    let (mut db, _) = seed();
    let made = ok(&mut db, "save_widget", json!({"title":"Compras","measure":"count","component":"progress","goal":5}));
    assert_eq!((&made["shows"]["value"], &made["shows"]["goal"], &made["definition"]["goal"]), (&json!(2), &json!(5), &json!(5)));
    let id = made["id"].clone();
    // What it returns can be sent back, and other changes leave the goal alone.
    let mut again = made["definition"].clone();
    again["id"] = id.clone();
    assert_eq!(ok(&mut db, "save_widget", again)["definition"], made["definition"]);
    assert_eq!(ok(&mut db, "save_widget", json!({"id":id,"color":"blue"}))["shows"]["goal"], 5);
    assert!(fails(&mut db, "save_widget", json!({"id":id,"measure":"sum"})).contains("goal"));
    assert_eq!(ok(&mut db, "save_widget", json!({"id":id,"measure":"sum","goal":500.5}))["shows"]["goal"], 500.5);
    assert!(fails(&mut db, "save_widget", json!({"id":id,"measure":"count"})).contains("goal"));
    let list = ok(&mut db, "save_widget", json!({"title":"Lista","measure":"count","component":"list"}));
    assert_eq!((&list["shows"]["value"], list["shows"]["rows"].as_array().unwrap().iter().map(|r| r["value"].as_f64().unwrap()).sum::<f64>()), (&json!(2), -420.5));
}

#[test]
fn an_agent_can_leave_things_out_and_ask_for_other_figures() {
    let (mut db, food) = seed();
    let made = ok(&mut db, "save_widget", json!({"title":"Sin tacos","component":"bars","group":"payee","exceptText":"tacos","sort":"change","tint":"#820AD1","caption":"este mes"}));
    assert_eq!((&made["shows"]["value"], &made["shows"]["rows"][0]["previous"], &made["definition"]["compare"]), (&json!(300.0), &json!(0.0), &json!(true)));
    let without = ok(&mut db, "save_widget", json!({"id":made["id"],"exceptCategories":[food]}));
    assert_eq!((&without["shows"]["value"], &without["definition"]["exceptCategories"]), (&json!(0.0), &json!([food])));
    assert!(fails(&mut db, "save_widget", json!({"title":"x","show":"minimum"})).contains("cifra"));
}
