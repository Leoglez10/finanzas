use chrono::NaiveDate;
use finanzas_core::{service::{self, ScheduleDraft}, store::Store, Frequency};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }

fn seed() -> (Store, i64, i64) {
    let mut db = Store::open_in_memory().unwrap();
    let bank = service::create_account(&mut db, "Banco", false, Some(100_000), day(10, 1), None).unwrap().id;
    let save = service::create_account(&mut db, "Ahorro", false, None, day(10, 1), None).unwrap().id;
    let netflix = service::save_schedule(&mut db, None, &ScheduleDraft { name: "Netflix".into(), amount: -200, account_id: Some(bank), category_id: None, payee: "Netflix".into(),
        frequency: Frequency::Monthly, interval: 1, start: day(11, 20), skip_weekend: false, auto_post: false, once: None }).unwrap();
    service::post_schedule(&mut db, netflix, day(11, 20)).unwrap();
    service::add_transfer(&mut db, bank, save, 5_000, day(12, 2), "", None).unwrap();
    for (date, amount, payee) in [(day(12, 3), -1_000, "=Súper"), (day(12, 4), 3_000, "Nómina"), (day(11, 5), -400, "Súper")] {
        service::add_entry(&db, service::NewEntry { date, amount, account_id: bank, payee: Some(payee.into()), category_id: None, notes: "a,b".into(), cleared: true }).unwrap();
    }
    (db, bank, netflix)
}

#[test]
fn subscriptions_show_their_cost_and_price_rises() {
    let (mut db, bank, netflix) = seed();
    service::save_schedule(&mut db, Some(netflix), &ScheduleDraft { name: "Netflix".into(), amount: -250, account_id: Some(bank), category_id: None, payee: "Netflix".into(),
        frequency: Frequency::Monthly, interval: 1, start: day(12, 20), skip_weekend: false, auto_post: false, once: None }).unwrap();
    let list = service::subscriptions(&db).unwrap();
    assert_eq!((list[0].monthly, list[0].yearly, list[0].previous, list[0].mine), (250, 3_000, Some(200), true));
}

#[test]
fn the_report_leaves_transfers_and_opening_balances_out() {
    let (db, ..) = seed();
    let report = service::report(&db, day(12, 14)).unwrap();
    let (now, before) = (report.months.last().unwrap(), &report.months[report.months.len() - 2]);
    assert_eq!((now.month.as_str(), now.income, now.spending), ("2026-12", 3_000, 1_000));
    assert_eq!((before.income, before.spending), (0, 600));
    assert_eq!(now.net_worth, 101_400);
    assert_eq!((report.payees[0].name.as_str(), report.payees[0].amount), ("=Súper", 1_000));
    assert_eq!((report.categories[0].current, report.categories[0].previous), (1_000, 600));
    let csv = service::export_csv(&db).unwrap();
    assert!(csv.starts_with("Fecha,Cuenta,Comercio,Categoría,Nota,Monto,Transferencia\n"));
    assert!(csv.contains("2026-12-03,Banco,'=Súper,,\"a,b\",-10.00,\n"), "{csv}");
    assert!(csv.contains(",-50.00,Ahorro\n"), "{csv}");
}

#[test]
fn the_calendar_has_cuts_payments_and_charges() {
    let (mut db, ..) = seed();
    let card = service::create_account(&mut db, "Oro", false, Some(-500), day(10, 1), None).unwrap().id;
    service::set_card_terms(&db, card, Some(service::CardTerms { cut_day: Some(5), due_day: Some(25), ..Default::default() })).unwrap();
    let events = service::calendar(&db, day(12, 14), day(12, 14)).unwrap();
    let got: Vec<_> = events.iter().map(|e| (e.date, e.kind, e.name.as_str())).collect();
    assert_eq!(got, vec![(day(12, 5), "cut", "Oro"), (day(12, 20), "charge", "Netflix"), (day(12, 25), "payment", "Oro")]);
}

#[test]
fn card_payments_show_the_closed_statement_and_estimate_the_open_one() {
    let (mut db, bank, _) = seed();
    let card = service::create_account(&mut db, "Oro", false, Some(-500), day(10, 1), None).unwrap().id;
    service::set_card_terms(&db, card, Some(service::CardTerms { cut_day: Some(5), due_day: Some(25), ..Default::default() })).unwrap();
    service::add_entry(&db, service::NewEntry { date: day(12, 10), amount: -300, account_id: card, payee: None, category_id: None, notes: String::new(), cleared: true }).unwrap();
    let payment = |db: &Store, y: i32, m: u32, today: NaiveDate| service::calendar(db, NaiveDate::from_ymd_opt(y, m, 1).unwrap(), today).unwrap()
        .into_iter().find(|e| e.kind == "payment").map(|e| (e.amount, e.estimated)).unwrap();
    assert_eq!(payment(&db, 2026, 12, day(12, 14)), (Some(500), false));
    assert_eq!(payment(&db, 2027, 1, day(12, 14)), (Some(300), true), "the closed statement is not counted twice");
    assert_eq!(payment(&db, 2027, 2, day(12, 14)), (None, false));
    assert_eq!(payment(&db, 2027, 1, day(12, 28)), (Some(800), true), "an overdue statement rolls into the next one");
    service::add_transfer(&mut db, bank, card, 500, day(12, 15), "", None).unwrap();
    assert_eq!(payment(&db, 2026, 12, day(12, 16)), (Some(0), false));
    assert_eq!(payment(&db, 2027, 1, day(12, 28)), (Some(300), true));
}
