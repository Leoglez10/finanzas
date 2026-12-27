use super::{EntryFilter, Store};
use crate::models::{Account, BudgetAmount, Category, CategoryGroup, Entry, Frequency, Payee, Recurrence, Schedule, WeekendMode};
use chrono::NaiveDate;

fn unique_db_path(name: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("finanzas-{name}-{}-{nanos}-{}.db", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}

fn assert_foreign_database_untouched(sql: &str) {
    let path = unique_db_path("foreign");
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(sql).unwrap();
    drop(conn);
    assert_existing_foreign_database_untouched(&path);
}

fn assert_existing_foreign_database_untouched(path: &std::path::Path) {
    let before = std::fs::read(path).unwrap();
    let result = Store::open(path);
    assert!(result.is_err(), "foreign database must be refused");
    let error = result.err().unwrap();
    assert!(error.to_string().contains("not a Finanzas database"), "unexpected error: {error}");
    match error {
        rusqlite::Error::ToSqlConversionFailure(inner) => {
            assert_eq!(inner.downcast_ref::<super::ForeignDatabase>().unwrap().0, path);
        }
        other => panic!("unexpected error type: {other}"),
    }
    assert_eq!(std::fs::read(path).unwrap(), before);
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(suffix);
        assert!(!std::path::Path::new(&sidecar).exists());
    }
}

#[test]
fn open_refuses_core_data_without_mutation() {
    assert_foreign_database_untouched("CREATE TABLE Z_METADATA (id INTEGER); CREATE TABLE ZACCOUNT (id INTEGER); PRAGMA user_version = 3;");
}

#[test]
fn open_refuses_core_data_primarykey_marker() {
    assert_foreign_database_untouched("CREATE TABLE Z_PRIMARYKEY (id INTEGER); PRAGMA user_version = 1;");
}

#[test]
fn open_refuses_unversioned_foreign_database_without_mutation() {
    assert_foreign_database_untouched("CREATE TABLE unrelated (id INTEGER);");
}

#[test]
fn open_refuses_versioned_foreign_database_without_mutation() {
    assert_foreign_database_untouched("CREATE TABLE unrelated (id INTEGER); PRAGMA user_version = 1;");
}

#[test]
fn open_refuses_future_version_without_mutation() {
    assert_foreign_database_untouched("CREATE TABLE unrelated (id INTEGER); PRAGMA user_version = 99;");
}

#[test]
fn open_refuses_future_version_even_with_all_finanzas_tables() {
    let path = unique_db_path("future-version");
    let mut conn = rusqlite::Connection::open(&path).unwrap();
    super::schema::migrate(&mut conn).unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    drop(conn);
    assert_existing_foreign_database_untouched(&path);
}

#[test]
fn open_refuses_finanzas_database_missing_a_table() {
    let path = unique_db_path("missing-table");
    let mut conn = rusqlite::Connection::open(&path).unwrap();
    super::schema::migrate(&mut conn).unwrap();
    conn.execute_batch("DROP TABLE help; DROP TABLE settings;").unwrap();
    drop(conn);
    assert_existing_foreign_database_untouched(&path);
}

#[test]
fn open_reopens_existing_finanzas_database() {
    let path = unique_db_path("reopen");
    let store = Store::open(&path).unwrap();
    let id = store.insert_account(&Account { id: 0, name: "Persisted".into(), off_budget: false, closed: false, sort_order: 0.0 }).unwrap();
    drop(store);
    assert_eq!(Store::open(&path).unwrap().get_account(id).unwrap().unwrap().name, "Persisted");
}

#[test]
fn family_catalog_upgrades_v9_and_persists_alongside_personal_accounts() {
    let path = unique_db_path("family-v9");
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(
        "CREATE TABLE account (id INTEGER PRIMARY KEY, name TEXT NOT NULL, off_budget INTEGER NOT NULL, closed INTEGER NOT NULL, sort_order REAL NOT NULL);
         CREATE TABLE category_group (id INTEGER PRIMARY KEY);
         CREATE TABLE category (id INTEGER PRIMARY KEY);
         CREATE TABLE payee (id INTEGER PRIMARY KEY);
         CREATE TABLE entry (id INTEGER PRIMARY KEY);
         CREATE TABLE schedule (id INTEGER PRIMARY KEY);
         CREATE TABLE budget_amount (id INTEGER PRIMARY KEY);
         CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
         INSERT INTO account VALUES (1, 'Personal', 0, 0, 0);
         CREATE TABLE credit_card (account_id INTEGER PRIMARY KEY);
         PRAGMA user_version = 9;",
    ).unwrap();
    drop(conn);

    let store = Store::open(&path).unwrap();
    assert!(store.family_members().unwrap().is_empty());
    let mom = store.add_family_member(" Mamá ").unwrap();
    let dad = store.add_family_member("Papá").unwrap();
    let card = store.add_family_card(mom.id, " Tarjeta externa ").unwrap();
    assert_eq!(mom.name, "Mamá");
    assert_eq!(card.alias, "Tarjeta externa");
    assert!(store.add_family_member(" \t ").is_err());
    assert!(store.add_family_card(mom.id, "").is_err());
    assert!(store.add_family_card(999, "Not a member").is_err());
    drop(store);

    let store = Store::open(&path).unwrap();
    assert_eq!(store.family_members().unwrap(), vec![mom.clone(), dad.clone()]);
    assert_eq!(store.family_cards(mom.id).unwrap(), vec![card]);
    assert!(store.family_cards(dad.id).unwrap().is_empty());
    let accounts = store.list_accounts().unwrap();
    assert_eq!(accounts.len(), 1);
    assert_eq!((accounts[0].id, accounts[0].name.as_str()), (1, "Personal"));
    drop(store);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn open_initializes_empty_file() {
    let path = unique_db_path("empty");
    std::fs::File::create(&path).unwrap();
    assert!(Store::open(&path).unwrap().list_accounts().unwrap().is_empty());
}

#[test]
fn open_creates_fresh_database() {
    let path = unique_db_path("fresh");
    assert!(!path.exists());
    let store = Store::open(&path).unwrap();
    assert!(path.exists());
    assert!(store.list_accounts().unwrap().is_empty());
}

#[test]
fn default_path_uses_environment_or_platform_data_dir() {
    let expected = std::env::var_os("FINANZAS_DB").map(std::path::PathBuf::from)
        .or_else(|| dirs::data_dir().map(|p| p.join("Finanzas").join("finanzas.db")));
    assert!(expected.is_some());
    assert_eq!(Store::default_path(), expected);
}

#[test]
fn account_balance_sums_its_entries() {
    let store = Store::open_in_memory().unwrap();
    let account = Account { id: 0, name: "Checking".into(), off_budget: false, closed: false, sort_order: 0.0 };
    let id = store.insert_account(&account).unwrap();
    let entry = Entry { id: 0, date: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), amount: 100_050, notes: String::new(), cleared: false, account_id: Some(id), category_id: None, payee_id: None, schedule_id: None };
    store.insert_entry(&entry).unwrap();
    store.insert_entry(&Entry { amount: -2550, ..entry }).unwrap();
    let empty_id = store.insert_account(&Account { name: "Empty".into(), ..account }).unwrap();
    let balances = store.account_balances().unwrap();
    assert_eq!(balances[&id], 97_500);
    assert_eq!(balances.get(&empty_id), Some(&0));
}

#[test]
fn loads_budget_from_store_ignoring_off_budget_and_uncategorized() {
    let store = Store::open_in_memory().unwrap();
    let account = Account { id: 0, name: "Bank".into(), off_budget: false, closed: false, sort_order: 0.0 };
    let on = store.insert_account(&account).unwrap();
    let off = store.insert_account(&Account { name: "Savings".into(), off_budget: true, ..account }).unwrap();
    let group = store.insert_category_group(&CategoryGroup { id: 0, name: "Food".into(), is_income: false, sort_order: 0.0 }).unwrap();
    let category = store.insert_category(&Category { id: 0, name: "Groceries".into(), hidden: false, sort_order: 0.0, group_id: Some(group) }).unwrap();
    let entry = Entry { id: 0, date: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), amount: -100, notes: String::new(), cleared: false, account_id: Some(on), category_id: Some(category), payee_id: None, schedule_id: None };
    store.insert_entry(&entry).unwrap();
    store.insert_entry(&Entry { account_id: Some(off), amount: -900, ..entry.clone() }).unwrap();
    store.insert_entry(&Entry { category_id: None, amount: 500, ..entry }).unwrap();
    assert_eq!(store.activity_by_month_category().unwrap().get(&(202609, category)), Some(&-100));
    store.set_budget(202609, category, 300).unwrap();
    let inputs = store.envelope_inputs().unwrap();
    assert_eq!(inputs.categories, vec![(category, false)]);
    assert_eq!(inputs.activity.get(&(202609, category)), Some(&-100));
    assert_eq!(inputs.budgeted.get(&(202609, category)), Some(&300));
}

#[test]
fn uncategorized_income_counts_only_this_months_on_budget_deposits_without_category() {
    let store = Store::open_in_memory().unwrap();
    let account = Account { id: 0, name: "Bank".into(), off_budget: false, closed: false, sort_order: 0.0 };
    let on = store.insert_account(&account).unwrap();
    let off = store.insert_account(&Account { off_budget: true, ..account }).unwrap();
    let category = store.insert_category(&Category { id: 0, name: "Income".into(), hidden: false, sort_order: 0.0, group_id: None }).unwrap();
    let entry = Entry { id: 0, date: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), amount: 500, notes: String::new(), cleared: false, account_id: Some(on), category_id: None, payee_id: None, schedule_id: None };
    store.insert_entry(&entry).unwrap();
    store.insert_entry(&Entry { account_id: Some(off), ..entry.clone() }).unwrap();
    store.insert_entry(&Entry { account_id: None, ..entry.clone() }).unwrap();
    store.insert_entry(&Entry { category_id: Some(category), ..entry.clone() }).unwrap();
    store.insert_entry(&Entry { amount: -100, ..entry.clone() }).unwrap();
    store.insert_entry(&Entry { date: NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), ..entry }).unwrap();
    assert_eq!(store.uncategorized_income(202609).unwrap(), 500);
    assert_eq!(store.uncategorized_income(202608).unwrap(), 0);
}

#[test]
fn payee_lookup_is_case_insensitive_and_creates_when_missing() {
    let store = Store::open_in_memory().unwrap();
    let id = store.find_or_create_payee("  Café Ñandú  ").unwrap().unwrap();
    assert_eq!(store.find_or_create_payee("CAFE nandu").unwrap(), Some(id));
    assert_eq!(store.find_or_create_payee("  ").unwrap(), None);
    assert_eq!(store.payee_suggestions(" CAFÉ n", 10).unwrap(), vec![Payee { id, name: "Café Ñandú".into() }]);
    assert!(store.payee_suggestions("cafe", 0).unwrap().is_empty());
}

macro_rules! crud_round_trip {
    ($name:ident, $value:expr, $insert:ident, $get:ident, $list:ident, $update:ident, $delete:ident) => {
        #[test]
        fn $name() {
            let store = Store::open_in_memory().unwrap();
            let mut value = $value;
            value.id = store.$insert(&value).unwrap();
            assert_eq!(store.$get(value.id).unwrap(), Some(value.clone()));
            assert_eq!(store.$list().unwrap(), vec![value.clone()]);
            value.name = "Updated".into();
            store.$update(&value).unwrap();
            assert_eq!(store.$get(value.id).unwrap(), Some(value.clone()));
            store.$delete(value.id).unwrap();
            assert_eq!(store.$get(value.id).unwrap(), None);
        }
    };
}
crud_round_trip!(account_crud_round_trip, Account { id: 0, name: "A".into(), off_budget: true, closed: true, sort_order: 1.0 }, insert_account, get_account, list_accounts, update_account, delete_account);
crud_round_trip!(category_group_crud_round_trip, CategoryGroup { id: 0, name: "G".into(), is_income: true, sort_order: 1.0 }, insert_category_group, get_category_group, list_category_groups, update_category_group, delete_category_group);
crud_round_trip!(category_crud_round_trip, Category { id: 0, name: "C".into(), hidden: true, sort_order: 1.0, group_id: None }, insert_category, get_category, list_categories, update_category, delete_category);

#[test]
fn entries_filter_search_sort_and_truncate() {
    let store = Store::open_in_memory().unwrap();
    let account = store.insert_account(&Account { id: 0, name: "Bank".into(), off_budget: false, closed: false, sort_order: 0.0 }).unwrap();
    let category = store.insert_category(&Category { id: 0, name: "Café".into(), hidden: false, sort_order: 0.0, group_id: None }).unwrap();
    let payee = store.insert_payee(&Payee { id: 0, name: "Peña".into() }).unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 9, 10).unwrap();
    let entry = Entry { id: 0, date, amount: -10, notes: "Té".into(), cleared: true, account_id: Some(account), category_id: Some(category), payee_id: Some(payee), schedule_id: None };
    let first = store.insert_entry(&entry).unwrap();
    let second = store.insert_entry(&entry).unwrap();
    store.insert_entry(&Entry { date: NaiveDate::from_ymd_opt(2026, 8, 1).unwrap(), ..entry }).unwrap();
    let mut filter = EntryFilter { account_id: Some(account), category_id: Some(category), start: Some(date), end: Some(date), search: Some("CAFE".into()), limit: Some(1) };
    let (rows, total) = store.entries(&filter).unwrap();
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, second);
    assert_eq!(rows[0].account_name.as_deref(), Some("Bank"));
    assert_eq!(rows[0].payee_name.as_deref(), Some("Peña"));
    assert_eq!(rows[0].category_name.as_deref(), Some("Café"));
    filter.search = Some("pena".into()); filter.limit = None;
    assert_eq!(store.entries(&filter).unwrap().0.iter().map(|r| r.id).collect::<Vec<_>>(), vec![second, first]);
    filter.search = Some("TE".into());
    assert_eq!(store.entries(&filter).unwrap().1, 2);
    filter.search = Some("absent".into());
    assert_eq!(store.entries(&filter).unwrap().1, 0);
    assert_eq!(store.recent_entries(1).unwrap()[0].id, second);
}

#[test]
fn entry_crud_round_trip() {
    let store = Store::open_in_memory().unwrap();
    let mut value = Entry { id: 0, date: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), amount: -20, notes: "note".into(), cleared: true, account_id: None, category_id: None, payee_id: None, schedule_id: None };
    value.id = store.insert_entry(&value).unwrap();
    assert_eq!(store.get_entry(value.id).unwrap(), Some(value.clone()));
    assert_eq!(store.list_entries().unwrap(), vec![value.clone()]);
    value.amount = 30;
    store.update_entry(&value).unwrap();
    assert_eq!(store.get_entry(value.id).unwrap(), Some(value.clone()));
    store.delete_entry(value.id).unwrap();
    assert_eq!(store.get_entry(value.id).unwrap(), None);
}

#[test]
fn schedule_round_trips_its_recurrence() {
    let store = Store::open_in_memory().unwrap();
    let date = NaiveDate::from_ymd_opt(2026, 9, 1).unwrap();
    let mut value = Schedule { id: 0, name: "Rent".into(), amount: -100, auto_post: true, completed: false, next_date: Some(date), recurrence: Some(Recurrence { start: date, frequency: Frequency::Monthly, interval: 2, skip_weekend: true, weekend_mode: WeekendMode::Before, end_date: Some(date) }), account_id: None, category_id: None, payee_id: None };
    value.id = store.insert_schedule(&value).unwrap();
    assert_eq!(store.get_schedule(value.id).unwrap(), Some(value.clone()));
    assert_eq!(store.list_schedules().unwrap(), vec![value.clone()]);
    value.recurrence = None;
    store.update_schedule(&value).unwrap();
    assert_eq!(store.get_schedule(value.id).unwrap(), Some(value.clone()));
    store.delete_schedule(value.id).unwrap();
    assert_eq!(store.get_schedule(value.id).unwrap(), None);
}

#[test]
fn budget_amount_crud_round_trip() {
    let store = Store::open_in_memory().unwrap();
    let mut value = BudgetAmount { id: 0, month: 202609, amount: 50, carryover: true, category_id: None };
    value.id = store.insert_budget_amount(&value).unwrap();
    assert_eq!(store.get_budget_amount(value.id).unwrap(), Some(value.clone()));
    assert_eq!(store.list_budget_amounts().unwrap(), vec![value.clone()]);
    value.amount = 70;
    store.update_budget_amount(&value).unwrap();
    assert_eq!(store.get_budget_amount(value.id).unwrap(), Some(value.clone()));
    store.delete_budget_amount(value.id).unwrap();
    assert_eq!(store.get_budget_amount(value.id).unwrap(), None);
}

#[test]
fn payee_crud_round_trip() {
    let store = Store::open_in_memory().unwrap();
    let mut value = Payee { id: 0, name: "One".into() };
    value.id = store.insert_payee(&value).unwrap();
    assert_eq!(store.get_payee(value.id).unwrap(), Some(value.clone()));
    assert_eq!(store.list_payees().unwrap(), vec![value.clone()]);
    value.name = "Two".into();
    store.update_payee(&value).unwrap();
    assert_eq!(store.get_payee(value.id).unwrap(), Some(value.clone()));
    store.delete_payee(value.id).unwrap();
    assert_eq!(store.get_payee(value.id).unwrap(), None);
}

#[test]
fn payee_named_finds_existing_without_creating() {
    let store = Store::open_in_memory().unwrap();
    let payee = Payee { id: 0, name: "José".into() };
    let id = store.insert_payee(&payee).unwrap();
    assert_eq!(store.payee_named(" JOSE ").unwrap(), Some(Payee { id, ..payee }));
    assert_eq!(store.payee_named("missing").unwrap(), None);
    assert_eq!(store.payee_named("").unwrap(), None);
}

#[test]
fn payee_suggests_its_most_recent_category() {
    let store = Store::open_in_memory().unwrap();
    let payee = store.insert_payee(&Payee { id: 0, name: "Shop".into() }).unwrap();
    let first = store.insert_category(&Category { id: 0, name: "First".into(), hidden: false, sort_order: 0.0, group_id: None }).unwrap();
    let second = store.insert_category(&Category { id: 0, name: "Second".into(), hidden: false, sort_order: 0.0, group_id: None }).unwrap();
    let entry = Entry { id: 0, date: NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(), amount: -1, notes: String::new(), cleared: false, account_id: None, category_id: Some(first), payee_id: Some(payee), schedule_id: None };
    store.insert_entry(&entry).unwrap();
    store.insert_entry(&Entry { category_id: Some(second), ..entry.clone() }).unwrap();
    store.insert_entry(&Entry { category_id: None, date: NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(), ..entry }).unwrap();
    assert_eq!(store.suggested_category(payee).unwrap(), Some(second));
    assert_eq!(store.suggested_category(payee + 100).unwrap(), None);
}

#[test]
fn setting_a_budget_updates_instead_of_duplicating() {
    let store = Store::open_in_memory().unwrap();
    let category = store.insert_category(&Category { id: 0, name: "Food".into(), hidden: false, sort_order: 0.0, group_id: None }).unwrap();
    store.set_budget(202609, category, 100).unwrap();
    store.set_budget(202609, category, 200).unwrap();
    let (amounts, _) = store.budget_rows().unwrap();
    assert_eq!(amounts.len(), 1);
    assert_eq!(amounts[&(202609, category)], 200);
}

#[test]
fn profile_paths_slugs_and_labels() {
    let home = std::path::Path::new("/data/Finanzas/finanzas.db");
    assert_eq!(Store::profile_path_beside(home, "personal"), Some(home.to_path_buf()));
    assert_eq!(Store::profile_path_beside(home, "mi-tienda"), Some(home.with_file_name("mi-tienda.db")));
    for bad in ["../x", "Mi Tienda", "finanzas", "", "a/b"] { assert_eq!(Store::profile_path_beside(home, bad), None, "{bad}"); }
    assert_eq!(Store::profile_slug("  Mi   Tienda! "), Some("mi-tienda".into()));
    assert_eq!(Store::profile_slug("Señora_Ñu"), Some("señora-ñu".into()));
    for bad in ["", "  ", "!!", "Personal", &"x".repeat(41)] { assert_eq!(Store::profile_slug(bad), None, "{bad}"); }
    assert_eq!(Store::profile_label("mi-tienda"), "Mi tienda");
    assert_eq!(Store::profile_path("personal"), Store::default_path());
}

#[test]
fn profiles_create_list_rename_and_delete() {
    let home = unique_db_path("profiles-home");
    let dir = home.with_extension("d"); std::fs::create_dir_all(&dir).unwrap();
    let home = dir.join("finanzas.db");
    Store::open(&home).unwrap();
    assert_eq!(Store::profiles_beside(&home), ["personal"]);
    let negocio = Store::profile_path_beside(&home, "negocio").unwrap();
    { let store = Store::open(&negocio).unwrap(); store.insert_account(&Account { id: 0, name: "Caja".into(), off_budget: false, closed: false, sort_order: 0.0 }).unwrap(); }
    std::fs::write(dir.join("notas.txt"), "x").unwrap();
    std::fs::write(dir.join("Raro Nombre.db"), "").unwrap();
    assert_eq!(Store::profiles_beside(&home), ["personal", "negocio"]);
    Store::rename_profile(&home, "negocio", "tienda").unwrap();
    assert!(!negocio.exists());
    let tienda = Store::profile_path_beside(&home, "tienda").unwrap();
    assert_eq!(Store::open(&tienda).unwrap().list_accounts().unwrap().len(), 1, "data moves with the rename");
    assert_eq!(Store::profiles_beside(&home), ["personal", "tienda"]);
    Store::open(Store::profile_path_beside(&home, "otro").unwrap()).unwrap();
    assert_eq!(Store::rename_profile(&home, "tienda", "otro"), Err("Ya existe un perfil con ese nombre".into()));
    assert_eq!(Store::rename_profile(&home, "personal", "x"), Err("El perfil Personal no se puede cambiar".into()));
    assert_eq!(Store::delete_profile(&home, "personal"), Err("El perfil Personal no se puede cambiar".into()));
    Store::delete_profile(&home, "tienda").unwrap();
    assert!(!tienda.exists() && !tienda.with_file_name("tienda.db-wal").exists() && !tienda.with_file_name("tienda.db-shm").exists());
    assert_eq!(Store::profiles_beside(&home), ["personal", "otro"]);
    assert!(home.exists(), "personal is never touched");
}

#[test]
fn version_2_wishes_become_purchases_without_a_date() {
    let path = unique_db_path("wish-v2");
    let mut conn = rusqlite::Connection::open(&path).unwrap();
    super::schema::migrate(&mut conn).unwrap();
    // Rebuild the version-2 wish table and mark the file as version 2.
    conn.execute_batch("DROP TABLE help; DROP TABLE transfer; DROP TRIGGER transfer_mirror; DROP TABLE loan; DROP TABLE investment_value; DROP TABLE credit_card; DROP TRIGGER stop_family_schedule_on_account_removal; DROP TABLE family_share; DROP TABLE family_schedule; DROP TABLE family_charge; DROP TABLE family_card; DROP TABLE family_member; DROP TABLE wish;
        CREATE TABLE wish (id INTEGER PRIMARY KEY, name TEXT NOT NULL, price INTEGER NOT NULL CHECK(price > 0), url TEXT NOT NULL, notes TEXT NOT NULL,
            category_id INTEGER REFERENCES category(id) ON DELETE SET NULL, reserved INTEGER NOT NULL DEFAULT 0 CHECK(reserved >= 0 AND reserved <= price),
            archived INTEGER NOT NULL DEFAULT 0 CHECK(archived IN (0,1)));
        INSERT INTO wish(name, price, url, notes) VALUES ('Bici', 900000, '', 'roja');
        INSERT INTO wish(name, price, url, notes, reserved, archived) VALUES ('Tele', 1000, 'u', 'n', 400, 0), ('Viejo', 500, '', '', 0, 1);
        PRAGMA user_version = 2;").unwrap();
    drop(conn);
    let store = Store::open(&path).unwrap();
    let wishes = store.wishes().unwrap();
    assert_eq!((wishes[0].name.as_str(), wishes[0].price, wishes[0].notes.as_str()), ("Bici", 900_000, "roja"));
    assert!(wishes.iter().all(|w| w.kind == crate::service::WishKind::Compra && w.target_date.is_none()));
    assert_eq!((wishes[1].reserved, wishes[1].archived, wishes[2].archived), (400, false, true));
    let version: i64 = store.conn.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
    assert_eq!(version, super::schema::CURRENT_VERSION);
    let tags: i64 = store.conn.query_row("SELECT COUNT(*) FROM wish_entry", [], |r| r.get(0)).unwrap();
    assert_eq!(tags, 0);
    let cards: i64 = store.conn.query_row("SELECT (SELECT COUNT(*) FROM credit_card) + (SELECT COUNT(*) FROM installment)", [], |r| r.get(0)).unwrap();
    assert_eq!(cards, 0);
    assert_eq!(wishes[0].achieved_date, None);
    let contributions: i64 = store.conn.query_row("SELECT COUNT(*) FROM wish_contribution", [], |r| r.get(0)).unwrap();
    assert_eq!(contributions, 1, "the 400 already set aside on Tele opens its history");
    let items: i64 = store.conn.query_row("SELECT COUNT(*) FROM wish_item", [], |r| r.get(0)).unwrap();
    assert_eq!(items, 0, "the line item table exists and is empty");
    assert!(store.conn.execute("UPDATE wish SET kind = 'otro'", []).is_err(), "kind is limited to the four types");
    drop(store);
    assert_eq!(Store::open(&path).unwrap().wishes().unwrap().len(), 3, "reopening is idempotent");
}

#[test]
fn money_already_set_aside_starts_the_history() {
    let path = unique_db_path("wish-v4");
    let mut conn = rusqlite::Connection::open(&path).unwrap();
    super::schema::migrate(&mut conn).unwrap();
    conn.execute_batch("DROP TABLE help; DROP TABLE transfer; DROP TRIGGER transfer_mirror; DROP TABLE loan; DROP TABLE investment_value; DROP TABLE credit_card; DROP TRIGGER stop_family_schedule_on_account_removal; DROP TABLE family_share; DROP TABLE family_schedule; DROP TABLE family_charge; DROP TABLE family_card; DROP TABLE family_member; DROP TABLE wish_entry; DROP TABLE wish_contribution; ALTER TABLE wish DROP COLUMN achieved_date; INSERT INTO wish(name, price, url, notes, reserved) VALUES ('Tele', 1000, '', '', 400), ('Bici', 900, '', '', 0); PRAGMA user_version = 4;").unwrap();
    drop(conn);
    let store = Store::open(&path).unwrap();
    let log = store.wish_contributions().unwrap();
    assert_eq!(log.iter().map(|c| (c.wish_id, c.amount)).collect::<Vec<_>>(), [(1, 400)], "one opening row per goal with money set aside");
}

#[test]
fn version_12_preserves_existing_cards_and_checks_optional_suffixes() {
    let mut conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE entry(id INTEGER PRIMARY KEY, amount INTEGER, date TEXT, account_id INTEGER); CREATE TABLE family_charge(id INTEGER PRIMARY KEY);
         CREATE TABLE credit_card(account_id INTEGER PRIMARY KEY, cut_day INTEGER);
         CREATE TABLE family_card(id INTEGER PRIMARY KEY, alias TEXT NOT NULL);
         INSERT INTO credit_card VALUES (1, 16);
         INSERT INTO family_card VALUES (2, 'Visa');
         PRAGMA user_version = 12;",
    ).unwrap();
    super::schema::migrate(&mut conn).unwrap();
    assert!(conn.query_row("SELECT cut_day = 16 AND last_four IS NULL FROM credit_card", [], |r| r.get::<_, bool>(0)).unwrap());
    assert!(conn.query_row("SELECT alias = 'Visa' AND last_four IS NULL FROM family_card", [], |r| r.get::<_, bool>(0)).unwrap());
    for table in ["credit_card", "family_card"] {
        let update = format!("UPDATE {table} SET last_four = ?1");
        for invalid in ["", "123", "12345", "x123", "１２３４", "0000\0extra"] {
            assert!(conn.execute(&update, [invalid]).is_err());
        }
        conn.execute(&update, ["0042"]).unwrap();
        assert_eq!(conn.query_row(&format!("SELECT last_four FROM {table}"), [], |r| r.get::<_, String>(0)).unwrap(), "0042");
        conn.execute(&update, [None::<String>]).unwrap();
    }
}

#[test]
fn version_14_family_data_keeps_its_meaning() {
    let path = unique_db_path("family-v14");
    let mut conn = rusqlite::Connection::open(&path).unwrap();
    super::schema::migrate(&mut conn).unwrap();
    // Rebuild the version-14 family tables, then store data the way that version did.
    conn.execute_batch("DROP TABLE help; DROP TABLE family_share; ALTER TABLE family_card DROP COLUMN is_cash; ALTER TABLE family_charge DROP COLUMN category_id;
        INSERT INTO account VALUES (1, 'Banco', 0, 0, 0);
        INSERT INTO entry(id, date, amount, notes, cleared, account_id) VALUES (1, '2026-12-01', -500, '', 1, 1);
        INSERT INTO family_member VALUES (1, 'Mamá');
        INSERT INTO family_card(id, member_id, alias, last_four) VALUES (1, 1, 'Visa', '0042');
        INSERT INTO family_charge(id, member_id, entry_id) VALUES (1, 1, 1);
        INSERT INTO family_charge(id, member_id, card_id, external_date, external_name, external_amount) VALUES (2, 1, 1, '2026-12-02', 'HBO', 39900);
        INSERT INTO schedule(id, name, amount, auto_post, completed, next_date) VALUES (1, 'HBO', -39900, 0, 0, '2027-01-02');
        INSERT INTO family_schedule VALUES (1, 1, 1);
        PRAGMA user_version = 14;").unwrap();
    drop(conn);
    let store = Store::open(&path).unwrap();
    let cards = store.family_cards(1).unwrap();
    assert_eq!((cards[0].alias.as_str(), cards[0].last_four.as_deref(), cards[0].cash), ("Visa", Some("0042"), false));
    let charges = store.family_charges(1).unwrap();
    assert_eq!(charges.iter().map(|c| (c.id, c.amount, c.entry_id)).collect::<Vec<_>>(), [(2, 39_900, None), (1, 500, Some(1))]);
    assert!(charges.iter().all(|c| c.shares.is_empty() && c.category_id.is_none()));
    assert_eq!(crate::service::family_owed(&charges), 500);
    let subs = crate::service::subscriptions(&store).unwrap();
    assert!(subs.iter().all(|s| s.covered == 0));
    assert_eq!(store.family_schedule(1).unwrap(), Some((1, Some(1))));
    assert_eq!(store.account_balances().unwrap()[&1], -500);
    let version: i64 = store.conn.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
    assert_eq!(version, super::schema::CURRENT_VERSION);
}
