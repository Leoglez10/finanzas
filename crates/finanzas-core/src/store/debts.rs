use super::Store;
use crate::service::{CardTerms, Installment};
use crate::{Cents, Id, MonthKey};
use chrono::NaiveDate;
use rusqlite::{params, OptionalExtension, Result};
use std::collections::HashMap;

impl Store {
    pub(crate) fn card_terms(&self) -> Result<HashMap<Id, CardTerms>> {
        let mut stmt = self.conn.prepare("SELECT account_id, credit_limit, cut_day, due_day, annual_rate, min_payment, last_four FROM credit_card")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, CardTerms { credit_limit: r.get(1)?, cut_day: r.get(2)?, due_day: r.get(3)?, annual_rate: r.get(4)?, min_payment: r.get(5)?, last_four: r.get(6)? })))?;
        rows.collect()
    }

    /// `None` stops treating the account as a credit card.
    pub(crate) fn put_card_terms(&self, account_id: Id, terms: Option<&CardTerms>) -> Result<()> {
        match terms {
            None => self.conn.execute("DELETE FROM credit_card WHERE account_id = ?1", [account_id])?,
            Some(t) => self.conn.execute("INSERT INTO credit_card(account_id, credit_limit, cut_day, due_day, annual_rate, min_payment, last_four) VALUES (?1,?2,?3,?4,?5,?6,?7)
                ON CONFLICT(account_id) DO UPDATE SET credit_limit=excluded.credit_limit, cut_day=excluded.cut_day, due_day=excluded.due_day, annual_rate=excluded.annual_rate, min_payment=excluded.min_payment, last_four=excluded.last_four",
                params![account_id, t.credit_limit, t.cut_day, t.due_day, t.annual_rate, t.min_payment, t.last_four])?,
        };
        Ok(())
    }

    // ponytail: debit-card marks live in the key/value `settings` table, so older builds keep opening
    // the database; give them a real table the next time the schema changes anyway.
    pub(crate) fn debit_cards(&self) -> Result<HashMap<Id, String>> {
        let mut stmt = self.conn.prepare("SELECT CAST(substr(key, 12) AS INTEGER), value FROM settings WHERE key GLOB 'debit_card:*'")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub(crate) fn put_debit_card(&self, account_id: Id, value: Option<&str>) -> Result<()> {
        let key = format!("debit_card:{account_id}");
        match value {
            None => self.conn.execute("DELETE FROM settings WHERE key = ?1", [key])?,
            Some(value) => self.conn.execute(
                "INSERT INTO settings(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value])?,
        };
        Ok(())
    }

    /// Cajitas: account id -> the account it sits inside. Same key/value storage as the debit-card marks.
    pub(crate) fn pockets(&self) -> Result<HashMap<Id, Id>> {
        let mut stmt = self.conn.prepare("SELECT CAST(substr(key, 8) AS INTEGER), CAST(value AS INTEGER) FROM settings WHERE key GLOB 'pocket:*'")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    /// Net money moved from budget accounts into cajitas between two months, both included.
    /// Categorized transfers are left out: the budget already counts them as spending or income.
    pub(crate) fn set_aside(&self, from: MonthKey, to: MonthKey) -> Result<Cents> {
        self.conn.query_row("WITH pocket AS (SELECT CAST(substr(key, 8) AS INTEGER) FROM settings WHERE key GLOB 'pocket:*')
            SELECT COALESCE(SUM(CASE WHEN o.account_id IN pocket THEN -i.amount ELSE i.amount END), 0)
            FROM transfer t JOIN entry o ON o.id = t.out_id JOIN entry i ON i.id = t.in_id
            JOIN account oa ON oa.id = o.account_id JOIN account ia ON ia.id = i.account_id
            WHERE ((ia.id IN pocket AND oa.off_budget = 0) OR (oa.id IN pocket AND ia.off_budget = 0))
              AND o.category_id IS NULL AND i.category_id IS NULL
              AND CAST(strftime('%Y%m', o.date) AS INTEGER) BETWEEN ?1 AND ?2", params![from, to], |r| r.get(0))
    }

    pub(crate) fn put_pocket(&self, account_id: Id, parent: Option<Id>) -> Result<()> {
        let key = format!("pocket:{account_id}");
        match parent {
            None => self.conn.execute("DELETE FROM settings WHERE key = ?1", [key])?,
            Some(parent) => self.conn.execute("INSERT OR REPLACE INTO settings(key, value) VALUES (?1, ?2)", params![key, parent.to_string()])?,
        };
        Ok(())
    }

    pub(crate) fn installments(&self) -> Result<Vec<Installment>> {
        let mut stmt = self.conn.prepare("SELECT id, account_id, name, total, months, start_date, annual_rate FROM installment ORDER BY start_date, id")?;
        let rows = stmt.query_map([], |r| Ok(Installment { id: r.get(0)?, account_id: r.get(1)?, name: r.get(2)?, total: r.get(3)?, months: r.get(4)?,
            start_date: NaiveDate::parse_from_str(&r.get::<_, String>(5)?, "%Y-%m-%d").map_err(|e| rusqlite::Error::FromSqlConversionFailure(5, rusqlite::types::Type::Text, Box::new(e)))?,
            annual_rate: r.get(6)? }))?;
        rows.collect()
    }

    pub(crate) fn put_installment(&self, i: &Installment) -> Result<Id> {
        if i.id == 0 {
            self.conn.execute("INSERT INTO installment(account_id, name, total, months, start_date, annual_rate) VALUES (?1,?2,?3,?4,?5,?6)",
                params![i.account_id, i.name, i.total, i.months, i.start_date.to_string(), i.annual_rate])?;
            Ok(self.conn.last_insert_rowid())
        } else {
            self.conn.execute("UPDATE installment SET account_id=?1, name=?2, total=?3, months=?4, start_date=?5, annual_rate=?6 WHERE id=?7",
                params![i.account_id, i.name, i.total, i.months, i.start_date.to_string(), i.annual_rate, i.id])?;
            Ok(i.id)
        }
    }

    pub(crate) fn remove_installment(&self, id: Id) -> Result<Option<Installment>> {
        let found = self.installments()?.into_iter().find(|i| i.id == id);
        if found.is_some() { self.conn.execute("DELETE FROM installment WHERE id = ?1", [id])?; }
        Ok(found)
    }

    /// Account balance counting only movements on or before `date`.
    pub(crate) fn balance_through(&self, account_id: Id, date: NaiveDate) -> Result<Cents> {
        self.conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM entry WHERE account_id = ?1 AND date <= ?2", params![account_id, date.to_string()], |r| r.get(0))
    }

    /// Money that came into the account after `after` and up to `through` (card payments, refunds).
    pub(crate) fn inflows_between(&self, account_id: Id, after: NaiveDate, through: NaiveDate) -> Result<Cents> {
        self.conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM entry WHERE account_id = ?1 AND amount > 0 AND date > ?2 AND date <= ?3",
            params![account_id, after.to_string(), through.to_string()], |r| r.get(0))
    }

    pub(crate) fn account_exists(&self, id: Id) -> Result<bool> {
        Ok(self.conn.query_row("SELECT 1 FROM account WHERE id = ?1", [id], |_| Ok(())).optional()?.is_some())
    }
}

type StyleRow = (Id, Option<String>, Option<String>, Option<(String, Vec<u8>)>);
impl Store {
    pub(crate) fn account_style_rows(&self) -> Result<Vec<StyleRow>> {
        let mut stmt = self.conn.prepare("SELECT account_id, icon, color, image_type, image FROM account_style")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, Option<String>>(3)?.zip(r.get::<_, Option<Vec<u8>>>(4)?))))?;
        rows.collect()
    }
    pub(crate) fn put_account_look(&self, account: Id, icon: Option<&str>, color: Option<&str>) -> Result<()> {
        self.conn.execute("INSERT INTO account_style(account_id, icon, color) VALUES (?1, ?2, ?3) ON CONFLICT(account_id) DO UPDATE SET icon = excluded.icon, color = excluded.color", params![account, icon, color])?;
        Ok(())
    }
    pub(crate) fn put_account_image(&self, account: Id, image: Option<(&str, &[u8])>) -> Result<()> {
        let (kind, bytes) = image.unzip();
        self.conn.execute("INSERT INTO account_style(account_id, image_type, image) VALUES (?1, ?2, ?3) ON CONFLICT(account_id) DO UPDATE SET image_type = excluded.image_type, image = excluded.image", params![account, kind, bytes])?;
        Ok(())
    }
}
