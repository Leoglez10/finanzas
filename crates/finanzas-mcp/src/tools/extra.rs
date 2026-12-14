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
        spec("save_loan", "Set the data of a loan account: original amount, yearly rate in percent, monthly payment, term and start. An account with no movements starts owing the principal. Payments are transfers into the account (save_transfer). Replaces the previous data; remove=true deletes it.",
            json!({"accountId":text("Account id"),"principal":{"type":"number","exclusiveMinimum":0},"annualRate":{"type":"number","minimum":0,"maximum":1000},"monthlyPayment":{"type":"number","exclusiveMinimum":0},"termMonths":{"type":"integer","minimum":1,"maximum":600},"startDate":date,"remove":{"type":"boolean"}}),
            &["accountId"], false, true),
        spec("save_investment_value", "Record what an investment account is worth on a day (default today). Money put in or taken out is a transfer, not a value. remove=true deletes that day.",
            json!({"accountId":text("Account id"),"value":{"type":"number","minimum":0},"date":date,"remove":{"type":"boolean"}}),
            &["accountId"], false, true),
        spec("get_assets", "Loans (owed, paid, months left, end date, interest left) and investments (contributed, current value, gain, history). extraPayment shows what paying that much more each month changes.",
            json!({"extraPayment":{"type":"number","minimum":0}}), &[], true, false),
    ]
}

pub(super) fn call(store: &mut Store, name: &str, a: &Args, today: NaiveDate) -> Result<Value, ToolError> {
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
        "save_loan" => {
            let n = account(a, store)?;
            let terms = if a.bool("remove")?.unwrap_or(false) { None } else {
                Some(service::LoanTerms {
                    principal: a.cents("principal")?,
                    annual_rate: percent(a, "annualRate", 1000)?.unwrap_or(0),
                    monthly_payment: a.cents("monthlyPayment")?,
                    term_months: if a.0.get("termMonths").is_some() { Some(a.int("termMonths", 0, 1, 600)? as u32) } else { None },
                    start_date: a.optional_date("startDate")?.unwrap_or(today),
                })
            };
            service::set_loan(store, n, terms).map_err(err)?;
            account_json(store, n)?
        }
        "save_investment_value" => {
            let n = account(a, store)?;
            let date = a.optional_date("date")?.unwrap_or(today);
            let value = if a.bool("remove")?.unwrap_or(false) { None } else { Some(a.cents("value")?) };
            service::set_investment_value(store, n, date, value).map_err(err)?;
            json!({"accountId": id("Account", n), "date": date.to_string(), "value": value.map(dec)})
        }
        "get_assets" => {
            let extra = if a.0.get("extraPayment").is_some() { a.cents("extraPayment")? } else { 0 };
            let all = service::assets(store, today, extra).map_err(err)?;
            json!({
                "loans": all.loans.iter().map(|l| json!({"accountId":id("Account",l.account_id),"name":l.name,"principal":dec(l.terms.principal),"owed":dec(l.owed),"paid":dec(l.paid),
                    "annualRate":dec(l.terms.annual_rate),"monthlyPayment":dec(l.terms.monthly_payment),"termMonths":l.terms.term_months,"startDate":l.terms.start_date.to_string(),
                    "monthsLeft":l.payoff.as_ref().map(|p| p.months),"endDate":l.payoff.as_ref().map(|p| p.end_date.to_string()),"interestLeft":l.payoff.as_ref().map(|p| dec(p.interest))})).collect::<Vec<_>>(),
                "investments": all.investments.iter().map(|v| json!({"accountId":id("Account",v.account_id),"name":v.name,"contributed":dec(v.contributed),"value":dec(v.value),"gain":dec(v.gain),
                    "history":v.history.iter().map(|p| json!({"date":p.date.to_string(),"value":dec(p.value)})).collect::<Vec<_>>()})).collect::<Vec<_>>()
            })
        }
        _ => return Err(ToolError(format!("Unknown tool: {name}"))),
    })
}
