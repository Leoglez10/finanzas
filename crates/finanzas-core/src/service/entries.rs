use super::{Result, ServiceError};
use crate::{Cents, Entry, Id, Shop, store::{EntryRow, Store}};
use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewEntry {
    pub date: NaiveDate, pub amount: Cents, pub account_id: Id, pub payee: Option<String>,
    pub category_id: Option<Id>, #[serde(default)] pub notes: String, #[serde(default = "default_cleared")] pub cleared: bool,
    /// What was bought, and the online shop; without one it is recognised by the merchant's name.
    #[serde(default)] pub product: String, #[serde(default)] pub shop: Option<Shop>,
}
fn default_cleared() -> bool { true }
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryChanges {
    pub date: Option<NaiveDate>, pub amount: Option<Cents>, pub account_id: Option<Id>,
    pub payee: Option<String>, pub category_id: Option<Option<Id>>, pub notes: Option<String>, pub cleared: Option<bool>,
    pub product: Option<String>, pub shop: Option<Option<Shop>>,
}
fn row(store: &Store, id: Id) -> Result<EntryRow> { store.entry_row(id)?.ok_or(ServiceError::NotFound) }
fn validate_account(store: &Store, id: Id) -> Result<()> { store.get_account(id)?.ok_or(ServiceError::NotFound)?; Ok(()) }

pub fn add_entry(store: &Store, new: NewEntry) -> Result<EntryRow> {
    validate_account(store, new.account_id)?;
    let payee_id = new.payee.as_deref().map(|s| store.find_or_create_payee(s)).transpose()?.flatten();
    let category_id = match (new.category_id, payee_id) { (None, Some(id)) => store.suggested_category(id)?, (category, _) => category };
    let id = store.insert_entry(&Entry { id: 0, date: new.date, amount: new.amount, notes: new.notes, cleared: new.cleared, account_id: Some(new.account_id), category_id, payee_id, schedule_id: None })?;
    store.put_purchase(id, new.product.trim(), new.shop)?;
    row(store, id)
}
pub fn update_entry(store: &Store, id: Id, changes: EntryChanges) -> Result<EntryRow> {
    let mut entry = store.get_entry(id)?.ok_or(ServiceError::NotFound)?;
    if store.transfer_of(id)?.is_some() {
        if matches!(changes.shop, Some(Some(_))) || changes.product.as_deref().is_some_and(|p| !p.trim().is_empty()) {
            return Err(ServiceError::Invalid("Una transferencia no lleva producto ni tienda"));
        }
        if matches!(changes.category_id, Some(Some(_))) {
            let (out, into) = store.transfer_of(id)?.ok_or(ServiceError::NotFound)?;
            let other = row(store, if out == id { into } else { out })?;
            let account = |a: Option<Id>| a.ok_or(ServiceError::NotFound);
            if budget_side(store, account(entry.account_id)?, account(other.account_id)?)? != entry.account_id { return Err(ServiceError::Invalid(NO_CATEGORY)); }
        }
        if changes.amount.is_some_and(|value| value == 0 || (value < 0) != (entry.amount < 0)) {
            return Err(ServiceError::Invalid("En una transferencia el importe no cambia de sentido ni queda en cero; edítala como transferencia"));
        }
    }
    if changes.amount.is_some_and(|value| value != entry.amount) && (store.is_settled_expense(id)? || store.is_payback(id)?) {
        return Err(ServiceError::Invalid("Este gasto familiar ya está pagado; márcalo como pendiente antes de cambiar el importe"));
    }
    if let Some(account) = changes.account_id {
        validate_account(store, account)?;
        if let Some((out, into)) = store.transfer_of(id)? {
            let other = row(store, if out == id { into } else { out })?;
            if other.account_id == Some(account) { return Err(ServiceError::Invalid("Una transferencia necesita dos cuentas distintas")); }
        }
        entry.account_id = Some(account);
    }
    if let Some(value) = changes.date { entry.date = value; }
    if let Some(value) = changes.amount { entry.amount = value; }
    if let Some(value) = changes.payee { entry.payee_id = store.find_or_create_payee(&value)?; }
    if let Some(value) = changes.category_id { entry.category_id = value; }
    if let Some(value) = changes.notes { entry.notes = value; }
    if let Some(value) = changes.cleared { entry.cleared = value; }
    store.update_entry(&entry)?;
    if changes.product.is_some() || changes.shop.is_some() {
        let now = row(store, id)?;
        store.put_purchase(id, changes.product.as_deref().unwrap_or(&now.product).trim(), changes.shop.unwrap_or(now.shop))?;
    }
    row(store, id)
}
pub fn delete_entry(store: &Store, id: Id) -> Result<EntryRow> {
    let deleted = row(store, id)?;
    if store.is_settled_expense(id)? {
        return Err(ServiceError::Invalid("Ya te pagaron este gasto; márcalo como pendiente o elimínalo desde Familia"));
    }
    store.delete_entry(id)?;
    Ok(deleted)
}

fn known_category(store: &Store, category: Option<Id>) -> Result<()> {
    if let Some(id) = category { store.get_category(id)?.ok_or(ServiceError::Invalid("La categoría no existe"))?; }
    Ok(())
}

const NO_CATEGORY: &str = "Solo una transferencia hacia o desde una cuenta fuera del presupuesto lleva categoría, en la cuenta que sí está dentro";

/// The on-budget account of a transfer that crosses the budget's edge: only that side takes a category.
fn budget_side(store: &Store, a: Id, b: Id) -> Result<Option<Id>> {
    let off = |id| -> Result<bool> { Ok(store.get_account(id)?.ok_or(ServiceError::NotFound)?.off_budget) };
    Ok(match (off(a)?, off(b)?) { (false, true) => Some(a), (true, false) => Some(b), _ => None })
}

fn validate_transfer(store: &Store, from: Id, to: Id, amount: Cents) -> Result<()> {
    if from == to { return Err(ServiceError::Invalid("Una transferencia necesita dos cuentas distintas")); }
    if amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }
    validate_account(store, from)?;
    validate_account(store, to)
}

/// Money from one own account to another: two linked movements, neither income nor spending, unless it leaves
/// the budget and is given a category.
pub fn add_transfer(store: &mut Store, from: Id, to: Id, amount: Cents, date: NaiveDate, notes: &str, category: Option<Id>) -> Result<(EntryRow, EntryRow)> {
    store.transaction(|s| {
        validate_transfer(s, from, to, amount)?;
        let side = budget_side(s, from, to)?;
        known_category(s, category)?;
        if category.is_some() && side.is_none() { return Err(ServiceError::Invalid(NO_CATEGORY)); }
        let leg = |account: Id, amount: Cents| Entry { id: 0, date, amount, notes: notes.trim().into(), cleared: true,
            account_id: Some(account), category_id: category.filter(|_| side == Some(account)), payee_id: None, schedule_id: None };
        let out = s.insert_entry(&leg(from, -amount))?;
        let into = s.insert_entry(&leg(to, amount))?;
        s.link_transfer(out, into)?;
        Ok((row(s, out)?, row(s, into)?))
    })
}

/// Rewrites both sides; `entry_id` is either one of them.
// ponytail: eight arguments mirror add_transfer plus the id; a TransferDraft struct if a third caller needs one.
#[allow(clippy::too_many_arguments)]
pub fn update_transfer(store: &mut Store, entry_id: Id, from: Id, to: Id, amount: Cents, date: NaiveDate, notes: &str, category: Option<Id>) -> Result<(EntryRow, EntryRow)> {
    store.transaction(|s| {
        validate_transfer(s, from, to, amount)?;
        let side = budget_side(s, from, to)?;
        known_category(s, category)?;
        if category.is_some() && side.is_none() { return Err(ServiceError::Invalid(NO_CATEGORY)); }
        let (out, into) = s.transfer_of(entry_id)?.ok_or(ServiceError::NotFound)?;
        for (id, account, value) in [(out, from, -amount), (into, to, amount)] {
            let mut entry = s.get_entry(id)?.ok_or(ServiceError::NotFound)?;
            entry.account_id = Some(account);
            entry.category_id = category.filter(|_| side == Some(account));
            entry.amount = value;
            entry.date = date;
            entry.notes = notes.trim().into();
            s.update_entry(&entry)?;
        }
        Ok((row(s, out)?, row(s, into)?))
    })
}
