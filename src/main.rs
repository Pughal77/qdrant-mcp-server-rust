mod qdrant;

use std::env;
use std::sync::Arc;
use anyhow::Result;
use qdrant::QdrantService;
use rmcp::transport::streamable_http_server::tower::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::ServiceExt;
use tokio::io::{stdin, stdout};

#[tokio::main]
async fn main() -> Result<()> {
    let qdrant_url = env::var("QDRANT_URL").unwrap_or_else(|_| "http://localhost:6334".to_string());
    let service = Arc::new(QdrantService::new(&qdrant_url)?);

    let mode = env::var("MCP_TRANSPORT").unwrap_or_else(|_| "stdio".to_string());

    match mode.as_str() {
        "http" => {
            let config = StreamableHttpServerConfig::default();
            let session_manager = Arc::new(LocalSessionManager::default());
            
            let service_factory = {
                let service = service.clone();
                move || Ok(service.clone())
            };

            let mcp_service = StreamableHttpService::new(
                service_factory,
                session_manager,
                config,
            );

            let app = axum::Router::new().fallback_service(mcp_service);

            let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
            let addr = format!("0.0.0.0:{}", port);
            eprintln!("Starting Qdrant MCP server on http://{}", addr);
            
            let listener = tokio::net::TcpListener::bind(addr).await?;
            axum::serve(listener, app).await?;
        }
        _ => {
            eprintln!("Starting Qdrant MCP server on stdio");
            let running_service = service.serve((stdin(), stdout())).await?;
            running_service.waiting().await?;
        }
    }

    Ok(())
}
