use chrono::NaiveDate;
use finanzas_core::{Account, Category, CategoryGroup, Entry, Payee, Schedule, Recurrence, Frequency, WeekendMode, store::Store};
use finanzas_mcp::{args::Args, tools::{call, specs}};
use serde_json::{json, Value};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }
struct Seed { store: Store, bank: i64, food: i64 }
impl Seed {
    fn new() -> Self {
        let store = Store::open_in_memory().unwrap();
        let bank = store.insert_account(&Account { id:0, name:"Banco".into(), off_budget:false, closed:false, sort_order:1.0 }).unwrap();
        let invest = store.insert_account(&Account { id:0, name:"Inversión".into(), off_budget:true, closed:false, sort_order:2.0 }).unwrap();
        let expenses = store.insert_category_group(&CategoryGroup { id:0, name:"Gastos".into(), is_income:false, sort_order:1.0 }).unwrap();
        let income = store.insert_category_group(&CategoryGroup { id:0, name:"Ingresos".into(), is_income:true, sort_order:2.0 }).unwrap();
        let food = store.insert_category(&Category { id:0, name:"Comida".into(), hidden:false, sort_order:1.0, group_id:Some(expenses) }).unwrap();
        let salary = store.insert_category(&Category { id:0, name:"Sueldo".into(), hidden:false, sort_order:1.0, group_id:Some(income) }).unwrap();
        let payee = store.insert_payee(&Payee { id:0, name:"Oxxo".into() }).unwrap();
        for (date,amount,account,category,payee,notes,cleared) in [(day(9,1),1000000,bank,Some(salary),None,"",true),(day(9,5),-12550,bank,Some(food),Some(payee),"súper",false),(day(9,6),-50000,invest,Some(food),None,"",false),(day(10,2),-3000,bank,None,None,"",false)] {
            store.insert_entry(&Entry { id:0,date,amount,notes:notes.into(),cleared,account_id:Some(account),category_id:category,payee_id:payee,schedule_id:None }).unwrap();
        }
        store.set_budget(202609,food,30000).unwrap();
        store.insert_schedule(&Schedule { id:0,name:"Gym".into(),amount:-55000,auto_post:false,completed:false,next_date:Some(day(10,11)),recurrence:Some(Recurrence {start:day(5,11),frequency:Frequency::Monthly,interval:1,skip_weekend:false,weekend_mode:WeekendMode::After,end_date:None}),account_id:Some(bank),category_id:None,payee_id:None }).unwrap();
        Self {store,bank,food}
    }
    fn call(&mut self, name: &str, args: Value) -> Value { call(&mut self.store,name,&args,day(10,15)).unwrap() }
}
#[test]
fn write_tools_behavior_red() {
    let mut s = Seed::new();
    let bank = format!("Account/p{}", s.bank);
    let food = format!("Category/p{}", s.food);
    let cases = [
        ("add_transaction", json!({"accountId":bank,"date":"2026-10-14","amount":1})),
        ("update_transaction", json!({"id":"LedgerEntry/p1","notes":"changed"})),
        ("delete_transaction", json!({"id":"LedgerEntry/p2"})),
        ("set_budget_amount", json!({"month":"2026-09","categoryId":food,"amount":42})),
        ("skip_schedule", json!({"id":"Schedule/p1"})),
    ];
    let failures: Vec<_> = cases.iter().filter_map(|(name,args)| call(&mut s.store,name,args,day(10,15)).err().map(|e| format!("{name}: {e}"))).collect();
    assert!(failures.is_empty(), "{}", failures.join("; "));
}
#[test]
fn set_budget_amount_validates_and_upserts() {
    let mut s = Seed::new(); let food = format!("Category/p{}",s.food);
    for amount in [50.0, 27.25, 0.0] {
        let r = s.call("set_budget_amount",json!({"month":"2026-09","categoryId":food,"amount":amount}));
        assert_eq!(r["budgeted"],amount); assert_eq!(r["category"],"Comida");
    }
    let salary = s.store.list_categories().unwrap().into_iter().find(|c| c.name == "Sueldo").unwrap().id;
    for (category,amount,expected) in [(format!("Category/p{salary}"),1,"Income categories cannot be budgeted"),(food,-1,"amount must be 0 or more")] {
        assert_eq!(call(&mut s.store,"set_budget_amount",&json!({"month":"2026-09","categoryId":category,"amount":amount}),day(10,15)).unwrap_err().to_string(),expected);
    }
}
#[test]
fn add_transaction_reuses_payee_defaults_cleared_and_learns_category() {
    let mut s = Seed::new(); let bank = format!("Account/p{}",s.bank);
    let r = s.call("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":-20,"payee":"oxxo"}));
    assert_eq!(r["payee"],"Oxxo"); assert_eq!(r["category"],"Comida"); assert_eq!(r["cleared"],true);
    assert_eq!(s.store.list_payees().unwrap().len(),1);
    let salary = s.store.list_categories().unwrap().into_iter().find(|c| c.name == "Sueldo").unwrap().id;
    let r = s.call("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":-20,"payee":"Oxxo","categoryId":format!("Category/p{salary}")}));
    assert_eq!(r["category"],"Sueldo");
}
#[test]
fn update_transaction_changes_only_given_fields() {
    let mut s = Seed::new(); let bank = format!("Account/p{}",s.bank);
    let t = s.call("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":-20,"payee":"oxxo","notes":"note"}));
    let r = s.call("update_transaction",json!({"id":t["id"],"notes":"","cleared":false}));
    assert_eq!(r["notes"],""); assert_eq!(r["cleared"],false); assert_eq!(r["amount"],-20.0); assert_eq!(r["payee"],"Oxxo");
    for (args,expected) in [(json!({"id":t["id"]}),"Provide at least one field to change (date, amount, payee, accountId, categoryId, product, shop, notes, cleared)"),(json!({"id":t["id"],"payee":"  "}),"Payee must not be empty")] {
        assert_eq!(call(&mut s.store,"update_transaction",&args,day(10,15)).unwrap_err().to_string(),expected);
    }
}
#[test]
fn delete_transaction_returns_the_deleted_row() {
    let mut s=Seed::new(); let bank=format!("Account/p{}",s.bank);
    let t=s.call("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":42}));
    let r=s.call("delete_transaction",json!({"id":t["id"]})); assert_eq!(r["deleted"],t);
    assert_eq!(call(&mut s.store,"delete_transaction",&json!({"id":t["id"]}),day(10,15)).unwrap_err().to_string(),"id: not found");
}
#[test]
fn schedules_skip_once_and_through() {
    let mut s=Seed::new();
    let r=s.call("skip_schedule",json!({"id":"Schedule/p1"})); assert_eq!(r["skipped"],1); assert_eq!(r["nextDate"],"2026-11-11");
    let r=s.call("skip_schedule",json!({"id":"Schedule/p1","through":"2027-01-31"})); assert_eq!(r["skipped"],3); assert_eq!(r["nextDate"],"2027-02-11");
    let mut schedule=s.store.get_schedule(1).unwrap().unwrap(); schedule.completed=true; s.store.update_schedule(&schedule).unwrap();
    assert_eq!(call(&mut s.store,"skip_schedule",&json!({"id":"Schedule/p1"}),day(10,15)).unwrap_err().to_string(),"Schedule is completed");
}
#[test]
fn write_bad_ids_and_wrong_types_are_errors() {
    let mut s=Seed::new(); let bank=format!("Account/p{}",s.bank);
    for (name,args,expected) in [
        ("skip_schedule",json!({"id":bank}),"id: not found"),
        ("add_transaction",json!({"date":"2026-10-14","amount":1}),"accountId: required"),
        ("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":5,"cleared":1}),"cleared: expected true or false"),
        ("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":"12.5"}),"amount: expected a number"),
        ("skip_schedule",json!({"id":"Schedule/p1","through":12}),"through: expected YYYY-MM-DD"),
        ("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":1e17}),"amount: must be between -1000000000000 and 1000000000000"),
    ] { assert_eq!(call(&mut s.store,name,&args,day(10,15)).unwrap_err().to_string(),expected); }
}
#[test]
fn json_zero_and_one_are_amounts_not_booleans() {
    let mut s=Seed::new(); let bank=format!("Account/p{}",s.bank); let food=format!("Category/p{}",s.food);
    let r=s.call("set_budget_amount",json!({"month":"2026-09","categoryId":food,"amount":0})); assert_eq!(r["budgeted"],0.0);
    let r=s.call("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":1})); assert_eq!(r["amount"],1.0);
    let r=s.call("update_transaction",json!({"id":r["id"],"amount":0})); assert_eq!(r["amount"],0.0);
}
#[test]
fn another_store_connection_bumps_data_version() {
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target").join(format!("data-version-{}-{:?}.db",std::process::id(),std::thread::current().id()));
    let app=Store::open(&path).unwrap(); let before=app.data_version().unwrap(); let other=Store::open(&path).unwrap();
    other.insert_account(&Account{id:0,name:"Desde IA".into(),off_budget:false,closed:false,sort_order:0.0}).unwrap();
    assert_ne!(app.data_version().unwrap(),before);
}
#[test]
fn remaining_swift_write_parity_cases() {
    let mut s = Seed::new();
    let bank = format!("Account/p{}", s.bank);
    let food = format!("Category/p{}", s.food);
    let first = s.call("set_budget_amount", json!({"month":"2026-10","categoryId":food,"amount":450.25}));
    assert_eq!(first["budgeted"], 450.25);
    s.call("set_budget_amount", json!({"month":"2026-10","categoryId":food,"amount":100}));
    assert_eq!(s.store.budget_rows().unwrap().0.len(), 2);
    let t = s.call("add_transaction", json!({"accountId":bank,"date":"2026-10-14","amount":-89.9,"payee":"OXXO","categoryId":food,"notes":"café"}));
    assert_eq!(t["amount"], -89.9); assert_eq!(t["notes"], "café");
    assert_eq!(s.store.account_balances().unwrap()[&s.bank], 984450 - 8990);
    let u = s.call("update_transaction", json!({"id":t["id"],"notes":"corregido","payee":"Uber"}));
    assert_eq!(u["notes"], "corregido"); assert_eq!(u["payee"], "Uber"); assert_eq!(u["amount"], -89.9);
    let float = s.call("add_transaction", json!({"accountId":bank,"date":"2026-10-14","amount":1.0,"cleared":false}));
    assert_eq!(float["amount"], 1.0); assert_eq!(float["cleared"], false);
    let big = s.call("add_transaction", serde_json::from_str(&format!(r#"{{"accountId":"{bank}","date":"2026-10-14","amount":-999999999999.99}}"#)).unwrap());
    assert_eq!(big["amount"].as_f64().unwrap(), -999_999_999_999.99);
    for (name,args,expected) in [
        ("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":1.234}),"amount: at most 2 decimals"),
        ("add_transaction",json!({"accountId":"nope","date":"2026-10-14","amount":1}),"accountId: not found"),
        ("add_transaction",json!({"accountId":bank,"date":"2026-10-14","amount":5,"cleared":"false"}),"cleared: expected true or false"),
        ("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-09-30","limit":1.5}),"limit: expected an integer from 1 to 1000"),
        ("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-09-30","limit":1e300}),"limit: expected an integer from 1 to 1000"),
        ("get_upcoming",json!({"days":-1e300}),"days: expected an integer from 0 to 365"),
        ("spending_by_category",json!({"startDate":"2026-09-01","endDate":"2026-09-30","includeOffBudget":"yes"}),"includeOffBudget: expected true or false"),
    ] { assert_eq!(call(&mut s.store,name,&args,day(10,15)).unwrap_err().to_string(),expected); }
}
#[test]
fn skip_schedule_caps_at_500_and_can_skip_none() {
    let mut s=Seed::new();
    let r=s.call("skip_schedule",json!({"id":"Schedule/p1","through":"2026-01-01"}));
    assert_eq!(r["skipped"],0); assert_eq!(r["nextDate"],"2026-10-11");
    let r=s.call("skip_schedule",json!({"id":"Schedule/p1","through":"2100-12-31"}));
    assert_eq!(r["skipped"],500); assert_eq!(r["nextDate"],"2068-06-11");
}
#[test]
fn amounts_accept_decimal_numbers_without_float_error() {
    for (text, expected) in [("0",0), ("1",100), ("89.9",8990), ("-999999999999.99",-99999999999999), ("1e-2",1)] {
        let value: Value = serde_json::from_str(&format!("{{\"amount\":{text}}}")).unwrap();
        assert_eq!(Args(&value).cents("amount").unwrap(), expected);
    }
    for (text, expected) in [("true","amount: expected a number"), ("1.234","amount: at most 2 decimals"), ("1e300","amount: must be between -1000000000000 and 1000000000000")] {
        let value: Value = serde_json::from_str(&format!("{{\"amount\":{text}}}")).unwrap();
        assert_eq!(Args(&value).cents("amount").unwrap_err().to_string(), expected);
    }
}
#[test]
fn huge_and_tiny_non_integer_values_are_rejected() {
    let mut s=Seed::new();
    for text in ["1e300", "1e-400"] {
        let args: Value = serde_json::from_str(&format!("{{\"days\":{text}}}")).unwrap();
        assert_eq!(call(&mut s.store,"get_upcoming",&args,day(10,15)).unwrap_err().to_string(),"days: expected an integer from 0 to 365");
    }
}
#[test]
fn bounded_integer_reports_its_range() {
    let mut s=Seed::new();
    assert_eq!(call(&mut s.store,"get_upcoming",&json!({"days":366}),day(10,15)).unwrap_err().to_string(),"days: expected an integer from 0 to 365");
}
#[test]
fn every_spec_has_an_object_schema() {
    let specs = specs();
    assert_eq!(specs.iter().map(|s| s.name).collect::<Vec<_>>(), ["list_accounts","get_transactions","list_categories","get_budget_month","suggest_budget","spending_by_category","add_transaction","update_transaction","delete_transaction","set_budget_amount","list_schedules","skip_schedule","list_wishes","save_wish","reserve_wish","archive_wish","evaluate_wish","get_upcoming","get_debts","set_card_terms","save_installment","delete_installment","create_account","set_account_style","create_category","update_category","save_category_group","save_schedule","post_schedule","delete_schedule","set_wish_item_paid","complete_wish","tag_transaction","get_overview","add_transactions","list_family","save_family_subscription","delete_family_subscription","set_payer","list_profiles","save_transfer","update_account","delete_account","save_loan","save_investment_value","get_assets","save_family_member","delete_family_member","save_family_card","delete_family_card","save_family_charge","delete_family_charge","set_family_reimbursed","get_subscriptions","get_report","get_calendar","restore_wish","restore_schedule","post_family_subscription","stop_family_subscription","get_debit_cards","set_debit_card","list_logos","set_logo","export_csv","create_pocket","get_settings","update_settings","create_profile","switch_profile","rename_profile","delete_profile","get_dashboard","save_widget","delete_widget","arrange_dashboard"]);
    assert!(specs.iter().all(|s| s.input_schema["type"] == "object"));
}
#[test]
fn list_accounts_returns_decimal_balances() {
    let mut s=Seed::new(); let bank=s.bank; let rows=s.call("list_accounts",json!({}));
    assert_eq!(rows[0]["name"],"Banco"); assert_eq!(rows[0]["balance"],9844.5); assert_eq!(rows[0]["id"],format!("Account/p{bank}")); assert_eq!(rows[1]["offBudget"],true);
}
#[test]
fn get_transactions_filters_sorts_and_truncates() {
    let mut s=Seed::new();
    let rows=s.call("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-09-30"}));
    assert_eq!(rows["total"],3); assert_eq!(rows["transactions"][0]["date"],"2026-09-06"); assert_eq!(rows["transactions"][1]["amount"],-125.5); assert_eq!(rows["transactions"][1]["payee"],"Oxxo");
    let r=s.call("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-10-31","accountId":format!("Account/p{}",s.bank),"limit":2})); assert_eq!(r["total"],3); assert_eq!(r["truncated"],true);
    let r=s.call("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-09-30","categoryId":format!("Category/p{}",s.food)})); assert_eq!(r["total"],2);
}
#[test]
fn list_categories_groups_with_flags() {
    let mut s=Seed::new(); let r=s.call("list_categories",json!({})); assert_eq!(r[0]["name"],"Gastos"); assert_eq!(r[1]["isIncome"],true); assert_eq!(r[0]["categories"][0]["hidden"],false);
}
#[test]
fn budget_month_matches_envelope_rules() {
    let mut s=Seed::new(); let r=s.call("get_budget_month",json!({"month":"2026-09"})); assert_eq!(r["toBudget"],9700.0); assert_eq!(r["income"],10000.0); assert_eq!(r["budgeted"],300.0); assert_eq!(r["groups"][0]["categories"][0]["spent"],-125.5); assert_eq!(r["groups"][0]["categories"][0]["available"],174.5);
}
#[test]
fn spending_by_category_excludes_inflows_and_off_budget() {
    let mut s=Seed::new(); let r=s.call("spending_by_category",json!({"startDate":"2026-09-01","endDate":"2026-10-31"})); assert_eq!(r["total"],155.5); assert_eq!(r["categories"][1]["category"],"Sin categoría");
    let r=s.call("spending_by_category",json!({"startDate":"2026-09-01","endDate":"2026-10-31","includeOffBudget":true})); assert_eq!(r["categories"][0]["spent"],625.5);
}
#[test]
fn spending_counts_outflows_without_an_account() {
    let mut s=Seed::new();
    s.store.insert_entry(&Entry {id:0,date:day(9,9),amount:-100,notes:String::new(),cleared:false,account_id:None,category_id:None,payee_id:None,schedule_id:None}).unwrap();
    let r=s.call("spending_by_category",json!({"startDate":"2026-09-01","endDate":"2026-10-31"}));
    assert_eq!(r["total"],156.5);
}
#[test]
fn budget_groups_follow_sort_order_not_income_status() {
    let mut s=Seed::new();
    let mut income=s.store.list_category_groups().unwrap().into_iter().find(|g| g.is_income).unwrap(); income.sort_order=0.0; s.store.update_category_group(&income).unwrap();
    let r=s.call("get_budget_month",json!({"month":"2026-09"})); assert_eq!(r["groups"][0]["name"],"Ingresos");
}
#[test]
fn schedules_list_and_upcoming() {
    let mut s=Seed::new(); let r=s.call("list_schedules",json!({})); assert_eq!(r[0]["nextDate"],"2026-10-11"); assert_eq!(r[0]["frequency"],"monthly"); assert_eq!(r[0]["amount"],-550.0);
    let r=s.call("get_upcoming",json!({"days":30})); assert_eq!(r[0]["date"],"2026-10-11"); assert_eq!(r[1]["date"],"2026-11-11"); assert_eq!(r[0]["projectedBalance"],9294.5); assert_eq!(r[1]["projectedBalance"],8744.5);
}
#[test]
fn unknown_tool_bad_ids_and_wrong_types_are_errors() {
    let mut s=Seed::new(); let today=day(10,15);
    for (name,args,expected) in [("nope",json!({}),"Unknown tool: nope"),("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-09-30","accountId":"Schedule/p1"}),"accountId: not found"),("get_transactions",json!({"startDate":"2026-09-01","endDate":"2026-09-30","accountId":123}),"accountId: expected a string"),("get_upcoming",json!({"days":true}),"days: expected an integer from 0 to 365"),("spending_by_category",json!({"startDate":"2026-09-01","endDate":"2026-09-30","includeOffBudget":1}),"includeOffBudget: expected true or false"),("get_budget_month",json!({"month":"2026-13"}),"month: expected YYYY-MM")] { assert_eq!(call(&mut s.store,name,&args,today).unwrap_err().to_string(),expected); }
}

#[test]
fn wishes_public_tools_save_evaluate_reserve_edit_and_archive() {
    let mut s = Seed::new();
    s.store.set_budget(202610, s.food, 50000).unwrap();
    let category = format!("Category/p{}", s.food);
    let wish = s.call("save_wish", json!({"name":"PlayStation", "price":500, "url":"https://example.com/ps5", "notes":"Con mando", "categoryId":category}));
    assert_eq!(wish["id"], "Wish/p1");
    assert_eq!(wish["price"], 500.0);
    assert_eq!(wish["categoryId"], category);
    let reserve = s.call("reserve_wish", json!({"id":wish["id"], "amount":350}));
    assert_eq!(reserve["reserved"], 350.0);
    let evaluation = s.call("evaluate_wish", json!({"id":wish["id"]}));
    assert_eq!(evaluation["budgetShortfall"], 0.0);
    assert_eq!(evaluation["horizonDays"], 30);
    let before = s.call("list_wishes", json!({}));
    for args in [json!({"id":wish["id"],"amount":501}),json!({"id":wish["id"],"amount":-1}),json!({"id":wish["id"],"amount":1.001})] {
        assert!(call(&mut s.store,"reserve_wish", &args, day(10,15)).is_err());
        assert_eq!(s.call("list_wishes", json!({})), before);
    }
    let edited = s.call("save_wish", json!({"id":wish["id"],"name":"PS5", "price":550, "url":"", "notes":"", "categoryId":category}));
    assert_eq!(edited["name"], "PS5");
    assert_eq!(edited["reserved"], 350.0);
    s.call("archive_wish", json!({"id":wish["id"]}));
    assert_eq!(s.call("list_wishes", json!({})), json!([]));
    assert_eq!(s.call("list_wishes", json!({"includeArchived":true}))[0]["wish"]["reserved"], 0.0);
    assert_eq!(s.call("list_wishes", json!({"includeArchived":true}))[0]["wish"]["archived"], true);
    for name in ["list_wishes", "save_wish", "reserve_wish", "archive_wish", "evaluate_wish"] {
        let tool = specs().into_iter().find(|t| t.name == name).unwrap();
        assert_eq!(tool.input_schema["properties"]["perfil"]["type"], "string");
        assert_eq!(tool.read_only, name == "list_wishes" || name == "evaluate_wish");
    }
}

#[test]
fn wishes_carry_goal_kind_target_date_and_plan() {
    let mut s = Seed::new();
    let plain = s.call("save_wish", json!({"name":"Bici", "price":900}));
    assert_eq!((plain["kind"].clone(), plain["targetDate"].clone()), (json!("compra"), Value::Null));
    assert_eq!(plain["achievedDate"], Value::Null);
    let trip = s.call("save_wish", json!({"name":"Cancún", "price":800, "kind":"viaje", "targetDate":"2027-01-15"}));
    assert_eq!((trip["kind"].clone(), trip["targetDate"].clone()), (json!("viaje"), json!("2027-01-15")));
    let listed = s.call("list_wishes", json!({}));
    let view = listed.as_array().unwrap().iter().find(|v| v["wish"]["id"] == trip["id"]).unwrap();
    // From Oct 15 to Jan 15: four monthly set-asides of $200.
    assert_eq!(view["plan"], json!({"targetDate":"2027-01-15","remaining":800.0,"monthsLeft":4,"monthly":200.0,"overdue":false}));
    assert_eq!(listed.as_array().unwrap().iter().find(|v| v["wish"]["id"] == plain["id"]).unwrap()["plan"], Value::Null);
    for (args, message) in [(json!({"name":"X","price":1,"kind":"crucero"}), "kind: expected compra, viaje, experiencia or fondo"), (json!({"name":"X","price":1,"targetDate":"15/01/2027"}), "targetDate: expected YYYY-MM-DD")] {
        assert_eq!(call(&mut s.store, "save_wish", &args, day(10, 15)).unwrap_err().0, message);
    }
    let spec = specs().into_iter().find(|t| t.name == "save_wish").unwrap();
    assert_eq!(spec.input_schema["properties"]["kind"]["enum"], json!(["compra","viaje","experiencia","fondo"]));
}

#[test]
fn wishes_take_line_items_and_keep_them_when_omitted() {
    let mut s = Seed::new();
    let trip = s.call("save_wish", json!({"name":"Cancún", "price":1, "kind":"viaje", "items":[{"name":"Vuelo","amount":300},{"name":"Hotel","amount":200,"paid":true}]}));
    assert_eq!((trip["price"].clone(), trip["paid"].clone()), (json!(500.0), json!(200.0)));
    let items = s.call("list_wishes", json!({}))[0]["items"].clone();
    assert_eq!(items.as_array().unwrap().iter().map(|i| (i["name"].clone(), i["amount"].clone(), i["paid"].clone())).collect::<Vec<_>>(),
        [(json!("Vuelo"), json!(300.0), json!(false)), (json!("Hotel"), json!(200.0), json!(true))]);
    assert!(items[0]["id"].as_str().unwrap().starts_with("WishItem/p"));
    // Editing without items keeps them (and their sum as the price).
    let edited = s.call("save_wish", json!({"id":trip["id"], "name":"Cancún 2027", "price":1, "kind":"viaje"}));
    assert_eq!(edited["price"], 500.0);
    assert_eq!(s.call("list_wishes", json!({}))[0]["items"].as_array().unwrap().len(), 2);
    // Keeping one item by id and dropping the other.
    let kept = s.call("save_wish", json!({"id":trip["id"], "name":"Cancún", "price":1, "kind":"viaje", "items":[{"id":items[0]["id"],"name":"Vuelo","amount":350}]}));
    assert_eq!((kept["price"].clone(), kept["paid"].clone()), (json!(350.0), json!(0.0)));
    assert_eq!(call(&mut s.store, "save_wish", &json!({"name":"X","price":1,"items":[{"name":"","amount":1}]}), day(10, 15)).unwrap_err().0, "Line item name must not be empty");
}

#[test]
fn list_wishes_returns_the_contribution_log() {
    let mut s = Seed::new();
    s.store.set_budget(202610, s.food, 50000).unwrap();
    let wish = s.call("save_wish", json!({"name":"Bici", "price":300, "categoryId":format!("Category/p{}", s.food)}));
    s.call("reserve_wish", json!({"id":wish["id"], "amount":100}));
    s.call("reserve_wish", json!({"id":wish["id"], "amount":40}));
    assert_eq!(s.call("list_wishes", json!({}))[0]["spending"], json!({"total":0.0,"other":0.0,"items":[]}));
    assert_eq!(s.call("list_wishes", json!({}))[0]["contributions"], json!([{"date":"2026-10-15","amount":100.0},{"date":"2026-10-15","amount":-60.0}]));
}

#[test]
fn get_debts_reports_cards_with_their_payments_and_loans() {
    let store = Store::open_in_memory().unwrap();
    let card = store.insert_account(&Account { id:0, name:"Visa".into(), off_budget:false, closed:false, sort_order:1.0 }).unwrap();
    store.insert_entry(&Entry { id:0, date:day(11,2), amount:-300000, notes:String::new(), cleared:true, account_id:Some(card), category_id:None, payee_id:None, schedule_id:None }).unwrap();
    finanzas_core::service::set_card_terms(&store, card, Some(finanzas_core::service::CardTerms { credit_limit:Some(5000000), cut_day:Some(5), due_day:Some(25), annual_rate:Some(6000), min_payment:Some(1000), last_four: None })).unwrap();
    let mut store = store;
    let r = call(&mut store, "get_debts", &json!({}), day(11,10)).unwrap();
    assert_eq!(r["total"], 3000.0);
    let d = &r["debts"][0];
    assert_eq!((d["accountId"].as_str(), d["isCard"].as_bool(), d["debt"].as_f64()), (Some(format!("Account/p{card}").as_str()), Some(true), Some(3000.0)));
    assert_eq!((d["available"].as_f64(), d["toAvoidInterest"].as_f64(), d["dueDate"].as_str()), (Some(47000.0), Some(3000.0), Some("2026-11-25")));
    assert_eq!((d["annualRatePercent"].as_f64(), d["interestIfMinimum"].as_f64()), (Some(60.0), Some(156.6)));
    assert_eq!(d["missing"], json!([]));
    let tool = specs().into_iter().find(|t| t.name == "get_debts").unwrap();
    assert!(tool.read_only && !tool.destructive);
}

#[test]
fn card_terms_and_installments_can_be_managed_through_tools() {
    let mut store = Store::open_in_memory().unwrap();
    let card = store.insert_account(&Account { id:0, name:"Nu".into(), off_budget:false, closed:false, sort_order:1.0 }).unwrap();
    store.insert_entry(&Entry { id:0, date:day(10,1), amount:-120000, notes:String::new(), cleared:true, account_id:Some(card), category_id:None, payee_id:None, schedule_id:None }).unwrap();
    let account = format!("Account/p{card}");
    let today = day(11,10);
    let mut call = |name: &str, args: Value| call(&mut store, name, &args, today);

    // Only some terms: the rest stay empty and are reported as missing.
    let d = call("set_card_terms", json!({"accountId":account,"creditLimit":10000,"cutDay":5})).unwrap();
    assert_eq!((d["isCard"].as_bool(), d["creditLimit"].as_f64(), d["cutDay"].as_i64(), d["available"].as_f64()), (Some(true), Some(10000.0), Some(5), Some(8800.0)));
    assert_eq!(d["missing"], json!(["dueDay","annualRate","minPayment"]));
    // Replace semantics: omitted terms are cleared.
    let d = call("set_card_terms", json!({"accountId":account,"annualRatePercent":45.5,"minPaymentPercent":10})).unwrap();
    assert_eq!((d["annualRatePercent"].as_f64(), d["minPaymentPercent"].as_f64(), d["creditLimit"].is_null()), (Some(45.5), Some(10.0), true));

    for (args, expected) in [
        (json!({"accountId":account,"cutDay":32}), "cutDay: expected an integer from 1 to 31"),
        (json!({"accountId":account,"creditLimit":0}), "creditLimit: must be greater than 0"),
        (json!({"accountId":account,"annualRatePercent":1001}), "annualRatePercent: expected 0 to 1000"),
        (json!({"accountId":account,"minPaymentPercent":101}), "minPaymentPercent: expected 0 to 100"),
        (json!({"accountId":"Account/p999"}), "accountId: not found"),
    ] { assert_eq!(call("set_card_terms", args).unwrap_err().to_string(), expected); }

    let plan = call("save_installment", json!({"accountId":account,"name":"Laptop","total":1200,"months":12,"startDate":"2026-10-01"})).unwrap();
    assert_eq!((plan["name"].as_str(), plan["monthly"].as_f64(), plan["monthsLeft"].as_i64(), plan["annualRatePercent"].as_f64()), (Some("Laptop"), Some(100.0), Some(10), Some(0.0)), "charged Oct 1 and Nov 1 (no cut day: the purchase day)");
    let plan_id = plan["id"].as_str().unwrap().to_string();
    assert!(plan_id.starts_with("Installment/p"));
    let debts = call("get_debts", json!({})).unwrap();
    assert_eq!(debts["debts"][0]["installments"][0]["id"], plan_id.as_str());
    let edited = call("save_installment", json!({"id":plan_id,"accountId":account,"name":"Laptop Pro","total":2400,"months":12,"startDate":"2026-10-01","annualRatePercent":0})).unwrap();
    assert_eq!((edited["id"].as_str(), edited["name"].as_str(), edited["monthly"].as_f64()), (Some(plan_id.as_str()), Some("Laptop Pro"), Some(200.0)));
    for (args, expected) in [
        (json!({"accountId":account,"name":"X","total":100,"months":0,"startDate":"2026-10-01"}), "months: expected an integer from 1 to 120"),
        (json!({"accountId":account,"name":"","total":100,"months":3,"startDate":"2026-10-01"}), "name: required"),
        (json!({"accountId":account,"name":"X","total":-5,"months":3,"startDate":"2026-10-01"}), "total: must be greater than 0"),
        (json!({"id":"Installment/p999","accountId":account,"name":"X","total":100,"months":3,"startDate":"2026-10-01"}), "id: not found"),
    ] { assert_eq!(call("save_installment", args).unwrap_err().to_string(), expected); }

    let deleted = call("delete_installment", json!({"id":plan_id})).unwrap();
    assert_eq!(deleted["deleted"]["name"], "Laptop Pro");
    assert_eq!(call("delete_installment", json!({"id":plan_id})).unwrap_err().to_string(), "id: not found");

    let d = call("set_card_terms", json!({"accountId":account,"isCard":false})).unwrap();
    assert_eq!((d["isCard"].as_bool(), d["debt"].as_f64()), (Some(false), Some(1200.0)), "still a debt (negative balance), no longer a card");

    let tools = specs();
    let flags = |n: &str| { let t = tools.iter().find(|t| t.name == n).unwrap(); (t.read_only, t.destructive) };
    assert_eq!((flags("set_card_terms"), flags("save_installment"), flags("delete_installment")), ((false,false),(false,false),(false,true)));
}

#[test]
fn mcp_card_term_updates_preserve_private_last_four_without_exposing_it() {
    let mut store = Store::open_in_memory().unwrap();
    let card = store.insert_account(&Account { id:0, name:"Nu".into(), off_budget:false, closed:false, sort_order:1.0 }).unwrap();
    let today = day(11,10);
    finanzas_core::service::set_card_terms(&store, card, Some(finanzas_core::service::CardTerms {
        last_four: Some("0042".into()), ..Default::default()
    })).unwrap();

    let account = format!("Account/p{card}");
    let result = call(&mut store, "set_card_terms", &json!({"accountId":account,"creditLimit":10000}), today).unwrap();
    assert!(result.get("lastFour").is_none(), "MCP should not expose last four digits");
    let d = finanzas_core::service::debts(&store, today).unwrap().debts.remove(0);
    assert_eq!(d.terms.unwrap().last_four.as_deref(), Some("0042"));
}

#[test]
fn accounts_categories_and_groups_can_be_created_from_tools() {
    let mut s = Seed::new();
    let acc = s.call("create_account", json!({"name":" Nu ","openingBalance":-250.5,"date":"2026-10-01"}));
    assert_eq!((acc["name"].as_str(), acc["balance"].as_f64(), acc["offBudget"].as_bool()), (Some("Nu"), Some(-250.5), Some(false)));
    let tx = s.call("get_transactions", json!({"accountId":acc["id"],"startDate":"2026-10-01","endDate":"2026-10-01"}));
    assert_eq!(tx["transactions"][0]["notes"], "Saldo inicial");
    let saving = s.call("create_account", json!({"name":"Ahorro","offBudget":true}));
    assert_eq!((saving["balance"].as_f64(), saving["offBudget"].as_bool()), (Some(0.0), Some(true)));

    let group = s.call("save_category_group", json!({"name":"Hogar"}));
    assert_eq!((group["name"].as_str(), group["isIncome"].as_bool()), (Some("Hogar"), Some(false)));
    let renamed = s.call("save_category_group", json!({"id":group["id"],"name":"Casa"}));
    assert_eq!((renamed["id"].clone(), renamed["name"].as_str()), (group["id"].clone(), Some("Casa")));
    let rent = s.call("create_category", json!({"groupId":group["id"],"name":"Renta"}));
    assert_eq!((rent["name"].as_str(), rent["groupId"].clone(), rent["hidden"].as_bool()), (Some("Renta"), group["id"].clone(), Some(false)));
    let hidden = s.call("update_category", json!({"id":rent["id"],"hidden":true}));
    assert_eq!((hidden["name"].as_str(), hidden["hidden"].as_bool()), (Some("Renta"), Some(true)));
    let listed = s.call("list_categories", json!({}));
    assert!(listed.as_array().unwrap().iter().any(|g| g["name"] == "Casa" && g["categories"][0]["name"] == "Renta"));

    for (name, args, expected) in [
        ("create_account", json!({"name":"  "}), "name: required"),
        ("create_category", json!({"groupId":"CategoryGroup/p99","name":"X"}), "groupId: not found"),
        ("update_category", json!({"id":rent["id"]}), "Provide name or hidden"),
        ("update_category", json!({"id":rent["id"],"name":" "}), "name: must not be empty"),
        ("update_category", json!({"id":"Category/p99","hidden":true}), "id: not found"),
        ("save_category_group", json!({"id":"CategoryGroup/p99","name":"X"}), "id: not found"),
    ] { assert_eq!(call(&mut s.store, name, &args, day(10,15)).unwrap_err().to_string(), expected, "{name}"); }
}

#[test]
fn schedules_can_be_created_registered_and_deleted_from_tools() {
    let mut s = Seed::new();
    let bank = format!("Account/p{}", s.bank);
    let food = format!("Category/p{}", s.food);
    let rent = s.call("save_schedule", json!({"name":"Renta","amount":-8000,"accountId":bank,"categoryId":food,"payee":"Casero","frequency":"monthly","start":"2026-11-01"}));
    assert_eq!((rent["name"].as_str(), rent["amount"].as_f64(), rent["payee"].as_str(), rent["nextDate"].as_str(), rent["autoPost"].as_bool()), (Some("Renta"), Some(-8000.0), Some("Casero"), Some("2026-11-01"), Some(false)));
    let edited = s.call("save_schedule", json!({"id":rent["id"],"name":"Renta","amount":-8500,"accountId":bank,"frequency":"monthly","interval":2,"start":"2026-11-01"}));
    assert_eq!((edited["id"].clone(), edited["amount"].as_f64(), edited["interval"].as_i64()), (rent["id"].clone(), Some(-8500.0), Some(2)));
    // Automatic and already due: recorded right away, like the app.
    let auto = s.call("save_schedule", json!({"name":"Netflix","amount":-200,"accountId":bank,"start":"2026-10-10","autoPost":true}));
    assert_eq!(auto["nextDate"], "2026-11-10");
    let posted = s.call("post_schedule", json!({"id":rent["id"]}));
    assert_eq!((posted["amount"].as_f64(), posted["date"].as_str(), posted["scheduleId"].clone()), (Some(-8500.0), Some("2026-11-01"), rent["id"].clone()));
    let deleted = s.call("delete_schedule", json!({"id":rent["id"]}));
    assert_eq!(deleted["deleted"]["name"], "Renta");
    for (name, args, expected) in [
        ("save_schedule", json!({"name":"X","amount":0,"accountId":bank,"start":"2026-11-01"}), "amount: must not be 0"),
        ("save_schedule", json!({"name":"X","amount":-1,"accountId":bank,"start":"2026-11-01","frequency":"hourly"}), "frequency: expected daily, weekly, monthly or yearly"),
        ("save_schedule", json!({"name":"X","amount":-1,"accountId":bank,"start":"2026-11-01","interval":53}), "interval: expected an integer from 1 to 52"),
        ("save_schedule", json!({"id":"Schedule/p99","name":"X","amount":-1,"accountId":bank,"start":"2026-11-01"}), "id: not found"),
        ("post_schedule", json!({"id":rent["id"]}), "id: not found"),
        ("delete_schedule", json!({"id":rent["id"]}), "id: not found"),
    ] { assert_eq!(call(&mut s.store, name, &args, day(10,15)).unwrap_err().to_string(), expected, "{name}"); }
}

#[test]
fn goals_items_completion_and_tags_from_tools() {
    let mut s = Seed::new();
    let bank = format!("Account/p{}", s.bank);
    let wish = s.call("save_wish", json!({"name":"Cancún","price":1,"kind":"viaje","items":[{"name":"Vuelo","amount":3000},{"name":"Hotel","amount":5000}]}));
    let goals = s.call("list_wishes", json!({}));
    let items = goals[0]["items"].as_array().unwrap().clone();
    let flight = items.iter().find(|i| i["name"] == "Vuelo").unwrap()["id"].clone();
    let paid = s.call("set_wish_item_paid", json!({"id":flight,"paid":true}));
    assert_eq!(paid["paid"].as_f64(), Some(3000.0));
    let tx = s.call("add_transaction", json!({"accountId":bank,"date":"2026-10-14","amount":-450,"payee":"Taxi"}));
    let tagged = s.call("tag_transaction", json!({"id":tx["id"],"wishId":wish["id"],"itemId":flight}));
    assert_eq!((tagged["wishId"].clone(), tagged["wishItemId"].clone()), (wish["id"].clone(), flight.clone()));
    let untagged = s.call("tag_transaction", json!({"id":tx["id"],"wishId":null}));
    assert!(untagged["wishId"].is_null());
    let done = s.call("complete_wish", json!({"id":wish["id"],"accountId":bank}));
    assert_eq!(done["wish"]["archived"], true);
    let amounts: Vec<f64> = done["transactions"].as_array().unwrap().iter().map(|t| t["amount"].as_f64().unwrap()).collect();
    assert_eq!(amounts, vec![-5000.0], "only the unpaid item is recorded");
    for (name, args, expected) in [
        ("set_wish_item_paid", json!({"id":flight}), "paid: required"),
        ("set_wish_item_paid", json!({"id":"WishItem/p99","paid":true}), "id: not found"),
        ("tag_transaction", json!({"id":"LedgerEntry/p99","wishId":null}), "id: not found"),
        ("tag_transaction", json!({"id":tx["id"],"itemId":flight}), "itemId: requires wishId"),
        ("complete_wish", json!({"id":"Wish/p99","accountId":bank}), "id: not found"),
        ("complete_wish", json!({"id":wish["id"],"accountId":"Account/p99"}), "accountId: not found"),
    ] { assert_eq!(call(&mut s.store, name, &args, day(10,15)).unwrap_err().to_string(), expected, "{name}"); }
}

#[test]
fn overview_and_bulk_transactions_from_tools() {
    let mut s = Seed::new();
    let bank = format!("Account/p{}", s.bank);
    let o = s.call("get_overview", json!({"month":"2026-09"}));
    assert_eq!((o["month"].as_str(), o["months"].as_i64(), o["current"]["income"].as_f64(), o["current"]["expenses"].as_f64()), (Some("2026-09"), Some(1), Some(10000.0), Some(125.5)));
    assert_eq!(o["budgetProgress"][0]["category"], "Comida");
    assert_eq!(s.call("get_overview", json!({}))["month"], "2026-10", "defaults to the current month");
    assert_eq!(s.call("get_overview", json!({"month":"2026-10","months":2}))["months"], 2);

    let added = s.call("add_transactions", json!({"transactions":[{"accountId":bank,"date":"2026-10-01","amount":-10,"payee":"A"},{"accountId":bank,"date":"2026-10-02","amount":-20}]}));
    assert_eq!((added["added"].as_i64(), added["transactions"][1]["amount"].as_f64()), (Some(2), Some(-20.0)));
    let before = s.call("get_transactions", json!({"startDate":"2026-01-01","endDate":"2026-12-31"}))["total"].clone();
    let bad = call(&mut s.store, "add_transactions", &json!({"transactions":[{"accountId":bank,"date":"2026-10-03","amount":-1},{"accountId":bank,"date":"2026-13-01","amount":-1}]}), day(10,15));
    assert_eq!(bad.unwrap_err().to_string(), "transactions[1].date: expected YYYY-MM-DD");
    assert_eq!(s.call("get_transactions", json!({"startDate":"2026-01-01","endDate":"2026-12-31"}))["total"], before, "nothing is added when one item fails");
    assert_eq!(call(&mut s.store, "add_transactions", &json!({"transactions":[]}), day(10,15)).unwrap_err().to_string(), "transactions: expected 1 to 500 items");
    assert_eq!(call(&mut s.store, "get_overview", &json!({"months":25}), day(10,15)).unwrap_err().to_string(), "months: expected an integer from 1 to 24");
    let tool = specs().into_iter().find(|t| t.name == "list_profiles").unwrap();
    assert!(tool.read_only);
}

#[test]
fn accounts_get_an_icon_color_and_image_from_tools() {
    let mut s = Seed::new();
    let dir = std::env::temp_dir().join(format!("finanzas-mcp-logo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let svg = dir.join("nu.svg");
    std::fs::write(&svg, "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1 1\"/>").unwrap();
    let gif = dir.join("x.gif");
    std::fs::write(&gif, "GIF89a").unwrap();
    let big = dir.join("big.png");
    std::fs::write(&big, vec![0u8; 600 * 1024]).unwrap();

    let nu = s.call("create_account", json!({"name":"Nu","icon":"card","color":"violet","imagePath":svg.to_str().unwrap()}));
    assert_eq!((nu["icon"].as_str(), nu["color"].as_str(), nu["hasImage"].as_bool()), (Some("card"), Some("violet"), Some(true)));
    let listed = s.call("list_accounts", json!({}));
    let row = listed.as_array().unwrap().iter().find(|a| a["name"] == "Nu").unwrap();
    assert_eq!((row["icon"].as_str(), row["hasImage"].as_bool()), (Some("card"), Some(true)));
    assert!(row.get("image").is_none(), "the image bytes are not sent to the agent");
    let plain = listed.as_array().unwrap().iter().find(|a| a["name"] == "Banco").unwrap();
    assert_eq!((plain["icon"].clone(), plain["color"].clone(), plain["hasImage"].as_bool()), (Value::Null, Value::Null, Some(false)));

    // Omitted keys stay; null resets; removeImage drops the image.
    let r = s.call("set_account_style", json!({"accountId":nu["id"],"color":"red"}));
    assert_eq!((r["icon"].as_str(), r["color"].as_str(), r["hasImage"].as_bool()), (Some("card"), Some("red"), Some(true)));
    let r = s.call("set_account_style", json!({"accountId":nu["id"],"icon":null,"removeImage":true}));
    assert_eq!((r["icon"].clone(), r["color"].as_str(), r["hasImage"].as_bool()), (Value::Null, Some("red"), Some(false)));

    let account = nu["id"].as_str().unwrap();
    for (args, expected) in [
        (json!({"accountId":account,"icon":"rocket"}), "icon: expected one of bank, card, cash, wallet, piggy, chart, house, car, gift, shield, star, plane"),
        (json!({"accountId":account,"color":"#fff"}), "color: expected one of violet, blue, teal, green, lime, yellow, orange, red, pink, gray"),
        (json!({"accountId":account,"imagePath":gif.to_str().unwrap()}), "imagePath: expected a PNG, JPEG, WebP or SVG image"),
        (json!({"accountId":account,"imagePath":big.to_str().unwrap()}), "imagePath: image is larger than 512 KB"),
        (json!({"accountId":account,"imagePath":dir.join("missing.png").to_str().unwrap()}), "imagePath: file not found"),
        (json!({"accountId":account,"imagePath":svg.to_str().unwrap(),"removeImage":true}), "Pass imagePath or removeImage, not both"),
        (json!({"accountId":"Account/p99","color":"red"}), "accountId: not found"),
    ] { assert_eq!(call(&mut s.store, "set_account_style", &args, day(10,15)).unwrap_err().to_string(), expected); }
    assert_eq!(call(&mut s.store, "create_account", &json!({"name":"Mal","icon":"rocket"}), day(10,15)).unwrap_err().to_string(), "icon: expected one of bank, card, cash, wallet, piggy, chart, house, car, gift, shield, star, plane");
    assert!(!s.call("list_accounts", json!({})).as_array().unwrap().iter().any(|a| a["name"] == "Mal"), "a bad look creates no account");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn family_subscriptions_are_listed_saved_and_deleted() {
    let mut s = Seed::new();
    let member = s.store.add_family_member("Ana").unwrap().id;
    let card = s.store.add_family_card_with_last_four(member, "Visa Ana", Some("0042")).unwrap().id;
    let member_id = format!("FamilyMember/p{member}");
    let saved = s.call("save_family_subscription", json!({"memberId":member_id,"name":"HBO","amount":199,"cardId":format!("FamilyCard/p{card}"),"start":"2026-11-01"}));
    assert_eq!((&saved["name"], &saved["amount"], &saved["paymentLabel"], &saved["frequency"]), (&json!("HBO"), &json!(199.0), &json!("Visa Ana"), &json!("monthly")));
    let edited = s.call("save_family_subscription", json!({"memberId":member_id,"id":saved["id"],"name":"Max","amount":249,"accountId":format!("Account/p{}", s.bank),"start":"2026-11-01","frequency":"yearly"}));
    assert_eq!((&edited["id"], &edited["paymentLabel"], &edited["cardId"]), (&saved["id"], &json!("Banco"), &json!(null)));
    let listed = s.call("list_family", json!({}));
    assert_eq!(listed[0]["subscriptions"][0]["name"], "Max");
    assert_eq!(listed[0]["cards"][0], json!({"id":format!("FamilyCard/p{card}"),"alias":"Visa Ana","cash":false}), "no last four digits");
    for args in [json!({"memberId":member_id,"name":"X","amount":1,"start":"2026-11-01"}), json!({"memberId":member_id,"name":"X","amount":1,"start":"2026-11-01","accountId":format!("Account/p{}", s.bank),"cardId":format!("FamilyCard/p{card}")})] {
        assert_eq!(call(&mut s.store, "save_family_subscription", &args, day(10,15)).unwrap_err().to_string(), "give exactly one of accountId or cardId");
    }
    assert_eq!(s.call("delete_family_subscription", json!({"memberId":member_id,"id":saved["id"]}))["deleted"]["name"], "Max");
    assert_eq!(s.call("list_family", json!({}))[0]["subscriptions"], json!([]));
}
#[test]
fn suggest_budget_proposes_without_saving_and_its_amounts_can_be_assigned() {
    let mut s=Seed::new();
    s.store.insert_entry(&Entry { id:0,date:day(10,14),amount:-30000,notes:String::new(),cleared:true,account_id:Some(s.bank),category_id:Some(s.food),payee_id:None,schedule_id:None }).unwrap();
    let before=s.call("get_budget_month",json!({"month":"2026-10"}));
    assert_eq!(before["cash"].as_f64().unwrap(), before["toBudget"].as_f64().unwrap()+before["groups"].as_array().unwrap().iter().flat_map(|g| g["categories"].as_array().unwrap()).map(|c| c["available"].as_f64().unwrap()).sum::<f64>());
    let r=s.call("suggest_budget",json!({}));
    assert_eq!(r["month"],"2026-10");
    assert!(!r["categories"].as_array().unwrap().is_empty(), "{r}");
    assert_eq!(s.call("get_budget_month",json!({"month":"2026-10"})), before);
    for c in r["categories"].as_array().unwrap() { let set=s.call("set_budget_amount",json!({"month":"2026-10","categoryId":c["categoryId"],"amount":c["assign"]})); assert_eq!(set["budgeted"],c["assign"]); }
    assert_eq!(s.call("suggest_budget",json!({}))["categories"], json!([]));
}
