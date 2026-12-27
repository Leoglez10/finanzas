use super::{add_entry, delete_entry, update_entry, EntryChanges, NewEntry, Result, ServiceError};
use crate::{Cents, Frequency, Id, Recurrence, Schedule, WeekendMode, domain::schedule, store::{FamilyCharge, FamilyShare, ShareOf, Store}};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub fn update_family_card(
    store: &mut Store, member_id: Id, id: Id, alias: &str, last_four: Option<&str>,
) -> Result<crate::store::FamilyCard> {
    let alias = alias.trim();
    if alias.is_empty() { return Err(ServiceError::Invalid("Escribe un alias para la tarjeta")); }
    super::validate_last_four(last_four)?;
    if last_four.is_some() && store.family_cards(member_id)?.iter().any(|c| c.id == id && c.cash) {
        return Err(ServiceError::Invalid("El efectivo no lleva últimos 4 dígitos"));
    }
    store.update_family_card(member_id, id, alias, last_four)?.ok_or(ServiceError::NotFound)
}

pub fn delete_family_card(store: &mut Store, member_id: Id, id: Id) -> Result<()> {
    match store.delete_family_card(member_id, id) {
        Ok(true) => Ok(()),
        Ok(false) => Err(ServiceError::NotFound),
        Err(error) if error.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) =>
            Err(ServiceError::Invalid("Esta tarjeta tiene cargos o suscripciones; no se puede eliminar.")),
        Err(error) => Err(error.into()),
    }
}

pub fn add_family_card(
    store: &mut Store, member_id: Id, alias: &str, last_four: Option<&str>,
) -> Result<crate::store::FamilyCard> {
    let alias = alias.trim();
    if alias.is_empty() { return Err(ServiceError::Invalid("Escribe un alias para la tarjeta")); }
    super::validate_last_four(last_four)?;
    store.add_family_card_with_last_four(member_id, alias, last_four).map_err(Into::into)
}

/// A family member's cash, to pay with like one of their cards.
pub fn add_family_cash(store: &mut Store, member_id: Id, alias: &str) -> Result<crate::store::FamilyCard> {
    let alias = alias.trim();
    if alias.is_empty() { return Err(ServiceError::Invalid("Escribe un nombre para el efectivo")); }
    store.add_family_cash(member_id, alias).map_err(Into::into)
}

/// Whose an expense paid by a family member is. The part nobody is given belongs to the payer.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Split {
    /// Category of your part.
    pub category_id: Option<Id>,
    pub shares: Vec<FamilyShare>,
}

fn check_split(store: &Store, payer: Id, amount: Cents, split: &Split) -> Result<()> {
    let members = store.family_members()?;
    let mut left = amount;
    for (i, share) in split.shares.iter().enumerate() {
        if share.amount <= 0 { return Err(ServiceError::Invalid("Cada parte debe ser mayor que cero")); }
        if share.member_id == Some(payer) { return Err(ServiceError::Invalid("Lo que no se reparte ya es de quien paga")); }
        if share.member_id.is_some_and(|id| !members.iter().any(|m| m.id == id)) { return Err(ServiceError::Invalid("El familiar del reparto no existe")); }
        if split.shares[..i].iter().any(|s| s.member_id == share.member_id) { return Err(ServiceError::Invalid("Cada persona va una sola vez en el reparto")); }
        if share.amount > left { return Err(ServiceError::Invalid("El reparto suma más que el importe")); }
        left -= share.amount;
    }
    match split.category_id.map(|id| store.is_expense_category(id)).transpose()? {
        Some(None) => Err(ServiceError::Invalid("La categoría no existe")),
        Some(Some(false)) => Err(ServiceError::Invalid("Elige una categoría de gasto")),
        _ => Ok(()),
    }
}

/// Only what a family member pays is split; an expense of yours for them is already theirs to pay back.
fn no_split(split: Option<&Split>) -> Result<()> {
    if split.is_some_and(|s| s.category_id.is_some() || !s.shares.is_empty()) {
        return Err(ServiceError::Invalid("El reparto es para gastos que paga un familiar"));
    }
    Ok(())
}

fn split_charge(store: &Store, payer: Id, id: Id, amount: Cents, split: &Split) -> Result<()> {
    check_split(store, payer, amount, split)?;
    store.put_charge_category(id, split.category_id)?;
    Ok(store.put_family_shares(ShareOf::Charge(id), &split.shares)?)
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FamilyPayment {
    Personal { account_id: Id },
    External { card_id: Id },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyChargeDraft {
    pub date: NaiveDate,
    pub name: String,
    pub amount: Cents,
    pub payment: FamilyPayment,
    #[serde(default)]
    pub split: Option<Split>,
}

pub fn add_family_charge(store: &mut Store, member_id: Id, draft: FamilyChargeDraft) -> Result<FamilyCharge> {
    let name = draft.name.trim();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el concepto del gasto")); }
    if draft.amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }

    store.transaction(|store| {
        let id = match draft.payment {
            FamilyPayment::Personal { account_id } => {
                no_split(draft.split.as_ref())?;
                let account = store.get_account(account_id)?.ok_or(ServiceError::NotFound)?;
                if account.closed { return Err(ServiceError::Invalid("La cuenta está cerrada")); }
                let entry = add_entry(store, NewEntry {
                    date: draft.date,
                    amount: -draft.amount,
                    account_id,
                    payee: Some(name.to_owned()),
                    category_id: None,
                    notes: String::new(),
                    cleared: true, ..Default::default()
                })?;
                store.attach_family_charge(member_id, entry.id)?
            }
            FamilyPayment::External { card_id } => {
                let id = store.insert_external_charge(member_id, card_id, draft.date, name, draft.amount)?
                    .ok_or(ServiceError::Invalid("La tarjeta no pertenece a este familiar"))?;
                if let Some(split) = &draft.split { split_charge(store, member_id, id, draft.amount, split)?; }
                id
            }
        };
        store.family_charge(id)?.ok_or(ServiceError::NotFound)
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilySubscriptionDraft {
    pub name: String,
    pub amount: Cents,
    pub payment: FamilyPayment,
    pub start: NaiveDate,
    pub frequency: Frequency,
    pub auto_post: bool,
    /// Omitted in an edit, it stays as it was.
    #[serde(default)]
    pub split: Option<Split>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilySubscription {
    pub id: Id,
    pub name: String,
    pub amount: Cents,
    pub payment_label: String,
    pub frequency: Option<Frequency>,
    pub next_date: Option<NaiveDate>,
    pub auto_post: bool,
    pub start: Option<NaiveDate>,
    pub account_id: Option<Id>,
    pub card_id: Option<Id>,
    pub active: bool,
    pub category_id: Option<Id>,
    pub shares: Vec<FamilyShare>,
}

/// Edits only a subscription belonging to the selected family member.
/// Completed subscriptions stay completed even when their recurrence is edited.
pub fn update_family_subscription(store: &mut Store, member_id: Id, id: Id, draft: FamilySubscriptionDraft) -> Result<()> {
    let name = draft.name.trim();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el nombre de la suscripción")); }
    if draft.amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }
    store.transaction(|store| {
        let (_, old_card) = store.family_schedule(id)?.filter(|(member, _)| *member == member_id).ok_or(ServiceError::NotFound)?;
        let schedule = store.get_schedule(id)?.ok_or(ServiceError::NotFound)?;
        let was_completed = schedule.completed;
        let (account_id, card_id, payee_id) = match draft.payment {
            FamilyPayment::Personal { account_id } => {
                no_split(draft.split.as_ref())?;
                let account = store.get_account(account_id)?.ok_or(ServiceError::NotFound)?;
                if account.closed { return Err(ServiceError::Invalid("La cuenta está cerrada")); }
                (Some(account_id), None, store.find_or_create_payee(name)?)
            }
            FamilyPayment::External { card_id } => {
                if !store.family_cards(member_id)?.iter().any(|card| card.id == card_id) {
                    return Err(ServiceError::Invalid("La tarjeta no pertenece a este familiar"));
                }
                (None, Some(card_id), None)
            }
        };
        let split = match (card_id, draft.split) {
            (None, _) => Split::default(),
            (Some(_), Some(split)) => split,
            (Some(_), None) => Split { category_id: schedule.category_id, shares: store.family_shares(ShareOf::Subscription(id))? },
        };
        check_split(store, member_id, draft.amount, &split)?;
        let mut updated = super::schedules::apply_draft(Some(schedule.clone()), payee_id, &super::schedules::ScheduleDraft {
            name: name.to_owned(), amount: -draft.amount, account_id, category_id: split.category_id,
            payee: String::new(), frequency: draft.frequency, interval: 1, start: draft.start,
            skip_weekend: false, auto_post: draft.auto_post, once: Some(false),
        });
        updated.payee_id = payee_id;
        if was_completed {
            updated.completed = true;
            updated.next_date = None;
            updated.auto_post = false;
        }
        // Link the card first so clearing account_id is not mistaken for account removal.
        if old_card != card_id { store.update_family_schedule_card(id, member_id, card_id)?; }
        store.update_schedule(&updated)?;
        Ok(store.put_family_shares(ShareOf::Subscription(id), &split.shares)?)
    })
}

/// Removes a recurring definition while leaving previously recorded charges untouched.
pub fn delete_family_subscription(store: &mut Store, member_id: Id, id: Id) -> Result<()> {
    store.transaction(|store| {
        if !store.family_schedule(id)?.is_some_and(|(member, _)| member == member_id) {
            return Err(ServiceError::NotFound);
        }
        store.delete_schedule(id)?;
        Ok(())
    })
}

pub fn add_family_subscription(store: &mut Store, member_id: Id, draft: FamilySubscriptionDraft) -> Result<Id> {
    let name = draft.name.trim();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el nombre de la suscripción")); }
    if draft.amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }
    store.transaction(|store| {
        let (account_id, card_id) = match draft.payment {
            FamilyPayment::Personal { account_id } => {
                no_split(draft.split.as_ref())?;
                let account = store.get_account(account_id)?.ok_or(ServiceError::NotFound)?;
                if account.closed { return Err(ServiceError::Invalid("La cuenta está cerrada")); }
                (Some(account_id), None)
            }
            FamilyPayment::External { card_id } => {
                if !store.family_cards(member_id)?.iter().any(|card| card.id == card_id) {
                    return Err(ServiceError::Invalid("La tarjeta no pertenece a este familiar"));
                }
                (None, Some(card_id))
            }
        };
        let split = draft.split.unwrap_or_default();
        check_split(store, member_id, draft.amount, &split)?;
        let id = store.insert_schedule(&Schedule {
            id: 0,
            name: name.to_owned(),
            amount: -draft.amount,
            auto_post: draft.auto_post,
            completed: false,
            next_date: None,
            recurrence: Some(Recurrence {
                start: draft.start, frequency: draft.frequency, interval: 1,
                skip_weekend: false, weekend_mode: WeekendMode::After, end_date: None,
            }),
            account_id,
            category_id: split.category_id,
            payee_id: if account_id.is_some() { store.find_or_create_payee(name)? } else { None },
        })?;
        store.link_family_schedule(id, member_id, card_id)?;
        store.put_family_shares(ShareOf::Subscription(id), &split.shares)?;
        Ok(id)
    })
}

/// Stop future occurrences without touching any recorded charge.
pub fn stop_family_subscription(store: &mut Store, member_id: Id, id: Id) -> Result<()> {
    store.transaction(|store| {
        if !store.family_schedule(id)?.is_some_and(|(member, _)| member == member_id) {
            return Err(ServiceError::NotFound);
        }
        let mut schedule = store.get_schedule(id)?.ok_or(ServiceError::NotFound)?;
        schedule.completed = true;
        schedule.next_date = None;
        schedule.auto_post = false;
        store.update_schedule(&schedule)?;
        Ok(())
    })
}

pub fn family_subscriptions(store: &Store, member_id: Id) -> Result<Vec<FamilySubscription>> {
    store.family_schedule_labels(member_id)?.into_iter().map(|(id, payment_label)| {
        let s = store.get_schedule(id)?.ok_or(ServiceError::NotFound)?;
        Ok(FamilySubscription {
            id, name: s.name.clone(), amount: s.amount.saturating_neg(), payment_label,
            next_date: schedule::effective_next_date(&s),
            frequency: s.recurrence.as_ref().map(|rule| rule.frequency), auto_post: s.auto_post,
            start: s.recurrence.as_ref().map(|rule| rule.start), account_id: s.account_id,
            card_id: store.family_schedule(id)?.and_then(|(_, card_id)| card_id), active: !s.completed,
            category_id: s.category_id, shares: store.family_shares(ShareOf::Subscription(id))?,
        })
    }).collect()
}

/// Someone's part of what another family member pays.
#[derive(Debug, Serialize)]
pub struct FamilyCovered { pub name: String, pub payer: String, pub amount: Cents, pub total: Cents, pub date: Option<NaiveDate>, pub subscription: bool }

/// Active subscriptions first, then recorded charges, newest first.
pub fn family_covered(store: &Store, member_id: Id) -> Result<Vec<FamilyCovered>> {
    let part = |shares: &[FamilyShare]| shares.iter().find(|s| s.member_id == Some(member_id)).map(|s| s.amount);
    let (mut list, mut charges) = (Vec::new(), Vec::new());
    for payer in store.family_members()?.into_iter().filter(|m| m.id != member_id) {
        for s in family_subscriptions(store, payer.id)?.into_iter().filter(|s| s.active) {
            if let Some(amount) = part(&s.shares) { list.push(FamilyCovered { name: s.name, payer: payer.name.clone(), amount, total: s.amount, date: s.next_date, subscription: true }); }
        }
        for c in store.family_charges(payer.id)? {
            if let Some(amount) = part(&c.shares) { charges.push(FamilyCovered { name: c.name, payer: payer.name.clone(), amount, total: c.amount, date: Some(c.date), subscription: false }); }
        }
    }
    charges.sort_by_key(|c| std::cmp::Reverse(c.date));
    list.extend(charges);
    Ok(list)
}

pub fn rename_family_member(store: &Store, id: Id, name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el nombre del familiar")); }
    if !store.rename_family_member(id, name)? { return Err(ServiceError::NotFound); }
    Ok(())
}

pub fn delete_family_member(store: &Store, id: Id) -> Result<()> {
    store.drop_finished_help(id)?;
    match store.delete_family_member(id) {
        Ok(true) => Ok(()),
        Ok(false) => Err(ServiceError::NotFound),
        Err(error) if error.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) =>
            Err(ServiceError::Invalid("Este familiar tiene gastos, tarjetas, suscripciones, partes de un gasto o te ayuda a pagar algo; quítalo primero.")),
        Err(error) => Err(error.into()),
    }
}

fn charge_of(store: &Store, member_id: Id, id: Id) -> Result<FamilyCharge> {
    store.family_charge(id)?.filter(|c| c.member_id == member_id).ok_or(ServiceError::NotFound)
}

/// How a charge was paid does not change; delete it and add it again for that.
#[derive(Debug, Deserialize)]
pub struct ChargeEdit {
    pub date: NaiveDate, pub name: String, pub amount: Cents,
    /// Omitted, it stays as it was.
    #[serde(default)]
    pub split: Option<Split>,
}

pub fn update_family_charge(store: &mut Store, member_id: Id, id: Id, edit: ChargeEdit) -> Result<FamilyCharge> {
    let name = edit.name.trim().to_owned();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el concepto del gasto")); }
    if edit.amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }
    store.transaction(|s| {
        let charge = charge_of(s, member_id, id)?;
        match charge.entry_id {
            Some(entry) => { no_split(edit.split.as_ref())?; update_entry(s, entry, EntryChanges { date: Some(edit.date), amount: Some(-edit.amount), payee: Some(name.clone()), ..Default::default() })?; }
            None => {
                s.update_external_charge(id, edit.date, &name, edit.amount)?;
                let split = edit.split.unwrap_or(Split { category_id: charge.category_id, shares: charge.shares });
                split_charge(s, member_id, id, edit.amount, &split)?;
            }
        }
        charge_of(s, member_id, id)
    })
}

/// Removes the charge, the movement it recorded and the one that paid it back.
pub fn delete_family_charge(store: &mut Store, member_id: Id, id: Id) -> Result<()> {
    store.transaction(|s| {
        let charge = charge_of(s, member_id, id)?;
        if let Some(paid_back) = s.reimbursement_entry(id)? { delete_entry(s, paid_back)?; }
        match charge.entry_id {
            // Past the guard against deleting a settled expense: here the whole charge goes.
            Some(entry) => { s.delete_entry(entry)?; }
            None => s.delete_family_charge_row(id)?,
        }
        Ok(())
    })
}

/// The day they paid it back; with an account, the money is also recorded as coming into it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reimbursement { pub date: NaiveDate, pub account_id: Option<Id> }

pub fn set_family_reimbursed(store: &mut Store, member_id: Id, id: Id, paid: Option<Reimbursement>) -> Result<FamilyCharge> {
    store.transaction(|s| {
        let charge = charge_of(s, member_id, id)?;
        if charge.entry_id.is_none() { return Err(ServiceError::Invalid("Se pagó con su tarjeta: no te lo debe")); }
        // Marking it twice would drop the income already recorded.
        if paid.is_some() && charge.reimbursed_date.is_some() { return Err(ServiceError::Invalid("Ya está marcado como pagado")); }
        if let Some(old) = s.reimbursement_entry(id)? { delete_entry(s, old)?; }
        let entry = match paid.as_ref().and_then(|p| p.account_id.map(|a| (a, p.date))) {
            None => None,
            Some((account_id, date)) => {
                let member = s.family_members()?.into_iter().find(|m| m.id == member_id).ok_or(ServiceError::NotFound)?;
                Some(add_entry(s, NewEntry { date, amount: charge.amount, account_id, payee: Some(member.name),
                    category_id: None, notes: format!("Reembolso: {}", charge.name), cleared: true, ..Default::default() })?.id)
            }
        };
        s.put_reimbursement(id, paid.map(|p| p.date), entry)?;
        charge_of(s, member_id, id)
    })
}

/// What was paid with your own money for them and has not come back.
pub fn family_owed(charges: &[FamilyCharge]) -> Cents {
    charges.iter().filter(|c| c.entry_id.is_some() && c.reimbursed_date.is_none()).map(|c| c.amount).sum()
}
