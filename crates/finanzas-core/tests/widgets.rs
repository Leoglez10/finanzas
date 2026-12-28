use chrono::NaiveDate;
use finanzas_core::{service::{self, *}, store::Store, CategoryGroup, Frequency, Id};
use serde_json::{json, Value};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }
const TODAY: (u32, u32) = (12, 16);
fn today() -> NaiveDate { day(TODAY.0, TODAY.1) }

struct Seed { db: Store, bank: Id, save: Id, food: Id }
fn seed() -> Seed {
    let mut db = Store::open_in_memory().unwrap();
    let bank = create_account(&mut db, "Banco", false, Some(100_000), day(10, 1), None).unwrap().id;
    let save = create_account(&mut db, "Ahorro", true, None, day(10, 1), None).unwrap().id;
    let group = |db: &Store, name: &str, is_income| db.insert_category_group(&CategoryGroup { id: 0, name: name.into(), is_income, sort_order: 0.0 }).unwrap();
    let (earn, spend) = (group(&db, "Ingresos", true), group(&db, "Gastos", false));
    let pay = create_category(&mut db, earn, "Sueldo").unwrap().id;
    let food = create_category(&mut db, spend, "Comida").unwrap().id;
    let home = create_category(&mut db, spend, "Casa").unwrap().id;
    db.set_budget(202612, food, 10_000).unwrap();
    for (date, amount, payee, category) in [
        (day(12, 1), 50_000, "Empresa", Some(pay)), (day(12, 2), -3_000, "Súper", Some(food)), (day(12, 9), -1_500, "Amazon", Some(food)),
        (day(12, 9), 500, "Súper", Some(food)), (day(12, 10), -20_000, "Renta", Some(home)), (day(12, 11), -700, "Kiosco", None),
        (day(12, 12), 9_999, "Un amigo", None), (day(11, 9), -2_000, "Súper", Some(food)),
    ] { add_entry(&db, NewEntry { date, amount, account_id: bank, payee: Some(payee.into()), category_id: category, notes: String::new(), cleared: true, ..Default::default() }).unwrap(); }
    add_entry(&db, NewEntry { date: day(12, 3), amount: -400, account_id: save, payee: Some("Comisión".into()), category_id: None, notes: String::new(), cleared: true, ..Default::default() }).unwrap();
    add_transfer(&mut db, bank, save, 5_000, day(12, 4), "", None).unwrap();
    Seed { db, bank, save, food }
}
fn spec(fields: Value) -> WidgetSpec {
    let mut all = json!({"title": "Prueba", "period": "thisMonth"});
    all.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
    serde_json::from_value(all).unwrap()
}
impl Seed {
    fn read(&self, fields: Value) -> WidgetData { preview_widget(&self.db, spec(fields), today(), this_month(today())).unwrap() }
    fn refused(&self, fields: Value) -> String { save_widget(&self.db, None, spec(fields)).unwrap_err().to_string() }
}
fn rows(data: &WidgetData) -> Vec<(&str, i64)> { data.rows.iter().map(|r| (r.label.as_str(), r.value)).collect() }

#[test]
fn spending_by_category_leaves_out_transfers_openings_and_loans_and_nets_refunds() {
    let s = seed();
    let data = s.read(json!({"group": "category"}));
    assert_eq!(rows(&data), [("Casa", 20_000), ("Comida", 4_000), ("Sin categoría", 700)]);
    assert_eq!((data.value, data.left_out), (24_700, 1));
    // What has a category is what Resumen says.
    assert_eq!(data.value - 700, overview(&s.db, 202612, 0).unwrap().current.expenses);
    assert_eq!(s.read(json!({"kind": "income"})).value, 50_000);
    assert_eq!(s.read(json!({"kind": "net"})).value, 50_000 - 24_700);
    assert_eq!(s.read(json!({"includeOffBudget": true})).value, 25_100);
    assert_eq!(s.read(json!({"accounts": [s.save]})).value, 400);
}

#[test]
fn filters_narrow_what_is_added_up() {
    let s = seed();
    for (fields, value) in [
        (json!({"categories": [s.food]}), 4_000), (json!({"text": "SUPER"}), 2_500), (json!({"shop": "amazon"}), 1_500),
        (json!({"min": 2_000}), 23_000), (json!({"max": 1_000}), 200), (json!({"period": "custom", "start": "2026-12-09", "end": "2026-12-09"}), 1_000),
        (json!({"period": "lastMonth"}), 2_000), (json!({"period": "thisWeek"}), 0),
    ] {
        assert_eq!(s.read(fields.clone()).value, value, "{fields}");
    }
}

#[test]
fn timelines_keep_quiet_points_stop_today_and_limit_to_the_latest() {
    let s = seed();
    let days = s.read(json!({"group": "day"}));
    assert_eq!((days.rows.len(), days.rows[0].date, days.rows[15].date), (16, Some(day(12, 1)), Some(today())));
    assert_eq!((days.rows[1].value, days.rows[2].value), (3_000, 0));
    let months = s.read(json!({"group": "month", "period": "last3Months"}));
    assert_eq!(months.rows.iter().map(|r| (r.key.as_str(), r.value)).collect::<Vec<_>>(), [("2026-10-01", 0), ("2026-11-01", 2_000), ("2026-12-01", 24_700)]);
    let last = s.read(json!({"group": "month", "period": "last3Months", "limit": 1}));
    assert_eq!((last.rows[0].value, last.total_rows, last.value), (24_700, 3, 26_700));
    let weeks = s.read(json!({"group": "week"}));
    assert_eq!((weeks.rows[0].key.as_str(), weeks.rows.len()), ("2026-11-30", 3));
    assert_eq!(rows(&s.read(json!({"group": "weekday", "categories": [s.food]}))), [("Miércoles", 4_000)]);
}

#[test]
fn measures_and_comparison() {
    let s = seed();
    assert_eq!(s.read(json!({"measure": "count", "categories": [s.food]})).value, 3);
    assert_eq!(s.read(json!({"measure": "average", "categories": [s.food]})).value, 1_333);
    // Sixteen days so far, not the thirty-one of the month.
    assert_eq!(s.read(json!({"measure": "perDay"})).value, 1_544);
    assert_eq!(s.read(json!({"measure": "perMonth", "period": "last3Months"})).value, 8_900);
    assert_eq!(s.read(json!({"compare": true})).previous, Some(2_000));
}

#[test]
fn movements_come_newest_first_with_their_sign() {
    let s = seed();
    let data = s.read(json!({"kind": "net", "component": "list", "limit": 2}));
    assert_eq!(rows(&data), [("Kiosco", -700), ("Renta", -20_000)]);
    assert!(data.rows[0].entry_id.is_some());
    assert_eq!(data.total_rows, 6);
}

#[test]
fn the_other_sources_match_their_screens() {
    let mut s = seed();
    let budget = s.read(json!({"source": "budget", "component": "progress"}));
    assert_eq!((rows(&budget), budget.goal), (vec![("Casa", 20_000), ("Comida", 4_000)], Some(10_000)));
    let accounts = s.read(json!({"source": "accounts"}));
    assert_eq!(accounts.value, overview(&s.db, 202612, 0).unwrap().total_balance);
    let worth = s.read(json!({"source": "netWorth", "component": "line", "compare": true}));
    assert_eq!((worth.value, worth.previous, worth.rows.len()), (accounts.value, Some(98_000), 16));
    save_schedule(&mut s.db, None, &ScheduleDraft { name: "Netflix".into(), amount: -200, account_id: Some(s.bank), category_id: None, payee: "Netflix".into(),
        frequency: Frequency::Monthly, interval: 1, start: day(12, 20), skip_weekend: false, auto_post: false, once: None }).unwrap();
    let upcoming = s.read(json!({"source": "upcoming", "days": 7}));
    assert_eq!((rows(&upcoming), upcoming.rows[0].date), (vec![("Netflix", 200)], Some(day(12, 20))));
    assert_eq!(s.read(json!({"source": "subscriptions"})).value, 200);
    let wish = save_wish(&mut s.db, None, WishDraft { name: "Consola".into(), price: 9_000, url: String::new(), notes: String::new(), category_id: Some(s.food), kind: WishKind::Compra, target_date: None, items: None }).unwrap();
    reserve_wish(&mut s.db, wish.id, 3_000, today()).unwrap();
    let wishes = s.read(json!({"source": "wishes", "component": "progress"}));
    assert_eq!((wishes.value, wishes.goal), (3_000, Some(9_000)));
    for source in ["debts", "family"] { assert_eq!(s.read(json!({"source": source})).value, 0); }
    assert_eq!(s.read(json!({"source": "note", "component": "text", "note": "Hola"})), WidgetData::default());
}

#[test]
fn definitions_that_cannot_be_drawn_are_refused() {
    let s = seed();
    for (fields, why) in [
        (json!({"title": " "}), "título"), (json!({"component": "text"}), "nota"), (json!({"source": "note", "component": "text"}), "Escribe"),
        (json!({"component": "line"}), "línea"), (json!({"component": "progress"}), "meta"), (json!({"source": "accounts", "group": "month"}), "agrupar"),
        (json!({"source": "wishes", "measure": "count"}), "movimientos"), (json!({"icon": "<svg>"}), "icono"), (json!({"categories": [999]}), "categorías"),
        (json!({"accounts": [999]}), "cuentas"), (json!({"limit": 0}), "renglones"), (json!({"goal": -5}), "meta"), (json!({"width": 7}), "tamaño"),
        (json!({"min": 5, "max": 1}), "mínimo"), (json!({"period": "custom"}), "desde"), (json!({"days": 0}), "días"),
    ] { let got = s.refused(fields.clone()); assert!(got.contains(why), "{fields}: {got}"); }
    assert!(widgets(&s.db).unwrap().is_empty());
    for bad in [json!({"title": "x", "html": "<b>"}), json!({"title": "x", "color": "#ff0000"}), json!({"component": "list"})] { assert!(serde_json::from_value::<WidgetSpec>(bad).is_err()); }
}

#[test]
fn a_widget_is_saved_changed_deleted_and_brought_back() {
    let s = seed();
    let (first, other) = (save_widget(&s.db, None, spec(json!({}))).unwrap(), save_widget(&s.db, None, spec(json!({"title": "Otro"}))).unwrap());
    save_widget(&s.db, Some(first), spec(json!({"title": "Cambiado", "color": "violet"}))).unwrap();
    assert_eq!(widget(&s.db, first).unwrap().title, "Cambiado");
    let old = delete_widget(&s.db, other).unwrap();
    assert!(matches!(save_widget(&s.db, Some(other), old.clone()), Err(ServiceError::NotFound)));
    // Its id is not given to the next one, whose place on Resumen it would take.
    assert!(save_widget(&s.db, None, spec(json!({}))).unwrap() > other);
    assert_eq!(restore_widget(&s.db, Some(other), old).unwrap(), other);
    assert_eq!(widgets(&s.db).unwrap().len(), 3);
    let shown = dashboard(&s.db, today(), this_month(today())).unwrap();
    assert!(shown.layout.is_none() && shown.widgets.iter().all(|w| w.data.is_some() && w.error.is_none()));
}

#[test]
fn a_widget_outlives_the_category_it_reads() {
    let s = seed();
    let id = save_widget(&s.db, None, spec(json!({"categories": [s.food]}))).unwrap();
    s.db.delete_category(s.food).unwrap();
    let shown = dashboard(&s.db, today(), this_month(today())).unwrap();
    assert_eq!((shown.widgets[0].id, shown.widgets[0].data.as_ref().unwrap().value), (id, 0));
}

#[test]
fn an_agent_arranges_what_the_app_arranged() {
    let s = seed();
    let own = format!("w{}", save_widget(&s.db, None, spec(json!({"width": 3, "height": 2}))).unwrap());
    let ids = |places: &[WidgetPlace]| places.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    let start = dashboard_places(&s.db).unwrap();
    assert_eq!((start[0].id.as_str(), start.last().unwrap().id.as_str(), start.last().unwrap().w), ("hero", own.as_str(), Some(3)));
    save_dashboard_layout(&s.db, r#"{"wide":[{"id":"kpis","hidden":false,"x":0,"y":0,"w":6,"h":1},{"id":"hero","hidden":true,"x":0,"y":1,"w":2,"h":2},{"id":"gone","hidden":false,"x":0,"y":0,"w":1,"h":1}],"narrow":null}"#).unwrap();
    let app = dashboard_places(&s.db).unwrap();
    assert_eq!((&ids(&app)[..2], app[1].hidden, app[1].w), (&["kpis".to_owned(), "hero".to_owned()][..], true, Some(2)));
    let moves = [WidgetMove { id: own.clone(), w: Some(6), ..Default::default() }, WidgetMove { id: "hero".into(), hidden: Some(false), ..Default::default() }];
    let after = arrange_dashboard(&s.db, &moves).unwrap();
    assert_eq!((&ids(&after)[..3], after[0].w, after[0].h, after[1].hidden), (&[own, "hero".into(), "kpis".into()][..], Some(6), Some(2), false));
    assert_eq!(dashboard_places(&s.db).unwrap(), after);
    assert_eq!(after.len(), 15);
    for moves in [vec![WidgetMove { id: "nada".into(), ..Default::default() }], vec![WidgetMove { id: "hero".into(), ..Default::default() }; 2], vec![WidgetMove { id: "hero".into(), h: Some(9), ..Default::default() }]] {
        assert!(arrange_dashboard(&s.db, &moves).is_err());
    }
    assert!(save_dashboard_layout(&s.db, "{").is_err());
    assert_eq!(dashboard_places(&s.db).unwrap(), after);
    save_dashboard_layout(&s.db, "null").unwrap();
    assert!(dashboard(&s.db, today(), this_month(today())).unwrap().layout.is_none());
}

#[test]
fn a_database_from_0_19_gets_widgets_and_keeps_its_movements() {
    let path = std::env::temp_dir().join(format!("finanzas-widgets-{}.db", std::process::id()));
    let mut db = Store::open(&path).unwrap();
    let bank = create_account(&mut db, "Nu", false, Some(5_000), day(1, 1), None).unwrap().id;
    drop(db);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch("DROP TABLE widget; PRAGMA user_version = 16;").unwrap();
    drop(conn);
    let db = Store::open(&path).unwrap();
    assert_eq!(db.account_balances().unwrap()[&bank], 5_000);
    let id = service::save_widget(&db, None, spec(json!({}))).unwrap();
    drop(db);
    assert_eq!(service::widgets(&Store::open(&path).unwrap()).unwrap()[0].0, id);
    for end in ["", "-wal", "-shm"] { let _ = std::fs::remove_file(format!("{}{end}", path.display())); }
}

#[test]
fn a_deleted_account_leaves_the_widget_editable_and_never_shows_the_next_one() {
    let mut s = seed();
    let gone = create_account(&mut s.db, "Temporal", false, None, today(), None).unwrap().id;
    let only = save_widget(&s.db, None, spec(json!({"source": "accounts", "accounts": [gone]}))).unwrap();
    let both = save_widget(&s.db, None, spec(json!({"source": "accounts", "accounts": [gone, s.bank]}))).unwrap();
    delete_account(&mut s.db, gone).unwrap();
    create_account(&mut s.db, "Otra", false, Some(5_000), today(), None).unwrap();
    assert_eq!((widget(&s.db, only).unwrap().accounts, widget(&s.db, both).unwrap().accounts), (vec![0], vec![s.bank]));
    let kept = WidgetSpec { title: "Con otro nombre".into(), ..widget(&s.db, only).unwrap() };
    save_widget(&s.db, Some(only), kept).unwrap();
    assert!(dashboard(&s.db, today(), this_month(today())).unwrap().widgets[0].data.as_ref().unwrap().rows.is_empty());
}

#[test]
fn a_movement_written_down_ahead_is_in_the_total_and_in_its_column() {
    let s = seed();
    add_entry(&s.db, NewEntry { date: day(12, 20), amount: -1_000, account_id: s.bank, payee: Some("Súper".into()), category_id: Some(s.food), ..Default::default() }).unwrap();
    for group in ["day", "week", "month"] {
        let data = s.read(json!({"group": group}));
        assert_eq!((data.value, data.rows.iter().map(|r| r.value).sum::<i64>()), (25_700, 25_700), "{group}");
    }
    assert_eq!(s.read(json!({"group": "day"})).rows.last().unwrap().date, Some(day(12, 20)));
}

#[test]
fn ranges_and_texts_have_a_sensible_size() {
    let s = seed();
    assert!(s.refused(json!({"source": "netWorth", "component": "line", "period": "custom", "start": "-262143-01-01", "end": "2026-12-31"})).contains("1900"));
    assert!(s.refused(json!({"text": "x".repeat(201)})).contains("200"));
}

#[test]
fn an_agent_keeps_the_narrow_arrangement_and_says_what_it_moved() {
    let s = seed();
    let saved = || serde_json::from_str::<Value>(&dashboard(&s.db, today(), this_month(today())).unwrap().layout.unwrap()).unwrap();
    let hero = |w| [WidgetMove { id: "hero".into(), w, hidden: Some(true), h: None }];
    let moved = |v: &Value| v["list"].as_array().unwrap().iter().filter(|p| p["moved"] == true).map(|p| p["id"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    // Nothing saved yet: an arrangement from 0.19 may still be waiting, so what was asked for is marked, call after call.
    arrange_dashboard(&s.db, &hero(None)).unwrap();
    arrange_dashboard(&s.db, &[WidgetMove { id: "kpis".into(), ..Default::default() }]).unwrap();
    assert_eq!(moved(&saved()), ["kpis", "hero"]);
    save_dashboard_layout(&s.db, r#"{"wide":[{"id":"hero","hidden":false,"x":0,"y":0,"w":4,"h":2}],"narrow":[{"id":"hero","hidden":false,"x":1,"y":3,"w":2,"h":2},{"id":"kpis","hidden":false,"x":0,"y":0,"w":4,"h":1}]}"#).unwrap();
    arrange_dashboard(&s.db, &hero(Some(6))).unwrap();
    let after = saved();
    assert!(moved(&after).is_empty());
    assert_eq!(after["narrow"], json!([{"id":"hero","hidden":true,"x":1,"y":3,"w":4,"h":2},{"id":"kpis","hidden":false,"x":0,"y":0,"w":4,"h":1}]));
}

#[test]
fn a_debt_someone_helps_with_shows_your_part_and_the_whole_against_the_limit() {
    let mut s = seed();
    let card = create_account(&mut s.db, "Nu", true, Some(-5_800), day(12, 1), None).unwrap().id;
    let debts = json!({"source": "debts", "accounts": [card]});
    assert_eq!((s.read(debts.clone()).value, s.read(debts.clone()).rows[0].detail.clone()), (5_800, None));
    let mom = s.db.add_family_member("Mamá").unwrap().id;
    set_help(&mut s.db, HelpFor::Account(card), Some((mom, Some(1_500)))).unwrap();
    let mine = s.read(debts);
    assert_eq!((mine.value, mine.goal, mine.rows[0].detail.as_deref()), (4_300, None, Some("Mamá paga $15.00 de $58.00")));
    assert_eq!(s.read(json!({"source": "debts", "accounts": [card], "component": "progress"})).value, 5_800);
}

#[test]
fn a_donut_of_one_card_splits_its_limit() {
    let mut s = seed();
    let terms = CardTerms { credit_limit: Some(20_000), ..Default::default() };
    let card = create_account(&mut s.db, "Nu", true, Some(-5_800), day(12, 1), Some(terms)).unwrap().id;
    let donut = json!({"source": "debts", "component": "donut", "accounts": [card], "limit": 1});
    assert_eq!(rows(&s.read(donut.clone())), [("Debes", 5_800), ("Disponible", 14_200)]);
    let mom = s.db.add_family_member("Mamá").unwrap().id;
    set_help(&mut s.db, HelpFor::Account(card), Some((mom, Some(1_500)))).unwrap();
    let shared = s.read(donut);
    assert_eq!((rows(&shared), shared.value, shared.goal), (vec![("Tú", 4_300), ("Mamá", 1_500), ("Disponible", 14_200)], 4_300, Some(20_000)));
    // Several debts are compared with each other, as before.
    create_account(&mut s.db, "Otra", true, Some(-200), day(12, 1), None).unwrap();
    let all = s.read(json!({"source": "debts", "component": "donut", "includeOffBudget": true}));
    assert_eq!(rows(&all), [("Nu", 4_300), ("Otra", 200)]);
}
