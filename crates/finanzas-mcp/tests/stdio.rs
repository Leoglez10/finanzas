use std::{io::{BufRead, BufReader, Write}, process::{Command, Stdio}, time::{SystemTime, UNIX_EPOCH}};
use serde_json::{json, Value};

#[test]
fn stdio_initializes_lists_and_calls_tools() {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("finanzas-mcp-{}-{unique}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (db, negocio) = (dir.join("finanzas.db"), dir.join("negocio.db"));
    let mut child = Command::new(env!("CARGO_BIN_EXE_finanzas-mcp"))
        .env("FINANZAS_DB", &db).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    fn send(input: &mut impl Write, value: Value) { writeln!(input, "{value}").unwrap(); input.flush().unwrap(); }
    fn recv(output: &mut impl BufRead) -> Value { let mut line = String::new(); assert!(output.read_line(&mut line).unwrap() > 0, "server closed stdout"); serde_json::from_str(&line).unwrap() }
    send(&mut input,json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"claude-code","version":"1"}}}));
    let init=recv(&mut output); assert_eq!(init["result"]["serverInfo"]["name"],"finanzas"); assert_eq!(init["result"]["serverInfo"]["version"],"1.0.0"); assert!(init["result"]["instructions"].as_str().unwrap().contains("set_account_style"));
    send(&mut input,json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    send(&mut input,json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}));
    let list=recv(&mut output); let tools=list["result"]["tools"].as_array().unwrap();
    let names: Vec<_> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names,["list_accounts","get_transactions","list_categories","get_budget_month","suggest_budget","spending_by_category","add_transaction","update_transaction","delete_transaction","set_budget_amount","list_schedules","skip_schedule","list_wishes","save_wish","reserve_wish","archive_wish","evaluate_wish","get_upcoming","get_debts","set_card_terms","save_installment","delete_installment","create_account","set_account_style","create_category","update_category","save_category_group","save_schedule","post_schedule","delete_schedule","set_wish_item_paid","complete_wish","tag_transaction","get_overview","add_transactions","list_family","save_family_subscription","delete_family_subscription","set_payer","list_profiles","save_transfer","update_account","delete_account","save_loan","save_investment_value","get_assets","save_family_member","delete_family_member","save_family_card","delete_family_card","save_family_charge","delete_family_charge","set_family_reimbursed","get_subscriptions","get_report","get_calendar","restore_wish","restore_schedule","post_family_subscription","stop_family_subscription","get_debit_cards","set_debit_card","list_logos","set_logo","export_csv","create_pocket","get_settings","update_settings","create_profile","switch_profile","rename_profile","delete_profile","get_dashboard","save_widget","delete_widget","arrange_dashboard"]);
    assert_eq!(tools[0]["annotations"]["readOnlyHint"],true); assert_eq!(tools[8]["annotations"]["destructiveHint"],true);
    send(&mut input,json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_accounts","arguments":{}}}));
    let result=recv(&mut output); assert_eq!(result["result"]["content"][0]["text"],"[]"); assert_ne!(result["result"]["isError"],true);
    send(&mut input,json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_upcoming","arguments":{"days":366}}}));
    let error=recv(&mut output); assert_eq!(error["result"]["content"][0]["text"],"Error: days: expected an integer from 0 to 365"); assert_eq!(error["result"]["isError"],true);
    send(&mut input,json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"get_transactions","arguments":{"startDate":"2026-09-01","endDate":"2026-09-30"}}}));
    let sorted=recv(&mut output); assert_eq!(sorted["result"]["content"][0]["text"],"{\n  \"total\": 0,\n  \"transactions\": [],\n  \"truncated\": false\n}");
    assert_eq!(tools[0]["inputSchema"]["properties"]["perfil"]["type"],"string");
    std::fs::write(&negocio, b"").unwrap();
    send(&mut input,json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"set_budget_amount","arguments":{"perfil":"negocio","month":"2026-11","categoryId":"Category/p999","amount":1}}}));
    let separate=recv(&mut output); assert_eq!(separate["result"]["content"][0]["text"],"Error: categoryId: not found");
    assert!(negocio.exists(), "negocio profile opens its own file");
    send(&mut input,json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"list_accounts","arguments":{"perfil":"otro"}}}));
    let bad=recv(&mut output); assert_eq!(bad["result"]["content"][0]["text"],"Error: perfil: unknown profile otro"); assert_eq!(bad["result"]["isError"],true);
    send(&mut input,json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"nope","arguments":{}}}));
    let unknown=recv(&mut output); assert_eq!(unknown["result"]["content"][0]["text"],"Error: Unknown tool: nope"); assert_eq!(unknown["result"]["isError"],true);
    assert!(dir.join("mcp-clients").join("claude").exists(), "a known client marks itself connected");
    assert!(!dir.join("mcp-clients").join("codex").exists());
    send(&mut input,json!({"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"save_wish","arguments":{"perfil":"negocio","name":"PS5","price":500}}}));
    let saved = recv(&mut output); assert_ne!(saved["result"]["isError"],true);
    let wish: Value = serde_json::from_str(saved["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(wish["price"],500.0); assert_eq!(wish["id"],"Wish/p1");
    send(&mut input,json!({"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"list_wishes","arguments":{}}}));
    assert_eq!(recv(&mut output)["result"]["content"][0]["text"],"[]");
    send(&mut input,json!({"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"list_wishes","arguments":{"perfil":"negocio"}}}));
    let listed = recv(&mut output);
    let wishes: Value = serde_json::from_str(listed["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(wishes[0]["wish"]["name"],"PS5"); assert_eq!(wishes[0]["evaluation"]["status"],"unknown");
    // A switch turned off in the app applies to the next call of a server already running.
    std::fs::write(dir.join("settings.json"), r#"{"agents_write":false}"#).unwrap();
    send(&mut input,json!({"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"save_wish","arguments":{"name":"No","price":1}}}));
    let refused = recv(&mut output); assert_eq!(refused["result"]["isError"],true); assert!(refused["result"]["content"][0]["text"].as_str().unwrap().contains("Registrar y editar"));
    send(&mut input,json!({"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"list_wishes","arguments":{}}}));
    assert_eq!(recv(&mut output)["result"]["content"][0]["text"],"[]", "nothing was saved, and reading still works");
    drop(input); assert!(child.wait().unwrap().success());
}
