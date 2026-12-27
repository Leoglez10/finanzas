//! What a finished tool call changed, in the words the app shows and with the screen where it is.
use crate::tools;
use finanzas_core::activity::Change;
use serde_json::Value;

/// `None` for calls that only read.
pub fn change(tool: &str, args: &Value, result: &Value, profile: &str) -> Option<Change> {
    if tools::specs().iter().find(|s| s.name == tool)?.read_only { return None; }
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let deleted = tool.starts_with("delete_") || args.get("remove").and_then(Value::as_bool) == Some(true);
    let verb = if deleted { "Eliminado" }
        else if tool.starts_with("add_") || tool.starts_with("create_") || (tool.starts_with("save_") && args.get("id").is_none()) { "Nuevo" }
        else { "Actualizado" };
    let made = |name: String, amount: Option<f64>, route: String| Some(Change { at: 0, profile: profile.into(), text: format!("{verb}: {name}"), amount, route });
    match tool {
        "add_transaction" | "update_transaction" => {
            let number = text(result, "id").and_then(|id| id.strip_prefix("LedgerEntry/p").map(str::to_owned));
            return made(text(result, "payee").unwrap_or("movimiento".into()), result.get("amount").and_then(Value::as_f64), number.map_or("movimientos".into(), |n| format!("movimientos?ver={n}")));
        }
        "add_transactions" => {
            let count = args.get("transactions").and_then(Value::as_array).map_or(0, Vec::len);
            return made(format!("{count} movimiento{}", if count == 1 { "" } else { "s" }), None, "movimientos".into());
        }
        "save_widget" | "delete_widget" => {
            let number = text(result, "id").and_then(|id| id.strip_prefix("Widget/p").map(str::to_owned)).filter(|_| !deleted);
            return made(text(result, "title").map_or("widget".into(), |t| format!("{t} (widget)")), None, number.map_or("resumen".into(), |n| format!("resumen?widget={n}")));
        }
        "arrange_dashboard" => return made("acomodo de Resumen".into(), None, "resumen".into()),
        "save_transfer" => return made("transferencia".into(), args.get("amount").and_then(Value::as_f64), "movimientos".into()),
        _ => {}
    }
    // The first word found in the tool's name decides; the narrower ones come first.
    let (_, what, route) = [
        ("subscription", "suscripción", "suscripciones"), ("family", "gasto familiar", "familia"), ("schedule", "pago programado", "proximos"), ("wish", "deseo", "deseos"),
        ("installment", "compra a meses", "tarjetas"), ("card", "tarjeta", "tarjetas"), ("loan", "préstamo", "resumen"), ("investment", "inversión", "resumen"),
        ("payer", "quién lo paga", "proximos"), ("budget", "presupuesto", "presupuesto"), ("category", "categoría", "presupuesto"), ("pocket", "cajita", "apartados"), ("logo", "imagen", "movimientos"),
        ("transaction", "movimiento", "movimientos"), ("account", "cuenta", "resumen"), ("profile", "perfil", "ajustes/perfil"), ("settings", "ajustes", "ajustes/general"),
    ].into_iter().find(|(word, ..)| tool.contains(word)).unwrap_or(("", "tus datos", "resumen"));
    let name = text(args, "name").or_else(|| text(result, "name"));
    made(name.map_or(what.into(), |n| format!("{n} ({what})")), None, route.into())
}

#[cfg(test)]
mod tests {
    use super::change;
    use serde_json::json;

    #[test]
    fn changes_say_what_and_where() {
        let of = |tool: &str, args, result| change(tool, &args, &result, "personal").map(|c| (c.text, c.amount, c.route));
        let s = |t: &str| t.to_owned();
        assert_eq!(of("add_transaction", json!({}), json!({"id":"LedgerEntry/p128","payee":"Amazon","amount":-319.0})), Some((s("Nuevo: Amazon"), Some(-319.0), s("movimientos?ver=128"))));
        assert_eq!(of("add_transactions", json!({"transactions":[{}, {}]}), json!([])), Some((s("Nuevo: 2 movimientos"), None, s("movimientos"))));
        assert_eq!(of("delete_transaction", json!({"id":"LedgerEntry/p1"}), json!({})), Some((s("Eliminado: movimiento"), None, s("movimientos"))));
        assert_eq!(of("save_family_subscription", json!({"name":"HBO"}), json!({})), Some((s("Nuevo: HBO (suscripción)"), None, s("suscripciones"))));
        assert_eq!(of("save_schedule", json!({"id":"Schedule/p1","name":"Renta"}), json!({})), Some((s("Actualizado: Renta (pago programado)"), None, s("proximos"))));
        assert_eq!(of("save_widget", json!({}), json!({"id":"Widget/p3","title":"Comida"})), Some((s("Nuevo: Comida (widget)"), None, s("resumen?widget=3"))));
        assert_eq!(of("delete_widget", json!({"id":"Widget/p3"}), json!({"id":"Widget/p3","title":"Comida"})), Some((s("Eliminado: Comida (widget)"), None, s("resumen"))));
        assert_eq!(of("arrange_dashboard", json!({}), json!([])), Some((s("Actualizado: acomodo de Resumen"), None, s("resumen"))));
        assert_eq!(of("get_transactions", json!({}), json!({})), None);
        assert_eq!(of("nope", json!({}), json!({})), None);
    }
}
