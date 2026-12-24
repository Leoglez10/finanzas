//! Cajitas: money set aside inside an account.
use chrono::NaiveDate;
use finanzas_core::{service, store::Store, Id};

fn day() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 22).unwrap() }
fn setup() -> (Store, Id) {
    let mut db = Store::open_in_memory().unwrap();
    let nu = service::create_account(&mut db, "Nu", false, Some(100_000), day(), None).unwrap().id;
    (db, nu)
}

#[test]
fn a_pocket_belongs_to_an_account_and_is_not_money_to_spend() {
    let (mut db, nu) = setup();
    let pocket = service::create_pocket(&mut db, nu, "  Ahorro  ").unwrap();
    assert_eq!((pocket.name.as_str(), pocket.off_budget), ("Ahorro", true));
    assert_eq!(service::pockets(&db).unwrap(), [(pocket.id, nu)].into());
    assert_eq!(service::account_styles(&db).unwrap()[&pocket.id].icon.as_deref(), Some("piggy"));
    let second = service::create_pocket(&mut db, nu, "Viaje").unwrap().id;
    let styles = service::account_styles(&db).unwrap();
    assert_eq!((styles[&pocket.id].color.as_deref(), styles[&second].color.as_deref()), (Some("teal"), Some("violet")));
    service::add_transfer(&mut db, nu, pocket.id, 90_000, day(), "", None).unwrap();
    let balances = db.account_balances().unwrap();
    assert_eq!((balances[&nu], balances[&pocket.id]), (10_000, 90_000));
}

#[test]
fn only_a_real_open_account_can_hold_pockets() {
    let (mut db, nu) = setup();
    let pocket = service::create_pocket(&mut db, nu, "Ahorro").unwrap().id;
    assert!(service::create_pocket(&mut db, pocket, "Otra").is_err());
    assert!(service::create_pocket(&mut db, 999, "Otra").is_err());
    assert!(service::create_pocket(&mut db, nu, "  ").is_err());
    assert_eq!(service::delete_account(&mut db, nu).unwrap_err().to_string(), "La cuenta tiene movimientos, pagos programados o compras a meses; ciérrala en vez de borrarla.");
    assert_eq!(db.list_accounts().unwrap().len(), 2);
}

#[test]
fn an_empty_account_with_pockets_is_not_deleted() {
    let mut db = Store::open_in_memory().unwrap();
    let nu = service::create_account(&mut db, "Nu", false, None, day(), None).unwrap().id;
    service::create_pocket(&mut db, nu, "Ahorro").unwrap();
    assert_eq!(service::delete_account(&mut db, nu).unwrap_err().to_string(), "La cuenta tiene cajitas; quítalas primero.");
}

#[test]
fn removing_a_pocket_needs_it_empty_and_keeps_its_history() {
    let (mut db, nu) = setup();
    let unused = service::create_pocket(&mut db, nu, "Sin usar").unwrap().id;
    service::remove_pocket(&mut db, unused).unwrap();
    assert!(db.get_account(unused).unwrap().is_none());

    let pocket = service::create_pocket(&mut db, nu, "Ahorro").unwrap().id;
    service::add_transfer(&mut db, nu, pocket, 500, day(), "", None).unwrap();
    assert_eq!(service::remove_pocket(&mut db, pocket).unwrap_err().to_string(), "Saca primero el dinero de la cajita");
    service::add_transfer(&mut db, pocket, nu, 500, day(), "", None).unwrap();
    service::remove_pocket(&mut db, pocket).unwrap();
    assert!(db.get_account(pocket).unwrap().unwrap().closed);
    assert!(service::remove_pocket(&mut db, nu).is_err());
    assert!(service::pockets(&db).unwrap().contains_key(&pocket));
}

#[test]
fn overview_sets_pocket_money_aside_and_leaves_debts_out_of_the_balance() {
    let (mut db, nu) = setup();
    let pocket = service::create_pocket(&mut db, nu, "Ahorro").unwrap().id;
    let card = service::create_account(&mut db, "Crédito", true, Some(-30_000), day(), Some(service::CardTerms::default())).unwrap().id;
    service::create_account(&mut db, "Préstamo", true, Some(-5_000), day(), None).unwrap();
    service::add_transfer(&mut db, nu, pocket, 20_000, day(), "", None).unwrap();
    service::add_transfer(&mut db, pocket, nu, 5_000, day(), "", None).unwrap();
    // Paying the card is not setting money aside, and neither is a transfer in another month.
    service::add_transfer(&mut db, nu, card, 1_000, day(), "", None).unwrap();
    service::add_transfer(&mut db, nu, pocket, 700, NaiveDate::from_ymd_opt(2026, 11, 30).unwrap(), "", None).unwrap();
    // A categorized transfer is already an expense, so it must not be subtracted twice.
    let group = service::save_category_group(&mut db, None, "Gastos").unwrap().id;
    let category = service::create_category(&mut db, group, "Ahorro").unwrap().id;
    service::add_transfer(&mut db, nu, pocket, 300, day(), "", Some(category)).unwrap();

    let view = service::overview(&db, 202612, 0).unwrap();
    assert_eq!((view.set_aside, view.current.expenses), (15_000, 300));
    assert_eq!(view.total_balance, 100_000 - 15_000 - 1_000 - 700 - 300);
    assert_eq!(service::overview_span(&db, 202612, 2, 0).unwrap().set_aside, 15_700);
}
