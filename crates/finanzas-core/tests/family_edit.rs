use chrono::NaiveDate;
use finanzas_core::{service::{self, ChargeEdit, FamilyChargeDraft, FamilyPayment, Reimbursement}, store::Store};

fn day(d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, 12, d).unwrap() }

#[test]
fn members_and_charges_can_be_edited_and_paid_back() {
    let mut db = Store::open_in_memory().unwrap();
    let bank = service::create_account(&mut db, "Banco", false, Some(100_000), day(1), None).unwrap().id;
    let mom = db.add_family_member("Mama").unwrap().id;
    let card = service::add_family_card(&mut db, mom, "Su Visa", None).unwrap().id;
    let mine = service::add_family_charge(&mut db, mom, FamilyChargeDraft { split: None, date: day(2), name: "Súper".into(), amount: 500, payment: FamilyPayment::Personal { account_id: bank } }).unwrap();
    let theirs = service::add_family_charge(&mut db, mom, FamilyChargeDraft { split: None, date: day(3), name: "Gas".into(), amount: 300, payment: FamilyPayment::External { card_id: card } }).unwrap();

    service::rename_family_member(&db, mom, "  Mamá ").unwrap();
    assert_eq!(db.family_members().unwrap()[0].name, "Mamá");
    for (id, amount) in [(mine.id, 700), (theirs.id, 400)] {
        let edited = service::update_family_charge(&mut db, mom, id, ChargeEdit { split: None, date: day(4), name: "Nuevo".into(), amount }).unwrap();
        assert_eq!((edited.date, edited.name.as_str(), edited.amount), (day(4), "Nuevo", amount));
    }
    assert_eq!(service::family_owed(&db.family_charges(mom).unwrap()), 700, "only what was paid with my money");

    let paid = service::set_family_reimbursed(&mut db, mom, mine.id, Some(Reimbursement { date: day(5), account_id: Some(bank) })).unwrap();
    assert_eq!(paid.reimbursed_date, Some(day(5)));
    assert_eq!(service::family_owed(&db.family_charges(mom).unwrap()), 0);
    assert_eq!(db.account_balances().unwrap()[&bank], 100_000, "the money came back");
    assert!(service::set_family_reimbursed(&mut db, mom, theirs.id, Some(Reimbursement { date: day(5), account_id: None })).is_err());

    // Once paid back, the amounts are settled: undo that first.
    let change = |amount| ChargeEdit { split: None, date: day(4), name: "Nuevo".into(), amount };
    assert!(service::update_family_charge(&mut db, mom, mine.id, change(900)).is_err());
    service::update_family_charge(&mut db, mom, mine.id, change(700)).unwrap();
    let expense = db.family_charges(mom).unwrap().into_iter().find(|c| c.id == mine.id).unwrap().entry_id.unwrap();
    assert!(service::delete_entry(&db, expense).is_err(), "the pay back would be left alone");
    assert!(service::set_family_reimbursed(&mut db, mom, mine.id, Some(Reimbursement { date: day(5), account_id: None })).is_err());

    let undone = service::set_family_reimbursed(&mut db, mom, mine.id, None).unwrap();
    assert_eq!(undone.reimbursed_date, None);
    assert_eq!(db.account_balances().unwrap()[&bank], 99_300);

    // Deleting the income movement by hand also unmarks the charge.
    service::set_family_reimbursed(&mut db, mom, mine.id, Some(Reimbursement { date: day(5), account_id: Some(bank) })).unwrap();
    let income = db.entries(&Default::default()).unwrap().0.into_iter().find(|r| r.amount == 700 && r.date == day(5)).unwrap();
    service::delete_entry(&db, income.id).unwrap();
    assert_eq!(service::family_owed(&db.family_charges(mom).unwrap()), 700);

    assert_eq!(service::delete_family_member(&db, mom).unwrap_err().to_string(), "Este familiar tiene gastos, tarjetas, suscripciones, partes de un gasto o te ayuda a pagar algo; quítalo primero.");
    service::set_family_reimbursed(&mut db, mom, mine.id, Some(Reimbursement { date: day(5), account_id: Some(bank) })).unwrap();
    service::delete_family_charge(&mut db, mom, mine.id).unwrap();
    service::delete_family_charge(&mut db, mom, theirs.id).unwrap();
    assert_eq!(db.account_balances().unwrap()[&bank], 100_000, "expense and pay back both removed");
    service::delete_family_card(&mut db, mom, card).unwrap();
    service::delete_family_member(&db, mom).unwrap();
    assert!(db.family_members().unwrap().is_empty());
}

#[test]
fn a_charge_paid_back_without_an_account_can_still_be_deleted() {
    let mut db = Store::open_in_memory().unwrap();
    let bank = service::create_account(&mut db, "Banco", false, Some(100_000), day(1), None).unwrap().id;
    let mom = db.add_family_member("Mamá").unwrap().id;
    let charge = service::add_family_charge(&mut db, mom, FamilyChargeDraft { split: None, date: day(2), name: "Súper".into(), amount: 500, payment: FamilyPayment::Personal { account_id: bank } }).unwrap();
    service::set_family_reimbursed(&mut db, mom, charge.id, Some(Reimbursement { date: day(5), account_id: None })).unwrap();

    service::delete_family_charge(&mut db, mom, charge.id).unwrap();
    assert!(db.family_charges(mom).unwrap().is_empty());
    assert_eq!(db.account_balances().unwrap()[&bank], 100_000);
}
