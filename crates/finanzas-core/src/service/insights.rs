//! Read-only views over everything: subscriptions, reports, the month's calendar and the CSV export.

use super::Result;
use crate::{domain::schedule, store::{EntryFilter, EntryRow, Store}, Cents, Frequency, Id};
use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionView {
    pub schedule_id: Id, pub name: String, pub amount: Cents, pub monthly: Cents, pub yearly: Cents,
    pub next_date: Option<NaiveDate>, pub account: Option<String>,
    /// What it cost the last time it was recorded at a different price.
    pub previous: Option<Cents>,
    /// Whose it is, when it belongs to a family member; `mine` says whether your own money pays it.
    pub member: Option<String>, pub mine: bool,
    /// Your part when a family member pays it: per charge and per month.
    pub covered: Cents, pub covered_monthly: Cents,
}

pub fn subscriptions(store: &Store) -> Result<Vec<SubscriptionView>> {
    let accounts: HashMap<Id, String> = store.list_accounts()?.into_iter().map(|a| (a.id, a.name)).collect();
    let members: HashMap<Id, String> = store.family_members()?.into_iter().map(|m| (m.id, m.name)).collect();
    let (family, external) = (store.personal_family_schedule_members()?, store.family_schedule_ids(true)?);
    let covered = store.covered_subscriptions()?;
    let mut posted: HashMap<Id, Vec<Cents>> = HashMap::new();
    for (id, amount) in store.posted_amounts()? { posted.entry(id).or_default().push(amount); }
    let mut owner: HashMap<Id, String> = family.into_iter().filter_map(|(s, m)| Some((s, members.get(&m)?.clone()))).collect();
    for (id, name) in &members {
        for (schedule_id, _) in store.family_schedule_labels(*id)? { owner.insert(schedule_id, name.clone()); }
    }
    let mut list = Vec::new();
    for s in store.list_schedules()? {
        let (Some(rule), false) = (&s.recurrence, s.completed || s.amount >= 0 || s.recurrence.as_ref().is_some_and(|r| r.is_once())) else { continue };
        let amount = -s.amount;
        let per_year = match rule.frequency { Frequency::Daily => 365, Frequency::Weekly => 52, Frequency::Monthly => 12, Frequency::Yearly => 1 };
        let per_year = |amount: Cents| amount * per_year / Cents::from(rule.interval.max(1));
        let monthly = |amount: Cents| (per_year(amount) as f64 / 12.0).round() as Cents;
        let covered = covered.get(&s.id).copied().unwrap_or(0);
        list.push(SubscriptionView {
            schedule_id: s.id, name: s.name.clone(), amount, monthly: monthly(amount), yearly: per_year(amount),
            next_date: schedule::effective_next_date(&s), account: s.account_id.and_then(|id| accounts.get(&id).cloned()),
            previous: posted.get(&s.id).and_then(|a| a.iter().copied().find(|p| *p != amount)),
            member: owner.get(&s.id).cloned(), mine: !external.contains(&s.id),
            covered, covered_monthly: monthly(covered),
        });
    }
    list.sort_by(|a, b| b.yearly.cmp(&a.yearly).then_with(|| a.name.cmp(&b.name)));
    Ok(list)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthTotals {
    pub month: String, pub income: Cents, pub spending: Cents, pub net_worth: Cents,
    /// Your part of what family members paid; never included in `spending`.
    pub covered: Cents,
}
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCompare { pub name: String, pub current: Cents, pub previous: Cents, pub covered: Cents, pub previous_covered: Cents }
#[derive(Debug, Serialize)]
pub struct PayeeTotal { pub name: String, pub amount: Cents, pub count: u32 }
/// How much of your spending a family member covered in the month.
#[derive(Debug, Serialize)]
pub struct CoveredBy { pub name: String, pub amount: Cents }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report { pub months: Vec<MonthTotals>, pub categories: Vec<CategoryCompare>, pub payees: Vec<PayeeTotal>, pub covered_by: Vec<CoveredBy> }

fn first_of(date: NaiveDate) -> NaiveDate { date.with_day(1).unwrap_or(date) }
fn last_of(first: NaiveDate) -> NaiveDate { first.checked_add_months(Months::new(1)).and_then(|d| d.pred_opt()).unwrap_or(first) }

/// The opening balance of an account is where it started, not money earned or spent.
fn is_opening(r: &EntryRow) -> bool { r.notes == "Saldo inicial" && r.payee_id.is_none() && r.category_id.is_none() }

fn all_entries(store: &Store) -> Result<Vec<EntryRow>> { Ok(store.entries(&EntryFilter::default())?.0) }

/// Twelve months ending in the month of `date`; categories and payees compare that month with the one before.
pub fn report(store: &Store, date: NaiveDate) -> Result<Report> {
    let entries = all_entries(store)?;
    let types = super::account_types(store)?;
    let off_budget: Vec<Id> = store.list_accounts()?.into_iter().filter(|a| a.off_budget).map(|a| a.id).collect();
    let values = store.investment_rows()?;
    // Money of your own that came in or went out: no transfers, openings or off-budget accounts.
    let flows: Vec<&EntryRow> = entries.iter().filter(|r| r.transfer_account_id.is_none_or(|other| r.category_id.is_some() && off_budget.contains(&other)) && !is_opening(r)
        && r.account_id.is_some_and(|a| !off_budget.contains(&a))).collect();
    let covered = store.covered_for_you()?;
    let (current, previous) = (first_of(date), first_of(date).checked_sub_months(Months::new(1)).unwrap_or(date));

    let months = (0..12).rev().filter_map(|back| current.checked_sub_months(Months::new(back))).map(|first| -> Result<MonthTotals> {
        let last = last_of(first);
        let inside = |r: &&&EntryRow| r.date >= first && r.date <= last;
        let mut balances: HashMap<Id, Cents> = HashMap::new();
        for r in entries.iter().filter(|r| r.date <= last) { if let Some(a) = r.account_id { *balances.entry(a).or_default() += r.amount; } }
        // An investment is worth what was last recorded, not what was put in.
        for (account, history) in values.iter().filter(|(a, _)| types.get(a) == Some(&super::AccountType::Investment)) {
            if let Some(point) = history.iter().rev().find(|p| p.date <= last) {
                let balance = balances.get(account).copied().unwrap_or(0);
                balances.insert(*account, super::assets::worth(store, *account, point, balance)?);
            }
        }
        Ok(MonthTotals {
            month: first.format("%Y-%m").to_string(),
            income: flows.iter().filter(inside).filter(|r| r.amount > 0).map(|r| r.amount).sum(),
            spending: -flows.iter().filter(inside).filter(|r| r.amount < 0).map(|r| r.amount).sum::<Cents>(),
            net_worth: balances.values().sum(),
            covered: covered.iter().filter(|(d, ..)| *d >= first && *d <= last).map(|(.., amount)| amount).sum(),
        })
    }).collect::<Result<Vec<_>>>()?;

    let mut categories: BTreeMap<String, CategoryCompare> = BTreeMap::new();
    let mut payees: BTreeMap<String, (Cents, u32)> = BTreeMap::new();
    for r in flows.iter().filter(|r| r.amount < 0) {
        let month = first_of(r.date);
        if month != current && month != previous { continue; }
        let slot = categories.entry(r.category_name.clone().unwrap_or_else(|| "Sin categoría".into())).or_default();
        if month == current {
            slot.current -= r.amount;
            let payee = payees.entry(r.payee_name.clone().unwrap_or_else(|| "Sin comercio".into())).or_default();
            payee.0 -= r.amount;
            payee.1 += 1;
        } else { slot.previous -= r.amount; }
    }
    let mut payers: BTreeMap<String, Cents> = BTreeMap::new();
    for (date, category, payer, amount) in covered {
        let month = first_of(date);
        if month != current && month != previous { continue; }
        let slot = categories.entry(category.unwrap_or_else(|| "Sin categoría".into())).or_default();
        if month == current { slot.covered += amount; *payers.entry(payer).or_default() += amount; } else { slot.previous_covered += amount; }
    }
    let mut categories: Vec<_> = categories.into_iter().map(|(name, c)| CategoryCompare { name, ..c }).collect();
    categories.sort_by_key(|c| std::cmp::Reverse((c.current + c.covered, c.previous + c.previous_covered)));
    let mut payees: Vec<_> = payees.into_iter().map(|(name, (amount, count))| PayeeTotal { name, amount, count }).collect();
    payees.sort_by_key(|p| std::cmp::Reverse(p.amount));
    let mut covered_by: Vec<_> = payers.into_iter().map(|(name, amount)| CoveredBy { name, amount }).collect();
    covered_by.sort_by_key(|c| std::cmp::Reverse(c.amount));
    Ok(Report { months, categories, payees, covered_by })
}

/// Every movement, oldest first.
pub fn export_csv(store: &Store) -> Result<String> {
    fn cell(text: &str) -> String {
        // A spreadsheet runs a cell that starts like a formula; bank imports are not trusted text.
        let safe = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}") } else { text.to_owned() };
        if safe.contains([',', '"', '\n', '\r']) { format!("\"{}\"", safe.replace('"', "\"\"")) } else { safe }
    }
    let mut out = String::from("Fecha,Cuenta,Comercio,Categoría,Nota,Monto,Transferencia\n");
    for r in all_entries(store)?.iter().rev() {
        let amount = format!("{}{}.{:02}", if r.amount < 0 { "-" } else { "" }, r.amount.unsigned_abs() / 100, r.amount.unsigned_abs() % 100);
        let text = |o: &Option<String>| cell(o.as_deref().unwrap_or(""));
        out.push_str(&format!("{},{},{},{},{},{},{}\n", r.date, text(&r.account_name), text(&r.payee_name), text(&r.category_name), cell(&r.notes), amount, text(&r.transfer_account)));
    }
    Ok(out)
}

#[derive(Debug, Serialize)]
pub struct CalendarEvent {
    pub date: NaiveDate,
    /// "cut", "payment", "charge", "income", "posted" (a scheduled movement already recorded)
    /// or "family" (paid by a family member; it never leaves your accounts).
    pub kind: &'static str,
    pub name: String,
    pub amount: Option<Cents>,
    /// Who pays a "family" event.
    pub payer: Option<String>,
    /// A card payment whose statement has not closed: the amount is what it adds up to so far.
    pub estimated: bool,
}

/// Card cuts and due days, loan payments, scheduled movements and what family members pay in the month of `date`.
/// Card payments carry an amount for the closed statement and the open one; later ones are unknown.
pub fn calendar(store: &Store, date: NaiveDate, today: NaiveDate) -> Result<Vec<CalendarEvent>> {
    let (first, last) = (first_of(date), last_of(first_of(date)));
    let on = |day: u32| first.with_day(day.min(last.day())).unwrap_or(last);
    let names: HashMap<Id, String> = store.list_accounts()?.into_iter().filter(|a| !a.closed).map(|a| (a.id, a.name)).collect();
    let balances = store.account_balances()?;
    let types = super::account_types(store)?;
    let mut events = Vec::new();
    let card_payments = super::debts::card_payments(store, today)?;
    for (account, terms) in store.card_terms()? {
        let Some(name) = names.get(&account) else { continue };
        if let Some(day) = terms.cut_day { events.push(CalendarEvent { date: on(day), kind: "cut", name: name.clone(), amount: None, payer: None, estimated: false }); }
        if let Some(day) = terms.due_day {
            let known = card_payments.iter().find(|p| p.account_id == account && p.date == on(day));
            events.push(CalendarEvent { date: on(day), kind: "payment", name: name.clone(), amount: known.map(|p| p.amount), payer: None, estimated: known.is_some_and(|p| p.estimated) });
        }
    }
    for (account, loan) in store.loan_rows()? {
        let Some(name) = names.get(&account).filter(|_| types.get(&account) == Some(&super::AccountType::Loan)) else { continue };
        if balances.get(&account).copied().unwrap_or(0) < 0 && on(loan.start_date.day()) > loan.start_date {
            events.push(CalendarEvent { date: on(loan.start_date.day()), kind: "payment", name: name.clone(), amount: Some(loan.monthly_payment), payer: None, estimated: false });
        }
    }
    let external = store.family_schedule_ids(true)?;
    let mut payers: HashMap<Id, String> = HashMap::new();
    for member in store.family_members()? {
        for (schedule_id, _) in store.family_schedule_labels(member.id)? { payers.insert(schedule_id, member.name.clone()); }
    }
    let schedules = store.list_schedules()?;
    for s in &schedules {
        let family = external.contains(&s.id);
        let (Some(next), Some(rule)) = (schedule::effective_next_date(s), &s.recurrence) else { continue };
        for date in rule.occurrences(next.max(first), last) {
            let kind = if family { "family" } else if s.amount < 0 { "charge" } else { "income" };
            events.push(CalendarEvent { date, kind, name: s.name.clone(), amount: Some(s.amount.abs()), payer: payers.get(&s.id).filter(|_| family).cloned(), estimated: false });
        }
    }
    for r in all_entries(store)?.into_iter().filter(|r| r.date >= first && r.date <= last) {
        let Some(found) = r.schedule_id.and_then(|id| schedules.iter().find(|s| s.id == id)) else { continue };
        events.push(CalendarEvent { date: r.date, kind: "posted", name: found.name.clone(), amount: Some(r.amount.abs()), payer: None, estimated: false });
    }
    events.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.name.cmp(&b.name)));
    Ok(events)
}
