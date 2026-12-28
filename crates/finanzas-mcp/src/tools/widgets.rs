//! Resumen: its widgets, the ones the user or an agent made and how they are arranged.
use super::*;
use finanzas_core::service::{WidgetBackground, WidgetColor, WidgetComponent, WidgetData, WidgetGoalKind, WidgetGroup, WidgetKind, WidgetLink, WidgetMeasure, WidgetMove, WidgetPeriod, WidgetPlace, WidgetShow, WidgetSort, WidgetSource, WidgetSpec, WIDGET_ICONS};

const MONEY: [&str; 3] = ["goal", "min", "max"];
const LISTS: [(&str, &str); 4] = [("categories", "Category"), ("accounts", "Account"), ("exceptCategories", "Category"), ("exceptAccounts", "Account")];

pub(super) fn specs() -> Vec<ToolSpec> {
    let text = |d: &str| json!({"type":"string","description":d});
    let flag = |d: &str| json!({"type":"boolean","description":d});
    let one_of = |names: &[&str], d: &str| json!({"type":"string","enum":names,"description":d});
    let ids = |d: &str| json!({"type":"array","items":{"type":"string"},"description":d});
    let cells = |d: &str| json!({"type":["integer","null"],"minimum":1,"maximum":6,"description":d});
    let money = |d: &str| json!({"type":["number","null"],"description":d});
    vec![
        spec("get_dashboard", "The widgets of Resumen, the app's home, in reading order: id, title, hidden, and width and height in cells of a 6-column grid (null: the widget's own size). Widgets made with save_widget (ids Widget/pN) also carry their definition and what they show now.", json!({}), &[], true, false),
        spec("save_widget", "Make a widget for Resumen from what the user asks for, or change one when id is given (only the given fields change; null puts a field back to its default). It is drawn by the app with its own components: choose a source, how to group and filter it, a component and its look. It appears on Resumen at once. Returns the definition and the numbers it shows: check them before answering. \
Examples: eating out per month as columns with a limit = {title, component:columns, categories:[..], group:month, period:last6Months, goal:3000}; what is left until a savings target = {title, source:wishes, component:progress}; top shops = {title, component:bars, group:payee, limit:5}; spending without rent at this pace = {title, measure:projected, period:thisMonth, exceptCategories:[..]}; what grew most = {title, component:bars, group:category, sort:change}.", json!({
            "id":text("Widget id to change (see get_dashboard)"), "title":text("Up to 60 letters, in the user's language"),
            "source":one_of(WidgetSource::NAMES, "movements (default): spending, income or both, with every filter and group below. budget: spent against assigned per category. accounts: balances now. netWorth: net worth over time. upcoming: scheduled payments of the next `days`. subscriptions: monthly cost. wishes: set aside against price. debts: what the user pays of each card or loan, with who pays the rest in detail; with component progress, the whole debt against the credit limit; with donut and a single card in accounts, its whole limit: the user, who helps and what is available. family: what each person owes. installments: what is left of purchases in months (with progress, ring or gauge, what is already paid of the price). note: free text, with component text"),
            "component":one_of(WidgetComponent::NAMES, "figure: one big number. list: rows with icon and amount. table: rows with share and count. bars: horizontal bars, good for categories. columns: vertical bars, good over time. line: over time, needs a date group or netWorth. donut: shares of a total. progress: against goal, or per row against its own target in budget, wishes, debts and installments. ring and gauge: one amount against goal or the sum of those targets, as a circle or a half dial. stack: one bar split like a donut, good for small widgets. heatmap: a square per day, darker with more; needs group day. text: only for note"),
            "period":one_of(WidgetPeriod::NAMES, "Default screen: the months the user has chosen on Resumen. thisFortnight is the 1st to the 15th or the 16th to the end; all goes back to the first movement; custom needs start and end"),
            "start":text("YYYY-MM-DD, with period custom"), "end":text("YYYY-MM-DD, with period custom"),
            "days":json!({"type":"integer","minimum":1,"maximum":365,"description":"How far ahead upcoming looks; default 30"}),
            "kind":one_of(WidgetKind::NAMES, "expenses (default, positive, refunds taken off), income, or net (signed). Applies to movements and upcoming. Money in without a category is not income"),
            "show":one_of(WidgetShow::NAMES, "Which figure; auto is the main one. debts: whole (also what others pay), available, noInterest (left to pay to avoid interest), minimum, statement. budget and wishes: left (to spend, to save), whole (assigned, price). installments: whole, monthly. upcoming: whole (also what others pay). subscriptions: yearly"),
            "exceptCategories":ids("Category ids to leave out"), "exceptAccounts":ids("Account ids to leave out"), "exceptText":text("Leave out rows with this text; several separated by commas"),
            "weekdays":json!({"type":"array","items":{"type":"integer","minimum":1,"maximum":7},"description":"Only movements of these days, 1 Monday to 7 Sunday; weekends are [6,7]"}),
            "running":flag("Each point of a timeline adds the ones before it; needs a date group"),
            "tint":json!({"type":["string","null"],"description":"Exact color #rrggbb instead of color, for example a bank's"}), "caption":text("Text under the number, or inside the donut, instead of the period; up to 80 letters, never an amount"),
            "center":flag("Center the number and its text"), "showLogo":flag("The image of its only account instead of the icon"),
            "categories":ids("Category ids to keep; empty is all"), "accounts":ids("Account ids to keep; empty is all the ones in the budget"),
            "text":text("Keep only rows whose name, product, note or category has this text; several separated by commas, any is enough"),
            "shop":json!({"type":["string","null"],"enum":["amazon","mercadolibre","online","physical",null]}), "min":money("Smallest amount to count, without sign"), "max":money("Largest amount to count, without sign"),
            "includeOffBudget":flag("Also accounts outside the budget"),
            "group":one_of(WidgetGroup::NAMES, "Only for movements (dates also for netWorth). none lists the movements themselves"),
            "measure":one_of(WidgetMeasure::NAMES, "Only for movements: sum (default), count of movements, average per movement, perDay, perMonth, biggest single one, or projected: what the period will end at if it goes on like so far"),
            "sort":one_of(WidgetSort::NAMES, "auto: dates in order, the rest largest first. change: what grew most against the period before"), "limit":json!({"type":["integer","null"],"minimum":1,"maximum":50,"description":"Rows drawn; default as many as fit"}),
            "compare":flag("Also show the change against the period before, per row too when grouped by something other than dates"), "goal":money("What to measure against, positive: an amount, or a whole number of movements with measure count"), "goalKind":one_of(WidgetGoalKind::NAMES, "limit: not to go over it (default). target: to reach it"),
            "note":text("Small line under the title; the text itself with source note"), "icon":json!({"type":["string","null"],"enum":WIDGET_ICONS.iter().map(|i| json!(i)).chain([Value::Null]).collect::<Vec<_>>()}),
            "color":one_of(WidgetColor::NAMES, "auto: each category its own, otherwise the app's"), "background":one_of(WidgetBackground::NAMES, "plain, soft tint or solid color"),
            "showTitle":flag("Default true"), "showTotal":flag("The total above rows; default true"), "showIcons":flag("Default true"), "showShare":flag("Percentage of each row"), "decimals":flag("Default true; false rounds to whole units"), "dense":flag("Tighter rows"),
            "link":one_of(WidgetLink::NAMES, "Screen a click opens; auto is the one of its source"), "width":cells("Columns it starts with"), "height":cells("Rows it starts with, of about 100 px"),
        }), &[], false, false),
        spec("delete_widget", "Delete a widget made with save_widget. The ones the app brings cannot be deleted: hide them with arrange_dashboard. Returns the deleted definition.", json!({"id":text("Widget id (see get_dashboard)")}), &["id"], false, true),
        spec("arrange_dashboard", "Reorder, resize, hide or show widgets of Resumen. The given ones go first, in that order, and the rest follow as they were; to change only one in place, give every widget up to it. Returns the whole arrangement.", json!({
            "widgets":{"type":"array","minItems":1,"items":schema(json!({"id":text("Id from get_dashboard: hero, kpis, Widget/p3…"),"hidden":{"type":"boolean"},"width":cells("Columns"),"height":cells("Rows of about 100 px")}), &["id"])}}), &["widgets"], false, false),
    ]
}

fn place_json(p: &WidgetPlace) -> Value {
    let own = p.id.strip_prefix('w').filter(|n| n.parse::<i64>().is_ok());
    json!({"id":own.map_or_else(|| p.id.clone(), |n| format!("Widget/p{n}")),"title":p.title,"hidden":p.hidden,"width":p.w,"height":p.h})
}
/// The definition as the tool takes it: decimal amounts and prefixed ids.
fn spec_json(spec: &WidgetSpec) -> Value {
    let mut v = serde_json::to_value(spec).expect("a widget is plain data");
    // A goal is in what the widget measures.
    for key in MONEY.into_iter().filter(|k| *k != "goal" || spec.measure != WidgetMeasure::Count) { if let Some(cents) = v[key].as_i64() { v[key] = json!(dec(cents)); } }
    for (key, entity) in LISTS { v[key] = v[key].as_array().into_iter().flatten().filter_map(Value::as_i64).map(|n| json!(id(entity, n))).collect(); }
    v
}
fn data_json(spec: &WidgetSpec, d: &WidgetData) -> Value {
    let amount = |n: i64| if spec.measure == WidgetMeasure::Count { json!(n) } else { json!(dec(n)) };
    // Ungrouped, the rows are the movements themselves.
    let row = |n: i64| if spec.group == WidgetGroup::None { json!(dec(n)) } else { amount(n) };
    json!({"value":amount(d.value),"previous":d.previous.map(amount),"goal":d.goal.map(amount),"startDate":d.start,"endDate":d.end,"totalRows":d.total_rows,"leftOutOffBudget":d.left_out,
        "rows":d.rows.iter().take(50).map(|r| {
            let mut v = json!({"label":r.label,"value":row(r.value),"target":r.target.map(dec),"date":r.date,"detail":r.detail});
            if let Some(before) = r.previous { v["previous"] = row(before); }
            v
        }).collect::<Vec<_>>()})
}

pub(super) fn call(store: &mut Store, name: &str, a: &Args, today: NaiveDate) -> Result<Value, ToolError> {
    let month = service::this_month(today);
    Ok(match name {
        "get_dashboard" => {
            let shown = service::dashboard(store, today, month).map_err(err)?.widgets;
            service::dashboard_places(store).map_err(err)?.iter().map(|p| {
                let mut v = place_json(p);
                if let Some(w) = shown.iter().find(|w| p.id == format!("w{}", w.id)) {
                    v["definition"] = spec_json(&w.spec);
                    v["shows"] = w.data.as_ref().map_or_else(|| json!({"error":w.error}), |d| data_json(&w.spec, d));
                }
                v
            }).collect()
        }
        "save_widget" => {
            let widget = a.id("id", "Widget")?;
            let mut fields = match widget { Some(n) => serde_json::to_value(service::widget(store, n).map_err(err)?).map_err(err)?, None => json!({}) };
            let all = fields.as_object_mut().expect("a definition is an object");
            let counts = |all: &serde_json::Map<String, Value>| all.get("measure").is_some_and(|m| m == "count");
            let counted = counts(all);
            for (key, value) in a.0.as_object().into_iter().flatten().filter(|(k, _)| !["id", "perfil"].contains(&k.as_str())) {
                let entity = LISTS.iter().find(|(list, _)| list == key).map(|(_, entity)| *entity);
                if value.is_null() { all.remove(key); }
                else if MONEY.contains(&key.as_str()) { all.insert(key.clone(), json!(a.cents(key)?)); }
                else if let Some(entity) = entity {
                    let list = value.as_array().ok_or_else(|| ToolError(format!("{key}: expected a list of ids")))?;
                    let numbers = list.iter().map(|v| if *v == json!(id(entity, 0)) { Ok(0) } else { required_id(&Args(&json!({key:v})), key, entity) }).collect::<Result<Vec<_>, _>>()?;
                    all.insert(key.clone(), json!(numbers));
                } else { all.insert(key.clone(), value.clone()); }
            }
            if counts(all) {
                if a.0.get("goal").is_some_and(|g| !g.is_null()) { all.insert("goal".into(), json!(a.int("goal", 0, 1, 1_000_000)?)); }
                else if !counted && all.get("goal").is_some_and(|g| !g.is_null()) { return Err(ToolError("goal: with measure count it is a number of movements; give a new one, or null".into())); }
            } else if counted && a.0.get("goal").is_none() && all.get("goal").is_some_and(|g| !g.is_null()) { return Err(ToolError("goal: it was a number of movements; give an amount, or null".into())); }
            let definition: WidgetSpec = serde_json::from_value(fields).map_err(err)?;
            let saved = service::save_widget(store, widget, definition).map_err(err)?;
            let definition = service::widget(store, saved).map_err(err)?;
            let data = service::preview_widget(store, definition.clone(), today, month).map_err(err)?;
            json!({"id":id("Widget", saved),"title":definition.title,"definition":spec_json(&definition),"shows":data_json(&definition, &data)})
        }
        "delete_widget" => {
            let widget = required_id(a, "id", "Widget")?;
            let definition = service::delete_widget(store, widget).map_err(err)?;
            json!({"id":id("Widget", widget),"title":definition.title,"definition":spec_json(&definition)})
        }
        "arrange_dashboard" => {
            let list = a.0.get("widgets").and_then(Value::as_array).filter(|l| !l.is_empty()).ok_or_else(|| ToolError("widgets: expected a list of widgets".into()))?;
            let moves = list.iter().map(|item| {
                let item = Args(item);
                let id = item.required_string("id")?;
                let size = |key: &str| Ok::<_, ToolError>(Some(item.int(key, 0, 1, 6)?).filter(|n| *n > 0).map(|n| n as u32));
                Ok(WidgetMove { id: id.strip_prefix("Widget/p").map_or_else(|| id.to_owned(), |n| format!("w{n}")), hidden: item.bool("hidden")?, w: size("width")?, h: size("height")? })
            }).collect::<Result<Vec<_>, ToolError>>()?;
            service::arrange_dashboard(store, &moves).map_err(err)?.iter().map(place_json).collect()
        }
        _ => return Err(ToolError(format!("Unknown tool: {name}"))),
    })
}
