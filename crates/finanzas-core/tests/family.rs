use chrono::NaiveDate;
use finanzas_core::{Account, service::{self, FamilyChargeDraft, FamilyPayment}, store::{EntryFilter, Store}};

#[test]
fn family_expenses_keep_one_personal_movement_and_no_external_ledger_effect() {
    let mut db = Store::open_in_memory().unwrap();
    let member = db.add_family_member("Mamá").unwrap();
    let other = db.add_family_member("Papá").unwrap();
    let external = db.add_family_card(member.id, "Tarjeta de mamá").unwrap();
    let other_card = db.add_family_card(other.id, "Tarjeta externa").unwrap();
    let account_id = db.insert_account(&Account {
        id: 0, name: "Mi tarjeta".into(), off_budget: false, closed: false, sort_order: 0.0,
    }).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let draft = |name: &str, amount, payment| FamilyChargeDraft { date, name: name.into(), amount, payment };
    let mine = service::add_family_charge(&mut db, member.id,
        draft("Netflix", 19_900, FamilyPayment::Personal { account_id })).unwrap();
    let hers = service::add_family_charge(&mut db, member.id,
        draft("Música", 9_900, FamilyPayment::External { card_id: external.id })).unwrap();

    let (ledger, count) = db.entries(&EntryFilter::default()).unwrap();
    assert_eq!(count, 1);
    assert_eq!(ledger.len(), 1);
    assert_eq!(Some(ledger[0].id), mine.entry_id);
    assert_eq!(ledger[0].amount, -19_900);
    assert_eq!(mine.payment_label, "Mi tarjeta");
    assert_eq!(hers.entry_id, None);
    assert_eq!(hers.payment_label, "Tarjeta de mamá");
    assert_eq!(db.account_balances().unwrap()[&account_id], -19_900);
    assert_eq!(service::spending_by_category(&db, date, date, true).unwrap().total, 19_900);
    assert_eq!(db.family_charges(member.id).unwrap(), [hers.clone(), mine.clone()]);
    assert!(db.family_charges(other.id).unwrap().is_empty());

    assert!(service::add_family_charge(&mut db, member.id,
        draft("Invalid", 500, FamilyPayment::External { card_id: other_card.id })).is_err());
    assert!(service::add_family_charge(&mut db, 999,
        draft("Invalid", 500, FamilyPayment::Personal { account_id })).is_err());
    assert_eq!(db.family_charges(member.id).unwrap(), [hers, mine]);
    assert_eq!(db.entries(&EntryFilter::default()).unwrap(), (ledger, count));
    assert_eq!(db.account_balances().unwrap()[&account_id], -19_900);
}
