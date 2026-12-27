use super::Store;
use crate::{service::{Help, HelpFor}, Id};
use rusqlite::{params, Result};
use std::collections::HashMap;

impl HelpFor {
    fn key(self) -> (&'static str, Id) {
        match self { Self::Schedule(id) => ("schedule_id", id), Self::Wish(id) => ("wish_id", id), Self::Account(id) => ("account_id", id) }
    }
}
impl Store {
    pub(crate) fn helps(&self) -> Result<HashMap<HelpFor, Help>> {
        let mut stmt = self.conn.prepare_cached("SELECT h.schedule_id, h.wish_id, h.account_id, h.member_id, m.name, h.amount FROM help h JOIN family_member m ON m.id = h.member_id")?;
        let rows = stmt.query_map([], |r| {
            let of = match (r.get::<_, Option<Id>>(0)?, r.get::<_, Option<Id>>(1)?) {
                (Some(id), _) => HelpFor::Schedule(id),
                (_, Some(id)) => HelpFor::Wish(id),
                _ => HelpFor::Account(r.get(2)?),
            };
            Ok((of, Help { member_id: r.get(3)?, name: r.get(4)?, amount: r.get(5)? }))
        })?;
        let mut helps: HashMap<HelpFor, Help> = rows.collect::<Result<_>>()?;
        for (of, help) in &mut helps {
            if let HelpFor::Account(id) = of { help.amount = self.debt_help_left(*id, help.amount)?; }
        }
        helps.retain(|_, h| h.amount > 0);
        Ok(helps)
    }
    /// What is left of the help with a debt: money that reached the account without coming from another of yours was theirs,
    /// and a debt paid off ends it, so the next purchase is all yours.
    // ponytail: a refund to the card also counts as theirs; say who paid each deposit if that ever matters.
    fn debt_help_left(&self, account: Id, agreed: i64) -> Result<i64> {
        let since: i64 = self.conn.query_row("SELECT since_entry FROM help WHERE account_id = ?1", [account], |r| r.get(0))?;
        let mut balance: i64 = self.conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM entry WHERE account_id = ?1 AND id <= ?2", [account, since], |r| r.get(0))?;
        let mut stmt = self.conn.prepare_cached("SELECT amount, EXISTS(SELECT 1 FROM transfer WHERE in_id = entry.id) FROM entry WHERE account_id = ?1 AND id > ?2 ORDER BY id")?;
        let mut left = agreed;
        for row in stmt.query_map([account, since], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, bool>(1)?)))? {
            let (amount, own) = row?;
            balance += amount;
            if amount > 0 && !own { left -= amount; }
            left = left.min(-balance).max(0);
        }
        Ok(left)
    }
    /// Help with what is already finished does not hold the member.
    pub(crate) fn drop_finished_help(&self, member: Id) -> Result<()> {
        self.conn.execute("DELETE FROM help WHERE member_id = ?1 AND (schedule_id IN (SELECT id FROM schedule WHERE completed = 1) OR wish_id IN (SELECT id FROM wish WHERE archived = 1))", [member])?;
        for of in self.account_helps(member)? { if !self.helps()?.contains_key(&of) { self.put_help(of, None)?; } }
        Ok(())
    }
    fn account_helps(&self, member: Id) -> Result<Vec<HelpFor>> {
        let mut stmt = self.conn.prepare("SELECT account_id FROM help WHERE member_id = ?1 AND account_id IS NOT NULL")?;
        let rows = stmt.query_map([member], |r| Ok(HelpFor::Account(r.get(0)?)))?;
        rows.collect()
    }
    pub(crate) fn put_help(&self, of: HelpFor, help: Option<(Id, i64)>) -> Result<()> {
        let (column, id) = of.key();
        self.conn.execute(&format!("DELETE FROM help WHERE {column} = ?1"), [id])?;
        if let Some((member, amount)) = help {
            self.conn.execute(&format!("INSERT INTO help({column}, member_id, amount, since_entry) VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(id), 0) FROM entry))"), params![id, member, amount])?;
        }
        Ok(())
    }
}
