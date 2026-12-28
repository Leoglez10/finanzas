//! A month's budget proposed from what is owed, what is due, who pays it and what is usually spent.
//! Nothing is saved here: the user accepts it.

use super::{budget_month, debts, family_owed, family_subscriptions, upcoming, Result};
use crate::{domain::{money, month}, store::{EntryFilter, Store}, Cents, Id, MonthKey};
use chrono::{Datelike, NaiveDate};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Why some money is asked for. `kind`: overspent, fixed, debt, usual or extra (the rest of a debt).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedPart { pub kind: &'static str, pub amount: Cents, pub text: String }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedCategory { pub category_id: Id, pub name: String,
    /// Assigned now, and what it would be.
    pub before: Cents, pub after: Cents, pub parts: Vec<SuggestedPart> }
/// Something to pay that no category can hold yet.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unplaced { pub name: String, pub amount: Cents, pub text: String }
/// Someone's part of something, to know but not to set aside.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SomeoneElse { pub name: String, pub who: String, pub amount: Cents }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetSuggestion {
    pub month: MonthKey, pub categories: Vec<SuggestedCategory>, pub unplaced: Vec<Unplaced>,
    /// Owed or due, and in no category yet.
    pub pending: Cents,
    /// Left to assign once `pending` is set aside. Negative: it does not reach.
    pub free: Cents,
    /// How much of `pending` there is no money for.
    pub short: Cents,
    /// Paid by someone else in the next 30 days, and what the family owes you.
    pub covered: Vec<SomeoneElse>, pub receivable: Vec<SomeoneElse>,
    /// Where the money for debts waits: a card is paid with a transfer that carries this category.
    pub debt_category: Option<Id>,
    /// Whole months behind the usual spending; 0 means there is none yet.
    pub history_months: u32,
}

const DAYS: i64 = 30;
const HISTORY: u32 = 3;

struct Need { category: Option<Id>, name: String, kind: &'static str, amount: Cents, text: String }

fn spoken(date: NaiveDate) -> String {
    let title = month::spanish_title(month::month_of(date)).to_lowercase();
    format!("{} de {}", date.day(), title.split(' ').next().unwrap_or_default())
}

/// Average spending per category in the last whole months, less what this month already took.
fn usual(store: &Store, today: NaiveDate) -> Result<(HashMap<Id, Cents>, u32)> {
    let this = month::month_of(today);
    let Some(first) = store.first_budget_entry()? else { return Ok((HashMap::new(), 0)) };
    let (mut start, mut months) = (this, 0);
    while months < HISTORY {
        let before = month::previous(start);
        // A month that began to be recorded after its first week is not a whole one.
        if first > month::first_day(before) + chrono::Days::new(6) { break; }
        start = before; months += 1;
    }
    if months == 0 { return Ok((HashMap::new(), 0)); }
    let inside: HashSet<Id> = store.list_accounts()?.into_iter().filter(|a| !a.off_budget).map(|a| a.id).collect();
    let (rows, _) = store.entries(&EntryFilter { start: Some(month::first_day(start)), end: Some(month::last_day(this)), ..Default::default() })?;
    let (mut past, mut now): (HashMap<Id, Cents>, HashMap<Id, Cents>) = Default::default();
    // Scheduled payments are asked for by themselves, on their own dates.
    for e in rows.iter().filter(|e| e.transfer_account_id.is_none() && e.schedule_id.is_none() && e.account_id.is_some_and(|id| inside.contains(&id))) {
        let Some(category) = e.category_id else { continue };
        *(if month::month_of(e.date) == this { &mut now } else { &mut past }).entry(category).or_default() -= e.amount;
    }
    // Whole units: an average with cents looks more exact than it is.
    Ok((past.into_iter().map(|(id, spent)| (id, spent / months as i64 / 100 * 100 - now.get(&id).copied().unwrap_or(0).max(0))).filter(|(_, left)| *left > 0).collect(), months))
}

/// Suggests the month `today` is in.
pub fn suggest_budget(store: &Store, today: NaiveDate) -> Result<BudgetSuggestion> {
    let this = month::month_of(today);
    let view = budget_month(store, this)?;
    let categories: Vec<_> = view.groups.iter().filter(|g| !g.is_income).flat_map(|g| &g.categories).collect();
    let known = |id: Option<Id>| id.filter(|id| categories.iter().any(|c| c.id == *id));
    // ponytail: found by its name; make it a setting if people call it something else.
    let debt_category = ["deuda", "tarjeta", "crédito", "credito"].iter()
        .find_map(|word| categories.iter().find(|c| !c.hidden && c.name.to_lowercase().contains(word))).map(|c| c.id);
    let off_budget: HashSet<Id> = store.list_accounts()?.into_iter().filter(|a| a.off_budget).map(|a| a.id).collect();
    let mut covered = Vec::new();

    // Most urgent first: money is handed out in this order.
    let mut needs: Vec<Need> = categories.iter().filter(|c| c.available < 0)
        .map(|c| Need { category: Some(c.id), name: c.name.clone(), kind: "overspent", amount: -c.available, text: "Gastaste más de lo que tenía".into() }).collect();
    let month_end = month::last_day(this);
    for p in upcoming(store, today, DAYS.max((month_end - today).num_days()))?.into_iter().filter(|p| p.amount < 0) {
        if let Some(help) = p.help.as_ref().filter(|_| p.mine != p.amount) { covered.push(SomeoneElse { name: p.name.clone(), who: help.name.clone(), amount: p.mine - p.amount }); }
        // One charged to a card kept off the budget is paid with the card.
        if p.mine < 0 && p.date <= month_end && !p.account_id.is_some_and(|id| off_budget.contains(&id)) {
            let schedule = store.get_schedule(p.schedule_id)?;
            let part = if p.mine != p.amount { ", tu parte" } else { "" };
            needs.push(Need { category: known(schedule.and_then(|s| s.category_id)), text: format!("{}{part}, {} {}", p.name, if p.overdue { "venció el" } else { "el" }, spoken(p.date)), name: p.name, kind: "fixed", amount: -p.mine });
        }
    }
    let fixed: HashSet<Id> = needs.iter().filter(|n| n.kind == "fixed").filter_map(|n| n.category).collect();
    let mut extra = Vec::new();
    // A debt inside the budget already lowered what is left to assign.
    for d in debts(store, today)?.debts.into_iter().filter(|d| off_budget.contains(&d.account_id)) {
        if let Some(help) = d.help.as_ref().filter(|_| d.debt > d.mine) { covered.push(SomeoneElse { name: d.name.clone(), who: help.name.clone(), amount: d.debt - d.mine }); }
        let now = d.to_avoid_interest.unwrap_or(0).min(d.mine);
        if now > 0 {
            let when = match d.due_date { Some(date) if d.overdue => format!(", venció el {}", spoken(date)), Some(date) => format!(", antes del {}", spoken(date)), None => String::new() };
            let least = d.minimum.filter(|m| *m > 0 && *m < now).map(|m| format!(". Mínimo: {}", money::format(m))).unwrap_or_default();
            needs.push(Need { category: debt_category, name: d.name.clone(), kind: "debt", amount: now, text: format!("{}: para no generar intereses{when}{least}", d.name) });
        }
        // Monthly charges still to come are not late: they are asked for when billed.
        let later: Cents = d.installments.iter().map(|p| p.remaining).sum();
        let rest = (d.mine - now - later).max(0);
        if rest > 0 {
            let text = if d.statement.is_some() { format!("{}: compras que se cobran en el siguiente corte", d.name) } else { format!("{}: lo que debes", d.name) };
            extra.push(Need { category: debt_category, name: d.name, kind: "extra", amount: rest, text });
        }
    }
    let (habits, history_months) = usual(store, today)?;
    let mut habits: Vec<_> = habits.into_iter().filter(|(id, _)| !fixed.contains(id) && Some(*id) != debt_category).collect();
    habits.sort();
    for (id, amount) in habits {
        let Some(c) = categories.iter().find(|c| c.id == id && !c.hidden) else { continue };
        needs.push(Need { category: Some(id), name: c.name.clone(), kind: "usual", amount,
            text: format!("Lo que sueles gastar en el resto del mes ({history_months} {})", if history_months == 1 { "mes de historial" } else { "meses de historial" }) });
    }
    needs.append(&mut extra);

    // What each category still has, without what is reserved for goals.
    let mut pool: HashMap<Id, Cents> = categories.iter().map(|c| (c.id, c.available.max(0))).collect();
    for w in store.wishes()?.into_iter().filter(|w| !w.archived) {
        if let Some(left) = w.category_id.and_then(|id| pool.get_mut(&id)) { *left = (*left - w.reserved).max(0); }
    }
    let mut money = view.to_budget.max(0);
    let (mut pending, mut unplaced) = (0, Vec::new());
    let mut parts: HashMap<Id, Vec<SuggestedPart>> = HashMap::new();
    for need in needs {
        let mut missing = need.amount;
        if let Some(left) = need.category.and_then(|id| pool.get_mut(&id)) { let used = missing.min(*left); *left -= used; missing -= used; }
        if missing == 0 { continue; }
        if need.kind != "usual" { pending += missing; }
        let given = missing.min(money);
        money -= given;
        match need.category {
            Some(id) if given > 0 => parts.entry(id).or_default().push(SuggestedPart { kind: need.kind, amount: given, text: need.text }),
            Some(_) => {}
            None => unplaced.push(Unplaced { name: need.name, amount: missing, text: need.text }),
        }
    }
    let suggested = categories.iter().filter_map(|c| {
        let parts = parts.remove(&c.id)?;
        Some(SuggestedCategory { category_id: c.id, name: c.name.clone(), before: c.budgeted, after: c.budgeted + parts.iter().map(|p| p.amount).sum::<Cents>(), parts })
    }).collect();

    let mut receivable = Vec::new();
    for member in store.family_members()? {
        let owed = family_owed(&store.family_charges(member.id)?);
        if owed > 0 { receivable.push(SomeoneElse { name: "Te debe".into(), who: member.name.clone(), amount: owed }); }
        for s in family_subscriptions(store, member.id)?.into_iter().filter(|s| s.active && s.card_id.is_some() && s.next_date.is_some_and(|d| d <= today + chrono::Days::new(DAYS as u64))) {
            covered.push(SomeoneElse { name: s.name, who: member.name.clone(), amount: s.amount });
        }
    }
    let free = view.to_budget - pending;
    Ok(BudgetSuggestion { month: this, categories: suggested, unplaced, pending, free, short: (-free).clamp(0, pending), covered, receivable, debt_category, history_months })
}
