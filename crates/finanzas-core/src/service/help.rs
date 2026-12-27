//! What a family member pays of something of yours: a scheduled payment, a goal or a debt. The rest is your part.

use super::{Result, ServiceError};
use crate::{store::Store, Cents, Id};
use serde::{Deserialize, Serialize};

/// What is being paid together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum HelpFor { Schedule(Id), Wish(Id), Account(Id) }

/// Who pays and how much, as agreed: it can be more than what is left after a payment, so read it through `yours`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Help { pub member_id: Id, pub name: String, pub amount: Cents }

/// Your part of `total` (a positive amount).
pub fn yours(total: Cents, help: Option<&Help>) -> Cents { (total - help.map_or(0, |h| h.amount)).max(0) }
/// The same for a signed movement: nobody helps with an income.
pub(super) fn yours_signed(amount: Cents, help: Option<&Help>) -> Cents { if amount < 0 { -yours(-amount, help) } else { amount } }

/// Sets who pays part of something (`None` for the amount: all of it), or takes it back with `None`.
pub fn set_help(store: &mut Store, of: HelpFor, help: Option<(Id, Option<Cents>)>) -> Result<()> {
    store.transaction(|store| {
        let Some((member, amount)) = help else { return Ok(store.put_help(of, None)?) };
        if !store.family_members()?.iter().any(|m| m.id == member) { return Err(ServiceError::NotFound); }
        let mut auto_post = false;
        let total = match of {
            HelpFor::Schedule(id) => {
                let s = store.get_schedule(id)?.ok_or(ServiceError::NotFound)?;
                if store.family_schedule(id)?.is_some() { return Err(ServiceError::Invalid("Esa suscripción se reparte en Familia")); }
                auto_post = s.auto_post;
                -s.amount
            }
            HelpFor::Wish(id) => store.wishes()?.into_iter().find(|w| w.id == id && !w.archived).map(|w| w.price - w.paid).ok_or(ServiceError::NotFound)?,
            HelpFor::Account(id) => { store.get_account(id)?.ok_or(ServiceError::NotFound)?; -store.account_balances()?.get(&id).copied().unwrap_or(0) }
        };
        if total <= 0 { return Err(ServiceError::Invalid("No hay nada por pagar ahí")); }
        let amount = amount.unwrap_or(total);
        if amount <= 0 { return Err(ServiceError::Invalid("El importe debe ser mayor que cero")); }
        if amount > total { return Err(ServiceError::Invalid("Es más de lo que hay que pagar")); }
        if auto_post && amount == total { return Err(ALL_AUTOMATIC); }
        store.put_help(of, Some((member, amount)))?;
        if let HelpFor::Wish(id) = of { super::wishes::release_excess(store, id)?; }
        Ok(())
    })
}
/// Recording it by itself would take from your account money that someone else puts.
pub(super) const ALL_AUTOMATIC: ServiceError = ServiceError::Invalid("Lo paga otra persona: quita “Registrar automáticamente”");
