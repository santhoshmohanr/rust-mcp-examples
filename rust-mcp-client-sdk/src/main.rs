
use anyhow::{Context, Result};

use rmcp::{
    model::{CallToolRequestParams, ClientRequest},
    transport::TokioChildProcess,
    ServiceExt,
};

use serde_json::json;
use tokio::process::Command;

#[tokio::main]
async fn main() -> Result<()> {

    let server_path = std::env::args()
        .nth(1)
        .context("Usage: rust-mcp-client <server-path>")?;

    // Create STDIO transport
    let transport = TokioChildProcess::new(
        Command::new(server_path)
    )?;

    // Connect and initialize MCP server
    let client = ().serve(transport).await?;

    println!("Connected to MCP server");

    // 1. SERVER DISCOVERY
    println!("\n===== SERVER DISCOVERY =====");

    if let Some(info) = client.peer_info() {
        println!("{:#?}", info);
    }

    // 2. TOOLS/LIST
    println!("\n===== TOOLS/LIST =====");

    let tools = client.list_all_tools().await?;

    for tool in &tools {
        println!("Name: {}", tool.name);
        println!("Description: {:?}", tool.description);
        println!("Schema: {:#?}", tool.input_schema);
        println!("------------------------");
    }

    // 3. TOOLS/CALL - ADD
    println!("\n===== TOOLS/CALL - ADD =====");

    let result = client.call_tool(
        CallToolRequestParams::new("add")
            .with_arguments(
                serde_json::from_value(json!({
                    "a": 10,
                    "b": 20
                }))?
            )
    ).await?;

    println!("{:#?}", result);

    // TOOLS/CALL - GREET
    println!("\n===== TOOLS/CALL - GREET =====");

    let result = client.call_tool(
        CallToolRequestParams::new("greet")
            .with_arguments(
                serde_json::from_value(json!({
                    "name": "Santhosh"
                }))?
            )
    ).await?;

    println!("{:#?}", result);

    // TOOLS/CALL - CROP DETAILS
    println!("\n===== TOOLS/CALL - CROP =====");

    let result = client.call_tool(
        CallToolRequestParams::new("get_crop_details")
            .with_arguments(
                serde_json::from_value(json!({
                    "crop": "tomato"
                }))?
            )
    ).await?;

    println!("{:#?}", result);

    // 4. INVALID METHOD - TOOLS/FLY
    println!("\n===== TOOLS/FLY =====");

    let request: ClientRequest =
        serde_json::from_value(json!({
            "method": "tools/fly",
            "params": {}
        }))?;

    match client.peer().send_request(request).await {
        Ok(response) => {
            println!("Response: {:#?}", response);
        }
        Err(error) => {
            println!("Expected error: {}", error);
        }
    }

    // Disconnect MCP client
    client.cancel().await?;

    println!("\nDisconnected from MCP server");

    Ok(())
}
