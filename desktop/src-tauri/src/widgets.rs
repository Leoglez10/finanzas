//! Resumen: how it is arranged and the widgets the user or an agent made.
use super::AppState;
use chrono::{Local, NaiveDate};
use finanzas_core::service::{self, WidgetData, WidgetSpec};
use tauri::State;

#[derive(serde::Serialize)]
pub struct DashboardView { #[serde(flatten)] dashboard: service::Dashboard, profile: String }

/// `start` and `end` are the days Resumen shows. The profile it was read from comes along, so the page never mixes two.
#[tauri::command(async)]
pub fn dashboard(state: State<'_, AppState>, start: NaiveDate, end: NaiveDate) -> Result<DashboardView, String> {
    loop {
        let profile = state.active()?;
        let dashboard = state.with_store(|s| service::dashboard(s, Local::now().date_naive(), (start, end)).map_err(|e| e.to_string()))?;
        if profile == state.active()? { return Ok(DashboardView { dashboard, profile }); }
    }
}
/// Does not count as a change: the page that saves it already shows it. One meant for a `profile` that is no longer open is not saved; says whether it was.
#[tauri::command(async)]
pub fn save_dashboard_layout(state: State<'_, AppState>, layout: String, profile: Option<String>) -> Result<bool, String> {
    if profile.is_some_and(|p| state.active().is_ok_and(|now| now != p)) { return Ok(false); }
    state.with_store(|s| service::save_dashboard_layout(s, &layout).map_err(|e| e.to_string()))?;
    Ok(true)
}
#[tauri::command(async)]
pub fn preview_widget(state: State<'_, AppState>, spec: WidgetSpec, start: NaiveDate, end: NaiveDate) -> Result<WidgetData, String> {
    state.with_store(|s| service::preview_widget(s, spec, Local::now().date_naive(), (start, end)).map_err(|e| e.to_string()))
}
/// `restore` puts back one that was deleted, with the id it had.
#[tauri::command(async)]
pub fn save_widget(state: State<'_, AppState>, id: Option<i64>, spec: WidgetSpec, restore: bool) -> Result<i64, String> {
    let id = state.with_store(|s| if restore { service::restore_widget(s, id, spec) } else { service::save_widget(s, id, spec) }.map_err(|e| e.to_string()))?;
    state.changed(); Ok(id)
}
#[tauri::command(async)]
pub fn delete_widget(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.with_store(|s| service::delete_widget(s, id).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
