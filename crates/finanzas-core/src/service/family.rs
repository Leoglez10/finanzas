use super::{add_entry, NewEntry, Result, ServiceError};
use crate::{Cents, Id, store::{FamilyCharge, Store}};
use chrono::NaiveDate;
use serde::Deserialize;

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
