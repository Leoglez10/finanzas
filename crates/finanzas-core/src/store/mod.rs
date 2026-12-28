//! SQLite storage.

mod crud;
mod wishes;
mod assets;
mod debts;
mod family;
mod help;
pub use family::{FamilyCard, FamilyCharge, FamilyMember, FamilyShare};
pub(crate) use family::ShareOf;
mod records;
mod entries;
pub use entries::{EntryFilter, EntryRow};
mod payees;
pub(crate) use payees::normalize;
mod widgets;
mod schema;
mod swiftdata;
mod actual;
pub use actual::extract_actual;
pub use swiftdata::{ImportError, ImportSummary};

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::models::{Account, Category, CategoryGroup, Cents, Entry, Id, MonthKey};
use rusqlite::{params, Connection, OpenFlags, Result};

#[derive(Debug)]
pub struct ForeignDatabase(pub PathBuf);

impl std::fmt::Display for ForeignDatabase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "not a Finanzas database: {}", self.0.display())
    }
}

impl std::error::Error for ForeignDatabase {}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn transaction<T, E: From<rusqlite::Error>>(&mut self, operation: impl FnOnce(&Store) -> std::result::Result<T, E>) -> std::result::Result<T, E> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        match operation(self) {
            Ok(value) => { self.conn.execute_batch("COMMIT")?; Ok(value) }
            Err(error) => { self.conn.execute_batch("ROLLBACK")?; Err(error) }
        }
    }
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("FINANZAS_DB").map(std::path::PathBuf::from)
            .or_else(|| dirs::data_dir().map(|p| p.join("Finanzas").join("finanzas.db")))
    }

    /// Profiles keep separate data: `personal` is the default database (`home`), any other
    /// profile is `<slug>.db` beside it, so settings stay shared.
    pub fn profile_path(profile: &str) -> Option<PathBuf> { Self::profile_path_beside(&Self::default_path()?, profile) }
    pub fn profile_path_beside(home: &Path, profile: &str) -> Option<PathBuf> {
        if profile == "personal" { return Some(home.to_path_buf()); }
        if Self::profile_slug(profile).as_deref() != Some(profile) { return None; }
        let path = home.with_file_name(format!("{profile}.db"));
        (path != home).then_some(path)
    }
    /// A profile name typed by the user as a file-safe slug: lowercase letters and digits, words joined by `-`.
    pub fn profile_slug(name: &str) -> Option<String> {
        let cleaned: String = name.to_lowercase().chars()
            .map(|c| if c.is_whitespace() || c == '_' { '-' } else { c })
            .filter(|c| c.is_alphanumeric() || *c == '-').collect();
        let slug = cleaned.split('-').filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-");
        (!slug.is_empty() && slug.chars().count() <= 40 && slug != "personal").then_some(slug)
    }
    /// "mi-tienda" → "Mi tienda".
    pub fn profile_label(profile: &str) -> String {
        let words = profile.replace('-', " ");
        let mut chars = words.chars();
        chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
    }
    /// `personal` first, then every other profile file beside `home`, sorted.
    pub fn profiles_beside(home: &Path) -> Vec<String> {
        let dir = home.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
        let mut found: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().filter_map(|entry| {
            let path = entry.ok()?.path();
            let stem = path.file_stem()?.to_str()?.to_owned();
            (path.extension()? == "db" && Self::profile_path_beside(home, &stem).as_deref() == Some(path.as_path())).then_some(stem)
        }).collect();
        found.sort();
        found.insert(0, "personal".into());
        found
    }
    fn profile_files(path: &Path) -> [PathBuf; 3] {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        [path.to_path_buf(), path.with_file_name(format!("{name}-wal")), path.with_file_name(format!("{name}-shm"))]
    }
    fn editable_profile(home: &Path, profile: &str) -> std::result::Result<PathBuf, String> {
        if profile == "personal" { return Err("El perfil Personal no se puede cambiar".into()); }
        Self::profile_path_beside(home, profile).ok_or_else(|| "Nombre de perfil inválido".into())
    }
    /// Moves a profile's database (and its WAL files) to a new name; never overwrites another profile.
    pub fn rename_profile(home: &Path, from: &str, to: &str) -> std::result::Result<(), String> {
        let (from, to) = (Self::editable_profile(home, from)?, Self::editable_profile(home, to)?);
        if to.exists() { return Err("Ya existe un perfil con ese nombre".into()); }
        for (a, b) in Self::profile_files(&from).iter().zip(Self::profile_files(&to)) {
            match std::fs::rename(a, &b) {
                Err(e) if !(a != &from && e.kind() == std::io::ErrorKind::NotFound) => return Err(format!("No se pudo renombrar el perfil: {e}")),
                _ => {}
            }
        }
        Ok(())
    }
    /// Permanently deletes a profile's database and its WAL files. `personal` is refused.
    pub fn delete_profile(home: &Path, profile: &str) -> std::result::Result<(), String> {
        let path = Self::editable_profile(home, profile)?;
        for file in Self::profile_files(&path) {
            match std::fs::remove_file(&file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("No se pudo borrar el perfil: {e}")),
                _ => {}
            }
        }
        Ok(())
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        }
        match std::fs::metadata(path) {
            Ok(metadata) if metadata.len() > 0 => {
                let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
                let (table_count, has_core_data): (i64, bool) = conn.query_row(
                    "SELECT COUNT(*) FILTER (WHERE name IN ('account', 'category_group', 'category', 'payee', 'entry', 'schedule', 'budget_amount', 'settings')), EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND upper(name) IN ('Z_METADATA', 'Z_PRIMARYKEY')) FROM sqlite_master WHERE type = 'table'",
                    [], |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                if !(1..=schema::CURRENT_VERSION).contains(&version) || table_count != 8 || has_core_data {
                    return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(ForeignDatabase(path.to_owned()))));
                }
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(error))),
        }
        Self::configure(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::configure(Connection::open_in_memory()?)
    }

    fn configure(mut conn: Connection) -> Result<Self> {
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        schema::migrate(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn envelope_inputs(&self) -> Result<crate::domain::envelope::EnvelopeInputs> {
        let mut stmt = self.conn.prepare("SELECT c.id, COALESCE(g.is_income, 0) FROM category c LEFT JOIN category_group g ON g.id = c.group_id ORDER BY c.sort_order, c.name, c.id")?;
        let categories = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>>>()?;
        let (budgeted, carryover) = self.budget_rows()?;
        let activity = self.activity_by_month_category()?;
        // Everything the budget accounts moved, less what a category already explains. Transfers between them cancel out.
        let mut stmt = self.conn.prepare("SELECT CAST(strftime('%Y%m', e.date) AS INTEGER), SUM(e.amount) FROM entry e JOIN account a ON a.id = e.account_id WHERE a.off_budget = 0 GROUP BY 1")?;
        let mut uncategorized = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<HashMap<MonthKey, Cents>>>()?;
        for ((month, _), amount) in &activity { *uncategorized.entry(*month).or_default() -= amount; }
        Ok(crate::domain::envelope::EnvelopeInputs { categories, budgeted, carryover, activity, uncategorized })
    }

    pub fn first_run_checks(&self) -> Result<(bool, bool, bool)> {
        self.conn.query_row("SELECT EXISTS(SELECT 1 FROM account WHERE closed=0), EXISTS(SELECT 1 FROM entry e JOIN category c ON c.id=e.category_id JOIN category_group g ON g.id=c.group_id WHERE e.amount>0 AND g.is_income=1), EXISTS(SELECT 1 FROM budget_amount WHERE amount>0)", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
    }

    pub fn data_version(&self) -> Result<i64> {
        self.conn.pragma_query_value(None, "data_version", |row| row.get(0))
    }

    pub fn insert_account(&self, value: &Account) -> Result<Id> {
        self.conn.execute("INSERT INTO account(name, off_budget, closed, sort_order) VALUES (?1, ?2, ?3, ?4)", params![value.name, value.off_budget, value.closed, value.sort_order])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn insert_category_group(&self, value: &CategoryGroup) -> Result<Id> {
        self.conn.execute("INSERT INTO category_group(name, is_income, sort_order) VALUES (?1, ?2, ?3)", params![value.name, value.is_income, value.sort_order])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn insert_category(&self, value: &Category) -> Result<Id> {
        self.conn.execute("INSERT INTO category(name, hidden, sort_order, group_id) VALUES (?1, ?2, ?3, ?4)", params![value.name, value.hidden, value.sort_order, value.group_id])?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn insert_entry(&self, value: &Entry) -> Result<Id> {
        self.conn.execute("INSERT INTO entry(date, amount, notes, cleared, account_id, category_id, payee_id, schedule_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)", params![value.date.to_string(), value.amount, value.notes, value.cleared, value.account_id, value.category_id, value.payee_id, value.schedule_id])?;
        Ok(self.conn.last_insert_rowid())
    }

    /// (schedule, positive amount) of every recorded occurrence, newest first.
    pub(crate) fn posted_amounts(&self) -> Result<Vec<(Id, Cents)>> {
        let mut stmt = self.conn.prepare("SELECT schedule_id, -amount FROM entry WHERE schedule_id IS NOT NULL ORDER BY date DESC, id DESC")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub(crate) fn link_transfer(&self, out_id: Id, in_id: Id) -> Result<()> {
        self.conn.execute("INSERT INTO transfer(out_id, in_id) VALUES (?1, ?2)", params![out_id, in_id])?;
        Ok(())
    }

    /// (out, in) of the transfer that `entry_id` belongs to.
    pub(crate) fn transfer_of(&self, entry_id: Id) -> Result<Option<(Id, Id)>> {
        use rusqlite::OptionalExtension;
        self.conn.query_row("SELECT out_id, in_id FROM transfer WHERE out_id = ?1 OR in_id = ?1", [entry_id], |r| Ok((r.get(0)?, r.get(1)?))).optional()
    }

    pub fn uncategorized_income(&self, month: MonthKey) -> Result<Cents> {
        self.conn.query_row("SELECT COALESCE(SUM(e.amount), 0) FROM entry e JOIN account a ON a.id = e.account_id WHERE a.off_budget = 0 AND e.category_id IS NULL AND e.amount > 0 AND e.id NOT IN (SELECT in_id FROM transfer) AND CAST(strftime('%Y%m', e.date) AS INTEGER) = ?1", [month], |row| row.get(0))
    }

    pub fn account_balances(&self) -> Result<HashMap<Id, Cents>> {
        let mut stmt = self.conn.prepare("SELECT a.id, COALESCE(SUM(e.amount), 0) FROM account a LEFT JOIN entry e ON e.account_id = a.id GROUP BY a.id")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub fn activity_by_month_category(&self) -> Result<HashMap<(MonthKey, Id), Cents>> {
        let mut stmt = self.conn.prepare("SELECT CAST(strftime('%Y%m', e.date) AS INTEGER), e.category_id, SUM(e.amount) FROM entry e JOIN account a ON a.id = e.account_id WHERE e.category_id IS NOT NULL AND a.off_budget = 0 AND NOT EXISTS (SELECT 1 FROM transfer t JOIN entry o ON o.id=CASE t.out_id WHEN e.id THEN t.in_id ELSE t.out_id END JOIN account oa ON oa.id=o.account_id WHERE (t.out_id=e.id OR t.in_id=e.id) AND oa.off_budget=0) GROUP BY 1, 2")?;
        let rows = stmt.query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?;
        rows.collect()
    }

    /// Net purchases per category with credit cards kept off the budget, where they count only when the card is paid.
    pub fn card_spending(&self, month: MonthKey) -> Result<HashMap<Id, Cents>> {
        let mut stmt = self.conn.prepare("SELECT e.category_id, -SUM(e.amount) FROM entry e JOIN account a ON a.id = e.account_id JOIN credit_card k ON k.account_id = a.id WHERE a.off_budget = 1 AND e.category_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM transfer t WHERE t.out_id = e.id OR t.in_id = e.id) AND CAST(strftime('%Y%m', e.date) AS INTEGER) = ?1 GROUP BY 1")?;
        let rows = stmt.query_map([month], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    /// The day the budget accounts have their first movement.
    pub(crate) fn first_budget_entry(&self) -> Result<Option<chrono::NaiveDate>> {
        let first: Option<String> = self.conn.query_row("SELECT MIN(e.date) FROM entry e JOIN account a ON a.id = e.account_id WHERE a.off_budget = 0", [], |r| r.get(0))?;
        Ok(first.and_then(|d| d.parse().ok()))
    }

    pub fn set_budget(&self, month: MonthKey, category: Id, amount: Cents) -> Result<()> {
        self.conn.execute("INSERT INTO budget_amount(month, category_id, amount, carryover) VALUES (?1, ?2, ?3, 0) ON CONFLICT(month, category_id) DO UPDATE SET amount = excluded.amount", params![month, category, amount])?;
        Ok(())
    }

    pub fn budget_rows(&self) -> Result<BudgetRows> {
        let mut stmt = self.conn.prepare("SELECT month, category_id, amount, carryover FROM budget_amount WHERE category_id IS NOT NULL")?;
        let mut amounts = HashMap::new();
        let mut carryover = HashSet::new();
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let key = (row.get(0)?, row.get(1)?);
            amounts.insert(key, row.get(2)?);
            if row.get(3)? { carryover.insert(key); }
        }
        Ok((amounts, carryover))
    }
}

pub type BudgetRows = (HashMap<(MonthKey, Id), Cents>, HashSet<(MonthKey, Id)>);

#[cfg(test)]
mod tests;
