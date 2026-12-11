use super::{add_entry, NewEntry, Result, ServiceError};
use crate::{Cents, Frequency, Id, Recurrence, Schedule, WeekendMode, domain::schedule, store::{FamilyCharge, Store}};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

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
}

pub fn add_family_charge(store: &mut Store, member_id: Id, draft: FamilyChargeDraft) -> Result<FamilyCharge> {
    let name = draft.name.trim();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el concepto del gasto")); }
    if draft.amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }

    store.transaction(|store| {
        let id = match draft.payment {
            FamilyPayment::Personal { account_id } => {
                let account = store.get_account(account_id)?.ok_or(ServiceError::NotFound)?;
                if account.closed { return Err(ServiceError::Invalid("La cuenta está cerrada")); }
                let entry = add_entry(store, NewEntry {
                    date: draft.date,
                    amount: -draft.amount,
                    account_id,
                    payee: Some(name.to_owned()),
                    category_id: None,
                    notes: String::new(),
                    cleared: true,
                })?;
                store.attach_family_charge(member_id, entry.id)?
            }
            FamilyPayment::External { card_id } => store
                .insert_external_charge(member_id, card_id, draft.date, name, draft.amount)?
                .ok_or(ServiceError::Invalid("La tarjeta no pertenece a este familiar"))?,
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
}

pub fn add_family_subscription(store: &mut Store, member_id: Id, draft: FamilySubscriptionDraft) -> Result<Id> {
    let name = draft.name.trim();
    if name.is_empty() { return Err(ServiceError::Invalid("Escribe el nombre de la suscripción")); }
    if draft.amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }
    store.transaction(|store| {
        let (account_id, card_id) = match draft.payment {
            FamilyPayment::Personal { account_id } => {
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
            category_id: None,
            payee_id: if account_id.is_some() { store.find_or_create_payee(name)? } else { None },
        })?;
        store.link_family_schedule(id, member_id, card_id)?;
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
        })
    }).collect()
}
