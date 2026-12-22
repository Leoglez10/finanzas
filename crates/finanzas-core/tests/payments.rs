//! One-off payments: "I have to pay X before Friday", then "did you pay it?".
use chrono::NaiveDate;
use finanzas_core::{service::{self, Paid, ScheduleDraft}, store::Store, Account, Frequency, Id};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }
fn setup() -> (Store, Id) {
    let db = Store::open_in_memory().unwrap();
    let bank = db.insert_account(&Account { id: 0, name: "BBVA".into(), off_budget: false, closed: false, sort_order: 1.0 }).unwrap();
    (db, bank)
}
fn once(account_id: Option<Id>) -> ScheduleDraft {
    ScheduleDraft { name: "Camión".into(), amount: -30_000, account_id, category_id: None, payee: String::new(), frequency: Frequency::Monthly,
        interval: 1, start: day(12, 26), skip_weekend: true, auto_post: false, once: Some(true) }
}
fn names(items: Vec<service::UpcomingView>) -> Vec<(String, NaiveDate)> { items.into_iter().map(|i| (i.name, i.date)).collect() }

#[test]
fn a_one_off_payment_happens_once_and_is_not_a_subscription() {
    let (mut db, bank) = setup();
    let id = service::save_schedule(&mut db, None, &once(Some(bank))).unwrap();
    // 26/12/2026 is a Saturday: a deadline never moves.
    assert_eq!(names(service::upcoming(&db, day(12, 21), 365).unwrap()), [("Camión".to_owned(), day(12, 26))]);
    assert!(service::subscriptions(&db).unwrap().is_empty());
    assert_eq!(service::schedule_views(&db).unwrap()[0].label, "Una sola vez · próximo 26.12.2026");
    let paid = service::pay_schedule(&mut db, id, &Paid::default()).unwrap();
    assert_eq!(paid.entry.unwrap().amount, -30_000);
    assert!(service::upcoming(&db, day(12, 21), 365).unwrap().is_empty());
    assert_eq!(db.account_balances().unwrap()[&bank], -30_000);
}

#[test]
fn editing_keeps_or_changes_whether_it_happens_once() {
    let (mut db, bank) = setup();
    let id = service::save_schedule(&mut db, None, &once(Some(bank))).unwrap();
    service::save_schedule(&mut db, Some(id), &ScheduleDraft { once: None, start: day(12, 30), ..once(Some(bank)) }).unwrap();
    assert_eq!(names(service::upcoming(&db, day(12, 21), 90).unwrap()), [("Camión".to_owned(), day(12, 30))]);
    service::save_schedule(&mut db, Some(id), &ScheduleDraft { once: Some(false), start: day(12, 30), ..once(Some(bank)) }).unwrap();
    assert!(service::upcoming(&db, day(12, 21), 90).unwrap().len() > 1);
}

#[test]
fn a_payment_without_account_asks_where_the_money_came_from() {
    let (mut db, bank) = setup();
    let error = service::save_schedule(&mut db, None, &ScheduleDraft { auto_post: true, ..once(None) }).unwrap_err();
    assert_eq!(error.to_string(), "Elige una cuenta para registrarlo automáticamente");
    let id = service::save_schedule(&mut db, None, &once(None)).unwrap();
    assert_eq!(service::pay_schedule(&mut db, id, &Paid::default()).unwrap_err().to_string(), "Elige de dónde salió el dinero");
    assert!(service::post_schedule(&mut db, id, day(12, 26)).is_err());
    let paid = Paid { occurrence: Some(day(12, 26)), amount: Some(25_050), date: Some(day(12, 24)), account_id: Some(bank), card_id: None };
    let entry = service::pay_schedule(&mut db, id, &paid).unwrap().entry.unwrap();
    assert_eq!((entry.amount, entry.date, entry.account_id), (-25_050, day(12, 24), Some(bank)));
}

#[test]
fn answering_twice_never_pays_the_next_month() {
    let (mut db, bank) = setup();
    let id = service::save_schedule(&mut db, None, &ScheduleDraft { once: None, ..once(Some(bank)) }).unwrap();
    let first = names(service::upcoming(&db, day(12, 21), 10).unwrap())[0].1;
    let paid = Paid { occurrence: Some(first), ..Paid::default() };
    service::pay_schedule(&mut db, id, &paid).unwrap();
    assert_eq!(service::pay_schedule(&mut db, id, &paid).unwrap_err().to_string(), "Ese pago ya se registró o cambió de fecha");
    assert_eq!(db.account_balances().unwrap()[&bank], -30_000);
}

#[test]
fn money_from_a_family_member_is_your_expense_without_touching_your_balance() {
    let (mut db, bank) = setup();
    let mom = db.add_family_member("Mama").unwrap().id;
    let cash = service::add_family_cash(&mut db, mom, "Cartera Mamá").unwrap().id;
    let id = service::save_schedule(&mut db, None, &once(Some(bank))).unwrap();
    let both = Paid { account_id: Some(bank), card_id: Some(cash), ..Paid::default() };
    assert!(service::pay_schedule(&mut db, id, &both).is_err());
    let paid = service::pay_schedule(&mut db, id, &Paid { card_id: Some(cash), ..Paid::default() }).unwrap();
    let charge = paid.charge.unwrap();
    assert!(paid.entry.is_none());
    assert_eq!((paid.member_id, charge.amount, charge.shares[0].member_id, charge.shares[0].amount), (Some(mom), 30_000, None, 30_000));
    assert_eq!(db.account_balances().unwrap().get(&bank).copied().unwrap_or(0), 0);
    assert!(db.get_schedule(id).unwrap().unwrap().completed);
}

#[test]
fn bad_answers_change_nothing() {
    let (mut db, bank) = setup();
    let id = service::save_schedule(&mut db, None, &once(Some(bank))).unwrap();
    for paid in [Paid { amount: Some(0), ..Paid::default() }, Paid { account_id: Some(99), ..Paid::default() }, Paid { card_id: Some(99), ..Paid::default() }] {
        assert!(service::pay_schedule(&mut db, id, &paid).is_err(), "{paid:?}");
    }
    assert!(!db.get_schedule(id).unwrap().unwrap().completed);
}

#[test]
fn it_asks_from_the_reminder_day_until_paid_and_never_about_automatic_payments() {
    let (mut db, bank) = setup();
    let id = service::save_schedule(&mut db, None, &once(Some(bank))).unwrap();
    service::save_schedule(&mut db, None, &ScheduleDraft { name: "iCloud".into(), once: None, auto_post: true, ..once(Some(bank)) }).unwrap();
    service::save_schedule(&mut db, None, &ScheduleDraft { name: "Agua".into(), once: None, frequency: Frequency::Daily, start: day(12, 24), skip_weekend: false, ..once(Some(bank)) }).unwrap();
    assert!(service::pending_payments(&db, day(12, 21), 2).unwrap().is_empty());
    assert_eq!(names(service::pending_payments(&db, day(12, 24), 2).unwrap()), [("Agua".to_owned(), day(12, 24)), ("Camión".to_owned(), day(12, 26))]);
    assert!(names(service::pending_payments(&db, day(12, 31), 2).unwrap()).contains(&("Camión".to_owned(), day(12, 26))));
    service::pay_schedule(&mut db, id, &Paid::default()).unwrap();
    assert!(!names(service::pending_payments(&db, day(12, 31), 2).unwrap()).iter().any(|(n, _)| n == "Camión"));
    // The old "coming up" reminder stays only for what is recorded automatically.
    let titles: Vec<_> = service::reminders(&db, day(12, 21).and_hms_opt(8, 0, 0).unwrap(), 2, 9).unwrap().into_iter().map(|r| r.title).collect();
    assert!(!titles.is_empty() && titles.iter().all(|t| t == "Pago próximo: iCloud"), "{titles:?}");
}
