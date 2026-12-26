//! Plain data types. Money is always integer cents; dates are calendar days;
//! months are `yyyymm` integers (e.g. 202611).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub type Cents = i64;
pub type Id = i64;
/// `yyyy * 100 + mm`.
pub type MonthKey = i32;

/// Where something was bought; the app draws each one with its own icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Shop {
    Amazon,
    MercadoLibre,
    /// Any other online shop.
    Online,
    /// Bought in person.
    Physical,
}
impl Shop {
    pub const NAMES: [&'static str; 4] = ["amazon", "mercadolibre", "online", "physical"];
    pub fn as_str(self) -> &'static str { Self::NAMES[self as usize] }
    pub fn parse(text: &str) -> Option<Self> { [Self::Amazon, Self::MercadoLibre, Self::Online, Self::Physical].into_iter().find(|s| s.as_str() == text) }
    pub fn label(self) -> &'static str { ["Amazon", "Mercado Libre", "Tienda en línea", "Tienda física"][self as usize] }
    /// The shop a merchant's name gives away, also as banks write it ("AMZN Mktp MX", "MERCADOLIBRE*2 PROD").
    /// Whole words only: "Amazonas Café" is not Amazon, and Mercado Pago ("Merpago*…") pays in any shop.
    pub fn of_merchant(name: &str) -> Option<Self> {
        let name = name.to_lowercase();
        let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        if words.iter().any(|w| ["amazon", "amzn"].contains(w)) { Some(Self::Amazon) }
        else if words.contains(&"mercadolibre") || words.windows(2).any(|w| w == ["mercado", "libre"]) { Some(Self::MercadoLibre) }
        else { None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeekendMode {
    Before,
    #[default]
    After,
}

/// Same field names and raw values as the Swift `Recurrence` JSON, so stored
/// rules round-trip between both apps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recurrence {
    pub start: NaiveDate,
    pub frequency: Frequency,
    /// Values below 1 behave as 1.
    pub interval: u32,
    #[serde(default)]
    pub skip_weekend: bool,
    #[serde(default)]
    pub weekend_mode: WeekendMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: Id,
    pub name: String,
    pub off_budget: bool,
    pub closed: bool,
    pub sort_order: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryGroup {
    pub id: Id,
    pub name: String,
    pub is_income: bool,
    pub sort_order: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: Id,
    pub name: String,
    pub hidden: bool,
    pub sort_order: f64,
    pub group_id: Option<Id>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payee {
    pub id: Id,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: Id,
    pub date: NaiveDate,
    /// Signed: negative = outflow.
    pub amount: Cents,
    pub notes: String,
    pub cleared: bool,
    pub account_id: Option<Id>,
    pub category_id: Option<Id>,
    pub payee_id: Option<Id>,
    pub schedule_id: Option<Id>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub id: Id,
    pub name: String,
    pub amount: Cents,
    pub auto_post: bool,
    pub completed: bool,
    /// `None` means "first occurrence of the recurrence".
    pub next_date: Option<NaiveDate>,
    pub recurrence: Option<Recurrence>,
    pub account_id: Option<Id>,
    pub category_id: Option<Id>,
    pub payee_id: Option<Id>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetAmount {
    pub id: Id,
    pub month: MonthKey,
    pub amount: Cents,
    pub carryover: bool,
    pub category_id: Option<Id>,
}
