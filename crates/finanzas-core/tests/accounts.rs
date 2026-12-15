use chrono::NaiveDate;
use finanzas_core::{service::{self, AccountEdit, AccountType}, store::Store};

fn day() -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, 14).unwrap() }

#[test]
fn an_account_can_be_renamed_closed_and_change_type() {
    let mut db = Store::open_in_memory().unwrap();
    let id = service::create_account(&mut db, "Banco", false, Some(1_000), day(), None).unwrap().id;
    service::set_debit_card(&db, id, Some("0042")).unwrap();
    assert_eq!(service::account_types(&db).unwrap()[&id], AccountType::Debit);

    service::edit_account(&mut db, id, AccountEdit { name: Some("  Nu ".into()), kind: Some(AccountType::Credit), closed: Some(true), ..Default::default() }).unwrap();
    let account = db.get_account(id).unwrap().unwrap();
    assert_eq!((account.name.as_str(), account.closed), ("Nu", true));
    assert_eq!(service::account_types(&db).unwrap()[&id], AccountType::Credit);
    // The digits follow the card into its credit terms.
    assert_eq!(service::debts(&db, day()).unwrap().debts.len(), 0, "closed accounts are not debts");
    service::edit_account(&mut db, id, AccountEdit { closed: Some(false), ..Default::default() }).unwrap();
    assert_eq!(service::debts(&db, day()).unwrap().debts[0].terms.as_ref().unwrap().last_four.as_deref(), Some("0042"));

    for (kind, off_budget) in [(AccountType::Cash, false), (AccountType::Savings, false), (AccountType::Investment, true), (AccountType::Loan, false), (AccountType::Debit, false)] {
        service::edit_account(&mut db, id, AccountEdit { kind: Some(kind), off_budget: Some(off_budget), ..Default::default() }).unwrap();
        assert_eq!(service::account_types(&db).unwrap()[&id], kind);
    }
    assert!(service::edit_account(&mut db, id, AccountEdit { name: Some(" ".into()), ..Default::default() }).is_err());
}

#[test]
fn only_an_unused_account_can_be_deleted() {
    let mut db = Store::open_in_memory().unwrap();
    let used = service::create_account(&mut db, "Con movimientos", false, Some(1_000), day(), None).unwrap().id;
    let empty = service::create_account(&mut db, "Vacía", false, None, day(), None).unwrap().id;
    service::set_debit_card(&db, empty, Some("1234")).unwrap();

    assert_eq!(service::delete_account(&mut db, used).unwrap_err().to_string(), "La cuenta tiene movimientos, pagos programados o compras a meses; ciérrala en vez de borrarla.");
    service::delete_account(&mut db, empty).unwrap();
    assert!(db.get_account(empty).unwrap().is_none());
    assert!(service::debit_cards(&db).unwrap().is_empty(), "a reused id must not inherit the mark");
}

#[test]
fn an_account_with_purchases_in_months_is_not_deleted() {
    let mut db = Store::open_in_memory().unwrap();
    let card = service::create_account(&mut db, "Oro", false, None, day(), Some(Default::default())).unwrap().id;
    service::save_installment(&mut db, None, service::InstallmentDraft { account_id: card, name: "Tele".into(), total: 1_200, months: 12, start_date: day(), annual_rate: 0 }).unwrap();
    assert!(service::delete_account(&mut db, card).is_err());
}
