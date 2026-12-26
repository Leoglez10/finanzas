//! Accounts, categories and groups: the writes the app and the MCP server share.

use super::{set_card_terms, CardTerms, Result, ServiceError};
use crate::{store::Store, Account, Category, CategoryGroup, Cents, Entry, Id};
use chrono::NaiveDate;

fn name(text: &str) -> Result<String> {
    let text = text.trim();
    if text.is_empty() { Err(ServiceError::Invalid("Escribe un nombre")) } else { Ok(text.into()) }
}

/// A new account at the end of the list. A non-zero `opening` becomes a "Saldo inicial" movement on `date`;
/// `card` marks it as a credit card with those terms.
pub fn create_account(store: &mut Store, account_name: &str, off_budget: bool, opening: Option<Cents>, date: NaiveDate, card: Option<CardTerms>) -> Result<Account> {
    let account_name = name(account_name)?;
    store.transaction(|s| {
        let order = s.list_accounts()?.iter().map(|a| a.sort_order).fold(0.0, f64::max) + 1.0;
        let mut account = Account { id: 0, name: account_name, off_budget, closed: false, sort_order: order };
        account.id = s.insert_account(&account)?;
        if let Some(amount) = opening.filter(|v| *v != 0) {
            s.insert_entry(&Entry { id: 0, date, amount, notes: "Saldo inicial".into(), cleared: true, account_id: Some(account.id), category_id: None, payee_id: None, schedule_id: None })?;
        }
        if card.is_some() { set_card_terms(s, account.id, card)?; }
        Ok(account)
    })
}

const POCKET_COLORS: [&str; 6] = ["teal", "violet", "orange", "pink", "blue", "green"];

/// Cajitas: account id -> the account it sits inside.
pub fn pockets(store: &Store) -> Result<std::collections::HashMap<Id, Id>> { Ok(store.pockets()?) }

/// A cajita is an account of its own outside the budget, so its money is not counted as money to spend.
pub fn create_pocket(store: &mut Store, parent: Id, pocket_name: &str) -> Result<Account> {
    let pocket_name = name(pocket_name)?;
    store.transaction(|s| {
        let holder = s.get_account(parent)?.ok_or(ServiceError::NotFound)?;
        if holder.closed || s.pockets()?.contains_key(&parent) { return Err(ServiceError::Invalid("Elige una cuenta abierta que no sea una cajita")); }
        let order = s.list_accounts()?.iter().map(|a| a.sort_order).fold(0.0, f64::max) + 1.0;
        let mut account = Account { id: 0, name: pocket_name, off_budget: true, closed: false, sort_order: order };
        account.id = s.insert_account(&account)?;
        s.put_pocket(account.id, Some(parent))?;
        // Each new cajita takes the next color so they are told apart at a glance.
        let color = POCKET_COLORS[s.pockets()?.len().saturating_sub(1) % POCKET_COLORS.len()];
        s.put_account_look(account.id, Some("piggy"), Some(color))?;
        Ok(account)
    })
}

/// Deletes an unused cajita; one with history is closed. Either way it must be empty.
pub fn remove_pocket(store: &mut Store, id: Id) -> Result<()> {
    if !store.pockets()?.contains_key(&id) { return Err(ServiceError::NotFound); }
    if store.account_balances()?.get(&id).copied().unwrap_or(0) != 0 { return Err(ServiceError::Invalid("Saca primero el dinero de la cajita")); }
    match delete_account(store, id) {
        Err(ServiceError::Invalid(_)) => { edit_account(store, id, AccountEdit { closed: Some(true), ..Default::default() })?; Ok(()) }
        other => other,
    }
}

/// A new category at the end of its group.
pub fn create_category(store: &mut Store, group_id: Id, category_name: &str) -> Result<Category> {
    let category_name = name(category_name)?;
    if store.get_category_group(group_id)?.is_none() { return Err(ServiceError::NotFound); }
    let order = store.list_categories()?.iter().filter(|c| c.group_id == Some(group_id)).map(|c| c.sort_order).fold(0.0_f64, f64::max) + 1.0;
    let mut category = Category { id: 0, name: category_name, hidden: false, sort_order: order, group_id: Some(group_id) };
    category.id = store.insert_category(&category)?;
    Ok(category)
}

/// Renames and/or hides a category; `None` keeps that field.
pub fn update_category(store: &mut Store, id: Id, new_name: Option<&str>, hidden: Option<bool>) -> Result<Category> {
    let mut category = store.get_category(id)?.ok_or(ServiceError::NotFound)?;
    if let Some(n) = new_name { category.name = name(n)?; }
    if let Some(h) = hidden { category.hidden = h; }
    store.update_category(&category)?;
    Ok(category)
}

/// Renames a group, or creates an expense group at the end when `id` is None.
pub fn save_category_group(store: &mut Store, id: Option<Id>, group_name: &str) -> Result<CategoryGroup> {
    let group_name = name(group_name)?;
    match id {
        Some(id) => {
            let mut group = store.get_category_group(id)?.ok_or(ServiceError::NotFound)?;
            group.name = group_name;
            store.update_category_group(&group)?;
            Ok(group)
        }
        None => {
            let order = store.list_category_groups()?.iter().filter(|g| !g.is_income).map(|g| g.sort_order).fold(0.0_f64, f64::max) + 1.0;
            let mut group = CategoryGroup { id: 0, name: group_name, is_income: false, sort_order: order };
            group.id = store.insert_category_group(&group)?;
            Ok(group)
        }
    }
}

/// What an account is. Stored as its icon (plus card terms), so there is no extra column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountType { Debit, Credit, Cash, Savings, Investment, Loan, Other }

impl AccountType {
    pub const NAMES: [&'static str; 7] = ["debit", "credit", "cash", "savings", "investment", "loan", "other"];
    pub fn parse(text: &str) -> Option<Self> {
        [Self::Debit, Self::Credit, Self::Cash, Self::Savings, Self::Investment, Self::Loan, Self::Other].into_iter().find(|k| k.as_str() == text)
    }
    pub fn as_str(self) -> &'static str { Self::NAMES[self as usize] }
    fn icon(self) -> Option<&'static str> {
        match self { Self::Debit | Self::Credit => Some("card"), Self::Cash => Some("wallet"), Self::Savings => Some("piggy"),
            Self::Investment => Some("chart"), Self::Loan => Some("house"), Self::Other => Some("star") }
    }
}

/// The type of every account, as the app infers it (`accountKind` in the desktop app).
pub fn account_types(store: &Store) -> Result<std::collections::HashMap<Id, AccountType>> {
    let (terms, styles, marks) = (store.card_terms()?, super::account_styles(store)?, store.debit_cards()?);
    Ok(store.list_accounts()?.into_iter().map(|a| {
        let icon = styles.get(&a.id).and_then(|s| s.icon.as_deref());
        let name = a.name.to_lowercase();
        let kind = if terms.contains_key(&a.id) { AccountType::Credit }
            else if marks.get(&a.id).is_some_and(|m| m != "hidden") { AccountType::Debit }
            else { match icon {
                Some("cash" | "wallet") => AccountType::Cash,
                Some("piggy") => AccountType::Savings,
                Some("chart") => AccountType::Investment,
                Some("house" | "car") => AccountType::Loan,
                _ if name.contains("cartera") || name.contains("efectivo") => AccountType::Cash,
                _ if a.off_budget || !matches!(icon, None | Some("bank" | "card")) => AccountType::Other,
                _ => AccountType::Debit,
            } };
        (a.id, kind)
    }).collect())
}

/// Fields left as `None` keep their value.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountEdit { pub name: Option<String>, pub kind: Option<AccountType>, pub off_budget: Option<bool>, pub closed: Option<bool>, pub last_four: Option<String> }

pub fn edit_account(store: &mut Store, id: Id, edit: AccountEdit) -> Result<Account> {
    let new_name = edit.name.as_deref().map(name).transpose()?;
    store.transaction(|s| {
        let mut account = s.get_account(id)?.ok_or(ServiceError::NotFound)?;
        if let Some(value) = new_name { account.name = value; }
        if let Some(value) = edit.off_budget { account.off_budget = value; }
        if let Some(value) = edit.closed { account.closed = value; }
        s.update_account(&account)?;
        if let Some(kind) = edit.kind {
            let terms = s.card_terms()?.remove(&id);
            let digits = terms.as_ref().and_then(|t| t.last_four.clone())
                .or_else(|| s.debit_cards().ok()?.remove(&id).filter(|m| m != "hidden"));
            if kind == AccountType::Credit {
                let mut terms = terms.unwrap_or_default();
                terms.last_four = digits.clone();
                s.put_card_terms(id, Some(&terms))?;
                s.put_debit_card(id, None)?;
            } else {
                s.put_card_terms(id, None)?;
                s.put_debit_card(id, digits.as_deref().filter(|_| kind == AccountType::Debit))?;
            }
            let color = super::account_styles(s)?.remove(&id).and_then(|style| style.color);
            s.put_account_look(id, kind.icon(), color.as_deref())?;
        }
        if let Some(digits) = edit.last_four.as_deref() {
            super::validate_last_four(Some(digits))?;
            match account_types(s)?.get(&id) {
                Some(AccountType::Credit) => {
                    let mut terms = s.card_terms()?.remove(&id).unwrap_or_default();
                    terms.last_four = Some(digits.into());
                    s.put_card_terms(id, Some(&terms))?;
                }
                Some(AccountType::Debit) => s.put_debit_card(id, Some(digits))?,
                _ => return Err(ServiceError::Invalid("Solo las tarjetas llevan últimos 4 dígitos")),
            }
        }
        Ok(account)
    })
}

/// Only an account nothing was ever recorded on; anything else is closed instead, to keep history.
pub fn delete_account(store: &mut Store, id: Id) -> Result<()> {
    store.transaction(|s| {
        s.get_account(id)?.ok_or(ServiceError::NotFound)?;
        let used = s.entries(&crate::store::EntryFilter { account_id: Some(id), limit: Some(1), ..Default::default() })?.1 > 0
            || s.list_schedules()?.iter().any(|x| x.account_id == Some(id))
            || s.installments()?.iter().any(|x| x.account_id == id);
        if used { return Err(ServiceError::Invalid("La cuenta tiene movimientos, pagos programados o compras a meses; ciérrala en vez de borrarla.")); }
        if s.pockets()?.values().any(|parent| *parent == id) { return Err(ServiceError::Invalid("La cuenta tiene cajitas; quítalas primero.")); }
        s.put_debit_card(id, None)?;
        s.put_pocket(id, None)?;
        super::widgets::forget_account(s, id)?;
        s.delete_account(id)?;
        Ok(())
    })
}
