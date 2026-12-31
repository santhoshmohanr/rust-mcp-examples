
use anyhow::{Context, Result};
use serde_json::{json, Value};

use std::process::Stdio;

use tokio::{
    io::{
        AsyncBufReadExt,
        AsyncWriteExt,
        BufReader,
        Lines,
    },
    process::{
        Child,
        ChildStdin,
        ChildStdout,
        Command,
    },
};

struct McpClient {
    child: Child,
    stdin: ChildStdin,
    stdout: Lines<BufReader<ChildStdout>>,
    request_id: u64,
}

impl McpClient {

    // Connect to MCP server
    async fn connect(server_path: &str) -> Result<Self> {

        let mut child = Command::new(server_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true)
            .spawn()?;

        let stdin = child.stdin.take()
            .context("Failed to open server stdin")?;

        let stdout = child.stdout.take()
            .context("Failed to open server stdout")?;

        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout).lines(),
            request_id: 0,
        })
    }

    // Send JSON-RPC request
    async fn request(
        &mut self,
        method: &str,
        params: Value,
    ) -> Result<Value> {

        self.request_id += 1;
        let id = self.request_id;

        let request = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        });

        println!(
            "\nREQUEST:\n{}",
            serde_json::to_string_pretty(&request)?
        );

        self.send(request).await?;

        // Wait for the matching response
        while let Some(line) = self.stdout.next_line().await? {

            let response: Value = serde_json::from_str(&line)?;

            if response.get("id") == Some(&json!(id)) {
                println!(
                    "\nRESPONSE:\n{}",
                    serde_json::to_string_pretty(&response)?
                );

                return Ok(response);
            }
        }

        anyhow::bail!("MCP server closed the connection")
    }

    // Send JSON-RPC notification
    async fn notify(&mut self, method: &str) -> Result<()> {

        self.send(json!({
            "jsonrpc": "2.0",
            "method": method
        })).await
    }

    // Write JSON-RPC message to STDIO
    async fn send(&mut self, message: Value) -> Result<()> {

        let payload = format!("{}\n", message);

        self.stdin.write_all(payload.as_bytes()).await?;
        self.stdin.flush().await?;

        Ok(())
    }

    // 1. Server discovery
    async fn discover(&mut self) -> Result<Value> {

        let response = self.request(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {
                    "name": "rust-mcp-client",
                    "version": "1.0.0"
                }
            }),
        ).await?;

        if let Some(error) = response.get("error") {
            anyhow::bail!("Initialization failed: {}", error);
        }

        self.notify("notifications/initialized").await?;

        Ok(response)
    }

    // 2. List available tools
    async fn list_tools(&mut self) -> Result<Value> {

        self.request("tools/list", json!({})).await
    }

    // 3. Execute a tool
    async fn call_tool(
        &mut self,
        name: &str,
        arguments: Value,
    ) -> Result<Value> {

        self.request(
            "tools/call",
            json!({
                "name": name,
                "arguments": arguments
            }),
        ).await
    }

    // 4. Invalid method
    async fn fly(&mut self) -> Result<Value> {

        self.request("tools/fly", json!({})).await
    }

    // Disconnect from MCP server
    async fn disconnect(mut self) -> Result<()> {

        drop(self.stdin);
        self.child.wait().await?;

        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {

    let server_path = std::env::args()
        .nth(1)
        .context("Usage: rust-mcp-client <server-path>")?;

    let mut client = McpClient::connect(&server_path).await?;

    println!("\n===== SERVER DISCOVERY =====");
    client.discover().await?;

    println!("\n===== LIST TOOLS =====");
    client.list_tools().await?;

    println!("\n===== CALL ADD TOOL =====");
    client.call_tool(
        "add",
        json!({
            "a": 10,
            "b": 20
        }),
    ).await?;

    println!("\n===== CALL GREET TOOL =====");
    client.call_tool(
        "greet",
        json!({
            "name": "Santhosh"
        }),
    ).await?;

    println!("\n===== CALL CROP TOOL =====");
    client.call_tool(
        "get_crop_details",
        json!({
            "crop": "tomato"
        }),
    ).await?;

    println!("\n===== INVALID METHOD =====");
    client.fly().await?;

    client.disconnect().await?;

    Ok(())
}
