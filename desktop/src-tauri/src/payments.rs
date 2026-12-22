//! "Did you pay it?": one system notification a day per manual payment until it is paid, with a button that records it.
use crate::{AppState, features, settings::Settings, tray};
use chrono::{Local, NaiveDate, NaiveDateTime, Timelike};
use finanzas_core::{domain::reminders, service};
use std::collections::HashSet;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::{Action, ActionPerformed, ActionType, NotificationExt};

const TYPE: &str = "pago";
const PAID: &str = "pagado";
const PREFIX: &str = "pregunta-";

/// A QA script is driving a debug build: nothing may appear on its own.
pub fn qa() -> bool { cfg!(debug_assertions) && std::env::var_os("FINANZAS_DEV_EVAL").is_some() }

/// One question per payment and day; each profile numbers its own schedules.
fn question_id(profile: &str, schedule: i64, due: NaiveDate, today: NaiveDate) -> String { format!("{PREFIX}{profile}-{schedule}-{due}-{today}") }
/// Yesterday's questions can never repeat, so `sent` does not grow forever.
fn forget_old(sent: &mut HashSet<String>, today: NaiveDate) { sent.retain(|id| !id.starts_with(PREFIX) || id.ends_with(&today.to_string())); }

pub fn setup(app: &AppHandle) {
    let notifications = app.notification();
    // A single button on purpose: macOS hides two behind a menu whose own click would answer the first one.
    let result = notifications.register_action_types(vec![ActionType::builder(TYPE).actions(vec![Action::builder(PAID, "Ya pagué").build()]).build()])
        .and_then(|()| { let app = app.clone(); notifications.on_action(move |action| answer(&app, action)) });
    if let Err(e) = result { eprintln!("Los avisos no tendrán botón: {e}"); }
}

/// Asks from the chosen hour on, so a computer that was off at that time still gets the question.
pub fn ask(app: &AppHandle, settings: &mut Settings, profile: &str, now: NaiveDateTime) {
    if qa() || now.hour() < settings.hour { return; }
    // Looking at the app: the question is already there. It is sent later if the window loses focus.
    if app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false)) { return; }
    let (state, today) = (app.state::<AppState>(), now.date());
    let pending = match state.with_store(|s| service::pending_payments(s, today, settings.days).map_err(|e| e.to_string())) {
        Ok(pending) => pending,
        Err(e) => { eprintln!("No se pudieron calcular los pagos pendientes: {e}"); return; }
    };
    for p in pending {
        let id = question_id(profile, p.schedule_id, p.date, today);
        if settings.sent.contains(&id) { continue; }
        let (title, body) = reminders::question(&p.name, p.amount, p.date, p.account.as_deref(), today);
        let mut notification = app.notification().builder().title(title).body(body)
            .extra("profile", profile).extra("schedule", p.schedule_id).extra("due", p.date);
        // "Ya pagué" would be the wrong words for an income: that one opens the app.
        if p.amount < 0 { notification = notification.action_type_id(TYPE); }
        match notification.show() {
            Ok(()) => {
                forget_old(&mut settings.sent, today);
                settings.sent.insert(id);
                if let Err(e) = state.save_settings(settings) { eprintln!("No se pudo guardar el aviso: {e}"); }
            }
            Err(e) => eprintln!("No se pudo enviar el aviso: {e}"),
        }
    }
}

/// The button records the payment; anything that needs a decision opens the app with the question.
fn answer(app: &AppHandle, action: &ActionPerformed) {
    if action.action_id() == PAID && let Some(posted) = record(app, action) {
        let _ = app.emit_to("main", "payment-posted", posted);
        let _ = app.notification().builder().title("Pago registrado").body("Puedes deshacerlo en Finanzas.").show();
        return;
    }
    tray::show(app, None);
    let _ = app.emit_to("main", "ask-payments", ());
}
fn record(app: &AppHandle, action: &ActionPerformed) -> Option<features::Posted> {
    let extra = action.notification()?.extra();
    let state = app.state::<AppState>();
    // The schedule id only means something in the profile that asked.
    if extra.get("profile")?.as_str()? != state.profile.lock().ok()?.as_str() { return None; }
    let due = extra.get("due")?.as_str()?.parse().ok()?;
    let paid = service::Paid { occurrence: Some(due), date: Some(Local::now().date_naive()), ..Default::default() };
    features::pay(&state, extra.get("schedule")?.as_i64()?, &paid).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_question_is_asked_once_a_day_and_old_ones_are_forgotten() {
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        let mut sent = HashSet::from([question_id("personal", 1, day(20), day(21)), "pago-Schedule/1-20261220".to_owned()]);
        assert_ne!(question_id("personal", 1, day(20), day(22)), question_id("personal", 1, day(20), day(21)));
        assert_ne!(question_id("personal", 1, day(20), day(21)), question_id("negocio", 1, day(20), day(21)));
        sent.insert(question_id("personal", 1, day(20), day(22)));
        forget_old(&mut sent, day(22));
        assert_eq!(sent, HashSet::from([question_id("personal", 1, day(20), day(22)), "pago-Schedule/1-20261220".to_owned()]));
    }
}
