//! Ajustes and profiles: `settings.json` and one database file per profile, both beside the default database.
//! The app reads the same files; it picks a change up the next time it reads its settings.

use super::*;
use finanzas_core::settings::{self, Settings, MAX_DAYS, MAX_HOUR, PALETTES};

pub(super) fn specs() -> Vec<ToolSpec> {
    let text = |d: &str| json!({"type":"string","description":d});
    vec![
        spec("get_settings", "The app's preferences: reminders (enabled, days ahead, hour), theme (dark null follows the system, palette), tray, auto-update, the Deudas page, hidden profiles, the profile the app opens at launch, and what agents may do (only the user changes that, in the app).", json!({}), &[], true, false),
        spec("update_settings", "Change app preferences; only the given fields change. The app applies them the next time it reads its settings (reopen it or change a setting there). Launch-at-login is not exposed: it needs the operating system.",
            json!({"enabled":{"type":"boolean","description":"Payment reminders"},"days":{"type":"integer","minimum":0,"maximum":MAX_DAYS,"description":"Days ahead to remind"},"hour":{"type":"integer","minimum":0,"maximum":MAX_HOUR,"description":"Hour of the day to remind"},
                "dark":{"type":["boolean","null"],"description":"null follows the system"},"palette":{"type":"string","enum":PALETTES},"tray":{"type":"boolean"},"autoUpdate":{"type":"boolean"},"debtsPage":{"type":"boolean","description":"Show the Deudas page"},
                "hiddenProfiles":{"type":"array","items":{"type":"string"},"description":"Profile slugs kept out of the profile switcher"}}), &[], false, false),
        spec("create_profile", "Create an empty profile (its own database) from a name; pass its slug as `perfil` to any tool to use it. Does not switch the app to it.", json!({"name":text("Typed name, e.g. Mi tienda")}), &["name"], false, false),
        spec("switch_profile", "Choose the profile the app opens at launch (and shows in its switcher). To work on a profile through MCP pass `perfil` instead.", json!({"slug":text("Profile slug, personal for the default")}), &["slug"], false, false),
        spec("rename_profile", "Rename a profile's database. Not the default one, and not the one the app opens (switch_profile first, and close it in the app).", json!({"slug":text("Current slug"),"name":text("New typed name")}), &["slug","name"], false, false),
        spec("delete_profile", "Permanently delete a profile and all its data; it cannot be undone. Not the default one, and not the one the app opens. confirm must repeat the slug.", json!({"slug":text("Profile slug"),"confirm":text("The same slug, to confirm")}), &["slug","confirm"], false, true),
    ]
}

fn settings_json(s: &Settings) -> Value {
    json!({"enabled":s.enabled,"days":s.days,"hour":s.hour,"dark":s.dark,"palette":s.palette,"tray":s.tray,"autostart":s.autostart,"autoUpdate":s.auto_update,
        "debtsPage":s.debts_page,"hiddenProfiles":s.hidden_profiles,"profileColors":s.profile_colors,"profile":s.profile,
        "agents":{"write":s.agents_write,"delete":s.agents_delete,"manage":s.agents_manage}})
}
fn path() -> Result<std::path::PathBuf, ToolError> { settings::default_path().ok_or_else(|| ToolError("Unable to determine database path".into())) }
fn home() -> Result<std::path::PathBuf, ToolError> { Store::default_path().ok_or_else(|| ToolError("Unable to determine database path".into())) }
fn load() -> Result<(std::path::PathBuf, Settings), ToolError> { let p = path()?; let s = settings::load(&p).map_err(err)?; Ok((p, s)) }
fn existing(home: &std::path::Path, slug: &str) -> Result<(), ToolError> {
    if Store::profiles_beside(home).iter().any(|p| p == slug) { Ok(()) } else { Err(ToolError("slug: unknown profile".into())) }
}
/// The profile the app opens is the one it may have open right now: moving or deleting its file would pull it from under the app.
fn not_open(s: &Settings, slug: &str) -> Result<(), ToolError> {
    if s.profile == slug { Err(ToolError(format!("slug: the app opens {slug}; switch_profile to another one first"))) } else { Ok(()) }
}

pub(super) fn call(_: &mut Store, name: &str, a: &Args, _: NaiveDate) -> Result<Value, ToolError> {
    Ok(match name {
        "get_settings" => settings_json(&load()?.1),
        "update_settings" => {
            let (path, mut s) = load()?;
            let fields = ["enabled","days","hour","dark","palette","tray","autoUpdate","debtsPage","hiddenProfiles"];
            if !fields.iter().any(|k| a.0.get(k).is_some()) { return Err(ToolError(format!("Provide at least one field to change ({})", fields.join(", ")))); }
            if let Some(v) = a.bool("enabled")? { s.enabled = v; }
            if a.0.get("days").is_some() { s.days = a.int("days", 0, 0, MAX_DAYS)?; }
            if a.0.get("hour").is_some() { s.hour = a.int("hour", 0, 0, MAX_HOUR as i64)? as u32; }
            match a.0.get("dark") { None => {}, Some(Value::Null) => s.dark = None, Some(_) => s.dark = a.bool("dark")? }
            if let Some(p) = a.optional_string("palette")? {
                if !PALETTES.contains(&p) { return Err(ToolError(format!("palette: expected one of {}", PALETTES.join(", ")))); }
                s.palette = p.into();
            }
            if let Some(v) = a.bool("tray")? { s.tray = v; }
            if let Some(v) = a.bool("autoUpdate")? { s.auto_update = v; }
            if let Some(v) = a.bool("debtsPage")? { s.debts_page = v; }
            if let Some(list) = a.0.get("hiddenProfiles") {
                s.hidden_profiles = list.as_array().and_then(|l| l.iter().map(|v| v.as_str().map(str::to_owned)).collect()).ok_or_else(|| ToolError("hiddenProfiles: expected a list of strings".into()))?;
            }
            settings::save(&path, &s).map_err(err)?;
            settings_json(&s)
        }
        "create_profile" => {
            let home = home()?;
            let slug = Store::profile_slug(a.required_string("name")?).ok_or_else(|| ToolError("name: use letters or numbers (and not Personal)".into()))?;
            if Store::profiles_beside(&home).contains(&slug) { return Err(ToolError("name: a profile with that name already exists".into())); }
            Store::open(Store::profile_path_beside(&home, &slug).ok_or_else(|| ToolError("name: invalid".into()))?).map_err(err)?;
            json!({"perfil": slug, "name": Store::profile_label(&slug)})
        }
        "switch_profile" => {
            let (path, mut s) = load()?;
            let slug = a.required_string("slug")?;
            existing(&home()?, slug)?;
            s.profile = slug.into();
            settings::save(&path, &s).map_err(err)?;
            settings_json(&s)
        }
        "rename_profile" => {
            let (path, mut s) = load()?;
            let (home, from) = (home()?, a.required_string("slug")?);
            existing(&home, from)?;
            not_open(&s, from)?;
            let to = Store::profile_slug(a.required_string("name")?).ok_or_else(|| ToolError("name: use letters or numbers (and not Personal)".into()))?;
            Store::rename_profile(&home, from, &to).map_err(ToolError)?;
            for p in s.hidden_profiles.iter_mut().filter(|p| *p == from) { *p = to.clone(); }
            if let Some(color) = s.profile_colors.remove(from) { s.profile_colors.insert(to.clone(), color); }
            settings::save(&path, &s).map_err(err)?;
            json!({"perfil": to, "name": Store::profile_label(&to)})
        }
        "delete_profile" => {
            let (path, mut s) = load()?;
            let (home, slug) = (home()?, a.required_string("slug")?);
            existing(&home, slug)?;
            if a.required_string("confirm")? != slug { return Err(ToolError("confirm: repeat the slug to delete the profile and all its data".into())); }
            not_open(&s, slug)?;
            Store::delete_profile(&home, slug).map_err(ToolError)?;
            s.hidden_profiles.retain(|p| p != slug);
            s.profile_colors.remove(slug);
            settings::save(&path, &s).map_err(err)?;
            json!({"deleted": slug})
        }
        _ => return Err(ToolError(format!("Unknown tool: {name}"))),
    })
}
