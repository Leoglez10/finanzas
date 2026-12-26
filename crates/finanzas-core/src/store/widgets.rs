//! The user's own Resumen widgets and how Resumen is arranged. Both are JSON the service reads and checks.
use super::Store;
use crate::Id;
use rusqlite::{params, OptionalExtension, Result};

const DASHBOARD: &str = "dashboard";

impl Store {
    pub(crate) fn widget_rows(&self) -> Result<Vec<(Id, String)>> {
        let mut stmt = self.conn.prepare("SELECT id, spec FROM widget ORDER BY id")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }
    /// `None` makes a new one; an id that is not there is put back, which is how a delete is undone.
    pub(crate) fn put_widget(&self, id: Option<Id>, spec: &str) -> Result<Id> {
        self.conn.execute("INSERT INTO widget(id, spec) VALUES (?1, ?2) ON CONFLICT(id) DO UPDATE SET spec=excluded.spec", params![id, spec])?;
        Ok(id.unwrap_or_else(|| self.conn.last_insert_rowid()))
    }
    pub(crate) fn remove_widget(&self, id: Id) -> Result<()> { self.conn.execute("DELETE FROM widget WHERE id=?1", [id])?; Ok(()) }
    pub(crate) fn dashboard_layout(&self) -> Result<Option<String>> {
        self.conn.query_row("SELECT value FROM settings WHERE key=?1", [DASHBOARD], |r| r.get(0)).optional()
    }
    pub(crate) fn put_dashboard_layout(&self, layout: &str) -> Result<()> {
        if layout == "null" { self.conn.execute("DELETE FROM settings WHERE key=?1", [DASHBOARD])?; return Ok(()); }
        self.conn.execute("INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![DASHBOARD, layout])?;
        Ok(())
    }
}
