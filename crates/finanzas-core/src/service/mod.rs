//! Shared application services. Amounts are integer cents.

use crate::{Cents, Id, MonthKey, domain::{envelope, money, summary}, store::Store};
use serde::Serialize;
mod wishes;
pub use wishes::*;
mod entries;
mod family;
pub use family::*;
mod help;
pub use help::*;
mod debts;
pub use debts::*;
mod catalog;
pub use catalog::*;
mod account_style;
pub use account_style::*;
mod logos;
pub use logos::*;
mod schedules;
mod assets;
pub use assets::*;
mod insights;
pub use insights::*;
mod suggest;
pub use suggest::*;
mod widgets;
pub use widgets::*;
mod overview;
pub use overview::*;
pub use schedules::*;
pub use entries::{add_entry, add_transfer, update_entry, update_transfer, delete_entry, EntryChanges, NewEntry};

fn validate_last_four(value: Option<&str>) -> Result<()> {
    if value.is_some_and(|digits| digits.len() != 4 || !digits.bytes().all(|byte| byte.is_ascii_digit())) {
        return Err(ServiceError::Invalid("Escribe exactamente 4 dígitos del 0 al 9"));
    }
    Ok(())
}

#[derive(Debug)]
pub enum ServiceError {
    Store(rusqlite::Error),
    NotFound,
    IncomeCategory,
    CompletedSchedule,
    InvalidWish(&'static str),
    InvalidDebt(&'static str),
    Invalid(&'static str),
}
impl From<rusqlite::Error> for ServiceError {
    fn from(error: rusqlite::Error) -> Self { Self::Store(error) }
}
impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::InvalidWish(message) | Self::InvalidDebt(message) | Self::Invalid(message) => f.write_str(message), Self::Store(e) => e.fmt(f), Self::NotFound => write!(f, "not found"), Self::IncomeCategory => write!(f, "Income categories cannot be budgeted"), Self::CompletedSchedule => write!(f, "Schedule has no remaining occurrence") }
    }
}
impl std::error::Error for ServiceError {}
pub type Result<T> = std::result::Result<T, ServiceError>;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetCategory {
    pub id: Id, pub name: String, pub hidden: bool,
    pub budgeted: Cents, pub activity: Cents, pub available: Cents, pub spent_share: f64,
    /// Bought with cards kept off the budget; it is not in `activity`.
    pub on_card: Cents,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetGroup { pub id: Id, pub name: String, pub is_income: bool, pub categories: Vec<BudgetCategory> }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetView {
    pub month: MonthKey, pub to_budget: Cents, pub income: Cents, pub assigned: Cents,
    /// Money in the budget accounts at the end of the month: `to_budget` plus what every category has.
    pub cash: Cents,
    pub hint: String, pub uncategorized_income: Cents, pub groups: Vec<BudgetGroup>,
}

pub fn budget_month(store: &Store, month: MonthKey) -> Result<BudgetView> {
    let budget = envelope::month(&store.envelope_inputs()?, month);
    let mut groups = store.list_category_groups()?;
    groups.sort_by_key(|g| g.is_income);
    let categories = store.list_categories()?;
    let cards = store.card_spending(month)?;
    let cash = budget.to_budget + budget.rows.iter().map(|r| r.available).sum::<Cents>();
    let groups = groups.into_iter().map(|group| BudgetGroup {
        id: group.id, name: group.name, is_income: group.is_income,
        categories: categories.iter().filter(|c| c.group_id == Some(group.id)).filter_map(|c| {
            let row = budget.rows.iter().find(|row| row.category_id == c.id)?;
            Some(BudgetCategory { id: c.id, name: c.name.clone(), hidden: c.hidden, budgeted: row.budgeted, activity: row.activity, available: row.available, spent_share: row.spent_share(), on_card: cards.get(&c.id).copied().unwrap_or(0).max(0) })
        }).collect(),
    }).collect();
    Ok(BudgetView { month, to_budget: budget.to_budget, income: budget.income, assigned: budget.budgeted, cash, hint: summary::to_budget_hint(budget.to_budget), uncategorized_income: store.uncategorized_income(month)?, groups })
}

pub fn set_budget_from_text(store: &Store, month: MonthKey, category_id: Id, text: &str) -> Result<Option<Cents>> {
    let category = store.get_category(category_id)?.ok_or(ServiceError::NotFound)?;
    if let Some(group) = category.group_id.and_then(|id| store.get_category_group(id).transpose()).transpose()? {
        if group.is_income { return Err(ServiceError::IncomeCategory); }
    }
    let current = store.budget_rows()?.0.get(&(month, category_id)).copied().unwrap_or(0);
    let result = money::budgeted_from(text, current);
    if let Some(amount) = result { store.set_budget(month, category_id, amount)?; }
    Ok(result)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingCategory { pub category_id: Option<Id>, pub category: String, pub spent: Cents }
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingView { pub total: Cents, pub categories: Vec<SpendingCategory> }
pub fn spending_by_category(store: &Store, start: chrono::NaiveDate, end: chrono::NaiveDate, include_off_budget: bool) -> Result<SpendingView> {
    let categories: Vec<_> = store.spending_by_category(start, end, include_off_budget)?.into_iter().map(|(category_id, category, spent)| SpendingCategory { category_id, category, spent }).collect();
    Ok(SpendingView { total: categories.iter().map(|c| c.spent).sum(), categories })
}

#[cfg(test)]
mod tests;
