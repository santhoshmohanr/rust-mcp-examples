
use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_router, transport::stdio, ServiceExt};
use serde::{Deserialize};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct AddRequest {
    a: i32,
    b: i32,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct GreetRequest {
    name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct CropRequest {
    crop: String,
}

#[derive(Debug, Clone)]
struct DemoMCPServer;

#[tool_router(server_handler)]
impl DemoMCPServer {
    #[tool(description = "Add two numbers")]
    fn add(
        &self,
        Parameters(req): Parameters<AddRequest>
    ) -> String {
        (i64::from(req.a) + i64::from(req.b)).to_string()
    }

    #[tool(description="Generate a Personalized greetings")]
    fn greet(
        &self,
        Parameters(req): Parameters<GreetRequest>
    ) -> String {
        format!("Hello, {}! Welcome to Rust MCP.", req.name)
    }   

    #[tool(description = "Get sample agricultural crop details")]
    fn get_crop_details(
        &self,
        Parameters(req): Parameters<CropRequest>,
    ) -> String {
        match req.crop.to_lowercase().as_str() {
            "tomato" => {
                "Crop: Tomato, Duration: 90 days".to_string()
            }
            "rice" => {
                "Crop: Rice, Duration: 120 days".to_string()
            }
            "carrot" => {
                "Crop: Carrot, Duration: 80 days".to_string()
            }
            _ => format!("Crop {} not found", req.crop),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {

    eprintln!("Starting Rust MCP Server...");

    let service = DemoMCPServer
        .serve(stdio())
        .await?;

    service.waiting().await?;

    Ok(())
}