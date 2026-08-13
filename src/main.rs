mod client;
mod server;

use client::CiCdClient;
use rmcp::{ServiceExt, transport::stdio};
use server::CiCdServer;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("info".parse().unwrap()),
        )
        .init();
    let token = std::env::var("GITHUB_TOKEN")
        .or_else(|_| std::env::var("GITHUB_PERSONAL_ACCESS_TOKEN"))
        .unwrap_or_default();
    let client = Arc::new(CiCdClient::new(token));
    let server = CiCdServer {
        client,
        tasks: rmcp::task_manager::TaskManager::new(),
    };
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
