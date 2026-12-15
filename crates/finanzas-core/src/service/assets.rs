//! What a loan or an investment account knows beyond its balance.

use super::{Result, ServiceError};
use crate::{store::{EntryFilter, Store}, Cents, Entry, Id};
use chrono::{Months, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanTerms {
    pub principal: Cents,
    /// Yearly rate in basis points: 1250 is 12.5 %.
    pub annual_rate: i64,
    pub monthly_payment: Cents,
    pub term_months: Option<u32>,
    pub start_date: NaiveDate,
}

/// What is left of a loan paying a fixed amount every month.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payoff { pub months: u32, pub interest: Cents, pub end_date: NaiveDate }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanView {
    pub account_id: Id, pub name: String, pub terms: LoanTerms, pub owed: Cents, pub paid: Cents,
    /// Includes the extra payment asked for. `None` when the payment does not even cover the interest.
    pub payoff: Option<Payoff>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValuePoint { pub date: NaiveDate, pub value: Cents }

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestmentView {
    pub account_id: Id, pub name: String,
    /// The account balance: what was put in, minus what was taken out.
    pub contributed: Cents,
    /// The last recorded market value, or what was put in when none was recorded.
    pub value: Cents,
    pub gain: Cents,
    pub history: Vec<ValuePoint>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Assets { pub loans: Vec<LoanView>, pub investments: Vec<InvestmentView> }

fn payoff(owed: Cents, terms: &LoanTerms, extra: Cents, today: NaiveDate) -> Option<Payoff> {
    let rate = terms.annual_rate as f64 / 120_000.0;
    let payment = terms.monthly_payment + extra.max(0);
    let (mut left, mut months, mut interest) = (owed, 0u32, 0);
    while left > 0 {
        let charge = (left as f64 * rate).round() as Cents;
        // 100 years: a payment this close to the interest never really ends.
        if payment <= charge || months == 1_200 { return None; }
        left += charge - payment;
        interest += charge;
        months += 1;
    }
    Some(Payoff { months, interest, end_date: today.checked_add_months(Months::new(months))? })
}

/// The last recorded value plus the money put in or taken out after that day (the value includes its own day).
pub(crate) fn worth(store: &Store, account: Id, point: &ValuePoint, balance: Cents) -> Result<Cents> {
    Ok(point.value + balance - store.balance_through(account, point.date)?)
}

/// Loans and investment accounts that are open. `extra` is paid on top of each loan's monthly payment.
pub fn assets(store: &Store, today: NaiveDate, extra: Cents) -> Result<Assets> {
    let (balances, mut loans) = (store.account_balances()?, store.loan_rows()?);
    let types = super::account_types(store)?;
    let mut values = store.investment_rows()?;
    let mut result = Assets { loans: vec![], investments: vec![] };
    for account in store.list_accounts()?.into_iter().filter(|a| !a.closed) {
        let balance = balances.get(&account.id).copied().unwrap_or(0);
        if let Some(terms) = loans.remove(&account.id).filter(|_| types.get(&account.id) == Some(&super::AccountType::Loan)) {
            let owed = (-balance).max(0);
            result.loans.push(LoanView { account_id: account.id, name: account.name.clone(), owed,
                paid: (terms.principal - owed).max(0), payoff: payoff(owed, &terms, extra, today), terms });
        } else if types.get(&account.id) == Some(&super::AccountType::Investment) {
            let history: Vec<ValuePoint> = values.remove(&account.id).unwrap_or_default();
            let value = match history.last() {
                Some(point) => worth(store, account.id, point, balance)?,
                None => balance,
            };
            result.investments.push(InvestmentView { account_id: account.id, name: account.name, contributed: balance, value, gain: value - balance, history });
        }
    }
    Ok(result)
}

/// Stores or removes the loan data of an account. An account with no movements yet starts owing the principal.
pub fn set_loan(store: &mut Store, account: Id, terms: Option<LoanTerms>) -> Result<()> {
    if let Some(t) = &terms {
        if t.principal <= 0 || t.monthly_payment <= 0 { return Err(ServiceError::Invalid("El monto y la mensualidad deben ser mayores que cero")); }
        if !(0..=100_000).contains(&t.annual_rate) { return Err(ServiceError::Invalid("La tasa debe estar entre 0 y 1000 %")); }
        if t.term_months.is_some_and(|m| !(1..=600).contains(&m)) { return Err(ServiceError::Invalid("El plazo debe estar entre 1 y 600 meses")); }
    }
    store.transaction(|s| {
        if !s.account_exists(account)? { return Err(ServiceError::NotFound); }
        if let Some(t) = &terms {
            if super::account_types(s)?.get(&account) != Some(&super::AccountType::Loan) {
                return Err(ServiceError::Invalid("Primero cambia el tipo de la cuenta a Préstamo"));
            }
            if let Some(old) = s.loan_rows()?.remove(&account) {
                let opening = s.entries(&EntryFilter { account_id: Some(account), ..Default::default() })?.0.into_iter()
                    .find(|r| r.notes == "Saldo inicial" && r.payee_id.is_none() && r.amount == -old.principal);
                if let Some(mut entry) = opening.map(|r| s.get_entry(r.id)).transpose()?.flatten() {
                    entry.amount = -t.principal;
                    s.update_entry(&entry)?;
                }
            }
            if s.entries(&EntryFilter { account_id: Some(account), limit: Some(1), ..Default::default() })?.1 == 0 {
                s.insert_entry(&Entry { id: 0, date: t.start_date, amount: -t.principal, notes: "Saldo inicial".into(), cleared: true,
                    account_id: Some(account), category_id: None, payee_id: None, schedule_id: None })?;
            }
        }
        Ok(s.put_loan(account, terms.as_ref())?)
    })
}

/// Records what an investment is worth on a day; `None` removes that day.
pub fn set_investment_value(store: &Store, account: Id, date: NaiveDate, value: Option<Cents>) -> Result<()> {
    if value.is_some_and(|v| v < 0) { return Err(ServiceError::Invalid("El valor no puede ser negativo")); }
    if !store.account_exists(account)? { return Err(ServiceError::NotFound); }
    Ok(store.put_investment_value(account, date, value)?)
}
