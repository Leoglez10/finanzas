//! Tools added after the first set: transfers, account editing, loans, investments, family and reports.

use super::*;
pub(super) fn specs() -> Vec<ToolSpec> {
    let date = json!({"type":"string","description":"YYYY-MM-DD"});
    let text = |d: &str| json!({"type":"string","description":d});
    vec![
        spec("save_transfer", "Move money between two own accounts (paying a credit card from a bank account, saving, cash withdrawal). It is neither income nor spending, except that a transfer to or from an off-budget account may take a categoryId, which counts it against that category. Pass id (either side) to rewrite an existing transfer. delete_transaction on one side removes both.",
            json!({"id":text("LedgerEntry id of an existing transfer"),"fromAccountId":text("Account the money leaves"),"toAccountId":text("Account the money reaches"),"amount":{"type":"number","exclusiveMinimum":0},"date":date,"notes":text("Optional note"),"categoryId":{"type":["string","null"],"description":"Only when one account is off budget; when rewriting, omitted keeps the current one and null removes it"}}),
            &["fromAccountId","toAccountId","amount","date"], false, false),
        spec("update_account", "Rename an account, change its type, close or reopen it, or take it off budget. Only the given fields change. type credit starts with empty card terms (see set_card_terms).",
            json!({"accountId":text("Account id"),"name":text("New name"),"type":{"type":"string","enum":service::AccountType::NAMES},"offBudget":{"type":"boolean"},"closed":{"type":"boolean"},"lastFour":text("Last four digits of its debit or credit card")}),
            &["accountId"], false, false),
        spec("delete_account", "Delete an account that has no movements or scheduled payments; otherwise close it with update_account.",
            json!({"accountId":text("Account id")}), &["accountId"], false, true),
        spec("save_loan", "Set the data of a loan account: original amount, yearly rate in percent, monthly payment, term and start. The account must be of type loan (update_account). An account with no movements starts owing the principal. Payments are transfers into the account (save_transfer). Replaces the previous data; remove=true deletes it.",
            json!({"accountId":text("Account id"),"principal":{"type":"number","exclusiveMinimum":0},"annualRate":{"type":"number","minimum":0,"maximum":1000},"monthlyPayment":{"type":"number","exclusiveMinimum":0},"termMonths":{"type":"integer","minimum":1,"maximum":600},"startDate":date,"remove":{"type":"boolean"}}),
            &["accountId"], false, true),
        spec("save_investment_value", "Record what an investment account is worth on a day (default today). Money put in or taken out is a transfer, not a value. remove=true deletes that day.",
            json!({"accountId":text("Account id"),"value":{"type":"number","minimum":0},"date":date,"remove":{"type":"boolean"}}),
            &["accountId"], false, true),
        spec("get_assets", "Loans (owed, paid, months left, end date, interest left) and investments (contributed, current value, gain, history). extraPayment shows what paying that much more each month changes.",
            json!({"extraPayment":{"type":"number","minimum":0}}), &[], true, false),
        spec("save_family_member", "Add a family member, or rename one when id is supplied.", json!({"id":text("FamilyMember id"),"name":text("Name")}), &["name"], false, false),
        spec("delete_family_member", "Delete a family member who has no charges, cards or subscriptions.", json!({"id":text("FamilyMember id")}), &["id"], false, true),
        spec("save_family_card", "Add a family member's own card, or their cash with cash=true, or edit one when id is supplied (omitting lastFour clears it).",
            json!({"cash":{"type":"boolean","description":"New entry is their cash, not a card (default false); it has no digits and cannot change later"},"memberId":text("FamilyMember id"),"id":text("FamilyCard id"),"alias":text("Name of the card; never the full number"),"lastFour":text("Last four digits")}), &["memberId","alias"], false, false),
        spec("delete_family_card", "Delete a family card with no charges or subscriptions.", json!({"memberId":text("FamilyMember id"),"id":text("FamilyCard id")}), &["memberId","id"], false, true),
        spec("save_family_charge", "Record a family member's expense, paid with your own account (accountId, creates the movement and they owe it to you) or their card (cardId). With accountId fill it like add_transaction: name is the store, and product, shop, categoryId and notes describe the purchase. With id, edits only what is given besides name and amount; how it was paid cannot change. When their card or cash pays, shares and categoryId say whose it is; omitted in an edit, the current ones stay.",
            json!({"shares":shares_schema(),"categoryId":{"type":["string","null"],"description":"With accountId, category of the movement; with cardId, category of your part"},"memberId":text("FamilyMember id"),"id":text("FamilyCharge id"),"name":text("With accountId, the store as in payee (H&M), never the product; with cardId, the concept"),"product":text("What was bought (Playera). Only with accountId"),"shop":{"type":["string","null"],"enum":["amazon","mercadolibre","online","physical",null],"description":"Where it was bought. Only with accountId"},"notes":text("Only with accountId"),"amount":{"type":"number","exclusiveMinimum":0},"date":date,"accountId":text("Your account"),"cardId":text("Their card")}),
            &["memberId","name","amount"], false, false),
        spec("delete_family_charge", "Delete a family expense together with the movements it recorded.", json!({"memberId":text("FamilyMember id"),"id":text("FamilyCharge id")}), &["memberId","id"], false, true),
        spec("set_family_reimbursed", "Mark that a family member paid an expense back (with accountId, also records the money coming in). paid=false undoes it.",
            json!({"memberId":text("FamilyMember id"),"id":text("FamilyCharge id"),"paid":{"type":"boolean","default":true},"date":date,"accountId":text("Account the money reached")}), &["memberId","id"], false, true),
        spec("get_subscriptions", "Every recurring payment with its monthly and yearly cost, next date and the previous price when it changed. Totals, monthly and yearly count only what the user pays; amount is the whole charge and paidBy who pays the rest; covered is your part of what a family member pays, and coveredMonthly their sum per month.", json!({}), &[], true, false),
        spec("get_report", "Twelve months of income, spending and net worth, plus the chosen month against the one before by category, and by payee, and net worth at the end of each day of that month. Transfers and opening balances are left out. covered is your part of what family members paid: it is not in spending or current, so your cost of living is both added.",
            json!({"month":text("YYYY-MM, default the current one")}), &[], true, false),
        spec("get_calendar", "Card cut and due days, loan payments and scheduled movements of a month. kind family is paid by the family member in payer, with its full amount: it does not leave your accounts. A card payment has what is left of the closed statement, or with estimated what the open one adds up to so far; null further ahead.", json!({"month":text("YYYY-MM, default the current one")}), &[], true, false),
        spec("restore_wish", "Take a wish out of the archive (its reservation is not brought back). A completed goal cannot be restored.", json!({"id":text("Wish id")}), &["id"], false, false),
        spec("restore_schedule", "Put a scheduled payment back where it was, for example after skip_schedule: nextDate is its previousNextDate. completed=true marks it finished. A deleted schedule is recreated with save_schedule.",
            json!({"id":text("Schedule id"),"nextDate":date,"completed":{"type":"boolean","default":false}}), &["id","nextDate"], false, false),
        spec("post_family_subscription", "Record a family member's subscription charge now (the next occurrence), like post_schedule. Returns the charge.", json!({"memberId":text("FamilyMember id"),"id":text("Schedule id of the subscription")}), &["memberId","id"], false, false),
        spec("stop_family_subscription", "Stop a family member's subscription: no future charges, recorded ones stay. Use delete_family_subscription to remove it entirely.", json!({"memberId":text("FamilyMember id"),"id":text("Schedule id of the subscription")}), &["memberId","id"], false, true),
        spec("get_debit_cards", "Accounts marked as debit cards: value is the last four digits, or hidden when the account is kept out of the Tarjetas screen.", json!({}), &[], true, false),
        spec("set_debit_card", "Mark an account as a debit card with its last four digits, or hidden to keep it out of Tarjetas; value null removes the mark.", json!({"accountId":text("Account id"),"value":{"type":["string","null"],"description":"Four digits, hidden, or null"}}), &["accountId"], false, false),
        spec("list_logos", "Names (lowercase, no accents) of the merchants and subscriptions that have their own image.", json!({}), &[], true, false),
        spec("set_logo", "Give a merchant or subscription its own image, shown wherever that exact name appears (movements, payments, subscriptions). The app already draws an icon for well-known brands and by kind of purchase, so use it when that is missing: after recording a purchase in a store without one, set it without being asked (list_logos has the names already done). Prefer an SVG link (light and sharp), then a PNG of about 128 px; PNG, JPEG, WebP or SVG up to 512 KB. Pass exactly one of imageUrl, imagePath or remove. The image is downloaded once and kept in the user's data.",
            json!({"name":text("Merchant or subscription name as recorded"),"imageUrl":text("https link to the image file itself"),"imagePath":text("Absolute path of an image on this computer"),"remove":{"type":"boolean","description":"true goes back to the app's icon"}}), &["name"], false, true),
        spec("export_csv", "All movements as CSV text.", json!({}), &[], true, false),
        spec("create_pocket", "Create a cajita: money set aside inside an account, kept out of the budget so it is not counted as spendable. Fill or empty it with save_transfer; close it with update_account once empty. list_accounts shows each cajita with pocketOf.", json!({"accountId":text("Account that holds it"),"name":text("Name")}), &["accountId","name"], false, false),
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
            let category = a.id("categoryId", "Category")?;
            let (out, into) = match existing {
                Some(entry) => {
                    // Omitted keeps the category while the transfer still crosses the budget; null removes it.
                    let off = |id| Ok::<_, ToolError>(store.get_account(id).map_err(|e| ToolError(e.to_string()))?.is_some_and(|a| a.off_budget));
                    let category = match category {
                        None if !a.0.get("categoryId").is_some_and(Value::is_null) && off(from)? != off(to)? =>
                            store.entry_row(entry).map_err(|e| ToolError(e.to_string()))?.and_then(|r| r.transfer_category_id),
                        c => c,
                    };
                    service::update_transfer(store, entry, from, to, amount, date, notes, category).map_err(missing("id"))?
                }
                None => service::add_transfer(store, from, to, amount, date, notes, category).map_err(missing("fromAccountId"))?,
            };
            json!({"from": entry_json(out), "to": entry_json(into)})
        }
        "update_account" => {
            let n = account(a, store)?;
            let kind = a.optional_string("type")?.map(|t| service::AccountType::parse(t).ok_or_else(|| ToolError(format!("type: expected one of {}", service::AccountType::NAMES.join(", "))))).transpose()?;
            let edit = service::AccountEdit { name: a.optional_string("name")?.map(str::to_owned), kind, off_budget: a.bool("offBudget")?, closed: a.bool("closed")?,
                last_four: a.optional_string("lastFour")?.map(str::to_owned) };
            service::edit_account(store, n, edit).map_err(err)?;
            account_json(store, n)?
        }
        "create_pocket" => {
            let n = account(a, store)?;
            let pocket = service::create_pocket(store, n, a.required_string("name")?).map_err(err)?;
            account_json(store, pocket.id)?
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
        "save_family_member" => {
            let name = a.required_string("name")?;
            let n = match a.id("id", "FamilyMember")? {
                Some(n) => { service::rename_family_member(store, n, name).map_err(missing("id"))?; n }
                None if name.trim().is_empty() => return Err(ToolError("name: must not be empty".into())),
                None => store.add_family_member(name).map_err(err)?.id,
            };
            json!({"id": id("FamilyMember", n), "name": name.trim()})
        }
        "delete_family_member" => {
            let n = required_id(a, "id", "FamilyMember")?;
            service::delete_family_member(store, n).map_err(missing("id"))?;
            json!({"deleted": id("FamilyMember", n)})
        }
        "save_family_card" => {
            let member = member_id(a, store)?;
            let alias = a.required_string("alias")?;
            let digits = a.optional_string("lastFour")?;
            let cash = a.bool("cash")?;
            let card = match a.id("id", "FamilyCard")? {
                Some(_) if cash.is_some() => return Err(ToolError("cash: only when adding".into())),
                None if cash == Some(true) && digits.is_some() => return Err(ToolError("lastFour: cash has no digits".into())),
                None if cash == Some(true) => service::add_family_cash(store, member, alias).map_err(err)?,
                Some(n) => service::update_family_card(store, member, n, alias, digits).map_err(missing("id"))?,
                None => service::add_family_card(store, member, alias, digits).map_err(err)?,
            };
            json!({"id": id("FamilyCard", card.id), "alias": card.alias, "cash": card.cash})
        }
        "delete_family_card" => {
            let member = member_id(a, store)?;
            let n = required_id(a, "id", "FamilyCard")?;
            service::delete_family_card(store, member, n).map_err(missing("id"))?;
            json!({"deleted": id("FamilyCard", n)})
        }
        "save_family_charge" => {
            let member = member_id(a, store)?;
            let name = a.required_string("name")?.to_owned();
            let amount = a.cents("amount")?;
            let date = a.optional_date("date")?;
            let editing = a.id("id", "FamilyCharge")?;
            let current = store.family_charges(member).map_err(err)?.into_iter().find(|c| Some(c.id) == editing);
            let own = current.as_ref().map_or(a.0.get("accountId").is_some(), |c| c.entry_id.is_some());
            let mut split = split(a, || Ok(current.map(|c| service::Split { category_id: c.category_id, shares: c.shares })))?;
            // Everything is checked before the charge is saved.
            let bought = if own {
                if let Some(s) = &mut split { s.category_id = None; }
                service::EntryChanges {
                    category_id: a.0.get("categoryId").map(|_| category(a, store)).transpose()?, product: a.optional_string("product")?.map(str::to_owned),
                    shop: a.0.get("shop").map(|_| shop(a)).transpose()?, notes: a.optional_string("notes")?.map(str::to_owned), ..Default::default()
                }
            } else if ["product", "shop", "notes"].iter().any(|k| a.0.get(k).is_some()) {
                return Err(ToolError("product, shop and notes describe the movement of your own account (accountId); with cardId, say it in name".into()));
            } else { service::EntryChanges::default() };
            let charge = match editing {
                Some(n) => {
                    // Without a date the charge keeps its own.
                    let date = date.or_else(|| store.family_charges(member).ok()?.into_iter().find(|c| c.id == n).map(|c| c.date)).unwrap_or(today);
                    service::update_family_charge(store, member, n, service::ChargeEdit { date, name, amount, split }).map_err(missing("id"))?
                }
                None => {
                    let payment = match (a.id("accountId", "Account")?, a.id("cardId", "FamilyCard")?) {
                        (Some(account_id), None) => service::FamilyPayment::Personal { account_id },
                        (None, Some(card_id)) => service::FamilyPayment::External { card_id },
                        _ => return Err(ToolError("give exactly one of accountId or cardId".into())),
                    };
                    service::add_family_charge(store, member, service::FamilyChargeDraft { split, date: date.unwrap_or(today), name, amount, payment }).map_err(missing("accountId"))?
                }
            };
            if let Some(entry) = charge.entry_id { service::update_entry(store, entry, bought).map_err(err)?; }
            let charge = store.family_charges(member).map_err(err)?.into_iter().find(|c| c.id == charge.id).unwrap_or(charge);
            charge_json(&charge)
        }
        "delete_family_charge" => {
            let member = member_id(a, store)?;
            let n = required_id(a, "id", "FamilyCharge")?;
            service::delete_family_charge(store, member, n).map_err(missing("id"))?;
            json!({"deleted": id("FamilyCharge", n)})
        }
        "set_family_reimbursed" => {
            let member = member_id(a, store)?;
            let n = required_id(a, "id", "FamilyCharge")?;
            let paid = if a.bool("paid")?.unwrap_or(true) {
                Some(service::Reimbursement { date: a.optional_date("date")?.unwrap_or(today), account_id: a.id("accountId", "Account")? })
            } else { None };
            charge_json(&service::set_family_reimbursed(store, member, n, paid).map_err(missing("id"))?)
        }
        "get_subscriptions" => {
            let list = service::subscriptions(store).map_err(err)?;
            let total = |f: fn(&service::SubscriptionView) -> i64| dec(list.iter().filter(|s| s.mine).map(f).sum());
            json!({"monthly": total(|s| s.monthly), "yearly": total(|s| s.yearly), "coveredMonthly": dec(list.iter().map(|s| s.covered_monthly).sum()), "subscriptions": list.iter().map(|s| json!({"id":id("Schedule",s.schedule_id),"name":s.name,
                "amount":dec(s.amount),"monthly":dec(s.monthly),"yearly":dec(s.yearly),"nextDate":s.next_date.map(|d| d.to_string()),"account":s.account,
                "previousAmount":s.previous.map(dec),"familyMember":s.member,"paidByYou":s.mine,"covered":dec(s.covered),"paidBy":super::help_json(s.help.as_ref())})).collect::<Vec<_>>()})
        }
        "get_report" => {
            let date = month_day(a, today)?;
            let report = service::report(store, date).map_err(err)?;
            // The service gives the whole year; a month of days is enough to read and asks for another month when not.
            let month = date.format("%Y-%m").to_string();
            json!({"days": report.days.iter().filter(|d| d.date.format("%Y-%m").to_string() == month).map(|d| json!({"date":d.date.to_string(),"netWorth":dec(d.net_worth)})).collect::<Vec<_>>(),
                "coveredBy": report.covered_by.iter().map(|c| json!({"name":c.name,"amount":dec(c.amount)})).collect::<Vec<_>>(),
                "months": report.months.iter().map(|m| json!({"month":m.month,"income":dec(m.income),"spending":dec(m.spending),"netWorth":dec(m.net_worth),"covered":dec(m.covered)})).collect::<Vec<_>>(),
                "categories": report.categories.iter().map(|c| json!({"name":c.name,"current":dec(c.current),"previous":dec(c.previous),"covered":dec(c.covered),"previousCovered":dec(c.previous_covered)})).collect::<Vec<_>>(),
                "payees": report.payees.iter().map(|p| json!({"name":p.name,"amount":dec(p.amount),"count":p.count})).collect::<Vec<_>>()})
        }
        "get_calendar" => {
            let events = service::calendar(store, month_day(a, today)?, today).map_err(err)?;
            json!(events.iter().map(|e| {
                let mut event = json!({"date":e.date.to_string(),"kind":e.kind,"name":e.name,"amount":e.amount.map(dec),"payer":e.payer});
                if e.estimated { event["estimated"] = json!(true); }
                event
            }).collect::<Vec<_>>())
        }
        "restore_wish" => {
            let n = required_id(a, "id", "Wish")?;
            wish_json(service::unarchive_wish(store, n).map_err(missing("id"))?)
        }
        "restore_schedule" => {
            let n = required_id(a, "id", "Schedule")?;
            let mut s = store.get_schedule(n).map_err(err)?.ok_or_else(|| ToolError("id: not found".into()))?;
            s.next_date = Some(a.date("nextDate")?);
            s.completed = a.bool("completed")?.unwrap_or(false);
            store.update_schedule(&s).map_err(err)?;
            schedule_by_id(store, n)?
        }
        "post_family_subscription" => {
            let member = member_id(a, store)?;
            let n = required_id(a, "id", "Schedule")?;
            charge_json(&service::post_family_subscription(store, member, n).map_err(missing("id"))?)
        }
        "stop_family_subscription" => {
            let member = member_id(a, store)?;
            let n = required_id(a, "id", "Schedule")?;
            service::stop_family_subscription(store, member, n).map_err(missing("id"))?;
            json!({"stopped": id("Schedule", n)})
        }
        "get_debit_cards" => {
            let mut cards: Vec<_> = service::debit_cards(store).map_err(err)?.into_iter().collect();
            cards.sort();
            json!(cards.into_iter().map(|(n, value)| json!({"accountId": id("Account", n), "value": value})).collect::<Vec<_>>())
        }
        "set_debit_card" => {
            let n = account(a, store)?;
            service::set_debit_card(store, n, a.optional_string("value")?).map_err(err)?;
            json!({"accountId": id("Account", n), "value": a.optional_string("value")?})
        }
        "list_logos" => json!(service::logos(store).map_err(err)?.into_keys().collect::<std::collections::BTreeSet<_>>()),
        "set_logo" => {
            let name = a.required_string("name")?;
            let image = match (a.optional_string("imageUrl")?, a.optional_string("imagePath")?, a.bool("remove")? == Some(true)) {
                (Some(url), None, false) => Some(service::download_image(url).map_err(|e| ToolError(format!("imageUrl: {e}")))?),
                (None, Some(path), false) => Some(read_image(path)?),
                (None, None, true) => None,
                _ => return Err(ToolError("Pass exactly one of imageUrl, imagePath or remove".into())),
            };
            service::set_logo(store, name, image.as_deref()).map_err(err)?;
            json!({"name":name,"hasLogo":image.is_some()})
        }
        "export_csv" => json!({"csv": service::export_csv(store).map_err(err)?}),
        _ => return prefs::call(store, name, a, today),
    })
}

pub(super) fn charge_json(c: &finanzas_core::store::FamilyCharge) -> Value {
    json!({"id":id("FamilyCharge",c.id),"date":c.date.to_string(),"name":c.name,"product":c.product,"transactionId":oid("LedgerEntry",c.entry_id),"amount":dec(c.amount),"paidWith":c.payment_label,
        "ownMoney":c.entry_id.is_some(),"reimbursedDate":c.reimbursed_date.map(|d| d.to_string()),
        "categoryId":oid("Category",c.category_id),"shares":shares_json(&c.shares)})
}

pub(super) fn shares_schema() -> Value {
    json!({"type":"array","description":"Fixed parts of the amount; the rest belongs to whoever pays. [] removes the split.","items":{"type":"object","additionalProperties":false,
        "properties":{"memberId":{"type":["string","null"],"description":"FamilyMember id; null is you"},"amount":{"type":"number","exclusiveMinimum":0}},"required":["memberId","amount"]}})
}
pub(super) fn shares_json(shares: &[finanzas_core::store::FamilyShare]) -> Value {
    json!(shares.iter().map(|s| json!({"memberId":oid("FamilyMember",s.member_id),"amount":dec(s.amount)})).collect::<Vec<_>>())
}
/// The split the call asks for. The key that is missing keeps its `current` value; with neither, nothing changes.
pub(super) fn split(a: &Args, current: impl FnOnce() -> Result<Option<service::Split>, ToolError>) -> Result<Option<service::Split>, ToolError> {
    let (shares, category) = (a.0.get("shares"), a.0.get("categoryId"));
    if shares.is_none() && category.is_none() { return Ok(None); }
    let mut split = current()?.unwrap_or_default();
    if category.is_some() { split.category_id = a.id("categoryId", "Category")?; }
    if let Some(list) = shares {
        let list = list.as_array().ok_or_else(|| ToolError("shares: expected an array".into()))?;
        split.shares = list.iter().map(|v| {
            // Guessing that a part without memberId is yours would hide a mistake.
            if v.get("memberId").is_none() { return Err(ToolError("shares: memberId is required (null is you)".into())); }
            let s = Args(v);
            Ok(finanzas_core::store::FamilyShare { member_id: s.id("memberId", "FamilyMember")?, amount: s.cents("amount")? })
        }).collect::<Result<_, _>>()?;
    }
    Ok(Some(split))
}

/// The first day of `month`, or today.
fn month_day(a: &Args, today: NaiveDate) -> Result<NaiveDate, ToolError> {
    match a.optional_string("month")? {
        None => Ok(today),
        Some(text) => NaiveDate::parse_from_str(&format!("{text}-01"), "%Y-%m-%d").map_err(|_| ToolError("month: expected YYYY-MM".into())),
    }
}
