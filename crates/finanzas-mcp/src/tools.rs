use chrono::NaiveDate;
use finanzas_core::{service, settings::Settings, store::{EntryFilter, Store}, Shop};
use serde_json::{json, Value};
use crate::args::Args;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{0}")]
pub struct ToolError(pub String);
#[derive(Debug)]
pub struct ToolSpec { pub name: &'static str, pub description: &'static str, pub input_schema: Value, pub read_only: bool, pub destructive: bool }
mod extra;
mod prefs;
mod widgets;
fn schema(properties: Value, required: &[&str]) -> Value { json!({"type":"object","properties":properties,"required":required}) }
fn spec(name: &'static str, description: &'static str, properties: Value, required: &[&str], read_only: bool, destructive: bool) -> ToolSpec {
    let mut properties = properties;
    properties.as_object_mut().expect("tool properties are an object").insert("perfil".into(), json!({"type":"string","description":"Profile whose data to use: personal (default) or a profile created in the app, e.g. negocio"}));
    ToolSpec { name, description, input_schema: schema(properties, required), read_only, destructive }
}
pub fn specs() -> Vec<ToolSpec> {
    let date = json!({"type":"string","description":"YYYY-MM-DD"});
    let month = json!({"type":"string","description":"YYYY-MM"});
    let amount = json!({"type":"number","description":"Decimal currency units, max 2 decimals; negative = outflow"});
    let product = json!({"type":"string","description":"What was bought, short and readable (Philips OneBlade, 2 cuchillas), not the full listing title. Not for services or transfers"});
    let shop = json!({"type":["string","null"],"enum":["amazon","mercadolibre","online","physical",null],"description":"Where it was bought: amazon, mercadolibre, online (any other website or app) or physical (in person). Omitted or null: recognized from the payee name when it is Amazon or Mercado Libre"});
    let mut tools = vec![
        spec("list_accounts", "List all accounts with id, name, off-budget/closed flags, current balance and look (icon, color, hasImage).", json!({}), &[], true, false),
        spec("get_transactions", "Get transactions in a date range (newest first), optionally for one account and/or category, or matching a text. Amounts: negative = outflow.", json!({"accountId":{"type":"string","description":"Account id; all accounts if omitted"},"startDate":date,"endDate":date,"categoryId":{"type":"string","description":"Only transactions in this category"},"search":{"type":"string","description":"Text in the payee, product, category or notes; ignores case and accents"},"limit":{"type":"integer","minimum":1,"maximum":1000,"description":"Max rows (default 100, max 1000)"}}), &["startDate","endDate"], true, false),
        spec("list_categories", "List category groups with their categories (ids, hidden and income flags).", json!({}), &[], true, false),
        spec("get_budget_month", "Envelope budget for a month: cash (money in the budget accounts), toBudget (the part of it in no category yet), income, uncategorizedIncome (money in without a category: in cash, not in income), and per category the assigned, spent and available amounts, plus onCard (bought with cards kept off the budget; it counts when the card is paid). toBudget does not know about debts or payments due: to say what the user can spend, use free from suggest_budget.", json!({"month":month}), &["month"], true, false),
        spec("suggest_budget", "The current month proposed from debts, payments due, who pays them and usual spending. Changes nothing: apply it with set_budget_amount, sending assign as amount, once the user agrees. categories: assigned now, assign (the new total) and why, each reason with kind (overspent, fixed, debt = what avoids interest, usual, extra = the rest of a debt) and amount. free is what the user can really spend after everything owed or due; short is how much is missing. unplaced has no category to go to. paidByOthers and owedToUser are only to mention, never count them. payDebtsWith is the category to send in the save_transfer that pays a card, so the money set aside is the one used. historyMonths 0 means there is no usual spending yet.", json!({}), &[], true, false),
        spec("spending_by_category", "Total outflows per category in a date range, largest first. Inflows are excluded, and so are off-budget accounts unless includeOffBudget is true.", json!({"startDate":date,"endDate":date,"includeOffBudget":{"type":"boolean","description":"Also count off-budget accounts (default false)"}}), &["startDate","endDate"], true, false),
        spec("add_transaction", "Add a transaction to an account. The payee is given by name: an existing payee is reused (case-insensitive), otherwise it is created. Without categoryId, the category last used with that payee is applied. For a purchase, give the store as payee, and product and shop. Cleared by default. Returns the transaction.", json!({"accountId":{"type":"string","description":"Account id (see list_accounts)"},"date":date,"amount":amount,"payee":{"type":"string","description":"Payee name"},"categoryId":{"type":"string","description":"Category id (see list_categories)"},"product":product.clone(),"shop":shop.clone(),"notes":{"type":"string","description":"Anything else worth remembering"},"cleared":{"type":"boolean","description":"Mark as cleared (default true)"}}), &["accountId","date","amount"], false, false),
        spec("update_transaction", "Change fields of an existing transaction; only the fields given are changed, at least one is required. The payee is given by name (reused case-insensitively, created if new).", json!({"id":{"type":"string","description":"Transaction id (see get_transactions)"},"date":date,"amount":amount,"payee":{"type":"string","description":"Payee name (non-empty)"},"accountId":{"type":"string","description":"Move it to this account"},"categoryId":{"type":["string","null"],"description":"Category id; null leaves it without category"},"product":{"type":"string","description":"What was bought; empty string clears it"},"shop":shop.clone(),"notes":{"type":"string","description":"Empty string clears the notes"},"cleared":{"type":"boolean"}}), &["id"], false, false),
        spec("delete_transaction", "Permanently delete a transaction by id. Returns the deleted transaction.", json!({"id":{"type":"string","description":"Transaction id (see get_transactions)"}}), &["id"], false, true),
        spec("set_budget_amount", "Set the amount assigned to an expense category for a month. Income categories cannot be budgeted. Returns the resulting assigned amount.", json!({"month":month,"categoryId":{"type":"string","description":"Expense category id (see list_categories)"},"amount":{"type":"number","minimum":0,"description":"Decimal currency units, 0 or more, max 2 decimals"}}), &["month","categoryId","amount"], false, false),
        spec("list_schedules", "List scheduled payments with id, name, payee, account, amount, myShare (what the user pays of it) and paidBy (who pays the rest), frequency, interval, next date, completed and auto-post flags.", json!({}), &[], true, false),
        spec("skip_schedule", "Skip the next occurrence of a scheduled payment once, or with `through` keep skipping every occurrence dated on or before that day (max 500 skips per call). Completed schedules cannot be skipped.", json!({"id":{"type":"string","description":"Schedule id (see list_schedules)"},"through":{"type":"string","description":"YYYY-MM-DD; skip all occurrences up to and including this date"}}), &["id"], false, false),
        spec("list_wishes", "List wishes and current-month affordability evaluations. myShare is what the user still has to pay; paidBy is who pays the rest. Amounts are decimal currency units.", json!({"includeArchived":{"type":"boolean","description":"Include archived wishes (default false)"}}), &[], true, false),
        spec("save_wish", "Create a wish or replace details when id is supplied. Changing category releases funds. Does not record a purchase.", json!({"id":{"type":"string"},"name":{"type":"string"},"price":{"type":"number","exclusiveMinimum":0},"url":{"type":"string","description":"HTTP(S) link; default empty"},"notes":{"type":"string"},"categoryId":{"type":["string","null"],"description":"Expense category; omitted/null clears it"},"kind":{"type":"string","enum":["compra","viaje","experiencia","fondo"],"description":"Goal type; default compra"},"targetDate":{"type":["string","null"],"description":"YYYY-MM-DD the goal is for; omitted/null clears it"},"items":{"type":"array","description":"Line items (flight, hotel…); their sum becomes the price. Omitted keeps the current items; [] removes them. Send an item's id to keep it.","items":{"type":"object","properties":{"id":{"type":"string"},"name":{"type":"string"},"amount":{"type":"number","exclusiveMinimum":0},"paid":{"type":"boolean"}},"required":["name","amount"]}}}), &["name","price"], false, false),
        spec("reserve_wish", "Set absolute reserved amount, not a delta. Zero releases funds. Partial reservations allowed; increases require unreserved current-month category funds. Does not move money or create expenses.", json!({"id":{"type":"string"},"amount":{"type":"number","minimum":0}}), &["id","amount"], false, false),
        spec("archive_wish", "Archive a wish and release its reservation. Keeps history and does not create or delete transactions.", json!({"id":{"type":"string"}}), &["id"], false, false),
        spec("evaluate_wish", "Evaluate current-month budget and outgoing payments for 30 days including overdue ones. Reports budget/cash shortfalls and unknown data. No future income or off-budget/closed accounts; not a guarantee.", json!({"id":{"type":"string"}}), &["id"], true, false),
        spec("get_upcoming", "Upcoming scheduled payments from overdue ones through the next `days` days (default 30), oldest first, with each account's projected balance after the payment. amount is the whole payment; myShare is what the user pays of it (0 when someone else pays it all) and paidBy who pays the rest. Plan only with myShare.", json!({"days":{"type":"integer","minimum":0,"maximum":365,"description":"Days ahead (default 30)"}}), &[], true, false),
        spec("get_debts", "Debts: credit cards (with optional terms) and other accounts with a negative balance, highest rate first. Per debt: amount owed (debt), myShare (what the user pays of it; myTotal adds them up) and paidBy (who pays the rest), then credit limit and available, last/next cut, due date and overdue flag, statement balance, amount left to pay to avoid interest, minimum payment, estimated interest if only the minimum is paid (16% VAT included), installment purchases, and `missing` card terms. Null fields need terms that were not entered.", json!({}), &[], true, false),
        spec("set_card_terms", "Mark an account as a credit card and set its terms, replacing the previous ones: omitted or null terms are cleared (every term is optional). isCard false stops treating it as a card; its installments are kept. Returns the account as get_debts reports it.", json!({"accountId":{"type":"string","description":"Account id (see list_accounts)"},"isCard":{"type":"boolean","description":"Default true; false removes the card terms"},"creditLimit":{"type":["number","null"],"exclusiveMinimum":0,"description":"Credit limit in decimal currency units"},"cutDay":{"type":["integer","null"],"minimum":1,"maximum":31,"description":"Statement cut day of the month"},"dueDay":{"type":["integer","null"],"minimum":1,"maximum":31,"description":"Payment due day of the month"},"annualRatePercent":{"type":["number","null"],"minimum":0,"maximum":1000,"description":"Annual interest rate in percent, e.g. 45.5"},"minPaymentPercent":{"type":["number","null"],"minimum":0,"maximum":100,"description":"Minimum payment as a percent of the statement balance"}}), &["accountId"], false, false),
        spec("save_installment", "Create a purchase paid in monthly installments on a card, or replace one when id is supplied. Record the full purchase as a transaction on the card separately; this only splits it so each cut bills one monthly charge. annualRatePercent 0 (default) means without interest (MSI). Returns the plan with its monthly charge and months left.", json!({"id":{"type":"string","description":"Installment id (see get_debts) to replace"},"accountId":{"type":"string","description":"Card account id"},"name":{"type":"string"},"total":{"type":"number","exclusiveMinimum":0,"description":"Purchase total in decimal currency units"},"months":{"type":"integer","minimum":1,"maximum":120},"startDate":{"type":"string","description":"YYYY-MM-DD purchase date"},"annualRatePercent":{"type":"number","minimum":0,"maximum":1000,"description":"Default 0 (without interest)"}}), &["accountId","name","total","months","startDate"], false, false),
        spec("delete_installment", "Permanently delete an installment plan by id. Does not touch transactions. Returns the deleted plan.", json!({"id":{"type":"string","description":"Installment id (see get_debts)"}}), &["id"], false, true),
        spec("create_account", "Create an account at the end of the list. A non-zero openingBalance is recorded as a \"Saldo inicial\" transaction on date (default today; negative for a debt such as a card). Optionally give it an icon, color and image (see set_account_style). Use set_card_terms afterwards to make it a credit card. Returns the account with its balance and look.", json!({"icon":{"type":["string","null"],"enum":["bank","card","cash","wallet","piggy","chart","house","car","gift","shield","star","plane",null],"description":"Preset icon; null resets it"},"color":{"type":["string","null"],"enum":["violet","blue","teal","green","lime","yellow","orange","red","pink","gray",null],"description":"Preset color; null resets it"},"imagePath":{"type":"string","description":"Absolute path of a local PNG, JPEG, WebP or SVG (max 512 KB), e.g. a bank logo you downloaded for the user; stored in their data"},"name":{"type":"string"},"offBudget":{"type":"boolean","description":"For savings or investments kept out of the budget (default false)"},"openingBalance":{"type":"number","description":"Current balance in decimal currency units; negative = owed"},"date":date.clone()}), &["name"], false, false),
        spec("set_account_style", "Change how an account looks in the app: a preset icon and color, and/or its own image. Keys you omit stay as they are. For a bank, use icon bank (card for a credit card) and the color closest to the bank's brand; to show its logo, download the logo (PNG or SVG, at most 512 KB) to a local file and pass its absolute path as imagePath. Returns the account.", json!({"accountId":{"type":"string"},"icon":{"type":["string","null"],"enum":["bank","card","cash","wallet","piggy","chart","house","car","gift","shield","star","plane",null],"description":"Preset icon; null resets it"},"color":{"type":["string","null"],"enum":["violet","blue","teal","green","lime","yellow","orange","red","pink","gray",null],"description":"Preset color; null resets it"},"imagePath":{"type":"string","description":"Absolute path of a local PNG, JPEG, WebP or SVG (max 512 KB), e.g. a bank logo you downloaded for the user; stored in their data"},"removeImage":{"type":"boolean","description":"true removes the image (the icon shows again)"}}), &["accountId"], false, false),
        spec("create_category", "Create a category at the end of a group (see list_categories for group ids).", json!({"groupId":{"type":"string"},"name":{"type":"string"}}), &["groupId","name"], false, false),
        spec("update_category", "Rename a category and/or hide or show it; only the fields given change, at least one is required.", json!({"id":{"type":"string","description":"Category id"},"name":{"type":"string"},"hidden":{"type":"boolean"}}), &["id"], false, false),
        spec("save_category_group", "Rename a category group, or create an expense group at the end when id is omitted.", json!({"id":{"type":"string","description":"CategoryGroup id to rename"},"name":{"type":"string"}}), &["name"], false, false),
        spec("save_schedule", "Create a scheduled payment or income, or replace one when id is supplied. For something the user still has to pay (\"I must pay X before Friday\") use once true with the deadline as start: the app keeps asking whether it was paid. The payee is given by name (reused or created). An autoPost schedule already due is recorded right away. Returns the schedule as list_schedules shows it.", json!({"id":{"type":"string","description":"Schedule id to replace"},"name":{"type":"string"},"amount":amount.clone(),"accountId":{"type":"string","description":"Account that will pay; omit when the user has not said, and it is asked when paying. Required with autoPost"},"once":{"type":"boolean","description":"A single payment due on start; omitted on an edit, it stays as it was"},"categoryId":{"type":"string"},"payee":{"type":"string"},"frequency":{"type":"string","enum":["daily","weekly","monthly","yearly"],"description":"Default monthly"},"interval":{"type":"integer","minimum":1,"maximum":52,"description":"Every N periods (default 1)"},"start":{"type":"string","description":"YYYY-MM-DD first occurrence"},"skipWeekend":{"type":"boolean","description":"Move weekend dates to Monday (default false)"},"autoPost":{"type":"boolean","description":"Record it automatically when due (default false)"}}), &["name","amount","start"], false, false),
        spec("post_schedule", "Record the next occurrence of a scheduled payment now and move the schedule forward. Optional fields say how it was really paid; omitted ones come from the schedule. Returns the transaction, or the family charge when a family member gave the money.", json!({"id":{"type":"string","description":"Schedule id"},"amount":{"type":"number","exclusiveMinimum":0,"description":"What was really paid (always positive)"},"date":{"type":"string","description":"YYYY-MM-DD it was paid; default the due date"},"accountId":{"type":"string","description":"Your account that paid"},"familyCardId":{"type":"string","description":"FamilyCard id (card or cash, see list_family) when a family member gave the money; your balances do not change"}}), &["id"], false, false),
        spec("delete_schedule", "Permanently delete a scheduled payment. Transactions it already recorded stay. Returns the deleted schedule.", json!({"id":{"type":"string","description":"Schedule id"}}), &["id"], false, true),
        spec("set_wish_item_paid", "Mark a goal's line item as paid or unpaid. Money set aside beyond what is still unpaid is released. Returns the goal.", json!({"id":{"type":"string","description":"WishItem id (see list_wishes)"},"paid":{"type":"boolean"}}), &["id","paid"], false, false),
        spec("complete_wish", "Complete a goal: records its expense on the account (one per unpaid line item, or one for the price) and archives it as an achievement. All or nothing. Returns the goal and the new transactions.", json!({"id":{"type":"string","description":"Wish id"},"accountId":{"type":"string","description":"Account that pays"}}), &["id","accountId"], false, false),
        spec("tag_transaction", "Tag a transaction with a goal and optionally one of its line items, to compare spent with planned; wishId null removes the tag. Returns the transaction.", json!({"id":{"type":"string","description":"Transaction id"},"wishId":{"type":["string","null"]},"itemId":{"type":["string","null"],"description":"WishItem id of that goal"}}), &["id"], false, false),
        spec("get_overview", "Summary like the app's Resumen for the `months` months ending at `month` (default the current month): totalBalance (money on hand, without cajitas or debts), setAside (net moved into cajitas), income, expenses, savings rate compared with the same number of months before, spending per category and budget progress.", json!({"month":month.clone(),"months":{"type":"integer","minimum":1,"maximum":24,"description":"Months in the period (default 1)"}}), &[], true, false),
        spec("add_transactions", "Add up to 500 transactions at once, all or none (like the app's CSV import). Each item takes the add_transaction fields. Returns how many were added and the transactions.", json!({"transactions":{"type":"array","minItems":1,"maxItems":500,"items":{"type":"object","properties":{"accountId":{"type":"string"},"date":date.clone(),"amount":amount.clone(),"payee":{"type":"string"},"categoryId":{"type":"string"},"product":product.clone(),"shop":shop.clone(),"notes":{"type":"string"},"cleared":{"type":"boolean"}},"required":["accountId","date","amount"]}}}), &["transactions"], false, false),
        spec("list_family", "List family members with their external cards, subscriptions, charges, what each one owes you and what other members cover for them. In shares, memberId null is you and what is not listed belongs to whoever pays. Amounts are positive.", json!({}), &[], true, false),
        spec("save_family_subscription", "Create a family member's subscription, or replace one when id is supplied (omitted optional fields go back to their defaults). Paid with exactly one of accountId (own account) or cardId (the member's external card). A stopped subscription stays stopped. When their card or cash pays, shares and categoryId say whose it is; omitted, the current ones stay. Returns the subscription.", json!({"shares":extra::shares_schema(),"categoryId":{"type":["string","null"],"description":"Category of your part"},"memberId":{"type":"string","description":"FamilyMember id (see list_family)"},"id":{"type":"string","description":"Schedule id to replace"},"name":{"type":"string"},"amount":{"type":"number","description":"Positive decimal currency units, max 2 decimals"},"accountId":{"type":"string"},"cardId":{"type":"string"},"frequency":{"type":"string","enum":["daily","weekly","monthly","yearly"],"description":"Default monthly"},"start":{"type":"string","description":"YYYY-MM-DD first occurrence"},"autoPost":{"type":"boolean","description":"Record it automatically when due (default false)"}}), &["memberId","name","amount","start"], false, false),
        spec("delete_family_subscription", "Permanently delete a family member's subscription. Charges it already recorded stay. Returns the deleted subscription.", json!({"memberId":{"type":"string"},"id":{"type":"string","description":"Schedule id"}}), &["memberId","id"], false, true),
        spec("set_payer", "Say that a family member pays part or all of something of the user's: a scheduled payment, a goal or a debt (exactly one of scheduleId, wishId, accountId). From then on myShare is only the rest and the app plans with it. Use it whenever the user says someone else pays or they split something; do not leave it in a note. It records no money. For a repeated payment keep it: it is split every time. For a debt, a deposit to that account that is not a transfer between the user's accounts uses it up by itself. When the money reaches the user instead, or their part of a goal is paid, call it with remove true. Family subscriptions use shares in save_family_subscription instead. Returns the item.", json!({"scheduleId":{"type":"string","description":"Schedule id; for a repeated payment it applies to every charge"},"wishId":{"type":"string","description":"Wish id"},"accountId":{"type":"string","description":"Account id of a card or loan with debt"},"memberId":{"type":"string","description":"FamilyMember id (see list_family; save_family_member adds one)"},"amount":{"type":"number","exclusiveMinimum":0,"description":"What they pay; omit it when they pay everything"},"remove":{"type":"boolean","description":"true: the user pays it all again"}}), &[], false, false),
        spec("list_profiles", "List the profiles created in the app; pass one as `perfil` to any tool to use its data.", json!({}), &[], true, false),
    ];
    tools.extend(extra::specs());
    tools.extend(prefs::specs());
    tools.extend(widgets::specs());
    tools
}
/// The `perfil` argument, `personal` when omitted.
pub fn profile(args: &Value) -> Result<String, ToolError> {
    match args.get("perfil") {
        None => Ok("personal".into()),
        Some(v) => v.as_str().map(str::to_owned).ok_or_else(|| ToolError("perfil: expected a string".into())),
    }
}
fn err(e: impl std::fmt::Display) -> ToolError { ToolError(e.to_string()) }
fn id(entity: &str, n: i64) -> String { format!("{entity}/p{n}") }
fn oid(entity: &str, n: Option<i64>) -> Option<String> { n.map(|n| id(entity, n)) }
fn dec(n: i64) -> f64 { n as f64 / 100.0 }
fn required_id(a: &Args<'_>, key: &str, entity: &str) -> Result<i64, ToolError> {
    a.required_string(key)?;
    a.id(key, entity)?.ok_or_else(|| ToolError(format!("{key}: required")))
}
fn entry_json(r: finanzas_core::store::EntryRow) -> Value {
    json!({"id":id("LedgerEntry",r.id),"date":r.date.to_string(),"amount":dec(r.amount),"accountId":oid("Account",r.account_id),"account":r.account_name,"transferAccountId":oid("Account",r.transfer_account_id),"transferAccount":r.transfer_account,"payee":r.payee_name,"categoryId":oid("Category",r.category_id),"category":r.category_name,"product":r.product,"shop":r.shown_shop,"notes":r.notes,"cleared":r.cleared,"scheduleId":oid("Schedule",r.schedule_id),"wishId":oid("Wish",r.wish_id),"wishItemId":oid("WishItem",r.wish_item_id)})
}
fn existing_account(a: &Args<'_>, store: &Store) -> Result<Option<i64>, ToolError> {
    let account = a.id("accountId", "Account")?;
    if let Some(n) = account { if store.get_account(n).map_err(err)?.is_none() { return Err(ToolError("accountId: not found".into())); } }
    Ok(account)
}
fn category(a: &Args<'_>, store: &Store) -> Result<Option<i64>, ToolError> {
    let category = a.id("categoryId", "Category")?;
    if let Some(n) = category { if store.get_category(n).map_err(err)?.is_none() { return Err(ToolError("categoryId: not found".into())); } }
    Ok(category)
}
/// Who pays part of it for the user, or null.
fn help_json(h: Option<&service::Help>) -> Value { h.map_or(Value::Null, |h| json!({"memberId":id("FamilyMember",h.member_id),"name":h.name,"amount":dec(h.amount)})) }
fn wish_json(w: service::Wish) -> Value {
    json!({"id":id("Wish",w.id),"name":w.name,"price":dec(w.price),"url":w.url,"notes":w.notes,
        "categoryId":oid("Category",w.category_id),"reserved":dec(w.reserved),"archived":w.archived,
        "myShare":dec(w.due()),"paidBy":help_json(w.help.as_ref()),"kind":w.kind.as_str(),"targetDate":w.target_date.map(|d| d.to_string()),"paid":dec(w.paid),"achievedDate":w.achieved_date.map(|d| d.to_string())})
}
fn plan_json(p: service::WishPlan) -> Value {
    json!({"targetDate":p.target_date.to_string(),"remaining":dec(p.remaining),"monthsLeft":p.months_left,"monthly":dec(p.monthly),"overdue":p.overdue})
}
fn items(a: &Args) -> Result<Option<Vec<service::WishItemDraft>>, ToolError> {
    let Some(list) = a.0.get("items").filter(|v| !v.is_null()) else { return Ok(None) };
    let list = list.as_array().ok_or_else(|| ToolError("items: expected an array".into()))?;
    list.iter().map(|v| {
        let i = Args(v);
        Ok(service::WishItemDraft { id: i.id("id", "WishItem")?, name: i.optional_string("name")?.unwrap_or("").into(), amount: i.cents("amount")?, paid: i.bool("paid")?.unwrap_or(false) })
    }).collect::<Result<Vec<_>, _>>().map(Some)
}
fn kind(a: &Args) -> Result<service::WishKind, ToolError> {
    match a.optional_string("kind")? {
        None => Ok(service::WishKind::Compra),
        Some(text) => ["compra","viaje","experiencia","fondo"].contains(&text).then(|| service::WishKind::parse(text))
            .ok_or_else(|| ToolError("kind: expected compra, viaje, experiencia or fondo".into())),
    }
}
fn shop(a: &Args) -> Result<Option<Shop>, ToolError> {
    a.optional_string("shop")?.map(|s| Shop::parse(s).ok_or_else(|| ToolError(format!("shop: expected one of {}", Shop::NAMES.join(", "))))).transpose()
}
fn new_entry(a: &Args, store: &Store) -> Result<service::NewEntry, ToolError> {
    let account = required_id(a,"accountId","Account")?;
    if store.get_account(account).map_err(err)?.is_none() { return Err(ToolError("accountId: not found".into())); }
    let category_id = category(a,store)?;
    let payee = a.optional_string("payee")?.map(str::to_owned);
    let date = a.date("date")?;
    let amount = a.cents("amount")?;
    let notes = a.optional_string("notes")?.unwrap_or("").to_owned();
    let cleared = a.bool("cleared")?.unwrap_or(true);
    Ok(service::NewEntry { date,amount,account_id:account,payee,category_id,notes,cleared,product:a.optional_string("product")?.unwrap_or("").to_owned(),shop:shop(a)? })
}
fn schedule_json(v: service::ScheduleView) -> Value {
    json!({"id":id("Schedule",v.schedule.id),"name":v.schedule.name,"amount":dec(v.schedule.amount),"myShare":dec(v.help.as_ref().map_or(v.schedule.amount, |h| -service::yours(-v.schedule.amount, Some(h)))),"paidBy":help_json(v.help.as_ref()),"payee":v.payee,"accountId":oid("Account",v.schedule.account_id),"account":v.account,"categoryId":oid("Category",v.schedule.category_id),"frequency":v.schedule.recurrence.as_ref().map(|r| r.frequency),"interval":v.schedule.recurrence.as_ref().map(|r| r.interval).unwrap_or(1),"nextDate":v.next_date.map(|d| d.to_string()),"completed":v.schedule.completed,"once":v.schedule.recurrence.as_ref().is_some_and(|r| r.is_once()),"autoPost":v.schedule.auto_post})
}
fn schedule_by_id(store: &Store, n: i64) -> Result<Value, ToolError> {
    service::schedule_views(store).map_err(err)?.into_iter().find(|v| v.schedule.id == n).map(schedule_json).ok_or_else(|| ToolError("id: not found".into()))
}
/// Icon and color to set: a key that is present replaces (null clears it); an absent key keeps the current one.
type Look = (Option<Option<String>>, Option<Option<String>>, Option<Vec<u8>>);
fn look(a: &Args) -> Result<Look, ToolError> {
    let pick = |key: &str, allowed: &[&str]| -> Result<Option<Option<String>>, ToolError> {
        match a.0.get(key) {
            None => Ok(None),
            Some(Value::Null) => Ok(Some(None)),
            Some(Value::String(v)) if allowed.contains(&v.as_str()) => Ok(Some(Some(v.clone()))),
            Some(_) => Err(ToolError(format!("{key}: expected one of {}", allowed.join(", ")))),
        }
    };
    let image = a.optional_string("imagePath")?.map(read_image).transpose()?;
    if image.is_some() && a.bool("removeImage")? == Some(true) { return Err(ToolError("Pass imagePath or removeImage, not both".into())); }
    Ok((pick("icon", &service::ACCOUNT_ICONS)?, pick("color", &service::ACCOUNT_COLORS)?, image))
}
/// An image file on this computer; its size is checked before it is read.
fn read_image(path: &str) -> Result<Vec<u8>, ToolError> {
    let meta = std::fs::metadata(path).map_err(|_| ToolError("imagePath: file not found".into()))?;
    if meta.len() > 512 * 1024 { return Err(ToolError("imagePath: image is larger than 512 KB".into())); }
    std::fs::read(path).map_err(|e| ToolError(format!("imagePath: {e}")))
}
fn apply_look(store: &Store, account: i64, a: &Args, (icon, color, image): Look) -> Result<(), ToolError> {
    if icon.is_some() || color.is_some() {
        let current = service::account_styles(store).map_err(err)?.remove(&account).unwrap_or_default();
        let icon = icon.unwrap_or(current.icon);
        let color = color.unwrap_or(current.color);
        service::set_account_style(store, account, icon.as_deref(), color.as_deref()).map_err(err)?;
    }
    if let Some(bytes) = image {
        service::set_account_image(store, account, Some(&bytes)).map_err(|e| match e {
            service::ServiceError::Invalid(_) => ToolError("imagePath: expected a PNG, JPEG, WebP or SVG image".into()), e => err(e) })?;
    } else if a.bool("removeImage")? == Some(true) {
        service::set_account_image(store, account, None).map_err(err)?;
    }
    Ok(())
}
fn account_json(store: &Store, n: i64) -> Result<Value, ToolError> {
    let a = store.get_account(n).map_err(err)?.ok_or_else(|| ToolError("accountId: not found".into()))?;
    let balance = store.account_balances().map_err(err)?.get(&n).copied().unwrap_or(0);
    let look = service::account_styles(store).map_err(err)?.remove(&n).unwrap_or_default();
    Ok(json!({"id":id("Account",a.id),"name":a.name,"offBudget":a.off_budget,"closed":a.closed,"balance":dec(balance),"icon":look.icon,"color":look.color,"hasImage":look.image.is_some(),"type":service::account_types(store).map_err(err)?.get(&n),"pocketOf":oid("Account",service::pockets(store).map_err(err)?.get(&n).copied())}))
}
fn category_json(c: finanzas_core::Category) -> Value { json!({"id":id("Category",c.id),"name":c.name,"hidden":c.hidden,"groupId":oid("CategoryGroup",c.group_id)}) }
fn frequency(a: &Args<'_>) -> Result<finanzas_core::Frequency, ToolError> {
    Ok(match a.optional_string("frequency")?.unwrap_or("monthly") {
        "daily" => finanzas_core::Frequency::Daily, "weekly" => finanzas_core::Frequency::Weekly,
        "monthly" => finanzas_core::Frequency::Monthly, "yearly" => finanzas_core::Frequency::Yearly,
        _ => return Err(ToolError("frequency: expected daily, weekly, monthly or yearly".into())),
    })
}
fn subscription_json(s: service::FamilySubscription) -> Value {
    json!({"id":id("Schedule",s.id),"name":s.name,"amount":dec(s.amount),"paymentLabel":s.payment_label,"accountId":oid("Account",s.account_id),"cardId":oid("FamilyCard",s.card_id),
        "frequency":s.frequency,"start":s.start.map(|d| d.to_string()),"nextDate":s.next_date.map(|d| d.to_string()),"autoPost":s.auto_post,"active":s.active,
        "categoryId":oid("Category",s.category_id),"shares":extra::shares_json(&s.shares)})
}
fn subscription(store: &Store, member: i64, n: i64) -> Result<Value, ToolError> {
    service::family_subscriptions(store, member).map_err(err)?.into_iter().find(|s| s.id == n).map(subscription_json).ok_or_else(|| ToolError("id: not found".into()))
}
fn member_id(a: &Args<'_>, store: &Store) -> Result<i64, ToolError> {
    let n = required_id(a, "memberId", "FamilyMember")?;
    if !store.family_members().map_err(err)?.iter().any(|m| m.id == n) { return Err(ToolError("memberId: not found".into())); }
    Ok(n)
}
/// Maps the service's NotFound to the argument that names the missing thing.
fn missing(key: &'static str) -> impl Fn(service::ServiceError) -> ToolError { move |e| match e { service::ServiceError::NotFound => ToolError(format!("{key}: not found")), e => err(e) } }
fn summary_json(m: &service::MonthSummaryView) -> Value { json!({"income":dec(m.income),"expenses":dec(m.expenses),"budgeted":dec(m.budgeted),"savingsRate":m.savings_rate}) }
fn account(a: &Args, store: &Store) -> Result<i64, ToolError> {
    let n = required_id(a, "accountId", "Account")?;
    if store.get_account(n).map_err(err)?.is_none() { return Err(ToolError("accountId: not found".into())); }
    Ok(n)
}
/// Money greater than zero, or None when omitted/null.
fn positive(a: &Args, key: &str) -> Result<Option<i64>, ToolError> {
    if a.0.get(key).is_none_or(Value::is_null) { return Ok(None); }
    let n = a.cents(key)?;
    if n <= 0 { return Err(ToolError(format!("{key}: must be greater than 0"))); }
    Ok(Some(n))
}
fn day_of_month(a: &Args, key: &str) -> Result<Option<u32>, ToolError> {
    if a.0.get(key).is_none_or(Value::is_null) { return Ok(None); }
    a.int(key, 0, 1, 31).map(|d| Some(d as u32))
}
/// A percentage with up to 2 decimals, as basis points (45.5 → 4550).
fn percent(a: &Args, key: &str, max: i64) -> Result<Option<i64>, ToolError> {
    if a.0.get(key).is_none_or(Value::is_null) { return Ok(None); }
    let bp = a.cents(key).map_err(|_| ToolError(format!("{key}: expected 0 to {max}")))?;
    if !(0..=max * 100).contains(&bp) { return Err(ToolError(format!("{key}: expected 0 to {max}"))); }
    Ok(Some(bp))
}
fn installment_json(p: &service::Installment, view: Option<&service::InstallmentView>) -> Value {
    json!({"id":id("Installment",p.id),"accountId":id("Account",p.account_id),"name":p.name,"total":dec(p.total),"months":p.months,
        "startDate":p.start_date.to_string(),"annualRatePercent":p.annual_rate as f64 / 100.0,
        "monthly":view.map(|v| dec(v.monthly)),"monthsLeft":view.map(|v| v.left),"remaining":view.map(|v| dec(v.remaining))})
}
fn installment_view(store: &Store, today: NaiveDate, n: i64) -> Result<Option<Value>, ToolError> {
    Ok(service::debts(store, today).map_err(err)?.debts.iter().flat_map(|d| &d.installments).find(|p| p.installment.id == n).map(|p| installment_json(&p.installment, Some(p))))
}
fn debt_json(d: service::DebtView) -> Value {
    let t = d.terms.clone().unwrap_or_default();
    let pct = |bp: Option<i64>| bp.map(|b| b as f64 / 100.0);
    json!({"accountId":id("Account",d.account_id),"name":d.name,"isCard":d.is_card,"debt":dec(d.debt),"myShare":dec(d.mine),"paidBy":help_json(d.help.as_ref()),
        "creditLimit":t.credit_limit.map(dec),"available":d.available.map(dec),"annualRatePercent":pct(t.annual_rate),"minPaymentPercent":pct(t.min_payment),
        "cutDay":t.cut_day,"dueDay":t.due_day,"lastCut":d.last_cut.map(|x| x.to_string()),"nextCut":d.next_cut.map(|x| x.to_string()),
        "dueDate":d.due_date.map(|x| x.to_string()),"overdue":d.overdue,"statement":d.statement.map(dec),"toAvoidInterest":d.to_avoid_interest.map(dec),
        "minimum":d.minimum.map(dec),"interestIfMinimum":d.interest_if_minimum.map(dec),"missing":d.missing,
        "installments":d.installments.iter().map(|p| installment_json(&p.installment, Some(p))).collect::<Vec<_>>()})
}
fn evaluation_json(e: service::WishEvaluation) -> Value {
    json!({"status":e.status,"asOf":e.as_of.to_string(),"horizonDays":e.horizon_days,
        "categoryAvailable":e.category_available.map(dec),"availableForWish":e.available_for_wish.map(dec),
        "budgetShortfall":e.budget_shortfall.map(dec),"reservationDeficit":dec(e.reservation_deficit),
        "cashBalance":e.cash_balance.map(dec),"upcomingOutflows":dec(e.upcoming_outflows),
        "cashShortfall":e.cash_shortfall.map(dec),"reasons":e.reasons})
}
pub fn call(store: &mut Store, name: &str, args: &Value, today: NaiveDate) -> Result<Value, ToolError> {
    let a = Args(args);
    Ok(match name {
        "list_wishes" => json!(service::list_wishes(store, today, a.bool("includeArchived")?.unwrap_or(false)).map_err(err)?.into_iter()
            .map(|v| json!({"wish":wish_json(v.wish),"evaluation":evaluation_json(v.evaluation),"plan":v.plan.map(plan_json),
                "spending":json!({"total":dec(v.spending.total),"other":dec(v.spending.other),"items":v.spending.items.into_iter().map(|i| json!({"itemId":id("WishItem",i.item_id),"spent":dec(i.spent)})).collect::<Vec<_>>()}),
                "contributions":v.contributions.into_iter().map(|c| json!({"date":c.date.to_string(),"amount":dec(c.amount)})).collect::<Vec<_>>(),
                "items":v.items.into_iter().map(|i| json!({"id":id("WishItem",i.id),"name":i.name,"amount":dec(i.amount),"paid":i.paid})).collect::<Vec<_>>()})).collect::<Vec<_>>()),
        "save_wish" => {
            let draft = service::WishDraft { name:a.required_string("name")?.into(), price:a.cents("price")?,
                url:a.optional_string("url")?.unwrap_or("").into(), notes:a.optional_string("notes")?.unwrap_or("").into(),
                category_id:category(&a,store)?, kind:kind(&a)?, target_date:a.optional_date("targetDate")?, items:items(&a)? };
            wish_json(service::save_wish(store,a.id("id","Wish")?,draft).map_err(err)?)
        }
        "reserve_wish" => {
            let n = required_id(&a,"id","Wish")?;
            wish_json(service::reserve_wish(store,n,a.cents("amount")?,today).map_err(err)?)
        }
        "archive_wish" => {
            let n = required_id(&a,"id","Wish")?;
            wish_json(service::archive_wish(store,n).map_err(err)?)
        }
        "evaluate_wish" => {
            let n = required_id(&a,"id","Wish")?;
            evaluation_json(service::evaluate_wish(store,n,today).map_err(err)?)
        }
        "list_accounts" => {
            let ids: Vec<i64> = store.list_accounts().map_err(err)?.into_iter().map(|v| v.id).collect();
            json!(ids.into_iter().map(|n| account_json(store, n)).collect::<Result<Vec<_>, _>>()?)
        }
        "get_transactions" => {
            let (start,end) = a.range()?;
            let account = a.id("accountId", "Account")?;
            if let Some(n) = account { if store.get_account(n).map_err(err)?.is_none() { return Err(ToolError("accountId: not found".into())); } }
            let category = a.id("categoryId", "Category")?;
            if let Some(n) = category { if store.get_category(n).map_err(err)?.is_none() { return Err(ToolError("categoryId: not found".into())); } }
            let limit = a.int("limit",100,1,1000)? as usize;
            let (rows,total) = store.entries(&EntryFilter { account_id:account,category_id:category,start:Some(start),end:Some(end),search:a.optional_string("search")?.map(str::to_owned),limit:Some(limit) }).map_err(err)?;
            json!({"total":total,"truncated":total>limit,"transactions":rows.into_iter().map(entry_json).collect::<Vec<_>>()})
        }
        "list_categories" => {
            let categories = store.list_categories().map_err(err)?;
            json!(store.list_category_groups().map_err(err)?.into_iter().map(|g| json!({"id":id("CategoryGroup",g.id),"name":g.name,"isIncome":g.is_income,"categories":categories.iter().filter(|c| c.group_id==Some(g.id)).map(|c| json!({"id":id("Category",c.id),"name":c.name,"hidden":c.hidden})).collect::<Vec<_>>()})).collect::<Vec<_>>())
        }
        "get_budget_month" => {
            let month = a.month("month")?;
            let mut view = service::budget_month(store,month).map_err(err)?;
            let groups = store.list_category_groups().map_err(err)?;
            view.groups.sort_by_key(|group| groups.iter().position(|g| g.id == group.id).unwrap_or(usize::MAX));
            json!({"month":format!("{:04}-{:02}",month/100,month%100),"toBudget":dec(view.to_budget),"cash":dec(view.cash),"income":dec(view.income),"uncategorizedIncome":dec(view.uncategorized_income),"budgeted":dec(view.assigned),"groups":view.groups.into_iter().map(|g| json!({"id":id("CategoryGroup",g.id),"name":g.name,"isIncome":g.is_income,"categories":g.categories.into_iter().map(|c| json!({"id":id("Category",c.id),"name":c.name,"budgeted":dec(c.budgeted),"spent":dec(c.activity),"available":dec(c.available),"onCard":dec(c.on_card)})).collect::<Vec<_>>()})).collect::<Vec<_>>()})
        }
        "suggest_budget" => {
            let v = service::suggest_budget(store, today).map_err(err)?;
            let others = |list: Vec<service::SomeoneElse>| list.into_iter().map(|o| json!({"name":o.name,"who":o.who,"amount":dec(o.amount)})).collect::<Vec<_>>();
            json!({"month":format!("{:04}-{:02}",v.month/100,v.month%100),"free":dec(v.free),"pending":dec(v.pending),"short":dec(v.short),"historyMonths":v.history_months,"payDebtsWith":oid("Category",v.debt_category),
                "categories":v.categories.into_iter().map(|c| json!({"categoryId":id("Category",c.category_id),"name":c.name,"assigned":dec(c.before),"assign":dec(c.after),
                    "why":c.parts.into_iter().map(|p| json!({"kind":p.kind,"amount":dec(p.amount),"text":p.text})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
                "unplaced":v.unplaced.into_iter().map(|u| json!({"name":u.name,"amount":dec(u.amount),"text":u.text})).collect::<Vec<_>>(),
                "paidByOthers":others(v.covered),"owedToUser":others(v.receivable)})
        }
        "spending_by_category" => {
            let (start,end) = a.range()?;
            let view = service::spending_by_category(store,start,end,a.bool("includeOffBudget")?.unwrap_or(false)).map_err(err)?;
            json!({"startDate":start.to_string(),"endDate":end.to_string(),"total":dec(view.total),"categories":view.categories.into_iter().map(|c| json!({"categoryId":oid("Category",c.category_id),"category":c.category,"spent":dec(c.spent)})).collect::<Vec<_>>()})
        }
        "list_schedules" => {
            let mut rows = service::schedule_views(store).map_err(err)?;
            rows.sort_by(|a,b| a.schedule.name.cmp(&b.schedule.name));
            json!(rows.into_iter().map(schedule_json).collect::<Vec<_>>())
        }
        "get_debts" => {
            let v = service::debts(store, today).map_err(err)?;
            json!({"total":dec(v.total),"myTotal":dec(v.mine),"monthlyInstallments":dec(v.monthly_installments),"debts":v.debts.into_iter().map(debt_json).collect::<Vec<_>>()})
        }
        "set_payer" => {
            let targets = [a.id("scheduleId", "Schedule")?.map(service::HelpFor::Schedule), a.id("wishId", "Wish")?.map(service::HelpFor::Wish), a.id("accountId", "Account")?.map(service::HelpFor::Account)];
            let mut given = targets.into_iter().flatten();
            let (Some(of), None) = (given.next(), given.next()) else { return Err(ToolError("Give exactly one of scheduleId, wishId or accountId".into())) };
            let help = if a.bool("remove")?.unwrap_or(false) { None } else { Some((member_id(&a, store)?, positive(&a, "amount")?)) };
            service::set_help(store, of, help).map_err(err)?;
            match of {
                service::HelpFor::Schedule(n) => schedule_by_id(store, n)?,
                service::HelpFor::Wish(n) => service::list_wishes(store, today, true).map_err(err)?.into_iter().find(|v| v.wish.id == n).map(|v| wish_json(v.wish)).ok_or_else(|| ToolError("wishId: not found".into()))?,
                service::HelpFor::Account(n) => service::debts(store, today).map_err(err)?.debts.into_iter().find(|d| d.account_id == n).map(debt_json).unwrap_or_else(|| json!({"accountId":id("Account",n),"debt":0.0})),
            }
        }
        "set_card_terms" => {
            let account = account(&a, store)?;
            let terms = if a.bool("isCard")?.unwrap_or(true) { Some(service::CardTerms {
                credit_limit: positive(&a, "creditLimit")?, cut_day: day_of_month(&a, "cutDay")?, due_day: day_of_month(&a, "dueDay")?,
                annual_rate: percent(&a, "annualRatePercent", 1000)?, min_payment: percent(&a, "minPaymentPercent", 100)?, ..Default::default()
            }) } else { None };
            service::set_financial_terms(store, account, terms).map_err(err)?;
            // A card that stopped being one and owes nothing is no longer listed.
            service::debts(store, today).map_err(err)?.debts.into_iter().find(|d| d.account_id == account).map(debt_json)
                .unwrap_or_else(|| json!({"accountId":id("Account",account),"isCard":false,"debt":0.0}))
        }
        "save_installment" => {
            let plan_id = a.id("id", "Installment")?;
            let account_id = account(&a, store)?;
            let name = a.required_string("name")?.trim();
            if name.is_empty() { return Err(ToolError("name: required".into())); }
            let total = positive(&a, "total")?.ok_or_else(|| ToolError("total: required".into()))?;
            if a.0.get("months").is_none_or(Value::is_null) { return Err(ToolError("months: expected an integer from 1 to 120".into())); }
            let draft = service::InstallmentDraft { account_id, name: name.into(), total, months: a.int("months", 0, 1, 120)? as u32,
                start_date: a.date("startDate")?, annual_rate: percent(&a, "annualRatePercent", 1000)?.unwrap_or(0) };
            // The account was checked above, so NotFound here means the plan id.
            let plan = service::save_installment(store, plan_id, draft).map_err(|e| match e { service::ServiceError::NotFound => ToolError("id: not found".into()), e => err(e) })?;
            installment_view(store, today, plan.id)?.unwrap_or_else(|| installment_json(&plan, None))
        }
        "delete_installment" => {
            let n = required_id(&a, "id", "Installment")?;
            let plan = service::delete_installment(store, n).map_err(|_| ToolError("id: not found".into()))?;
            json!({"deleted": installment_json(&plan, None)})
        }
        "create_account" => {
            let name = a.required_string("name")?.trim();
            if name.is_empty() { return Err(ToolError("name: required".into())); }
            let opening = if a.0.get("openingBalance").is_none_or(Value::is_null) { None } else { Some(a.cents("openingBalance")?) };
            let look = look(&a)?;
            let created = service::create_account(store, name, a.bool("offBudget")?.unwrap_or(false), opening, a.optional_date("date")?.unwrap_or(today), None).map_err(err)?;
            apply_look(store, created.id, &a, look)?;
            account_json(store, created.id)?
        }
        "set_account_style" => {
            let account = account(&a, store)?;
            let look = look(&a)?;
            apply_look(store, account, &a, look)?;
            account_json(store, account)?
        }
        "create_category" => {
            let group = required_id(&a, "groupId", "CategoryGroup")?;
            let name = a.required_string("name")?;
            if name.trim().is_empty() { return Err(ToolError("name: required".into())); }
            category_json(service::create_category(store, group, name).map_err(missing("groupId"))?)
        }
        "update_category" => {
            let n = required_id(&a, "id", "Category")?;
            let (name, hidden) = (a.optional_string("name")?, a.bool("hidden")?);
            if name.is_none() && hidden.is_none() { return Err(ToolError("Provide name or hidden".into())); }
            if name.is_some_and(|n| n.trim().is_empty()) { return Err(ToolError("name: must not be empty".into())); }
            category_json(service::update_category(store, n, name, hidden).map_err(missing("id"))?)
        }
        "save_category_group" => {
            let name = a.required_string("name")?;
            if name.trim().is_empty() { return Err(ToolError("name: required".into())); }
            let g = service::save_category_group(store, a.id("id", "CategoryGroup")?, name).map_err(missing("id"))?;
            json!({"id":id("CategoryGroup",g.id),"name":g.name,"isIncome":g.is_income})
        }
        "save_schedule" => {
            let n = a.id("id", "Schedule")?;
            let name = a.required_string("name")?.trim().to_owned();
            if name.is_empty() { return Err(ToolError("name: required".into())); }
            let amount = a.cents("amount")?;
            if amount == 0 { return Err(ToolError("amount: must not be 0".into())); }
            let account = existing_account(&a, store)?;
            let frequency = frequency(&a)?;
            let draft = service::ScheduleDraft { name, amount, account_id: account, category_id: category(&a, store)?, payee: a.optional_string("payee")?.unwrap_or("").into(),
                frequency, interval: a.int("interval", 1, 1, 52)? as u32, start: a.date("start")?, skip_weekend: a.bool("skipWeekend")?.unwrap_or(false), auto_post: a.bool("autoPost")?.unwrap_or(false), once: a.bool("once")? };
            let saved = service::save_schedule(store, n, &draft).map_err(missing("id"))?;
            // Same as the app: an automatic payment already due is recorded right away.
            service::auto_post_due(store, today).map_err(err)?;
            schedule_by_id(store, saved)?
        }
        "post_schedule" => {
            let n = required_id(&a, "id", "Schedule")?;
            let card = a.id("familyCardId", "FamilyCard")?;
            if let Some(card) = card {
                let mut cards = Vec::new();
                for m in store.family_members().map_err(err)? { cards.extend(store.family_cards(m.id).map_err(err)?); }
                if !cards.iter().any(|c| c.id == card) { return Err(ToolError("familyCardId: not found".into())); }
            }
            let paid = service::Paid { occurrence: None, amount: positive(&a, "amount")?, account_id: existing_account(&a, store)?, card_id: card,
                date: a.optional_string("date")?.is_some().then(|| a.date("date")).transpose()? };
            let result = service::pay_schedule(store, n, &paid).map_err(missing("id"))?;
            match (result.entry, result.charge) { (Some(entry), _) => entry_json(entry), (_, Some(charge)) => extra::charge_json(&charge), _ => return Err(ToolError("id: not found".into())) }
        }
        "delete_schedule" => {
            let n = required_id(&a, "id", "Schedule")?;
            let before = schedule_by_id(store, n)?;
            service::delete_schedule(store, n).map_err(missing("id"))?;
            json!({"deleted": before})
        }
        "list_family" => {
            let mut members = Vec::new();
            for m in store.family_members().map_err(err)? {
                let cards: Vec<_> = store.family_cards(m.id).map_err(err)?.into_iter().map(|c| json!({"id":id("FamilyCard",c.id),"alias":c.alias,"cash":c.cash})).collect();
                let subscriptions: Vec<_> = service::family_subscriptions(store, m.id).map_err(err)?.into_iter().map(subscription_json).collect();
                let charges = store.family_charges(m.id).map_err(err)?;
                let covered: Vec<_> = service::family_covered(store, m.id).map_err(err)?.into_iter().map(|c| json!({"name":c.name,"payer":c.payer,"amount":dec(c.amount),"total":dec(c.total),
                    "date":c.date.map(|d| d.to_string()),"subscription":c.subscription})).collect();
                members.push(json!({"id":id("FamilyMember",m.id),"name":m.name,"owes":dec(service::family_owed(&charges)),"cards":cards,"subscriptions":subscriptions,"covered":covered,
                    "charges":charges.iter().map(extra::charge_json).collect::<Vec<_>>()}));
            }
            json!(members)
        }
        "save_family_subscription" => {
            let member = member_id(&a, store)?;
            let payment = match (a.id("accountId", "Account")?, a.id("cardId", "FamilyCard")?) {
                (Some(account_id), None) => service::FamilyPayment::Personal { account_id },
                (None, Some(card_id)) => service::FamilyPayment::External { card_id },
                _ => return Err(ToolError("give exactly one of accountId or cardId".into())),
            };
            let editing = a.id("id", "Schedule")?;
            let split = extra::split(&a, || Ok(service::family_subscriptions(store, member).map_err(err)?.into_iter().find(|s| Some(s.id) == editing)
                .map(|s| service::Split { category_id: s.category_id, shares: s.shares })))?;
            let draft = service::FamilySubscriptionDraft { split, name: a.required_string("name")?.into(), amount: a.cents("amount")?, payment,
                start: a.date("start")?, frequency: frequency(&a)?, auto_post: a.bool("autoPost")?.unwrap_or(false) };
            let saved = match a.id("id", "Schedule")? {
                Some(n) => { service::update_family_subscription(store, member, n, draft).map_err(missing("id"))?; n }
                None => service::add_family_subscription(store, member, draft).map_err(missing("accountId"))?,
            };
            // Same as save_schedule: an automatic payment already due is recorded right away.
            service::auto_post_due(store, today).map_err(err)?;
            subscription(store, member, saved)?
        }
        "delete_family_subscription" => {
            let member = member_id(&a, store)?;
            let n = required_id(&a, "id", "Schedule")?;
            let before = subscription(store, member, n)?;
            service::delete_family_subscription(store, member, n).map_err(missing("id"))?;
            json!({"deleted": before})
        }
        "set_wish_item_paid" => {
            let n = required_id(&a, "id", "WishItem")?;
            let paid = a.bool("paid")?.ok_or_else(|| ToolError("paid: required".into()))?;
            wish_json(service::set_wish_item_paid(store, n, paid, today).map_err(missing("id"))?)
        }
        "complete_wish" => {
            let n = required_id(&a, "id", "Wish")?;
            let account = required_id(&a, "accountId", "Account")?;
            if store.get_account(account).map_err(err)?.is_none() { return Err(ToolError("accountId: not found".into())); }
            let done = service::complete_wish(store, n, account, today).map_err(missing("id"))?;
            json!({"wish": wish_json(done.wish), "transactions": done.entries.into_iter().map(entry_json).collect::<Vec<_>>()})
        }
        "tag_transaction" => {
            let n = required_id(&a, "id", "LedgerEntry")?;
            let wish = a.id("wishId", "Wish")?;
            let item = a.id("itemId", "WishItem")?;
            if wish.is_none() && item.is_some() { return Err(ToolError("itemId: requires wishId".into())); }
            entry_json(service::tag_entry(store, n, wish, item).map_err(missing("id"))?)
        }
        "get_overview" => {
            let month = match a.0.get("month").filter(|v| !v.is_null()) { Some(_) => a.month("month")?, None => { use chrono::Datelike; today.year() * 100 + today.month() as i32 } };
            let span = a.int("months", 1, 1, 24)? as u32;
            let o = service::overview_span(store, month, span, 0).map_err(err)?;
            let progress = |list: Vec<service::CategoryProgress>| list.into_iter().map(|p| json!({"categoryId":id("Category",p.category_id),"category":p.name,"spent":dec(p.spent),"budgeted":dec(p.budgeted)})).collect::<Vec<_>>();
            json!({"month":format!("{}-{:02}", month / 100, month % 100),"months":span,"totalBalance":dec(o.total_balance),"setAside":dec(o.set_aside),"openAccounts":o.open_account_count,
                "current":summary_json(&o.current),"previous":summary_json(&o.previous),"incomeChange":o.income_change,"expensesChange":o.expenses_change,"savingsRateChange":o.savings_rate_change,
                "spendingTotal":dec(o.spending_total),"spending":progress(o.spending),"budgetSpent":dec(o.budget_spent),"budgetAssigned":dec(o.budget_assigned),"budgetProgress":progress(o.budget_progress)})
        }
        "add_transactions" => {
            let list = a.0.get("transactions").and_then(Value::as_array).ok_or_else(|| ToolError("transactions: expected an array".into()))?;
            if list.is_empty() || list.len() > 500 { return Err(ToolError("transactions: expected 1 to 500 items".into())); }
            let drafts = list.iter().enumerate().map(|(i, v)| new_entry(&Args(v), store).map_err(|e| ToolError(format!("transactions[{i}].{}", e.0)))).collect::<Result<Vec<_>, _>>()?;
            // All or none, like the app's CSV import.
            let rows = store.transaction(|s| drafts.into_iter().map(|d| service::add_entry(s, d)).collect::<Result<Vec<_>, service::ServiceError>>()).map_err(err)?;
            json!({"added": rows.len(), "transactions": rows.into_iter().map(entry_json).collect::<Vec<_>>()})
        }
        "list_profiles" => {
            let home = Store::default_path().ok_or_else(|| ToolError("Unable to determine database path".into()))?;
            json!(Store::profiles_beside(&home).into_iter().map(|slug| json!({"perfil":slug,"name":Store::profile_label(&slug)})).collect::<Vec<_>>())
        }
        "get_upcoming" => {
            let days = a.int("days",30,0,365)?;
            json!(service::upcoming(store,today,days).map_err(err)?.into_iter().map(|v| json!({"scheduleId":id("Schedule",v.schedule_id),"name":v.name,"date":v.date.to_string(),"amount":dec(v.amount),"myShare":dec(v.mine),"paidBy":help_json(v.help.as_ref()),"accountId":oid("Account",v.account_id),"account":v.account,"autoPost":v.auto_post,"overdue":v.overdue,"projectedBalance":v.projected_balance.map(dec)})).collect::<Vec<_>>())
        }
        "add_transaction" => entry_json(service::add_entry(store, new_entry(&a, store)?).map_err(err)?),
        "update_transaction" => {
            let n = required_id(&a,"id","LedgerEntry")?;
            if store.get_entry(n).map_err(err)?.is_none() { return Err(ToolError("id: not found".into())); }
            let fields = ["date","amount","payee","accountId","categoryId","product","shop","notes","cleared"];
            if !fields.iter().any(|k| args.get(k).is_some()) { return Err(ToolError("Provide at least one field to change (date, amount, payee, accountId, categoryId, product, shop, notes, cleared)".into())); }
            let payee = a.optional_string("payee")?.map(str::to_owned);
            if payee.as_ref().is_some_and(|s| s.trim().is_empty()) { return Err(ToolError("Payee must not be empty".into())); }
            let date = if args.get("date").is_some() { Some(a.date("date")?) } else { None };
            let amount = if args.get("amount").is_some() { Some(a.cents("amount")?) } else { None };
            // null takes the category away; omitted keeps it.
            let category_id = if args.get("categoryId").is_some() { Some(category(&a,store)?) } else { None };
            let account_id = existing_account(&a,store)?;
            let product = a.optional_string("product")?.map(str::to_owned);
            let shop = if args.get("shop").is_some() { Some(shop(&a)?) } else { None };
            let notes = a.optional_string("notes")?.map(str::to_owned);
            let cleared = a.bool("cleared")?;
            entry_json(service::update_entry(store,n,service::EntryChanges {date,amount,account_id,payee,category_id,notes,cleared,product,shop}).map_err(err)?)
        }
        "delete_transaction" => {
            let n = required_id(&a,"id","LedgerEntry")?;
            if store.get_entry(n).map_err(err)?.is_none() { return Err(ToolError("id: not found".into())); }
            json!({"deleted":entry_json(service::delete_entry(store,n).map_err(err)?)})
        }
        "set_budget_amount" => {
            let month = a.month("month")?;
            let n = required_id(&a,"categoryId","Category")?;
            let c = store.get_category(n).map_err(err)?.ok_or_else(|| ToolError("categoryId: not found".into()))?;
            let amount = a.cents("amount")?;
            if amount < 0 { return Err(ToolError("amount must be 0 or more".into())); }
            let text = format!("{}.{:02}",amount / 100,amount % 100);
            service::set_budget_from_text(store,month,n,&text).map_err(err)?;
            json!({"month":format!("{:04}-{:02}",month/100,month%100),"categoryId":id("Category",n),"category":c.name,"budgeted":dec(amount)})
        }
        "skip_schedule" => {
            let n = required_id(&a,"id","Schedule")?;
            let s = store.get_schedule(n).map_err(err)?.ok_or_else(|| ToolError("id: not found".into()))?;
            if finanzas_core::domain::schedule::effective_next_date(&s).is_none() { return Err(ToolError("Schedule is completed".into())); }
            let through = if args.get("through").is_some() { Some(a.date("through")?) } else { None };
            let r = service::skip_schedule(store,n,through).map_err(err)?;
            json!({"id":id("Schedule",n),"name":s.name,"previousNextDate":r.previous_next_date.map(|d| d.to_string()),"nextDate":r.next_date.map(|d| d.to_string()),"completed":r.completed,"skipped":r.skipped})
        }
        _ => extra::call(store, name, &a, today)?,
    })
}

/// What the user lets agents do, from Ajustes › Agentes IA. Reading is always allowed.
pub fn allowed(name: &str, args: &Value, settings: &Settings) -> Result<(), ToolError> {
    // An unknown tool gets its own error from `call`.
    if specs().iter().find(|s| s.name == name).is_none_or(|s| s.read_only) { return Ok(()); }
    let refuse = |what: &str, switch: &str| Err(ToolError(format!(
        "The user does not allow agents to {what}. Tell them it is turned on in Finanzas, Ajustes, Agentes IA, \"{switch}\"; do not look for another way to do it")));
    let manages = name == "update_settings" || name.ends_with("_profile");
    let deletes = name.starts_with("delete_") || args.get("remove").and_then(Value::as_bool) == Some(true);
    if deletes && !settings.agents_delete { return refuse("delete data", "Eliminar"); }
    if manages && !settings.agents_manage { return refuse("change settings or profiles", "Cambiar ajustes y perfiles"); }
    if !manages && !deletes && !settings.agents_write { return refuse("record or edit data", "Registrar y editar"); }
    Ok(())
}
