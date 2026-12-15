use finanzas_core::{service, store::Store};
use chrono::NaiveDate;

#[test]
fn debit_card_digits_are_saved_per_account_without_becoming_credit() {
    let mut db = Store::open_in_memory().unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
    let account = service::create_account(&mut db, "BBVA", false, None, date, None).unwrap().id;

    service::set_debit_card(&db, account, Some("0042")).unwrap();
    assert_eq!(service::debit_cards(&db).unwrap()[&account], "0042");
    assert!(service::debts(&db, date).unwrap().debts.is_empty());

    service::set_debit_card(&db, account, Some("hidden")).unwrap();
    assert_eq!(service::debit_cards(&db).unwrap()[&account], "hidden");
    service::set_debit_card(&db, account, None).unwrap();
    assert!(service::debit_cards(&db).unwrap().is_empty());

    assert!(service::set_debit_card(&db, account, Some("12x4")).is_err());
    assert!(service::set_debit_card(&db, account + 1, Some("1234")).is_err());
}
