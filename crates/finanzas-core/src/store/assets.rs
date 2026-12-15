use super::{Result, Store};
use crate::{service::{LoanTerms, ValuePoint}, Cents, Id};
use chrono::NaiveDate;
use rusqlite::params;
use std::collections::HashMap;

fn date(row: &rusqlite::Row, index: usize) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(&row.get::<_, String>(index)?, "%Y-%m-%d").map_err(|e| rusqlite::Error::FromSqlConversionFailure(index, rusqlite::types::Type::Text, Box::new(e)))
}

impl Store {
    pub(crate) fn loan_rows(&self) -> Result<HashMap<Id, LoanTerms>> {
        let mut stmt = self.conn.prepare("SELECT account_id, principal, annual_rate, monthly_payment, term_months, start_date FROM loan")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, LoanTerms { principal: r.get(1)?, annual_rate: r.get(2)?, monthly_payment: r.get(3)?, term_months: r.get(4)?, start_date: date(r, 5)? })))?;
        rows.collect()
    }

    pub(crate) fn put_loan(&self, account: Id, terms: Option<&LoanTerms>) -> Result<()> {
        match terms {
            None => self.conn.execute("DELETE FROM loan WHERE account_id = ?1", [account])?,
            Some(t) => self.conn.execute("INSERT INTO loan VALUES (?1,?2,?3,?4,?5,?6) ON CONFLICT(account_id) DO UPDATE SET principal = excluded.principal, annual_rate = excluded.annual_rate, monthly_payment = excluded.monthly_payment, term_months = excluded.term_months, start_date = excluded.start_date",
                params![account, t.principal, t.annual_rate, t.monthly_payment, t.term_months, t.start_date.to_string()])?,
        };
        Ok(())
    }

    /// Oldest first.
    pub(crate) fn investment_rows(&self) -> Result<HashMap<Id, Vec<ValuePoint>>> {
        let mut stmt = self.conn.prepare("SELECT account_id, date, value FROM investment_value ORDER BY account_id, date")?;
        let mut map: HashMap<Id, Vec<ValuePoint>> = HashMap::new();
        for row in stmt.query_map([], |r| Ok((r.get::<_, Id>(0)?, ValuePoint { date: date(r, 1)?, value: r.get(2)? })))? {
            let (account, point) = row?;
            map.entry(account).or_default().push(point);
        }
        Ok(map)
    }

    pub(crate) fn put_investment_value(&self, account: Id, date: NaiveDate, value: Option<Cents>) -> Result<()> {
        match value {
            None => self.conn.execute("DELETE FROM investment_value WHERE account_id = ?1 AND date = ?2", params![account, date.to_string()])?,
            Some(v) => self.conn.execute("INSERT INTO investment_value VALUES (?1,?2,?3) ON CONFLICT(account_id, date) DO UPDATE SET value = excluded.value", params![account, date.to_string(), v])?,
        };
        Ok(())
    }
}
