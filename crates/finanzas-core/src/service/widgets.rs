//! Widgets made by the user or by their agent. A widget is data, never code: what to read, how to group it and which of
//! the app's components draws it. Every source ends in the same `WidgetData`, so any component can draw any of them.

use super::{insights::{all_entries, daily_worth, first_of, is_opening, last_of}, Result, ServiceError};
use crate::{store::{normalize, EntryRow, Store}, Cents, Id, Shop};
use chrono::{Datelike, Days, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use std::{cell::OnceCell, collections::{BTreeMap, HashMap, HashSet}};

pub const MAX_WIDGETS: usize = 60;
const MAX_POINTS: usize = 400;

/// A choice with its names as the app, the agents and the database write them.
macro_rules! choice {
    ($(#[$doc:meta])* $name:ident { $($(#[$attr:meta])* $variant:ident = $text:literal),+ $(,)? }) => {
        $(#[$doc])* #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name { $($(#[$attr])* #[serde(rename = $text)] $variant),+ }
        impl $name { pub const NAMES: &'static [&'static str] = &[$($text),+]; }
    };
}
choice!(/// Where the numbers come from.
    WidgetSource { #[default] Movements = "movements", Budget = "budget", Accounts = "accounts", NetWorth = "netWorth", Upcoming = "upcoming", Subscriptions = "subscriptions", Wishes = "wishes", Debts = "debts", Family = "family", Note = "note" });
choice!(WidgetComponent { #[default] Figure = "figure", List = "list", Table = "table", Bars = "bars", Columns = "columns", Line = "line", Donut = "donut", Progress = "progress", Text = "text" });
choice!(/// `screen` follows the months chosen on Resumen.
    WidgetPeriod { #[default] Screen = "screen", ThisWeek = "thisWeek", ThisMonth = "thisMonth", LastMonth = "lastMonth", Last3Months = "last3Months", Last6Months = "last6Months", Last12Months = "last12Months", ThisYear = "thisYear", Last7Days = "last7Days", Last30Days = "last30Days", Last90Days = "last90Days", All = "all", Custom = "custom" });
choice!(WidgetKind { #[default] Expenses = "expenses", Income = "income", Net = "net" });
choice!(WidgetGroup { #[default] None = "none", Category = "category", Payee = "payee", Account = "account", Shop = "shop", Day = "day", Week = "week", Month = "month", Year = "year", Weekday = "weekday" });
choice!(WidgetMeasure { #[default] Sum = "sum", Count = "count", Average = "average", PerDay = "perDay", PerMonth = "perMonth" });
choice!(WidgetSort { #[default] Auto = "auto", Most = "most", Least = "least", Name = "name", Newest = "newest", Oldest = "oldest" });
choice!(WidgetGoalKind { #[default] Limit = "limit", Target = "target" });
choice!(WidgetColor { #[default] Auto = "auto", Brand = "brand", Green = "green", Red = "red", Amber = "amber", Violet = "violet", Blue = "blue", Pink = "pink", Cyan = "cyan", Gray = "gray" });
choice!(WidgetBackground { #[default] Plain = "plain", Soft = "soft", Solid = "solid" });
choice!(/// Where a click on the widget goes; `auto` is the screen of its source.
    WidgetLink { #[default] Auto = "auto", Nowhere = "none", Movements = "movimientos", Budget = "presupuesto", Upcoming = "proximos", Subscriptions = "suscripciones", Calendar = "calendario", Wishes = "deseos", Debts = "deudas", Reports = "reportes", Cards = "tarjetas", Pockets = "apartados", Family = "familia" });

/// Icons of the app a widget may carry (`#i-…` in the page).
pub const WIDGET_ICONS: [&str; 45] = ["home", "users", "list", "pie", "cal", "plane", "star", "shield", "gift", "card", "bank", "clock", "repeat", "bell", "archive", "moon", "cash", "piggy", "house", "car", "wallet", "alert", "chart", "bolt", "store", "basket", "bag", "package", "coffee", "fork", "fuel", "bus", "pill", "gym", "scissors", "shirt", "laptop", "gamepad", "ticket", "tv", "wifi", "book", "paw", "briefcase", "handshake"];

fn yes() -> bool { true }
fn month_ahead() -> u32 { 30 }

/// Everything but the title has a default, so a definition says only what it changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidgetSpec {
    pub title: String,
    #[serde(default)] pub source: WidgetSource,
    #[serde(default)] pub component: WidgetComponent,
    // What to read.
    #[serde(default)] pub period: WidgetPeriod,
    #[serde(default)] pub start: Option<NaiveDate>,
    #[serde(default)] pub end: Option<NaiveDate>,
    /// How far ahead `upcoming` looks.
    #[serde(default = "month_ahead")] pub days: u32,
    #[serde(default)] pub kind: WidgetKind,
    #[serde(default)] pub categories: Vec<Id>,
    #[serde(default)] pub accounts: Vec<Id>,
    #[serde(default)] pub text: String,
    #[serde(default)] pub shop: Option<Shop>,
    #[serde(default)] pub min: Option<Cents>,
    #[serde(default)] pub max: Option<Cents>,
    #[serde(default)] pub include_off_budget: bool,
    // How to add it up.
    #[serde(default)] pub group: WidgetGroup,
    #[serde(default)] pub measure: WidgetMeasure,
    #[serde(default)] pub sort: WidgetSort,
    /// Rows drawn; without it each component decides.
    #[serde(default)] pub limit: Option<u32>,
    #[serde(default)] pub compare: bool,
    #[serde(default)] pub goal: Option<Cents>,
    #[serde(default)] pub goal_kind: WidgetGoalKind,
    // How it looks.
    #[serde(default)] pub note: String,
    #[serde(default)] pub icon: Option<String>,
    #[serde(default)] pub color: WidgetColor,
    #[serde(default)] pub background: WidgetBackground,
    #[serde(default = "yes")] pub show_title: bool,
    #[serde(default = "yes")] pub show_total: bool,
    #[serde(default = "yes")] pub show_icons: bool,
    #[serde(default)] pub show_share: bool,
    #[serde(default = "yes")] pub decimals: bool,
    #[serde(default)] pub dense: bool,
    #[serde(default)] pub link: WidgetLink,
    /// Size it starts with, in cells of the 6-column grid.
    #[serde(default)] pub width: Option<u32>,
    #[serde(default)] pub height: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetRow {
    /// Id, date (first day of a week, month or year) or weekday (1 is Monday) the row stands for.
    pub key: String,
    pub label: String,
    pub value: Cents,
    /// What `value` is measured against: assigned, price or credit limit.
    pub target: Option<Cents>,
    pub count: u32,
    pub date: Option<NaiveDate>,
    pub detail: Option<String>,
    pub category_id: Option<Id>, pub account_id: Option<Id>, pub entry_id: Option<Id>, pub shop: Option<Shop>,
}
/// Amounts are cents, except with `count`, where `value`, `previous`, `goal` and the grouped rows are numbers of movements.
/// Ungrouped rows are the movements themselves, always in cents.
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetData {
    pub value: Cents,
    pub previous: Option<Cents>,
    pub goal: Option<Cents>,
    pub start: Option<NaiveDate>, pub end: Option<NaiveDate>,
    pub rows: Vec<WidgetRow>,
    /// Before `limit`.
    pub total_rows: usize,
    /// Movements that match but are in accounts outside the budget.
    pub left_out: usize,
}
#[derive(Debug, Serialize)]
pub struct WidgetView { pub id: Id, pub spec: WidgetSpec, pub data: Option<WidgetData>, pub error: Option<String> }
#[derive(Debug, Serialize)]
pub struct Dashboard { pub layout: Option<String>, pub widgets: Vec<WidgetView> }

impl WidgetGroup {
    fn by_date(self) -> bool { matches!(self, Self::Day | Self::Week | Self::Month | Self::Year) }
}

/// Refuses what could not be drawn, saying what to change.
fn checked(store: &Store, mut spec: WidgetSpec) -> Result<WidgetSpec> {
    use {WidgetComponent as C, WidgetSource as S};
    let no = |message| Err(ServiceError::Invalid(message));
    spec.title = spec.title.trim().into();
    spec.text = spec.text.trim().into();
    spec.note = spec.note.trim().into();
    if spec.title.is_empty() || spec.title.chars().count() > 60 { return no("Ponle un título de hasta 60 letras"); }
    if spec.note.chars().count() > 1000 { return no("La nota puede tener hasta 1000 letras"); }
    if spec.text.chars().count() > 200 { return no("El texto a buscar puede tener hasta 200 letras"); }
    if (spec.source == S::Note) != (spec.component == C::Text) { return no("El texto libre solo se usa con la fuente nota, y la nota solo con texto"); }
    if spec.source == S::Note && spec.note.is_empty() { return no("Escribe el texto de la nota"); }
    if spec.limit.is_some_and(|n| !(1..=50).contains(&n)) { return no("Muestra entre 1 y 50 renglones"); }
    if !(1..=365).contains(&spec.days) { return no("Mira entre 1 y 365 días adelante"); }
    if spec.goal.is_some_and(|g| g <= 0) { return no("La meta debe ser mayor a cero"); }
    if spec.width.is_some_and(|n| !(1..=6).contains(&n)) || spec.height.is_some_and(|n| !(1..=6).contains(&n)) { return no("El tamaño va de 1 a 6 columnas y filas"); }
    if let (Some(min), Some(max)) = (spec.min, spec.max) { if min > max { return no("El monto mínimo es mayor que el máximo"); } }
    if spec.icon.as_deref().is_some_and(|i| !WIDGET_ICONS.contains(&i)) { return no("Ese icono no está en la app"); }
    if spec.period == WidgetPeriod::Custom {
        match (spec.start, spec.end) { (Some(a), Some(b)) if a <= b => {}, _ => return no("Elige desde y hasta qué día, en orden") }
        // Every day in between is worked out, so the range has to be a sensible one.
        if [spec.start, spec.end].iter().flatten().any(|d| !(1900..=2100).contains(&d.year())) { return no("Elige días entre 1900 y 2100"); }
    }
    let dated = spec.group.by_date();
    let groups = match spec.source { S::Movements => true, S::NetWorth => matches!(spec.group, WidgetGroup::None | WidgetGroup::Day | WidgetGroup::Week | WidgetGroup::Month | WidgetGroup::Year), _ => spec.group == WidgetGroup::None };
    if !groups { return no("Esa fuente no se puede agrupar así"); }
    if spec.component == C::Line && !dated && spec.source != S::NetWorth { return no("Una línea necesita agrupar por día, semana, mes o año"); }
    if spec.component == C::Progress && spec.goal.is_none() && !matches!(spec.source, S::Budget | S::Wishes | S::Debts) { return no("El avance necesita una meta"); }
    if spec.measure != WidgetMeasure::Sum && spec.source != S::Movements { return no("Contar y promediar solo se puede con movimientos"); }
    for id in &spec.categories { if store.get_category(*id)?.is_none() { return no("Una de las categorías no existe"); } }
    // 0 stands for an account that was deleted (see `forget_account`).
    for id in spec.accounts.iter().filter(|id| **id != 0) { if store.get_account(*id)?.is_none() { return no("Una de las cuentas no existe"); } }
    Ok(spec)
}

fn parsed(text: &str) -> Option<WidgetSpec> { serde_json::from_str(text).ok() }
pub fn widgets(store: &Store) -> Result<Vec<(Id, WidgetSpec)>> {
    // One that cannot be read is left out instead of taking the whole screen down with it.
    Ok(store.widget_rows()?.into_iter().filter_map(|(id, text)| Some((id, parsed(&text)?))).collect())
}
pub fn widget(store: &Store, id: Id) -> Result<WidgetSpec> { widgets(store)?.into_iter().find(|(i, _)| *i == id).map(|(_, spec)| spec).ok_or(ServiceError::NotFound) }

/// Creates a widget (`id` None) or replaces the definition of one.
pub fn save_widget(store: &Store, id: Option<Id>, spec: WidgetSpec) -> Result<Id> {
    match id {
        Some(id) => { widget(store, id)?; }
        None if store.widget_rows()?.len() >= MAX_WIDGETS => return Err(ServiceError::Invalid("Ya tienes 60 widgets propios; borra alguno para agregar otro")),
        None => {}
    }
    restore_widget(store, id, spec)
}
/// Like `save_widget`, but puts back an id that was deleted.
pub fn restore_widget(store: &Store, id: Option<Id>, spec: WidgetSpec) -> Result<Id> {
    let text = serde_json::to_string(&checked(store, spec)?).expect("a widget is plain data");
    Ok(store.put_widget(id, &text)?)
}
/// Returns the definition, to undo.
pub fn delete_widget(store: &Store, id: Id) -> Result<WidgetSpec> {
    let spec = widget(store, id)?;
    store.remove_widget(id)?;
    Ok(spec)
}

/// Takes a deleted account out of the widgets that read it, since its id may go to a new one. A widget that read no other
/// keeps 0, which is no account: with an empty list it would show them all.
pub(super) fn forget_account(store: &Store, account: Id) -> Result<()> {
    for (id, mut spec) in widgets(store)?.into_iter().filter(|(_, spec)| spec.accounts.contains(&account)) {
        spec.accounts.retain(|a| *a != account);
        if spec.accounts.is_empty() { spec.accounts.push(0); }
        store.put_widget(Some(id), &serde_json::to_string(&spec).expect("a widget is plain data"))?;
    }
    Ok(())
}

/// `screen` is the first and last day of the months chosen on Resumen.
pub fn dashboard(store: &Store, today: NaiveDate, screen: (NaiveDate, NaiveDate)) -> Result<Dashboard> {
    let reader = Reader::new(store, today, screen);
    let widgets = widgets(store)?.into_iter().map(|(id, spec)| {
        let (data, error) = match reader.read(&spec) { Ok(data) => (Some(data), None), Err(e) => (None, Some(e.to_string())) };
        WidgetView { id, spec, data, error }
    }).collect();
    Ok(Dashboard { layout: store.dashboard_layout()?, widgets })
}
/// What a definition would show, without saving it.
pub fn preview_widget(store: &Store, spec: WidgetSpec, today: NaiveDate, screen: (NaiveDate, NaiveDate)) -> Result<WidgetData> {
    Reader::new(store, today, screen).read(&checked(store, spec)?)
}
/// The month of `today`, for whoever asks without looking at Resumen.
pub fn this_month(today: NaiveDate) -> (NaiveDate, NaiveDate) { (first_of(today), last_of(first_of(today))) }

struct Reader<'a> { store: &'a Store, today: NaiveDate, screen: (NaiveDate, NaiveDate), entries: OnceCell<Vec<EntryRow>> }

#[derive(Default)]
struct Bucket { row: WidgetRow, sum: Cents }

impl<'a> Reader<'a> {
    fn new(store: &'a Store, today: NaiveDate, screen: (NaiveDate, NaiveDate)) -> Self { Self { store, today, screen, entries: OnceCell::new() } }
    /// Every movement, newest first; read once however many widgets there are.
    fn entries(&self) -> Result<&[EntryRow]> {
        if self.entries.get().is_none() { let _ = self.entries.set(all_entries(self.store)?); }
        Ok(self.entries.get().expect("set above"))
    }

    fn read(&self, spec: &WidgetSpec) -> Result<WidgetData> {
        let mut data = match spec.source {
            WidgetSource::Movements => self.movements(spec)?,
            WidgetSource::NetWorth => self.net_worth(spec)?,
            WidgetSource::Note => WidgetData::default(),
            _ => self.snapshot(spec)?,
        };
        data.goal = spec.goal.or(data.goal);
        // The parts of one debt keep their order and are never cut.
        if spec.source == WidgetSource::Debts && data.rows.first().is_some_and(|r| r.key == "mine") { data.total_rows = data.rows.len(); return Ok(data); }
        sort(&mut data.rows, spec);
        data.total_rows = data.rows.len();
        let limit = spec.limit.map_or(MAX_POINTS, |n| n as usize);
        // Of a timeline the latest points matter, still in order.
        if spec.group.by_date() && spec.sort == WidgetSort::Auto { data.rows.drain(..data.rows.len().saturating_sub(limit)); } else { data.rows.truncate(limit); }
        Ok(data)
    }

    fn range(&self, spec: &WidgetSpec) -> Result<(NaiveDate, NaiveDate)> {
        use WidgetPeriod as P;
        let (today, month) = (self.today, first_of(self.today));
        let months = |n: u32| (month.checked_sub_months(Months::new(n - 1)).unwrap_or(month), last_of(month));
        let days = |n: u64| (today.checked_sub_days(Days::new(n - 1)).unwrap_or(today), today);
        Ok(match spec.period {
            P::Screen => self.screen,
            P::ThisWeek => { let monday = monday(today); (monday, monday.checked_add_days(Days::new(6)).unwrap_or(today)) }
            P::ThisMonth => months(1),
            P::LastMonth => { let last = month.pred_opt().unwrap_or(month); (first_of(last), last) }
            P::Last3Months => months(3), P::Last6Months => months(6), P::Last12Months => months(12),
            P::ThisYear => (first_of(today.with_ordinal(1).unwrap_or(today)), NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap_or(today)),
            P::Last7Days => days(7), P::Last30Days => days(30), P::Last90Days => days(90),
            P::All => (self.entries()?.last().map_or(today, |r| r.date.min(today)), today),
            P::Custom => (spec.start.unwrap_or(today), spec.end.unwrap_or(today)),
        })
    }

    fn movements(&self, spec: &WidgetSpec) -> Result<WidgetData> {
        let (start, end) = self.range(spec)?;
        let off_budget: HashSet<Id> = self.store.list_accounts()?.into_iter().filter(|a| a.off_budget).map(|a| a.id).collect();
        let income_groups: HashSet<Id> = self.store.list_category_groups()?.into_iter().filter(|g| g.is_income).map(|g| g.id).collect();
        let income: HashSet<Id> = self.store.list_categories()?.into_iter().filter(|c| c.group_id.is_some_and(|g| income_groups.contains(&g))).map(|c| c.id).collect();
        let needle = normalize(&spec.text);
        // The amount as this widget counts it, or None when it does not. A refund lowers its category's spending;
        // money in without a category may be a loan, so it is not income, while money out without one is spent (as in Reportes).
        let counted = |r: &EntryRow| -> Option<Cents> {
            let earned = r.category_id.is_some_and(|c| income.contains(&c));
            let spent = !earned && (r.category_id.is_some() || r.amount < 0);
            match spec.kind {
                WidgetKind::Expenses => spent.then_some(-r.amount),
                WidgetKind::Income => earned.then_some(r.amount),
                WidgetKind::Net => (earned || spent).then_some(r.amount),
            }
        };
        let outside = |r: &EntryRow| r.account_id.is_none_or(|a| off_budget.contains(&a)) && !spec.include_off_budget && spec.accounts.is_empty();
        // A transfer moves your own money; it only counts when it leaves the budget with a category, like a loan payment.
        let own_transfer = |r: &EntryRow| r.transfer_account_id.is_some_and(|other| spec.include_off_budget || r.category_id.is_none() || !off_budget.contains(&other));
        let matches = |r: &&EntryRow| !is_opening(r) && !own_transfer(r)
            && (spec.accounts.is_empty() || r.account_id.is_some_and(|a| spec.accounts.contains(&a)))
            && (spec.categories.is_empty() || r.category_id.is_some_and(|c| spec.categories.contains(&c)))
            && spec.shop.is_none_or(|s| r.shown_shop == Some(s))
            && spec.min.is_none_or(|m| r.amount.abs() >= m) && spec.max.is_none_or(|m| r.amount.abs() <= m)
            && (needle.is_empty() || [r.payee_name.as_deref().unwrap_or(""), &r.product, &r.notes, r.category_name.as_deref().unwrap_or("")].iter().any(|t| normalize(t).contains(&needle)));
        let entries = self.entries()?;
        let inside = |from: NaiveDate, to: NaiveDate| entries.iter().filter(move |r| r.date >= from && r.date <= to).filter(matches).filter_map(|r| counted(r).map(|cents| (r, cents)));

        let measured = |sum: Cents, count: u32, from: NaiveDate, to: NaiveDate| {
            // Days that have not come yet do not lower the average.
            let to = to.min(self.today).max(from);
            let over = match spec.measure {
                WidgetMeasure::Sum => 1,
                WidgetMeasure::Count => return i64::from(count),
                WidgetMeasure::Average => i64::from(count.max(1)),
                WidgetMeasure::PerDay => (to - from).num_days() + 1,
                WidgetMeasure::PerMonth => i64::from((to.year() - from.year()) * 12 + to.month() as i32 - from.month() as i32 + 1),
            };
            (sum as f64 / over as f64).round() as i64
        };
        let total = |from, to| { let (sum, count) = inside(from, to).filter(|(r, _)| !outside(r)).fold((0, 0), |(s, n), (_, cents)| (s + cents, n + 1)); measured(sum, count, from, to) };

        let mut data = WidgetData { value: total(start, end), start: Some(start), end: Some(end), left_out: inside(start, end).filter(|(r, _)| outside(r)).count(), ..Default::default() };
        if spec.compare && spec.period != WidgetPeriod::All { let (from, to) = before(start, end); data.previous = Some(total(from, to)); }

        if spec.group == WidgetGroup::None {
            data.rows = inside(start, end).filter(|(r, _)| !outside(r)).map(|(r, _)| WidgetRow {
                key: r.id.to_string(), label: r.payee_name.clone().unwrap_or_else(|| "Sin comercio".into()), value: r.amount, count: 1, date: Some(r.date), detail: r.category_name.clone(),
                category_id: r.category_id, account_id: r.account_id, entry_id: Some(r.id), shop: r.shown_shop, ..Default::default()
            }).collect();
            return Ok(data);
        }
        let mut buckets: BTreeMap<String, Bucket> = BTreeMap::new();
        if spec.group.by_date() {
            // Quiet days and months are part of a timeline. It ends today, or at the last movement written down ahead.
            let ahead = inside(start, end).filter(|(r, _)| !outside(r)).map(|(r, _)| r.date).max();
            let mut points = Vec::new();
            let (mut date, last) = (bucket_of(spec.group, start), end.min(self.today.max(start)).max(ahead.unwrap_or(start)));
            while date <= last { points.push(date); let Some(next) = after(spec.group, date) else { break }; date = next; }
            // ponytail: the latest 400 points; a longer range reads better by week or month.
            for date in points.into_iter().rev().take(MAX_POINTS) { buckets.insert(date.to_string(), Bucket { row: WidgetRow { key: date.to_string(), label: date.to_string(), date: Some(date), ..Default::default() }, sum: 0 }); }
        }
        for (r, cents) in inside(start, end).filter(|(r, _)| !outside(r)) {
            let named = |id: Option<Id>, name: &Option<String>, none: &str| (id.map_or("0".into(), |id| id.to_string()), name.clone().unwrap_or_else(|| none.into()));
            let (key, label) = match spec.group {
                WidgetGroup::Category => named(r.category_id, &r.category_name, "Sin categoría"),
                WidgetGroup::Payee => named(r.payee_id, &r.payee_name, "Sin comercio"),
                WidgetGroup::Account => named(r.account_id, &r.account_name, "Sin cuenta"),
                WidgetGroup::Shop => r.shown_shop.map_or(("0".into(), "Sin tienda".into()), |s| (s.as_str().into(), s.label().into())),
                WidgetGroup::Weekday => { let n = r.date.weekday().number_from_monday(); (n.to_string(), ["Lunes", "Martes", "Miércoles", "Jueves", "Viernes", "Sábado", "Domingo"][n as usize - 1].into()) }
                _ => { let key = bucket_of(spec.group, r.date).to_string(); if !buckets.contains_key(&key) { continue; } (key.clone(), key) }
            };
            let slot = buckets.entry(key.clone()).or_default();
            slot.row.key = key; slot.row.label = label; slot.row.count += 1; slot.sum += cents;
            match spec.group {
                WidgetGroup::Category => slot.row.category_id = r.category_id,
                WidgetGroup::Account => slot.row.account_id = r.account_id,
                WidgetGroup::Shop => slot.row.shop = r.shown_shop,
                WidgetGroup::Payee => slot.row.detail = slot.row.detail.take().or_else(|| r.category_name.clone()),
                _ => {}
            }
        }
        data.rows = buckets.into_values().map(|b| {
            let (from, to) = match b.row.date { Some(date) => (date.max(start), after(spec.group, date).and_then(|d| d.pred_opt()).unwrap_or(date).min(end)), None => (start, end) };
            WidgetRow { value: measured(b.sum, b.row.count, from, to), ..b.row }
        }).collect();
        Ok(data)
    }

    fn net_worth(&self, spec: &WidgetSpec) -> Result<WidgetData> {
        let (start, end) = self.range(spec)?;
        let end = end.min(self.today).max(start);
        let days = daily_worth(self.store, self.entries()?, start.pred_opt().unwrap_or(start), end)?;
        let group = if spec.group == WidgetGroup::None { if (end - start).num_days() > 92 { WidgetGroup::Month } else { WidgetGroup::Day } } else { spec.group };
        // Each point is where its day, week or month ended.
        let mut points: BTreeMap<NaiveDate, Cents> = BTreeMap::new();
        for day in days.iter().filter(|d| d.date >= start) { points.insert(bucket_of(group, day.date), day.net_worth); }
        let skip = points.len().saturating_sub(MAX_POINTS);
        Ok(WidgetData {
            value: days.last().map_or(0, |d| d.net_worth), previous: days.first().filter(|_| spec.compare).map(|d| d.net_worth), start: Some(start), end: Some(end),
            rows: points.into_iter().skip(skip).map(|(date, value)| WidgetRow { key: date.to_string(), label: date.to_string(), value, date: Some(date), ..Default::default() }).collect(),
            ..Default::default()
        })
    }

    /// Sources that say how things are now, or what comes next.
    fn snapshot(&self, spec: &WidgetSpec) -> Result<WidgetData> {
        let (store, needle) = (self.store, normalize(&spec.text));
        let named = |name: &str| needle.is_empty() || normalize(name).contains(&needle);
        let in_account = |id: Option<Id>| spec.accounts.is_empty() || id.is_some_and(|a| spec.accounts.contains(&a));
        let mut data = WidgetData::default();
        match spec.source {
            WidgetSource::Budget => {
                let (_, end) = self.range(spec)?;
                let month = super::budget_month(store, end.year() * 100 + end.month() as i32)?;
                data.rows = month.groups.into_iter().filter(|g| !g.is_income).flat_map(|g| g.categories)
                    .filter(|c| named(&c.name) && if spec.categories.is_empty() { !c.hidden && (c.budgeted > 0 || c.activity < 0) } else { spec.categories.contains(&c.id) })
                    .map(|c| WidgetRow { key: c.id.to_string(), label: c.name, value: -c.activity, target: Some(c.budgeted), category_id: Some(c.id), ..Default::default() }).collect();
                (data.start, data.end) = (Some(first_of(end)), Some(last_of(first_of(end))));
            }
            WidgetSource::Accounts => {
                let balances = store.account_balances()?;
                let (pockets, cards) = (store.pockets()?, store.card_terms()?);
                // Without choosing any: money on hand, the same accounts as "Saldo en cuentas".
                let on_hand = |a: &crate::Account, balance: Cents| !pockets.contains_key(&a.id) && !cards.contains_key(&a.id) && !(a.off_budget && balance < 0);
                data.rows = store.list_accounts()?.into_iter().filter_map(|a| {
                    let balance = balances.get(&a.id).copied().unwrap_or(0);
                    let shown = if spec.accounts.is_empty() { !a.closed && (spec.include_off_budget || on_hand(&a, balance)) } else { spec.accounts.contains(&a.id) };
                    (shown && named(&a.name)).then(|| WidgetRow { key: a.id.to_string(), label: a.name, value: balance, account_id: Some(a.id), ..Default::default() })
                }).collect();
            }
            WidgetSource::Upcoming => {
                data.rows = super::upcoming(store, self.today, i64::from(spec.days))?.into_iter()
                    .filter(|u| named(&u.name) && in_account(u.account_id) && match spec.kind { WidgetKind::Expenses => u.amount < 0, WidgetKind::Income => u.amount > 0, WidgetKind::Net => true })
                    .map(|u| WidgetRow { key: format!("{}-{}", u.schedule_id, u.date), label: u.name, value: if spec.kind == WidgetKind::Expenses { -u.mine } else { u.mine }, date: Some(u.date), detail: u.account, account_id: u.account_id, count: 1, ..Default::default() }).collect();
            }
            WidgetSource::Subscriptions => {
                data.rows = super::subscriptions(store)?.into_iter().filter(|s| s.mine && named(&s.name))
                    .map(|s| WidgetRow { key: s.schedule_id.to_string(), label: s.name, value: s.monthly, date: s.next_date, detail: s.account, count: 1, ..Default::default() }).collect();
            }
            WidgetSource::Wishes => {
                data.rows = store_wishes(store)?.into_iter().filter(|w| named(&w.name))
                    .map(|w| WidgetRow { key: w.id.to_string(), value: (w.reserved + w.price - w.due()).min(w.price), label: w.name, target: Some(w.price), date: w.target_date, category_id: w.category_id, ..Default::default() }).collect();
            }
            WidgetSource::Debts => {
                // The credit line is taken up by the whole debt; anywhere else what counts is what you pay.
                let whole = spec.component == WidgetComponent::Progress;
                let debts: Vec<_> = super::debts(store, self.today)?.debts.into_iter().filter(|d| named(&d.name) && in_account(Some(d.account_id))).collect();
                // On its own, a debt has nothing to be compared with: its donut is the credit line, by who pays it.
                if let (WidgetComponent::Donut, [d]) = (spec.component, debts.as_slice()) {
                    let limit = d.terms.as_ref().and_then(|t| t.credit_limit);
                    let row = |key: &str, label: &str, value| WidgetRow { key: key.into(), label: label.into(), value, date: d.due_date, account_id: Some(d.account_id), ..Default::default() };
                    data.rows.push(row("mine", if d.help.is_some() { "Tú" } else { "Debes" }, d.mine));
                    if let Some(h) = &d.help { data.rows.push(row("help", &h.name, h.amount)); }
                    if let Some(limit) = limit { data.rows.push(row("free", "Disponible", (limit - d.debt).max(0))); }
                    (data.value, data.goal) = (d.mine, limit.filter(|l| *l > 0));
                    return Ok(data);
                }
                data.rows = debts.into_iter()
                    .map(|d| WidgetRow { key: d.account_id.to_string(), label: d.name, value: if whole { d.debt } else { d.mine },
                        target: d.terms.and_then(|t| t.credit_limit).filter(|_| whole || d.help.is_none()),
                        detail: d.help.map(|h| format!("{} paga {} de {}", h.name, crate::domain::money::format(h.amount), crate::domain::money::format(d.debt))),
                        date: d.due_date, account_id: Some(d.account_id), ..Default::default() }).collect();
            }
            WidgetSource::Family => {
                for m in store.family_members()? {
                    if named(&m.name) { data.rows.push(WidgetRow { key: m.id.to_string(), label: m.name, value: super::family_owed(&store.family_charges(m.id)?), ..Default::default() }); }
                }
            }
            WidgetSource::Movements | WidgetSource::NetWorth | WidgetSource::Note => unreachable!("read elsewhere"),
        }
        data.value = data.rows.iter().map(|r| r.value).sum();
        // Only when every row has one: a sum against part of its targets says nothing.
        data.goal = data.rows.iter().map(|r| r.target).sum::<Option<Cents>>().filter(|g| *g > 0);
        Ok(data)
    }
}

fn store_wishes(store: &Store) -> Result<Vec<super::Wish>> { Ok(store.wishes()?.into_iter().filter(|w| !w.archived).collect()) }

fn sort(rows: &mut [WidgetRow], spec: &WidgetSpec) {
    let auto = match spec.source {
        WidgetSource::NetWorth | WidgetSource::Upcoming => WidgetSort::Oldest,
        WidgetSource::Movements if spec.group.by_date() => WidgetSort::Oldest,
        WidgetSource::Movements if spec.group == WidgetGroup::None => WidgetSort::Newest,
        WidgetSource::Accounts | WidgetSource::Family => return if spec.sort != WidgetSort::Auto { sort_by(rows, spec.sort) },
        WidgetSource::Movements if spec.group == WidgetGroup::Weekday => return if spec.sort == WidgetSort::Auto { rows.sort_by(|a, b| a.key.cmp(&b.key)) } else { sort_by(rows, spec.sort) },
        _ => WidgetSort::Most,
    };
    sort_by(rows, if spec.sort == WidgetSort::Auto { auto } else { spec.sort });
}
fn sort_by(rows: &mut [WidgetRow], sort: WidgetSort) {
    match sort {
        WidgetSort::Most => rows.sort_by_key(|r| std::cmp::Reverse(r.value.abs())),
        WidgetSort::Least => rows.sort_by_key(|r| r.value.abs()),
        WidgetSort::Name => rows.sort_by_key(|r| normalize(&r.label)),
        // Without a date they go last.
        WidgetSort::Newest => rows.sort_by_key(|r| std::cmp::Reverse(r.date)),
        WidgetSort::Oldest => rows.sort_by_key(|r| (r.date.is_none(), r.date)),
        WidgetSort::Auto => {}
    }
}

fn monday(date: NaiveDate) -> NaiveDate { date.checked_sub_days(Days::new(u64::from(date.weekday().num_days_from_monday()))).unwrap_or(date) }
/// First day of the day, week, month or year a date falls in.
fn bucket_of(group: WidgetGroup, date: NaiveDate) -> NaiveDate {
    match group { WidgetGroup::Week => monday(date), WidgetGroup::Month => first_of(date), WidgetGroup::Year => date.with_ordinal(1).unwrap_or(date), _ => date }
}
fn after(group: WidgetGroup, date: NaiveDate) -> Option<NaiveDate> {
    match group { WidgetGroup::Week => date.checked_add_days(Days::new(7)), WidgetGroup::Month => date.checked_add_months(Months::new(1)), WidgetGroup::Year => date.checked_add_months(Months::new(12)), _ => date.succ_opt() }
}
/// The same stretch right before: whole months against whole months, otherwise the same number of days.
fn before(start: NaiveDate, end: NaiveDate) -> (NaiveDate, NaiveDate) {
    let to = start.pred_opt().unwrap_or(start);
    if start.day() == 1 && end == last_of(first_of(end)) {
        let months = (end.year() - start.year()) * 12 + end.month() as i32 - start.month() as i32 + 1;
        return (start.checked_sub_months(Months::new(months as u32)).unwrap_or(start), to);
    }
    (to.checked_sub_days(Days::new((end - start).num_days() as u64)).unwrap_or(to), to)
}

/// The widgets the app brings: id, title and whether Resumen starts without it. The app keeps their drawing and sizes.
pub const BUILT_IN_WIDGETS: [(&str, &str, bool); 14] = [
    ("hero", "Te sobra / te falta", false), ("pagos", "Pagos por hacer", false), ("kpis", "Indicadores", false), ("gasto", "¿En qué se va el dinero?", false),
    ("chart", "Ingresos vs gastos", false), ("presupuesto", "Presupuesto", false), ("recientes", "Últimos movimientos", false), ("cuentas", "Saldo por cuenta", false),
    ("deseos", "Deseos y metas", false), ("deudas", "Deudas", false), ("saldo", "Saldo en cuentas", true), ("ingresos", "Ingresos", true), ("gastos", "Gastos", true), ("apartado", "Apartado en deseos", true),
];
/// One place on Resumen, in reading order. Without a size the widget keeps its own.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WidgetPlace { pub id: String, pub title: String, pub hidden: bool, #[serde(rename = "width")] pub w: Option<u32>, #[serde(rename = "height")] pub h: Option<u32> }
/// What to change of a place; the order of the list is the order on screen.
#[derive(Clone, Debug, Default)]
pub struct WidgetMove { pub id: String, pub hidden: Option<bool>, pub w: Option<u32>, pub h: Option<u32> }

/// The slots of a saved arrangement: `list` in order when an agent made it, `wide` with cells once arranged in the app.
fn slots_of(saved: &serde_json::Value) -> Vec<serde_json::Value> { ["list", "wide"].iter().find_map(|k| saved.get(k)?.as_array()).cloned().unwrap_or_default() }
fn saved_layout(store: &Store) -> Result<serde_json::Value> { Ok(store.dashboard_layout()?.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()) }

/// Every widget there is, as Resumen has them.
pub fn dashboard_places(store: &Store) -> Result<Vec<WidgetPlace>> {
    let own = widgets(store)?;
    let mut known: HashMap<String, WidgetPlace> = BUILT_IN_WIDGETS.iter().map(|(id, title, hidden)| ((*id).to_owned(), WidgetPlace { id: (*id).into(), title: (*title).into(), hidden: *hidden, w: None, h: None })).collect();
    known.extend(own.iter().map(|(id, spec)| (format!("w{id}"), WidgetPlace { id: format!("w{id}"), title: spec.title.clone(), hidden: false, w: spec.width, h: spec.height })));
    let number = |v: &serde_json::Value, key: &str| v.get(key).and_then(serde_json::Value::as_u64);
    let mut slots = slots_of(&saved_layout(store)?);
    slots.sort_by_key(|s| (number(s, "y"), number(s, "x")));
    let mut places = Vec::new();
    for slot in &slots {
        let Some(mut place) = slot.get("id").and_then(serde_json::Value::as_str).and_then(|id| known.remove(id)) else { continue };
        place.hidden = slot.get("hidden").and_then(serde_json::Value::as_bool).unwrap_or(false);
        let size = |key| number(slot, key).filter(|n| (1..=6).contains(n)).map(|n| n as u32);
        (place.w, place.h) = (size("w").or(place.w), size("h").or(place.h));
        places.push(place);
    }
    for id in BUILT_IN_WIDGETS.iter().map(|(id, ..)| (*id).to_owned()).chain(own.iter().map(|(id, _)| format!("w{id}"))) { places.extend(known.remove(&id)); }
    Ok(places)
}
/// Puts the given widgets first, in that order; the rest follow as they were. The arrangement of the narrow window keeps
/// its own cells and only takes what was asked for.
pub fn arrange_dashboard(store: &Store, moves: &[WidgetMove]) -> Result<Vec<WidgetPlace>> {
    let mut rest = dashboard_places(store)?;
    let mut places = Vec::new();
    for change in moves {
        let Some(at) = rest.iter().position(|p| p.id == change.id) else { return Err(ServiceError::Invalid("Un widget no existe o se repite en la lista")) };
        if [change.w, change.h].iter().flatten().any(|n| !(1..=6).contains(n)) { return Err(ServiceError::Invalid("El tamaño va de 1 a 6 columnas y filas")); }
        let place = rest.remove(at);
        places.push(WidgetPlace { hidden: change.hidden.unwrap_or(place.hidden), w: change.w.or(place.w), h: change.h.or(place.h), ..place });
    }
    places.extend(rest);
    let saved = saved_layout(store)?;
    // Until the app saves an arrangement, there may be one from 0.19 it has not taken over yet: `moved` says what to change of it.
    let moved: HashSet<String> = slots_of(&saved).iter().filter(|s| s.get("moved").is_some_and(|m| m == true)).filter_map(|s| Some(s.get("id")?.as_str()?.to_owned())).collect();
    let pending = saved.is_null() || !moved.is_empty();
    let list: Vec<_> = places.iter().map(|p| serde_json::json!({"id": p.id, "hidden": p.hidden, "w": p.w, "h": p.h, "moved": pending && (moved.contains(&p.id) || moves.iter().any(|m| m.id == p.id))})).collect();
    let mut narrow = saved.get("narrow").and_then(serde_json::Value::as_array).cloned();
    if let Some(slots) = &mut narrow {
        for change in moves {
            let at = slots.iter().position(|s| s.get("id").is_some_and(|id| id == change.id.as_str())).unwrap_or_else(|| { slots.push(serde_json::json!({"id": change.id})); slots.len() - 1 });
            let Some(slot) = slots[at].as_object_mut() else { continue };
            if let Some(hidden) = change.hidden { slot.insert("hidden".into(), hidden.into()); }
            if let Some(w) = change.w { slot.insert("w".into(), w.min(4).into()); }
            if let Some(h) = change.h { slot.insert("h".into(), h.into()); }
        }
    }
    store.put_dashboard_layout(&serde_json::json!({"list": list, "narrow": narrow}).to_string())?;
    Ok(places)
}
/// Keeps the arrangement the app made; `null` forgets it. The app checks each slot when it reads it back.
pub fn save_dashboard_layout(store: &Store, layout: &str) -> Result<()> {
    if layout.len() > 64 * 1024 || serde_json::from_str::<serde_json::Value>(layout).is_err() { return Err(ServiceError::Invalid("El acomodo de Resumen no se puede leer")); }
    Ok(store.put_dashboard_layout(layout)?)
}
