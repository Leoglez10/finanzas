//! Tools added after the first set: transfers, account editing, loans, investments, family and reports.

use super::*;

pub(super) fn specs() -> Vec<ToolSpec> {
    let date = json!({"type":"string","description":"YYYY-MM-DD"});
    let text = |d: &str| json!({"type":"string","description":d});
    vec![
        spec("save_transfer", "Move money between two own accounts (paying a credit card from a bank account, saving, cash withdrawal). It is neither income nor spending. Pass id (either side) to rewrite an existing transfer. delete_transaction on one side removes both.",
            json!({"id":text("LedgerEntry id of an existing transfer"),"fromAccountId":text("Account the money leaves"),"toAccountId":text("Account the money reaches"),"amount":{"type":"number","exclusiveMinimum":0},"date":date,"notes":text("Optional note")}),
            &["fromAccountId","toAccountId","amount","date"], false, false),
        spec("update_account", "Rename an account, change its type, close or reopen it, or take it off budget. Only the given fields change. type credit starts with empty card terms (see set_card_terms).",
            json!({"accountId":text("Account id"),"name":text("New name"),"type":{"type":"string","enum":service::AccountType::NAMES},"offBudget":{"type":"boolean"},"closed":{"type":"boolean"},"lastFour":text("Last four digits of its debit card")}),
            &["accountId"], false, false),
        spec("delete_account", "Delete an account that has no movements or scheduled payments; otherwise close it with update_account.",
            json!({"accountId":text("Account id")}), &["accountId"], false, true),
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
        "update_account" => {
            let n = account(a, store)?;
            let kind = a.optional_string("type")?.map(|t| service::AccountType::parse(t).ok_or_else(|| ToolError(format!("type: expected one of {}", service::AccountType::NAMES.join(", "))))).transpose()?;
            let digits = a.optional_string("lastFour")?.map(str::to_owned);
            let edit = service::AccountEdit { name: a.optional_string("name")?.map(str::to_owned), kind, off_budget: a.bool("offBudget")?, closed: a.bool("closed")? };
            service::edit_account(store, n, edit).map_err(err)?;
            if let Some(digits) = digits { service::set_debit_card(store, n, Some(&digits)).map_err(err)?; }
            account_json(store, n)?
        }
        "delete_account" => {
            let n = account(a, store)?;
            let before = account_json(store, n)?;
            service::delete_account(store, n).map_err(err)?;
            json!({"deleted": before})
        }
        _ => return Err(ToolError(format!("Unknown tool: {name}"))),
    })
}
