use std::{collections::HashMap, path::PathBuf, sync::{Mutex, Once}};

use finanzas_core::{activity::Activity, settings, store::Store};
use finanzas_mcp::{notice, tools};
use rmcp::{
    model::{CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool, ToolAnnotations},
    service::RequestContext,
    ErrorData, RoleServer, ServerHandler, ServiceExt,
};
use serde_json::Value;

struct Finanzas { stores: Mutex<HashMap<String, Store>>, heartbeat_dir: PathBuf, beating: Once, activity: Mutex<Activity> }

impl Finanzas {
    /// Tells the app about a call, and what it changed.
    fn note(&self, change: Option<finanzas_core::activity::Change>) {
        if let Ok(mut activity) = self.activity.lock() { activity.record(&self.heartbeat_dir, change); }
    }
    /// Marks a known client as connected for the app's Ajustes screen, from its first request until the server ends.
    /// Asked on requests and not at startup: since MCP 2026-07-28 there is no handshake and each request carries the client.
    fn seen(&self, context: &RequestContext<RoleServer>) {
        let Some(agent) = context.client_info().and_then(|c| finanzas_core::agents::Agent::from_client(&c.name)) else { return };
        self.beating.call_once(|| {
            if let Ok(mut activity) = self.activity.lock() { activity.agent = Some(agent.name().into()); }
            let dir = self.heartbeat_dir.clone();
            let _ = finanzas_core::agents::beat(&dir, agent);
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(finanzas_core::agents::BEAT).await;
                    let _ = finanzas_core::agents::beat(&dir, agent);
                }
            });
        });
    }
}

impl ServerHandler for Finanzas {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("finanzas", "1.0.0"))
            .with_instructions("Personal finances of the user (Finanzas app). Amounts are decimal currency units; negative = outflow. \
To add a bank or card the user names: create_account, then set_account_style with icon bank (card for credit cards), the color closest \
to the bank's brand and, when you can, its logo downloaded to a local file passed as imagePath; for a credit card also set_card_terms. \
Purchases in months go to save_installment after recording the full purchase with add_transaction. \
For a purchase, payee is the store (Amazon), product what was bought in a few words, shop where (amazon, mercadolibre, online or physical), \
categoryId follows the product and not the store, and notes only something else worth remembering. Look for the same amount around that \
date first, so nothing is recorded twice. If the paying account is not known, ask. \
Before saying what the user owes or can spend, use myShare and not amount or debt: paidBy is what someone else pays. When the user says \
someone else pays something or they split it, save it with set_payer instead of a note. \
When the user wants to see something on the home screen, make it there with save_widget instead of only answering.")
    }

    async fn list_tools(&self, _: Option<PaginatedRequestParams>, context: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        self.seen(&context);
        let tools = tools::specs().into_iter().map(|spec| {
            let schema = spec.input_schema.as_object().expect("tool schema is an object").clone();
            Tool::new(spec.name, spec.description, schema)
                .with_annotations(ToolAnnotations::new().read_only(spec.read_only).destructive(spec.destructive))
        }).collect();
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(&self, request: CallToolRequestParams, context: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        self.seen(&context);
        self.note(None);
        let args = Value::Object(request.arguments.unwrap_or_default());
        // Read on every call, so a switch turned off in the app applies at once. Unreadable settings are refused, not guessed.
        let settings = settings::default_path().ok_or_else(|| "Unable to determine settings path".to_owned()).and_then(|p| settings::load(&p))
            .map_err(|e| tools::ToolError(format!("settings.json: {e}")));
        let result = settings.and_then(|s| tools::allowed(&request.name, &args, &s)).and_then(|()| tools::profile(&args)).and_then(|profile| {
            let mut stores = self.stores.lock().map_err(|e| tools::ToolError(e.to_string()))?;
            // Profiles are created, renamed and deleted in the app; only an existing one is opened.
            let path = Store::profile_path(&profile).filter(|path| profile == "personal" || path.exists());
            let Some(path) = path else { stores.remove(&profile); return Err(tools::ToolError(format!("perfil: unknown profile {profile}"))) };
            if !stores.contains_key(&profile) { stores.insert(profile.clone(), Store::open(path).map_err(|e| tools::ToolError(e.to_string()))?); }
            let store = stores.get_mut(&profile).expect("store opened above");
            let result = tools::call(store, &request.name, &args, chrono::Local::now().date_naive());
            // A renamed or deleted profile must not stay open here under its old name.
            if result.is_ok() && matches!(request.name.as_ref(), "rename_profile" | "delete_profile") {
                if let Some(slug) = args.get("slug").and_then(Value::as_str) { stores.remove(slug); }
            }
            if let Some(change) = result.as_ref().ok().and_then(|value| notice::change(&request.name, &args, value, &profile)) { self.note(Some(change)); }
            result
        }).and_then(|value| serde_json::to_string_pretty(&value).map_err(|e| tools::ToolError(e.to_string())));
        Ok(match result {
            Ok(text) => CallToolResult::success(vec![ContentBlock::text(text)]),
            Err(error) => CallToolResult::error(vec![ContentBlock::text(format!("Error: {error}"))]),
        }.into())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Store::default_path().ok_or("Unable to determine database path")?;
    let heartbeat_dir = finanzas_core::agents::heartbeat_dir(&path);
    let server = Finanzas { stores: Mutex::new(HashMap::from([("personal".to_owned(), Store::open(path)?)])), heartbeat_dir, beating: Once::new(), activity: Mutex::default() };
    let running = server.serve(rmcp::transport::stdio()).await?;
    running.waiting().await?;
    Ok(())
}
