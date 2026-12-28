use super::AppState;
use chrono::Local;
use finanzas_core::{service, store::{self, Store}, Schedule};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command(async)]
pub fn budget(state: State<'_, AppState>, month: i32) -> Result<service::BudgetView, String> {
    state.with_store(|s| service::budget_month(s, month).map_err(|e| e.to_string()))
}
#[tauri::command(async)]
pub fn suggest_budget(state: State<'_, AppState>) -> Result<service::BudgetSuggestion, String> { state.with_store(|s| service::suggest_budget(s, Local::now().date_naive()).map_err(|e| e.to_string())) }
#[tauri::command(async)]
pub fn assign_budget(state: State<'_, AppState>, month: i32, category_id: i64, text: String) -> Result<Option<i64>, String> {
    let result = state.with_store(|s| service::set_budget_from_text(s, month, category_id, &text).map_err(|e| e.to_string()))?;
    if result.is_some() { state.changed(); }
    Ok(result)
}
/// New account, with its opening balance as a "Saldo inicial" movement (same as the Rune app). Returns its id.
#[tauri::command(async)]
pub fn create_account(state: State<'_, AppState>, name: String, off_budget: bool, opening: Option<i64>, date: chrono::NaiveDate, card: Option<service::CardTerms>) -> Result<i64, String> {
    let account = state.with_store(|s| service::create_account(s, &name, off_budget, opening, date, card).map_err(|e| e.to_string()))?;
    state.changed(); Ok(account.id)
}
#[tauri::command(async)]
pub fn create_pocket(state: State<'_, AppState>, parent_id: i64, name: String) -> Result<i64, String> {
    let pocket = state.with_store(|s| service::create_pocket(s, parent_id, &name).map_err(|e| e.to_string()))?;
    state.changed(); Ok(pocket.id)
}
#[tauri::command(async)]
pub fn remove_pocket(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.with_store(|s| service::remove_pocket(s, id).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn set_account_style(state: State<'_, AppState>, account_id: i64, icon: Option<String>, color: Option<String>) -> Result<(), String> {
    state.with_store(|s| service::set_account_style(s, account_id, icon.as_deref(), color.as_deref()).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
/// Lets the user pick an image file; `None` when they cancel.
fn pick_image(app: &AppHandle, title: &str) -> Result<Option<Vec<u8>>, String> {
    let Some(file) = app.dialog().file().set_title(title).add_filter("Imagen", &["png", "jpg", "jpeg", "webp", "svg"]).blocking_pick_file() else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    // Checked before reading so a huge file is never loaded; the service checks the size and type again.
    if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > 512 * 1024 { return Err("La imagen pesa más de 512 KB".into()); }
    std::fs::read(&path).map(Some).map_err(|e| e.to_string())
}
/// Returns false when they cancel.
#[tauri::command(async)]
pub fn pick_account_image(app: AppHandle, state: State<'_, AppState>, account_id: i64) -> Result<bool, String> {
    let Some(bytes) = pick_image(&app, "Elige una imagen para la cuenta")? else { return Ok(false) };
    state.with_store(|s| service::set_account_image(s, account_id, Some(&bytes)).map_err(|e| e.to_string()))?;
    state.changed(); Ok(true)
}
/// The user's own images for merchants and subscriptions, by name.
#[tauri::command(async)]
pub fn logos(state: State<'_, AppState>) -> Result<std::collections::HashMap<String, String>, String> { state.with_store(|s| service::logos(s).map_err(|e| e.to_string())) }
/// With a link downloads the image; without one opens the file picker. Returns false when they cancel.
#[tauri::command(async)]
pub fn set_logo(app: AppHandle, state: State<'_, AppState>, name: String, url: Option<String>) -> Result<bool, String> {
    let bytes = match url {
        Some(url) => service::download_image(url.trim()).map_err(|e| e.to_string())?,
        None => match pick_image(&app, "Elige una imagen")? { Some(bytes) => bytes, None => return Ok(false) },
    };
    state.with_store(|s| service::set_logo(s, &name, Some(&bytes)).map_err(|e| e.to_string()))?;
    state.changed(); Ok(true)
}
#[tauri::command(async)]
pub fn clear_logo(state: State<'_, AppState>, name: String) -> Result<(), String> {
    state.with_store(|s| service::set_logo(s, &name, None).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn clear_account_image(state: State<'_, AppState>, account_id: i64) -> Result<(), String> {
    state.with_store(|s| service::set_account_image(s, account_id, None).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn debts(state: State<'_, AppState>) -> Result<service::DebtsView, String> { state.with_store(|s| service::debts(s, Local::now().date_naive()).map_err(|e| e.to_string())) }
/// Who else pays part of a payment, goal or debt; `amount: None` is all of it and `member_id: None` nobody.
#[tauri::command(async)]
pub fn set_help(state: State<'_, AppState>, of: service::HelpFor, member_id: Option<i64>, amount: Option<i64>) -> Result<(), String> {
    state.with_store(|s| service::set_help(s, of, member_id.map(|m| (m, amount))).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
/// `terms: None` stops treating the account as a credit card.
#[tauri::command(async)]
pub fn set_card_terms(state: State<'_, AppState>, account_id: i64, terms: Option<service::CardTerms>) -> Result<(), String> {
    state.with_store(|s| service::set_card_terms(s, account_id, terms).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn debit_cards(state: State<'_, AppState>) -> Result<std::collections::HashMap<i64, String>, String> { state.with_store(|s| service::debit_cards(s).map_err(|e| e.to_string())) }
#[tauri::command(async)]
pub fn set_debit_card(state: State<'_, AppState>, account_id: i64, value: Option<String>) -> Result<(), String> {
    state.with_store(|s| service::set_debit_card(s, account_id, value.as_deref()).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn edit_account(state: State<'_, AppState>, id: i64, edit: service::AccountEdit) -> Result<(), String> {
    state.with_store(|s| service::edit_account(s, id, edit).map(|_| ()).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn delete_account(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.with_store(|s| service::delete_account(s, id).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn assets(state: State<'_, AppState>, extra: i64) -> Result<service::Assets, String> {
    state.with_store(|s| service::assets(s, chrono::Local::now().date_naive(), extra).map_err(|e| e.to_string()))
}
#[tauri::command(async)]
pub fn set_loan(state: State<'_, AppState>, id: i64, terms: Option<service::LoanTerms>) -> Result<(), String> {
    state.with_store(|s| service::set_loan(s, id, terms).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn set_investment_value(state: State<'_, AppState>, id: i64, date: chrono::NaiveDate, value: Option<i64>) -> Result<(), String> {
    state.with_store(|s| service::set_investment_value(s, id, date, value).map_err(|e| e.to_string()))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn subscriptions(state: State<'_, AppState>) -> Result<Vec<service::SubscriptionView>, String> {
    state.with_store(|s| service::subscriptions(s).map_err(|e| e.to_string()))
}
#[tauri::command(async)]
pub fn report(state: State<'_, AppState>, date: chrono::NaiveDate) -> Result<service::Report, String> {
    state.with_store(|s| service::report(s, date).map_err(|e| e.to_string()))
}
#[tauri::command(async)]
pub fn month_calendar(state: State<'_, AppState>, date: chrono::NaiveDate) -> Result<Vec<service::CalendarEvent>, String> {
    state.with_store(|s| service::calendar(s, date, Local::now().date_naive()).map_err(|e| e.to_string()))
}
/// Saves every movement where the user chooses; false when they cancel.
#[tauri::command(async)]
pub fn export_csv(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    let csv = state.with_store(|s| service::export_csv(s).map_err(|e| e.to_string()))?;
    let Some(file) = app.dialog().file().set_title("Exportar movimientos").set_file_name("finanzas.csv").add_filter("CSV", &["csv"]).blocking_save_file() else { return Ok(false) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    // The BOM makes spreadsheet apps read the accents right.
    std::fs::write(path, format!("\u{feff}{csv}")).map_err(|e| e.to_string())?;
    Ok(true)
}
#[tauri::command(async)]
pub fn save_installment(state: State<'_, AppState>, id: Option<i64>, draft: service::InstallmentDraft) -> Result<service::Installment, String> {
    let plan = state.with_store(|s| service::save_installment(s, id, draft).map_err(|e| e.to_string()))?;
    state.changed(); Ok(plan)
}
/// Returns the removed plan, for undo.
#[tauri::command(async)]
pub fn delete_installment(state: State<'_, AppState>, id: i64) -> Result<service::Installment, String> {
    let plan = state.with_store(|s| service::delete_installment(s, id).map_err(|e| e.to_string()))?;
    state.changed(); Ok(plan)
}
#[tauri::command(async)]
pub fn change_category(state: State<'_, AppState>, id: i64, name: Option<String>, hidden: Option<bool>) -> Result<(), String> {
    state.with_store(|s| service::update_category(s, id, name.as_deref(), hidden).map_err(|e| not_found(e, "Categoría no encontrada")))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn change_group(state: State<'_, AppState>, id: Option<i64>, name: String) -> Result<(), String> {
    state.with_store(|s| service::save_category_group(s, id, &name).map_err(|e| not_found(e, "Grupo no encontrado")))?;
    state.changed(); Ok(())
}
#[tauri::command(async)]
pub fn create_category(state: State<'_, AppState>, group_id: i64, name: String) -> Result<i64, String> {
    let category = state.with_store(|s| service::create_category(s, group_id, &name).map_err(|e| not_found(e, "Grupo no encontrado")))?;
    state.changed(); Ok(category.id)
}
fn not_found(e: service::ServiceError, message: &str) -> String { if matches!(e, service::ServiceError::NotFound) { message.into() } else { e.to_string() } }
#[tauri::command(async)]
pub fn upcoming(state: State<'_, AppState>) -> Result<Vec<service::UpcomingView>, String> { state.with_store(|s| service::upcoming(s, Local::now().date_naive(), 30).map_err(|e| e.to_string())) }
#[tauri::command(async)]
pub fn schedules(state: State<'_, AppState>) -> Result<Vec<service::ScheduleView>, String> { state.with_store(|s| service::schedule_views(s).map_err(|e| e.to_string())) }
#[tauri::command(async)]
pub fn save_schedule(state: State<'_, AppState>, id: Option<i64>, draft: service::ScheduleDraft) -> Result<i64, String> {
    if draft.name.trim().is_empty() { return Err("Ponle un nombre".into()); }
    if draft.amount == 0 { return Err("Escribe un monto mayor a cero".into()); }
    if !(1..=52).contains(&draft.interval) { return Err("La frecuencia debe estar entre 1 y 52".into()); }
    let id = state.with_store(|s| { let id = service::save_schedule(s, id, &draft).map_err(|e| e.to_string())?; service::auto_post_due(s, Local::now().date_naive()).map_err(|e| e.to_string())?; Ok(id) })?;
    state.changed(); Ok(id)
}
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Posted { pub(crate) entry: Option<store::EntryRow>, pub(crate) charge: Option<store::FamilyCharge>, pub(crate) member_id: Option<i64>, pub(crate) before: Schedule }
pub(crate) fn pay(state: &AppState, id: i64, paid: &service::Paid) -> Result<Posted, String> {
    let posted = state.with_store(|s| {
        let before = s.get_schedule(id).map_err(|e| e.to_string())?.ok_or("El pago programado ya no existe")?;
        let service::PaidResult { entry, charge, member_id } = service::pay_schedule(s, id, paid).map_err(|e| e.to_string())?;
        Ok(Posted { entry, charge, member_id, before })
    })?;
    state.changed(); Ok(posted)
}
/// Registers the next occurrence; returns what it recorded and the schedule as it was, for undo.
#[tauri::command(async)]
pub fn post_schedule(state: State<'_, AppState>, id: i64, paid: Option<service::Paid>) -> Result<Posted, String> { pay(&state, id, &paid.unwrap_or_default()) }
/// Manual payments to ask about now. `force` also answers when a QA script drives the app.
#[tauri::command(async)]
pub fn pending_payments(state: State<'_, AppState>, force: bool) -> Result<Vec<service::UpcomingView>, String> {
    if crate::payments::qa() && !force { return Ok(Vec::new()); }
    let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    if !settings.enabled && !force { return Ok(Vec::new()); }
    state.with_store(|s| service::pending_payments(s, Local::now().date_naive(), settings.days).map_err(|e| e.to_string()))
}
/// Skips the next occurrence; returns the schedule as it was, for undo.
#[tauri::command(async)]
pub fn skip_schedule(state: State<'_, AppState>, id: i64) -> Result<Schedule, String> {
    let before = state.with_store(|s| { let before = s.get_schedule(id).map_err(|e| e.to_string())?.ok_or("El pago programado ya no existe")?; service::skip_schedule(s, id, None).map_err(|e| e.to_string())?; Ok(before) })?;
    state.changed(); Ok(before)
}
#[tauri::command(async)]
pub fn delete_schedule(state: State<'_, AppState>, id: i64) -> Result<Schedule, String> {
    let before = state.with_store(|s| { let before = s.get_schedule(id).map_err(|e| e.to_string())?.ok_or("El pago programado ya no existe")?; service::delete_schedule(s, id).map_err(|e| e.to_string())?; Ok(before) })?;
    state.changed(); Ok(before)
}
/// Undo for the three above: puts the schedule back exactly (a deleted one comes back with a new id).
#[tauri::command(async)]
pub fn restore_schedule(state: State<'_, AppState>, schedule: Schedule) -> Result<i64, String> {
    let id = state.with_store(|s| {
        if s.get_schedule(schedule.id).map_err(|e| e.to_string())?.is_some() { s.update_schedule(&schedule).map_err(|e| e.to_string())?; Ok(schedule.id) }
        else { s.insert_schedule(&Schedule { id: 0, ..schedule }).map_err(|e| e.to_string()) }
    })?;
    state.changed(); Ok(id)
}
#[tauri::command(async)]
pub fn import_availability(state: State<'_, AppState>) -> Result<(bool, bool), String> {
    let empty = state.with_store(|s| Ok(s.list_accounts().map_err(|e| e.to_string())?.is_empty() && s.entries(&store::EntryFilter { limit: Some(1), ..Default::default() }).map_err(|e| e.to_string())?.1 == 0))?;
    #[cfg(target_os = "macos")]
    let legacy = std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Library/Application Support/Finanzas/Finanzas.store").is_file()).unwrap_or(false);
    #[cfg(not(target_os = "macos"))]
    let legacy = false;
    Ok((empty, legacy))
}
#[tauri::command(async)]
pub fn import_data(app: AppHandle, state: State<'_, AppState>, source: String) -> Result<Option<store::ImportSummary>, String> {
    let path = if source == "actual" {
        let picked = app.dialog().file().set_title("Selecciona el db.sqlite o el respaldo .zip de Actual").blocking_pick_file();
        let Some(file) = picked else { return Ok(None) }; let path = file.into_path().map_err(|e| e.to_string())?;
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?.join(format!("actual-import-{}-{}", std::process::id(), Local::now().timestamp_nanos_opt().unwrap_or_default()));
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        store::extract_actual(&path, &cache).map_err(|e| e.to_string())?
    } else if source == "legacy" && cfg!(target_os = "macos") {
        std::path::PathBuf::from(std::env::var_os("HOME").ok_or("No se encontró el directorio personal")?).join("Library/Application Support/Finanzas/Finanzas.store")
    } else { return Err("Origen desconocido".into()); };
    let summary = state.with_store(|s: &mut Store| { let result = if source == "legacy" { s.import_swiftdata(&path) } else { s.import_actual(&path) }; result.map_err(|e| match e { store::ImportError::StoreNotEmpty => "Ya tienes datos".into(), _ => e.to_string() }) })?;
    state.changed(); Ok(Some(summary))
}

const IMPORT_TYPES: [&str; 5] = ["csv", "xlsx", "xls", "ods", "pdf"];
/// `text` for CSV (parsed in the webview); `sheets` for spreadsheets and PDFs, already split into cells.
#[derive(serde::Serialize)]
pub struct CsvFile { name: String, text: String, sheets: Option<Vec<Sheet>> }
#[derive(serde::Serialize)]
pub struct Sheet { name: String, rows: Vec<Vec<String>> }
/// Reads a dropped or picked bank file. Only CSV, spreadsheets or PDF statements up to 5 MB, so a stray drop never loads something huge.
fn read_csv_file(path: &std::path::Path) -> Result<CsvFile, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if !IMPORT_TYPES.contains(&ext.as_str()) { return Err("Solo puedo importar archivos .csv, .xlsx, .xls, .ods o .pdf".into()); }
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > 5 * 1024 * 1024 { return Err("El archivo pesa más de 5 MB".into()); }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if ext == "pdf" { return Ok(CsvFile { text: String::new(), sheets: Some(vec![Sheet { name: name.clone(), rows: crate::pdf_table::rows(path)? }]), name }); }
    if ext != "csv" { return Ok(CsvFile { name, text: String::new(), sheets: Some(sheets(path)?) }); }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    // Some banks export Latin-1; fall back so accents do not break the whole file.
    let text = String::from_utf8(bytes.clone()).unwrap_or_else(|_| bytes.iter().map(|&b| b as char).collect());
    Ok(CsvFile { name, text, sheets: None })
}
/// Every sheet that has any cell, as text: dates become `yyyy-mm-dd`, decimals keep two places.
fn sheets(path: &std::path::Path) -> Result<Vec<Sheet>, String> {
    use calamine::{Data, Reader};
    let mut book = calamine::open_workbook_auto(path).map_err(|e| format!("No pude leer la hoja de cálculo: {e}"))?;
    let cell = |c: &Data| match c {
        Data::DateTime(d) => d.as_datetime().map(|d| d.date().to_string()).unwrap_or_default(),
        Data::DateTimeIso(s) => s.chars().take(10).collect(),
        // Binary floats (0.1 + 0.2) would otherwise show as 0.30000000000000004.
        Data::Float(f) if f.fract() != 0.0 => format!("{f:.2}"),
        other => other.to_string(),
    };
    let sheets: Vec<Sheet> = book.worksheets().into_iter().filter(|(_, r)| !r.is_empty())
        .map(|(name, r)| Sheet { name, rows: r.rows().map(|row| row.iter().map(cell).collect()).collect() }).collect();
    if sheets.is_empty() { return Err("La hoja de cálculo está vacía".into()); }
    Ok(sheets)
}
#[tauri::command(async)]
pub fn read_csv(path: String) -> Result<CsvFile, String> { read_csv_file(std::path::Path::new(&path)) }
#[tauri::command(async)]
pub fn pick_csv(app: AppHandle) -> Result<Option<CsvFile>, String> {
    let Some(file) = app.dialog().file().set_title("Elige el archivo de tu banco").add_filter("CSV, Excel o PDF", &IMPORT_TYPES).blocking_pick_file() else { return Ok(None) };
    read_csv_file(&file.into_path().map_err(|e| e.to_string())?).map(Some)
}
/// Adds every row or none: a failure halfway leaves the ledger untouched. Returns the new ids for undo.
#[tauri::command(async)]
pub fn import_entries(state: State<'_, AppState>, entries: Vec<service::NewEntry>) -> Result<Vec<i64>, String> {
    let ids = state.with_store(|s| s.transaction(|s| entries.into_iter().map(|e| service::add_entry(s, e).map(|row| row.id)).collect::<Result<Vec<_>, _>>()).map_err(|e: service::ServiceError| e.to_string()))?;
    state.changed(); Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::read_csv_file;

    #[test]
    fn excel_files_become_one_row_list_per_sheet_with_data() {
        let file = read_csv_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/banco.xlsx")).unwrap();
        assert_eq!(file.name, "banco.xlsx");
        let sheets = file.sheets.unwrap();
        // Empty sheets are left out; the others keep their order and names.
        assert_eq!(sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Movimientos", "Febrero"]);
        assert_eq!(sheets[1].rows, vec![vec!["Fecha", "Concepto", "Importe"], vec!["2026-02-03", "Uber", "-80"]]);
        assert_eq!(sheets[0].rows, vec![
            vec!["Estado de cuenta", "", ""],
            vec!["", "", ""],
            vec!["Fecha", "Concepto", "Importe"],
            vec!["2026-11-09", "Netflix", "-350.50"],
            vec!["2026-11-10", "Nómina", "3200"],
            vec!["11/11/2026", "Redondeo", "0.30"],
        ]);
    }

    #[test]
    fn other_files_are_refused() {
        assert_eq!(read_csv_file(std::path::Path::new("notas.txt")).err().unwrap(), "Solo puedo importar archivos .csv, .xlsx, .xls, .ods o .pdf");
    }
}

#[cfg(test)]
mod pdf_tests {
    use super::read_csv_file;

    #[test]
    fn pdf_statements_become_rows_aligned_to_the_header_columns() {
        let file = read_csv_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/estado.pdf")).unwrap();
        let sheets = file.sheets.unwrap();
        assert_eq!(sheets.len(), 1);
        assert_eq!(sheets[0].rows, vec![
            vec!["Banco Ejemplo - Estado de cuenta"],
            vec!["Periodo: 01/11/2026 al 30/11/2026"],
            vec!["FECHA", "DESCRIPCION", "CARGOS", "ABONOS", "SALDO"],
            vec!["03/NOV", "COMPRA OXXO CENTRO 1234", "45.50", "", "9,954.50"],
            vec!["05/NOV", "DEPOSITO NOMINA", "", "15,000.00", "24,954.50"],
            vec!["07/NOV", "PAGO SERVICIO", "500.00", "", "24,454.50"],
            vec!["", "TELMEX HOGAR", "", "", ""],
            vec!["", "SALDO FINAL", "", "", "24,454.50"],
        ]);
    }
}
