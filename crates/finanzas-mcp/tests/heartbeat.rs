//! Clients on MCP 2026-07-28 never send `initialize`: each request says who they are. They must show as connected too.
use std::{io::{BufRead, BufReader, Write}, process::{Command, Stdio}};
use serde_json::{json, Value};

#[test]
fn a_client_that_identifies_itself_per_request_is_marked_connected() {
    let dir = std::env::temp_dir().join(format!("finanzas-mcp-heartbeat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_finanzas-mcp")).env("FINANZAS_DB", dir.join("finanzas.db")).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (mut input, mut output) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
    let mut ask = |id: i32, method: &str, mut params: Value| {
        let meta = json!({"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"claude-code","version":"2"},"io.modelcontextprotocol/clientCapabilities":{}});
        params["_meta"] = meta;
        writeln!(input, "{}", json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})).unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()
    };
    assert!(ask(1, "server/discover", json!({}))["result"].is_object());
    assert!(ask(2, "tools/list", json!({}))["result"]["tools"].is_array());
    assert!(dir.join("mcp-clients").join("claude").exists());
    // The app learns who is working; only changes are listed.
    let seen = || finanzas_core::activity::activities(&dir.join("mcp-clients"));
    ask(3, "tools/call", json!({"name":"list_accounts","arguments":{}}));
    assert_eq!((seen()[0].agent.as_deref(), seen()[0].changes.len()), (Some("Claude"), 0));
    ask(4, "tools/call", json!({"name":"save_wish","arguments":{"name":"PS5","price":500}}));
    ask(5, "tools/call", json!({"name":"save_wish","arguments":{"price":500}}));
    assert_eq!(seen()[0].changes.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["Nuevo: PS5 (deseo)"], "a refused call changed nothing");
    drop(input);
    assert!(child.wait().unwrap().success());
    std::fs::remove_dir_all(dir).unwrap();
}
