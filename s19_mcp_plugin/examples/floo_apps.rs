//! Run from examples/floo so the normal plugin loader finds its manifest.
use anthropic_ai_sdk::types::message::{Message, Role};
use anyhow::{Context, Result, ensure};
use s19_mcp_plugin::{
    LoopState, extract_text, get_llm_client, load_mcp_router,
    permission::{PermissionManager, PermissionMode},
    tool::toolset,
};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(180), run())
        .await
        .context("Floo example timed out")?
}

async fn run() -> Result<()> {
    let client = get_llm_client()?;
    let router = load_mcp_router().await?;
    let mut state = LoopState::new(
        client,
        toolset(),
        router,
        PermissionManager::try_new(PermissionMode::Default)?,
    );
    let result = async {
        let tools = state.mcp_router.all_tools();
        for name in ["list_orgs", "list_apps"] {
            ensure!(
                tools.iter().any(|tool| tool.name == format!("mcp__floo__apps__{name}")),
                "Missing {name}; run from s19_mcp_plugin/examples/floo, export FLOO_KEY, and check the connection log"
            );
        }
        state.context.push(Message::new_text(
            Role::User,
            "Use Floo list_orgs to find my organizations, then use list_apps to list the \
             apps in the first organization and summarize what is deployed there. Do not \
             create, change, or deploy anything.".to_string(),
        ));
        state.agent_loop().await?;
        if let Some(message) = state.context.last() {
            println!("Final response:\n{}", extract_text(&message.content));
        }
        Ok(())
    }.await;
    state.mcp_router.disconnect_all().await;
    result
}
