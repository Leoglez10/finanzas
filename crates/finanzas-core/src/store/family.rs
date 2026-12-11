use super::Store;
use crate::models::Id;
use rusqlite::{params, Result};
use serde::{Deserialize, Serialize};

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
}

impl Store {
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

    pub fn family_cards(&self, member_id: Id) -> Result<Vec<FamilyCard>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, member_id, alias FROM family_card WHERE member_id = ?1 ORDER BY id",
        )?;
        let rows = stmt.query_map([member_id], |r| {
            Ok(FamilyCard { id: r.get(0)?, member_id: r.get(1)?, alias: r.get(2)? })
        })?;
        rows.collect()
    }

    pub fn add_family_card(&self, member_id: Id, alias: &str) -> Result<FamilyCard> {
        let alias = alias.trim();
        self.conn.query_row(
            "INSERT INTO family_card(member_id, alias) VALUES (?1, ?2) RETURNING id, member_id, alias",
            params![member_id, alias],
            |r| Ok(FamilyCard { id: r.get(0)?, member_id: r.get(1)?, alias: r.get(2)? }),
        )
    }
}
