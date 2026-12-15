//! Settings and profiles live in files beside the default database, so this binary points FINANZAS_DB at a scratch folder.
use chrono::NaiveDate;
use finanzas_core::store::Store;
use finanzas_mcp::tools::call;
use serde_json::{json, Value};

fn run(name: &str, args: Value) -> Result<Value, String> {
    let mut db = Store::open_in_memory().unwrap();
    call(&mut db, name, &args, NaiveDate::from_ymd_opt(2026, 12, 14).unwrap()).map_err(|e| e.to_string())
}
fn ok(name: &str, args: Value) -> Value { run(name, args).unwrap() }

#[test]
fn settings_and_profiles_are_managed_in_the_files_the_app_reads() {
    let dir = std::env::temp_dir().join(format!("finanzas-mcp-profiles-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // One test per binary: nothing else reads this variable while it is set.
    unsafe { std::env::set_var("FINANZAS_DB", dir.join("finanzas.db")); }

    let defaults = ok("get_settings", json!({}));
    assert_eq!((defaults["days"].clone(), defaults["palette"].clone(), defaults["profile"].clone()), (json!(2), json!("petroleo"), json!("personal")));
    assert!(defaults.get("sent").is_none(), "reminders already shown stay internal");

    let saved = ok("update_settings", json!({"days": 5, "hour": 8, "palette": "arena", "dark": true, "debtsPage": true, "hiddenProfiles": ["x"]}));
    assert_eq!((saved["days"].clone(), saved["hour"].clone(), saved["dark"].clone(), saved["debtsPage"].clone()), (json!(5), json!(8), json!(true), json!(true)));
    assert_eq!(ok("get_settings", json!({})), saved);
    assert_eq!(ok("update_settings", json!({"dark": null}))["dark"], Value::Null, "null follows the system");
    assert_eq!(ok("get_settings", json!({}))["days"], json!(5), "fields not given keep their value");
    for bad in [json!({"palette": "neon"}), json!({"days": 99}), json!({"hour": 24}), json!({})] {
        assert!(run("update_settings", bad.clone()).is_err(), "{bad}");
    }

    let created = ok("create_profile", json!({"name": "Mi Tienda"}));
    assert_eq!((created["perfil"].clone(), created["name"].clone()), (json!("mi-tienda"), json!("Mi tienda")));
    assert!(dir.join("mi-tienda.db").exists());
    assert!(ok("list_profiles", json!({})).to_string().contains("mi-tienda"));
    assert!(run("create_profile", json!({"name": "mi tienda"})).is_err(), "already exists");
    assert!(run("create_profile", json!({"name": "Personal"})).is_err());
    assert!(run("create_profile", json!({"name": "  "})).is_err());

    assert_eq!(ok("switch_profile", json!({"slug": "mi-tienda"}))["profile"], json!("mi-tienda"));
    assert!(run("switch_profile", json!({"slug": "nope"})).is_err());
    let busy = run("rename_profile", json!({"slug": "mi-tienda", "name": "Tienda"})).unwrap_err();
    assert!(busy.contains("switch_profile"), "the profile the app has open cannot move: {busy}");
    assert!(run("delete_profile", json!({"slug": "mi-tienda", "confirm": "mi-tienda"})).is_err());
    ok("switch_profile", json!({"slug": "personal"}));

    ok("update_settings", json!({"hiddenProfiles": ["mi-tienda"]}));
    assert_eq!(ok("rename_profile", json!({"slug": "mi-tienda", "name": "Tienda"}))["perfil"], json!("tienda"));
    assert!(dir.join("tienda.db").exists() && !dir.join("mi-tienda.db").exists());
    assert_eq!(ok("get_settings", json!({}))["hiddenProfiles"], json!(["tienda"]));
    assert!(run("rename_profile", json!({"slug": "personal", "name": "Otro"})).is_err());
    assert!(run("rename_profile", json!({"slug": "ghost", "name": "Otro"})).is_err());

    assert!(run("delete_profile", json!({"slug": "tienda"})).is_err(), "needs confirm");
    assert!(run("delete_profile", json!({"slug": "tienda", "confirm": "otro"})).is_err(), "confirm must repeat the slug");
    assert!(dir.join("tienda.db").exists());
    ok("delete_profile", json!({"slug": "tienda", "confirm": "tienda"}));
    assert!(!dir.join("tienda.db").exists());
    assert_eq!(ok("get_settings", json!({}))["hiddenProfiles"], json!([]));
    assert!(run("delete_profile", json!({"slug": "personal", "confirm": "personal"})).is_err());

    std::fs::remove_dir_all(dir).unwrap();
}
