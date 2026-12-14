//! Tools added after the first set: transfers, account editing, loans, investments, family and reports.

use super::*;

pub(super) fn specs() -> Vec<ToolSpec> {
    let date = json!({"type":"string","description":"YYYY-MM-DD"});
    let text = |d: &str| json!({"type":"string","description":d});
    vec![
        spec("save_transfer", "Move money between two own accounts (paying a credit card from a bank account, saving, cash withdrawal). It is neither income nor spending. Pass id (either side) to rewrite an existing transfer. delete_transaction on one side removes both.",
            json!({"id":text("LedgerEntry id of an existing transfer"),"fromAccountId":text("Account the money leaves"),"toAccountId":text("Account the money reaches"),"amount":{"type":"number","exclusiveMinimum":0},"date":date,"notes":text("Optional note")}),
            &["fromAccountId","toAccountId","amount","date"], false, false),
    ]
}

pub(super) fn call(store: &mut Store, name: &str, a: &Args, _today: NaiveDate) -> Result<Value, ToolError> {
    Ok(match name {
        "save_transfer" => {
            let existing = a.id("id", "LedgerEntry")?;
            let from = required_id(a, "fromAccountId", "Account")?;
            let to = required_id(a, "toAccountId", "Account")?;
            let amount = a.cents("amount")?;
            let date = a.date("date")?;
            let notes = a.optional_string("notes")?.unwrap_or("");
            let (out, into) = match existing {
                Some(entry) => service::update_transfer(store, entry, from, to, amount, date, notes).map_err(missing("id"))?,
                None => service::add_transfer(store, from, to, amount, date, notes).map_err(missing("fromAccountId"))?,
            };
            json!({"from": entry_json(out), "to": entry_json(into)})
        }
        _ => return Err(ToolError(format!("Unknown tool: {name}"))),
    })
}
