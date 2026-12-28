use super::{records, Store};
use crate::models::{Cents, Id};
use chrono::NaiveDate;
use rusqlite::{params, OptionalExtension, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyMember {
    pub id: Id,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyCard {
    pub id: Id,
    pub member_id: Id,
    pub alias: String,
    pub last_four: Option<String>,
    /// Their cash rather than a card; it never has digits.
    pub cash: bool,
}

/// The part of an expense that belongs to someone other than whoever paid it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyShare {
    /// `None` is you.
    pub member_id: Option<Id>,
    pub amount: Cents,
}

/// Date, category name, payer and amount.
type CoveredPart = (NaiveDate, Option<String>, String, Cents);

#[derive(Clone, Copy)]
pub(crate) enum ShareOf { Charge(Id), Subscription(Id) }

impl ShareOf {
    fn key(self) -> (&'static str, Id) {
        match self { Self::Charge(id) => ("charge_id", id), Self::Subscription(id) => ("schedule_id", id) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyCharge {
    pub id: Id,
    pub member_id: Id,
    pub entry_id: Option<Id>,
    pub date: NaiveDate,
    pub amount: Cents,
    pub name: String,
    /// What was bought, when your own account paid.
    pub product: String,
    pub payment_label: String,
    /// When the family member paid this back.
    pub reimbursed_date: Option<NaiveDate>,
    /// Category of your part, when a family member paid.
    pub category_id: Option<Id>,
    /// What is not listed here belongs to the payer.
    pub shares: Vec<FamilyShare>,
}

// A personal expense projects current values from its movement rather than duplicating the amount.
const CHARGES: &str =
    "SELECT f.id, f.member_id, f.entry_id, COALESCE(e.date, f.external_date),
            COALESCE(-e.amount, f.external_amount), COALESCE(p.name, f.external_name, NULLIF(e.notes, ''), 'Gasto'),
            COALESCE(a.name, c.alias, 'Sin cuenta'), f.reimbursed_date, f.category_id, COALESCE(q.product, '')
     FROM family_charge f LEFT JOIN entry e ON e.id = f.entry_id LEFT JOIN entry_purchase q ON q.entry_id = e.id
     LEFT JOIN account a ON a.id = e.account_id LEFT JOIN payee p ON p.id = e.payee_id
     LEFT JOIN family_card c ON c.id = f.card_id";

fn charge_row(r: &rusqlite::Row<'_>) -> Result<FamilyCharge> {
    Ok(FamilyCharge {
        id: r.get(0)?, member_id: r.get(1)?, entry_id: r.get(2)?,
        date: records::date(r, 3)?.ok_or(rusqlite::Error::InvalidQuery)?, amount: r.get(4)?, name: r.get(5)?, payment_label: r.get(6)?,
        reimbursed_date: records::date(r, 7)?, category_id: r.get(8)?, product: r.get(9)?, shares: Vec::new(),
    })
}

impl Store {
    pub fn family_charges(&self, member_id: Id) -> Result<Vec<FamilyCharge>> {
        let mut stmt = self.conn.prepare(&format!(
            "{CHARGES} WHERE f.member_id = ?1 AND (e.id IS NULL OR e.amount < 0) ORDER BY 4 DESC, f.id DESC"
        ))?;
        let mut charges = stmt.query_map([member_id], charge_row)?.collect::<Result<Vec<_>>>()?;
        for charge in &mut charges { charge.shares = self.family_shares(ShareOf::Charge(charge.id))?; }
        Ok(charges)
    }

    pub(crate) fn family_shares(&self, of: ShareOf) -> Result<Vec<FamilyShare>> {
        let (column, id) = of.key();
        let mut stmt = self.conn.prepare_cached(&format!("SELECT member_id, amount FROM family_share WHERE {column} = ?1 ORDER BY id"))?;
        let rows = stmt.query_map([id], |r| Ok(FamilyShare { member_id: r.get(0)?, amount: r.get(1)? }))?;
        rows.collect()
    }

    pub(crate) fn put_family_shares(&self, of: ShareOf, shares: &[FamilyShare]) -> Result<()> {
        let (column, id) = of.key();
        self.conn.execute(&format!("DELETE FROM family_share WHERE {column} = ?1"), [id])?;
        for share in shares {
            self.conn.execute(&format!("INSERT INTO family_share({column}, member_id, amount) VALUES (?1, ?2, ?3)"), params![id, share.member_id, share.amount])?;
        }
        Ok(())
    }

    pub(crate) fn put_charge_category(&self, id: Id, category_id: Option<Id>) -> Result<()> {
        self.conn.execute("UPDATE family_charge SET category_id = ?2 WHERE id = ?1", params![id, category_id])?;
        Ok(())
    }

    /// `None` when it does not exist.
    pub(crate) fn is_expense_category(&self, id: Id) -> Result<Option<bool>> {
        self.conn.query_row(
            "SELECT NOT COALESCE(g.is_income, 0) FROM category c LEFT JOIN category_group g ON g.id = c.group_id WHERE c.id = ?1",
            [id], |r| r.get(0),
        ).optional()
    }

    /// Your part of every expense a family member paid.
    pub(crate) fn covered_for_you(&self) -> Result<Vec<CoveredPart>> {
        let mut stmt = self.conn.prepare(
            "SELECT f.external_date, c.name, m.name, s.amount FROM family_share s JOIN family_charge f ON f.id = s.charge_id
             JOIN family_member m ON m.id = f.member_id
             LEFT JOIN category c ON c.id = f.category_id WHERE s.member_id IS NULL",
        )?;
        let rows = stmt.query_map([], |r| Ok((records::date(r, 0)?.ok_or(rusqlite::Error::InvalidQuery)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        rows.collect()
    }

    /// Your part of each subscription a family member pays.
    pub(crate) fn covered_subscriptions(&self) -> Result<HashMap<Id, Cents>> {
        let mut stmt = self.conn.prepare("SELECT schedule_id, amount FROM family_share WHERE schedule_id IS NOT NULL AND member_id IS NULL")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub(crate) fn family_charge(&self, id: Id) -> Result<Option<FamilyCharge>> {
        self.conn.query_row(&format!("{CHARGES} WHERE f.id = ?1"), [id], charge_row).optional()?
            .map(|charge| Ok(FamilyCharge { shares: self.family_shares(ShareOf::Charge(id))?, ..charge })).transpose()
    }

    pub(crate) fn attach_family_charge(&self, member_id: Id, entry_id: Id) -> Result<Id> {
        self.conn.query_row(
            "INSERT INTO family_charge(member_id, entry_id) VALUES (?1, ?2) RETURNING id",
            params![member_id, entry_id],
            |r| r.get(0),
        )
    }

    pub(crate) fn insert_external_charge(
        &self, member_id: Id, card_id: Id, date: NaiveDate, name: &str, amount: Cents,
    ) -> Result<Option<Id>> {
        self.conn.query_row(
            "INSERT INTO family_charge(member_id, card_id, external_date, external_name, external_amount)
             SELECT member_id, id, ?3, ?4, ?5 FROM family_card WHERE member_id = ?1 AND id = ?2 RETURNING id",
            params![member_id, card_id, date.to_string(), name, amount],
            |r| r.get(0),
        ).optional()
    }

    pub(crate) fn link_family_schedule(&self, schedule_id: Id, member_id: Id, card_id: Option<Id>) -> Result<()> {
        self.conn.execute(
            "INSERT INTO family_schedule(schedule_id, member_id, card_id) VALUES (?1, ?2, ?3)",
            params![schedule_id, member_id, card_id],
        )?;
        Ok(())
    }

    pub(crate) fn family_schedule(&self, schedule_id: Id) -> Result<Option<(Id, Option<Id>)>> {
        self.conn.query_row(
            "SELECT member_id, card_id FROM family_schedule WHERE schedule_id = ?1",
            [schedule_id], |r| Ok((r.get(0)?, r.get(1)?)),
        ).optional()
    }

    pub(crate) fn update_family_schedule_card(&self, schedule_id: Id, member_id: Id, card_id: Option<Id>) -> Result<()> {
        self.conn.execute(
            "UPDATE family_schedule SET card_id = ?3 WHERE schedule_id = ?1 AND member_id = ?2",
            params![schedule_id, member_id, card_id],
        )?;
        Ok(())
    }

    pub(crate) fn family_schedule_ids(&self, external_only: bool) -> Result<HashSet<Id>> {
        let mut stmt = self.conn.prepare(
            "SELECT schedule_id FROM family_schedule WHERE NOT ?1 OR card_id IS NOT NULL",
        )?;
        let rows = stmt.query_map([external_only], |r| r.get(0))?;
        rows.collect()
    }

    pub(crate) fn personal_family_schedule_members(&self) -> Result<HashMap<Id, Id>> {
        let mut stmt = self.conn.prepare("SELECT schedule_id, member_id FROM family_schedule WHERE card_id IS NULL")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub(crate) fn family_schedule_labels(&self, member_id: Id) -> Result<Vec<(Id, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT f.schedule_id, COALESCE(a.name, c.alias, 'Sin cuenta') FROM family_schedule f
             JOIN schedule s ON s.id = f.schedule_id LEFT JOIN account a ON a.id = s.account_id
             LEFT JOIN family_card c ON c.id = f.card_id WHERE f.member_id = ?1 ORDER BY f.schedule_id",
        )?;
        let rows = stmt.query_map([member_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect()
    }

    pub fn family_members(&self) -> Result<Vec<FamilyMember>> {
        let mut stmt = self.conn.prepare("SELECT id, name FROM family_member ORDER BY id")?;
        let rows = stmt.query_map([], |r| Ok(FamilyMember { id: r.get(0)?, name: r.get(1)? }))?;
        rows.collect()
    }

    pub fn add_family_member(&self, name: &str) -> Result<FamilyMember> {
        let name = name.trim();
        self.conn.query_row(
            "INSERT INTO family_member(name) VALUES (?1) RETURNING id, name",
            [name],
            |r| Ok(FamilyMember { id: r.get(0)?, name: r.get(1)? }),
        )
    }

    pub(crate) fn rename_family_member(&self, id: Id, name: &str) -> Result<bool> {
        Ok(self.conn.execute("UPDATE family_member SET name = ?2 WHERE id = ?1", params![id, name])? > 0)
    }

    pub(crate) fn delete_family_member(&self, id: Id) -> Result<bool> {
        Ok(self.conn.execute("DELETE FROM family_member WHERE id = ?1", [id])? > 0)
    }

    pub(crate) fn update_external_charge(&self, id: Id, date: NaiveDate, name: &str, amount: Cents) -> Result<()> {
        self.conn.execute("UPDATE family_charge SET external_date = ?2, external_name = ?3, external_amount = ?4 WHERE id = ?1", params![id, date.to_string(), name, amount])?;
        Ok(())
    }

    pub(crate) fn delete_family_charge_row(&self, id: Id) -> Result<()> {
        self.conn.execute("DELETE FROM family_charge WHERE id = ?1", [id])?;
        Ok(())
    }

    /// The movement of a family expense that was already paid back.
    pub(crate) fn is_settled_expense(&self, entry_id: Id) -> Result<bool> {
        self.conn.query_row("SELECT EXISTS(SELECT 1 FROM family_charge WHERE entry_id = ?1 AND reimbursed_date IS NOT NULL)", [entry_id], |r| r.get(0))
    }

    /// The movement that paid a family expense back.
    pub(crate) fn is_payback(&self, entry_id: Id) -> Result<bool> {
        self.conn.query_row("SELECT EXISTS(SELECT 1 FROM family_charge WHERE reimbursed_entry = ?1)", [entry_id], |r| r.get(0))
    }

    /// The movement that brought the money back, when one was recorded.
    pub(crate) fn reimbursement_entry(&self, charge_id: Id) -> Result<Option<Id>> {
        self.conn.query_row("SELECT reimbursed_entry FROM family_charge WHERE id = ?1", [charge_id], |r| r.get(0))
    }

    pub(crate) fn put_reimbursement(&self, charge_id: Id, date: Option<NaiveDate>, entry_id: Option<Id>) -> Result<()> {
        // Two statements: clearing the entry fires a trigger that would also clear a date set together with it.
        self.conn.execute("UPDATE family_charge SET reimbursed_entry = ?2 WHERE id = ?1", params![charge_id, entry_id])?;
        self.conn.execute("UPDATE family_charge SET reimbursed_date = ?2 WHERE id = ?1", params![charge_id, date.map(|d| d.to_string())])?;
        Ok(())
    }

    pub fn family_cards(&self, member_id: Id) -> Result<Vec<FamilyCard>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, member_id, alias, last_four, is_cash FROM family_card WHERE member_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map([member_id], |r| {
            Ok(FamilyCard { id: r.get(0)?, member_id: r.get(1)?, alias: r.get(2)?, last_four: r.get(3)?, cash: r.get(4)? })
        })?;
        rows.collect()
    }

    pub fn add_family_card(&self, member_id: Id, alias: &str) -> Result<FamilyCard> {
        self.add_family_card_with_last_four(member_id, alias, None)
    }

    pub fn add_family_card_with_last_four(&self, member_id: Id, alias: &str, last_four: Option<&str>) -> Result<FamilyCard> {
        let alias = alias.trim();
        self.conn.query_row(
            "INSERT INTO family_card(member_id, alias, last_four) VALUES (?1, ?2, ?3) RETURNING id, member_id, alias, last_four, is_cash",
            params![member_id, alias, last_four],
            |r| Ok(FamilyCard { id: r.get(0)?, member_id: r.get(1)?, alias: r.get(2)?, last_four: r.get(3)?, cash: r.get(4)? }),
        )
    }

    pub(crate) fn add_family_cash(&self, member_id: Id, alias: &str) -> Result<FamilyCard> {
        self.conn.query_row(
            "INSERT INTO family_card(member_id, alias, is_cash) VALUES (?1, ?2, 1) RETURNING id, member_id, alias, last_four, is_cash",
            params![member_id, alias],
            |r| Ok(FamilyCard { id: r.get(0)?, member_id: r.get(1)?, alias: r.get(2)?, last_four: r.get(3)?, cash: r.get(4)? }),
        )
    }

    /// The foreign keys refuse to drop a card that still has charges or subscriptions.
    pub(crate) fn delete_family_card(&self, member_id: Id, id: Id) -> Result<bool> {
        Ok(self.conn.execute("DELETE FROM family_card WHERE member_id = ?1 AND id = ?2", params![member_id, id])? > 0)
    }

    pub(crate) fn update_family_card(
        &self, member_id: Id, id: Id, alias: &str, last_four: Option<&str>,
    ) -> Result<Option<FamilyCard>> {
        self.conn.query_row(
            "UPDATE family_card SET alias = ?3, last_four = ?4 WHERE member_id = ?1 AND id = ?2
             RETURNING id, member_id, alias, last_four, is_cash",
            params![member_id, id, alias.trim(), last_four],
            |r| Ok(FamilyCard { id: r.get(0)?, member_id: r.get(1)?, alias: r.get(2)?, last_four: r.get(3)?, cash: r.get(4)? }),
        ).optional()
    }
}
