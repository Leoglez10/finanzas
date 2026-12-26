//! What agents may do is the user's choice in the app; the server enforces it.
use finanzas_core::settings::Settings;
use finanzas_mcp::tools::{allowed, specs};
use serde_json::json;

#[test]
fn by_default_agents_may_do_everything() {
    for spec in specs() { assert!(allowed(spec.name, &json!({"remove": true}), &Settings::default()).is_ok(), "{}", spec.name); }
}

#[test]
fn each_switch_closes_only_its_own_tools() {
    let all = Settings::default();
    let keep = Settings { agents_delete: false, ..all.clone() };
    for name in ["delete_transaction", "delete_account", "delete_profile"] { assert!(allowed(name, &json!({}), &keep).unwrap_err().0.contains("\"Eliminar\""), "{name}"); }
    // Removing through a save is still deleting.
    assert!(allowed("save_loan", &json!({"remove": true}), &keep).is_err());
    for name in ["save_loan", "add_transaction", "update_settings", "get_transactions"] { assert!(allowed(name, &json!({"remove": false}), &keep).is_ok(), "{name}"); }

    let fixed = Settings { agents_manage: false, ..all.clone() };
    for name in ["update_settings", "create_profile", "switch_profile", "rename_profile", "delete_profile"] { assert!(allowed(name, &json!({}), &fixed).unwrap_err().0.contains("Cambiar ajustes y perfiles"), "{name}"); }
    for name in ["delete_transaction", "create_account", "get_settings", "list_profiles"] { assert!(allowed(name, &json!({}), &fixed).is_ok(), "{name}"); }

    let read_only = Settings { agents_write: false, agents_delete: false, agents_manage: false, ..all };
    for spec in specs() { assert_eq!(allowed(spec.name, &json!({}), &read_only).is_ok(), spec.read_only, "{}", spec.name); }
}
