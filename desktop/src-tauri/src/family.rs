use super::AppState;
use finanzas_core::{service, store::{FamilyCard, FamilyCharge, FamilyMember}};
use tauri::State;

#[derive(serde::Serialize)]
pub struct FamilyDetails {
    cards: Vec<FamilyCard>,
    charges: Vec<FamilyCharge>,
    subscriptions: Vec<service::FamilySubscription>,
    covered: Vec<service::FamilyCovered>,
}

#[tauri::command(async)]
pub fn family_members(state: State<'_, AppState>) -> Result<Vec<FamilyMember>, String> {
    state.with_store(|s| s.family_members().map_err(|e| e.to_string()))
}

#[tauri::command(async)]
pub fn family_details(state: State<'_, AppState>, member_id: i64) -> Result<FamilyDetails, String> {
    state.with_store(|s| Ok(FamilyDetails {
        cards: s.family_cards(member_id).map_err(|e| e.to_string())?,
        charges: s.family_charges(member_id).map_err(|e| e.to_string())?,
        subscriptions: service::family_subscriptions(s, member_id).map_err(|e| e.to_string())?,
        covered: service::family_covered(s, member_id).map_err(|e| e.to_string())?,
    }))
}

#[tauri::command(async)]
pub fn add_family_member(state: State<'_, AppState>, name: String) -> Result<FamilyMember, String> {
    if name.trim().is_empty() { return Err("Escribe el nombre del familiar".into()); }
    let member = state.with_store(|s| s.add_family_member(&name).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(member)
}

#[tauri::command(async)]
pub fn add_family_card(state: State<'_, AppState>, member_id: i64, alias: String, last_four: Option<String>) -> Result<FamilyCard, String> {
    let card = state.with_store(|s| service::add_family_card(s, member_id, &alias, last_four.as_deref()).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(card)
}

#[tauri::command(async)]
pub fn update_family_card(state: State<'_, AppState>, member_id: i64, id: i64, alias: String, last_four: Option<String>) -> Result<FamilyCard, String> {
    let card = state.with_store(|s| service::update_family_card(s, member_id, id, &alias, last_four.as_deref()).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(card)
}

#[tauri::command(async)]
pub fn delete_family_card(state: State<'_, AppState>, member_id: i64, id: i64) -> Result<(), String> {
    state.with_store(|s| service::delete_family_card(s, member_id, id).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(())
}

#[tauri::command(async)]
pub fn add_family_charge(state: State<'_, AppState>, member_id: i64, draft: service::FamilyChargeDraft) -> Result<FamilyCharge, String> {
    let charge = state.with_store(|s| service::add_family_charge(s, member_id, draft).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(charge)
}

#[tauri::command(async)]
pub fn add_family_subscription(state: State<'_, AppState>, member_id: i64, draft: service::FamilySubscriptionDraft) -> Result<i64, String> {
    let id = state.with_store(|s| service::add_family_subscription(s, member_id, draft).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(id)
}

#[tauri::command(async)]
pub fn update_family_subscription(state: State<'_, AppState>, member_id: i64, id: i64, draft: service::FamilySubscriptionDraft) -> Result<(), String> {
    state.with_store(|s| service::update_family_subscription(s, member_id, id, draft).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(())
}

#[tauri::command(async)]
pub fn delete_family_subscription(state: State<'_, AppState>, member_id: i64, id: i64) -> Result<(), String> {
    state.with_store(|s| service::delete_family_subscription(s, member_id, id).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(())
}

#[tauri::command(async)]
pub fn stop_family_subscription(state: State<'_, AppState>, member_id: i64, id: i64) -> Result<(), String> {
    state.with_store(|s| service::stop_family_subscription(s, member_id, id).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(())
}

/// Returns the schedule as it was too, so registering can be undone.
#[tauri::command(async)]
pub fn post_family_subscription(state: State<'_, AppState>, member_id: i64, id: i64) -> Result<crate::features::Posted, String> {
    let posted = state.with_store(|s| {
        let before = s.get_schedule(id).map_err(|e| e.to_string())?.ok_or("La suscripción ya no existe")?;
        let charge = service::post_family_subscription(s, member_id, id).map_err(|e| e.to_string())?;
        Ok(crate::features::Posted { entry: None, charge: Some(charge), member_id: Some(member_id), before })
    })?;
    state.changed();
    Ok(posted)
}

fn changed<T>(state: &State<'_, AppState>, work: impl FnOnce(&mut finanzas_core::store::Store) -> Result<T, service::ServiceError>) -> Result<T, String> {
    let value = state.with_store(|s| work(s).map_err(|e| e.to_string()))?;
    state.changed();
    Ok(value)
}

#[tauri::command(async)]
pub fn add_family_cash(state: State<'_, AppState>, member_id: i64, alias: String) -> Result<FamilyCard, String> {
    changed(&state, |s| service::add_family_cash(s, member_id, &alias))
}

#[tauri::command(async)]
pub fn rename_family_member(state: State<'_, AppState>, id: i64, name: String) -> Result<(), String> {
    changed(&state, |s| service::rename_family_member(s, id, &name))
}

#[tauri::command(async)]
pub fn delete_family_member(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    changed(&state, |s| service::delete_family_member(s, id))
}

#[tauri::command(async)]
pub fn update_family_charge(state: State<'_, AppState>, member_id: i64, id: i64, edit: service::ChargeEdit) -> Result<(), String> {
    changed(&state, |s| service::update_family_charge(s, member_id, id, edit).map(|_| ()))
}

#[tauri::command(async)]
pub fn delete_family_charge(state: State<'_, AppState>, member_id: i64, id: i64) -> Result<(), String> {
    changed(&state, |s| service::delete_family_charge(s, member_id, id))
}

#[tauri::command(async)]
pub fn set_family_reimbursed(state: State<'_, AppState>, member_id: i64, id: i64, paid: Option<service::Reimbursement>) -> Result<(), String> {
    changed(&state, |s| service::set_family_reimbursed(s, member_id, id, paid).map(|_| ()))
}
