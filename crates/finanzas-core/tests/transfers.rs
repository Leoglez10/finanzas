use chrono::NaiveDate;
use finanzas_core::{service::{self, EntryChanges}, store::Store};

fn day(d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, d).unwrap() }
fn account(db: &mut Store, name: &str) -> i64 { service::create_account(db, name, false, None, day(1), None).unwrap().id }

#[test]
fn a_transfer_moves_money_without_becoming_income_or_spending() {
    let mut db = Store::open_in_memory().unwrap();
    let (bank, card) = (account(&mut db, "Banco"), account(&mut db, "Tarjeta"));

    let (out, into) = service::add_transfer(&mut db, bank, card, 5_000, day(10), "pago", None).unwrap();
    assert_eq!((out.amount, into.amount), (-5_000, 5_000));
    assert_eq!(out.transfer_account.as_deref(), Some("Tarjeta"));
    assert_eq!(into.transfer_account_id, Some(bank));
    assert_eq!(db.uncategorized_income(202612).unwrap(), 0);
    assert!(db.spending_by_category(day(1), day(31), false).unwrap().is_empty());
    assert!(service::add_transfer(&mut db, bank, bank, 5_000, day(10), "", None).is_err());
    assert!(service::add_transfer(&mut db, bank, card, 0, day(10), "", None).is_err());
}

#[test]
fn editing_or_deleting_one_side_keeps_both_consistent() {
    let mut db = Store::open_in_memory().unwrap();
    let (bank, card, cash) = (account(&mut db, "Banco"), account(&mut db, "Tarjeta"), account(&mut db, "Cartera"));
    let (out, into) = service::add_transfer(&mut db, bank, card, 5_000, day(10), "", None).unwrap();

    service::update_entry(&db, into.id, EntryChanges { amount: Some(7_000), date: Some(day(11)), ..Default::default() }).unwrap();
    let out_now = db.entry_row(out.id).unwrap().unwrap();
    assert_eq!((out_now.amount, out_now.date), (-7_000, day(11)));
    assert!(service::update_entry(&db, into.id, EntryChanges { account_id: Some(bank), ..Default::default() }).is_err());

    // Swapping direction and accounts in one go.
    service::update_transfer(&mut db, out.id, card, cash, 100, day(12), "cambio", None).unwrap();
    assert_eq!((db.account_balances().unwrap()[&card], db.account_balances().unwrap()[&cash], db.account_balances().unwrap()[&bank]), (-100, 100, 0));

    service::delete_entry(&db, into.id).unwrap();
    assert!(db.entry_row(out.id).unwrap().is_none());
    assert!(db.entry_row(into.id).unwrap().is_none());
}

#[test]
fn one_side_cannot_be_turned_into_something_else() {
    let mut db = Store::open_in_memory().unwrap();
    let (bank, card) = (account(&mut db, "Banco"), account(&mut db, "Tarjeta"));
    let group = service::save_category_group(&mut db, None, "Casa").unwrap().id;
    let food = service::create_category(&mut db, group, "Comida").unwrap().id;
    let (out, _) = service::add_transfer(&mut db, bank, card, 5_000, day(10), "", None).unwrap();
    for bad in [5_000, 0] {
        assert!(service::update_entry(&db, out.id, EntryChanges { amount: Some(bad), ..Default::default() }).is_err());
    }
    assert!(service::update_entry(&db, out.id, EntryChanges { category_id: Some(Some(food)), ..Default::default() }).is_err());
    assert_eq!(db.entry_row(out.id).unwrap().unwrap().amount, -5_000);
}

#[test]
fn a_categorized_transfer_out_of_the_budget_is_taken_from_that_category() {
    let mut db = Store::open_in_memory().unwrap();
    let bank = account(&mut db, "Banco");
    let fund = service::create_account(&mut db, "Fondo", true, None, day(1), None).unwrap().id;
    let cash = account(&mut db, "Cartera");
    let group = service::save_category_group(&mut db, None, "Metas").unwrap().id;
    let saving = service::create_category(&mut db, group, "Ahorro").unwrap().id;
    let available = |db: &mut Store| service::budget_month(db, 202612).unwrap().groups.iter().flat_map(|g| g.categories.iter()).find(|c| c.id == saving).unwrap().available;

    assert!(service::add_transfer(&mut db, bank, cash, 1_000, day(10), "", Some(saving)).is_err());
    let (out, into) = service::add_transfer(&mut db, bank, fund, 1_000, day(10), "", Some(saving)).unwrap();
    assert_eq!((out.category_id, into.category_id, into.transfer_category_id), (Some(saving), None, Some(saving)));
    assert_eq!(available(&mut db), -1_000);
    assert_eq!(db.spending_by_category(day(1), day(31), false).unwrap()[0].2, 1_000);

    // Once both accounts are inside the budget the money never left it.
    service::update_transfer(&mut db, into.id, bank, cash, 1_000, day(10), "", None).unwrap();
    assert_eq!(available(&mut db), 0);
    assert!(db.spending_by_category(day(1), day(31), false).unwrap().is_empty());
}

#[test]
fn a_categorized_transfer_shows_in_the_report_and_refuses_an_unknown_category() {
    let mut db = Store::open_in_memory().unwrap();
    let bank = account(&mut db, "Banco");
    let fund = service::create_account(&mut db, "Fondo", true, None, day(1), None).unwrap().id;
    let group = service::save_category_group(&mut db, None, "Metas").unwrap().id;
    let saving = service::create_category(&mut db, group, "Ahorro").unwrap().id;
    assert!(matches!(service::add_transfer(&mut db, bank, fund, 1_000, day(10), "", Some(999)), Err(service::ServiceError::Invalid("La categoría no existe"))));
    service::add_transfer(&mut db, bank, fund, 1_000, day(10), "", Some(saving)).unwrap();
    assert_eq!(service::report(&db, day(10)).unwrap().months.last().unwrap().spending, 1_000);
}
