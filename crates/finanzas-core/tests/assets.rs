use chrono::NaiveDate;
use finanzas_core::{service::{self, LoanTerms}, store::Store};

fn day(m: u32, d: u32) -> NaiveDate { NaiveDate::from_ymd_opt(2026, m, d).unwrap() }

#[test]
fn a_loan_knows_what_is_paid_when_it_ends_and_what_paying_extra_saves() {
    let mut db = Store::open_in_memory().unwrap();
    let id = service::create_account(&mut db, "Auto", false, None, day(1, 1), None).unwrap().id;
    service::set_account_style(&db, id, Some("house"), None).unwrap();
    let bank = service::create_account(&mut db, "Banco", false, Some(100_000), day(1, 1), None).unwrap().id;
    let terms = LoanTerms { principal: 120_000, annual_rate: 1200, monthly_payment: 10_000, term_months: Some(13), start_date: day(1, 1) };
    service::set_loan(&mut db, id, Some(terms.clone())).unwrap();
    // With no movements yet, the original amount is what is owed.
    service::add_transfer(&mut db, bank, id, 20_000, day(2, 1), "", None).unwrap();

    let loan = &service::assets(&db, day(12, 14), 0).unwrap().loans[0];
    assert_eq!((loan.owed, loan.paid, loan.terms.clone()), (100_000, 20_000, terms));
    let plain = loan.payoff.as_ref().unwrap();
    assert_eq!((plain.months, plain.interest, plain.end_date), (11, 5_898, NaiveDate::from_ymd_opt(2027, 11, 14).unwrap()));

    let faster = service::assets(&db, day(12, 14), 10_000).unwrap().loans[0].payoff.clone().unwrap();
    assert!(faster.months < plain.months && faster.interest < plain.interest);

    let never = LoanTerms { monthly_payment: 100, ..loan.terms.clone() };
    service::set_loan(&mut db, id, Some(never)).unwrap();
    assert!(service::assets(&db, day(12, 14), 0).unwrap().loans[0].payoff.is_none(), "the payment does not cover the interest");
    service::set_loan(&mut db, id, None).unwrap();
    assert!(service::assets(&db, day(12, 14), 0).unwrap().loans.is_empty());
}

#[test]
fn an_investment_compares_what_was_put_in_with_what_it_is_worth() {
    let mut db = Store::open_in_memory().unwrap();
    let id = service::create_account(&mut db, "Cetes", true, Some(50_000), day(1, 1), None).unwrap().id;
    service::set_account_style(&db, id, Some("chart"), None).unwrap();

    let view = &service::assets(&db, day(12, 14), 0).unwrap().investments[0];
    assert_eq!((view.contributed, view.value, view.gain), (50_000, 50_000, 0));

    service::set_investment_value(&db, id, day(6, 1), Some(52_000)).unwrap();
    service::set_investment_value(&db, id, day(12, 1), Some(48_000)).unwrap();
    service::set_investment_value(&db, id, day(12, 1), Some(55_000)).unwrap();
    let view = &service::assets(&db, day(12, 14), 0).unwrap().investments[0];
    assert_eq!((view.value, view.gain, view.history.len()), (55_000, 5_000, 2));

    service::set_investment_value(&db, id, day(12, 1), None).unwrap();
    assert_eq!(service::assets(&db, day(12, 14), 0).unwrap().investments[0].value, 52_000);
    assert!(service::set_investment_value(&db, id, day(1, 1), Some(-1)).is_err());
}

#[test]
fn a_recorded_value_keeps_up_with_money_moved_afterwards() {
    let mut db = Store::open_in_memory().unwrap();
    let fund = service::create_account(&mut db, "Cetes", true, Some(1_000), day(1, 1), None).unwrap().id;
    let bank = service::create_account(&mut db, "Banco", false, Some(9_000), day(1, 1), None).unwrap().id;
    service::set_account_style(&db, fund, Some("chart"), None).unwrap();
    service::set_investment_value(&db, fund, day(2, 1), Some(1_100)).unwrap();
    service::add_transfer(&mut db, bank, fund, 500, day(3, 1), "", None).unwrap();
    let view = service::assets(&db, day(12, 14), 0).unwrap().investments[0].clone();
    assert_eq!((view.contributed, view.value, view.gain), (1_500, 1_600, 100));
    assert_eq!(service::report(&db, day(12, 14)).unwrap().months.last().unwrap().net_worth, 10_100);

    service::add_transfer(&mut db, fund, bank, 1_600, day(4, 1), "", None).unwrap();
    assert_eq!(service::report(&db, day(12, 14)).unwrap().months.last().unwrap().net_worth, 10_100);
    // Retyped, it is a plain account again.
    service::set_account_style(&db, fund, Some("piggy"), None).unwrap();
    assert_eq!(service::report(&db, day(12, 14)).unwrap().months.last().unwrap().net_worth, 10_000);
    assert!(service::assets(&db, day(12, 14), 0).unwrap().investments.is_empty());
}

#[test]
fn loan_data_follows_corrections_and_the_account_type() {
    let mut db = Store::open_in_memory().unwrap();
    let id = service::create_account(&mut db, "Auto", false, None, day(1, 1), None).unwrap().id;
    let terms = LoanTerms { principal: 1_000_000, annual_rate: 0, monthly_payment: 10_000, term_months: None, start_date: day(1, 1) };
    assert!(service::set_loan(&mut db, id, Some(terms.clone())).is_err(), "only a loan account takes loan data");
    service::set_account_style(&db, id, Some("house"), None).unwrap();
    service::set_loan(&mut db, id, Some(terms.clone())).unwrap();
    service::set_loan(&mut db, id, Some(LoanTerms { principal: 100_000, ..terms })).unwrap();
    assert_eq!(service::assets(&db, day(12, 14), 0).unwrap().loans[0].owed, 100_000);

    service::set_account_style(&db, id, Some("piggy"), None).unwrap();
    assert!(service::assets(&db, day(12, 14), 0).unwrap().loans.is_empty());
    assert!(service::calendar(&db, day(12, 14), day(12, 14)).unwrap().is_empty());
}

#[test]
fn the_opening_debt_of_a_loan_is_not_spending() {
    let mut db = Store::open_in_memory().unwrap();
    let id = service::create_account(&mut db, "Auto", false, None, day(1, 1), None).unwrap().id;
    service::set_account_style(&db, id, Some("house"), None).unwrap();
    service::set_loan(&mut db, id, Some(LoanTerms { principal: 120_000, annual_rate: 0, monthly_payment: 10_000, term_months: None, start_date: day(1, 1) })).unwrap();
    assert!(db.spending_by_category(day(1, 1), day(12, 31), false).unwrap().is_empty());
}
