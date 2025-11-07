mod api;
mod local;
mod types;
mod utils;

use anyhow::Result;
use clap::Parser;
use std::env;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use types::{ServerConfig, TransportType};

#[derive(Parser, Debug)]
#[command(name = "rust-context")]
#[command(about = "A Rust-based MCP server for library documentation with local support", long_about = None)]
struct Args {
    /// Transport type: stdio, http, or sse
    #[arg(long, default_value = "stdio", env = "TRANSPORT")]
    transport: String,

    /// Port for HTTP/SSE transport
    #[arg(long, default_value = "3000", env = "PORT")]
    port: u16,

    /// API key for Context7 API
    #[arg(long, env = "CONTEXT7_API_KEY")]
    api_key: Option<String>,

    /// Path to local documentation directory
    #[arg(long, env = "LOCAL_DOCS_PATH")]
    local_docs_path: Option<String>,

    /// Path to local documentation index
    #[arg(long, env = "LOCAL_DOCS_INDEX", default_value = "./docs-index")]
    local_docs_index: String,

    /// Enable local documentation caching
    #[arg(long, env = "ENABLE_LOCAL_CACHE", default_value = "true")]
    enable_local_cache: bool,

    /// Encryption key for client IP (64 hex characters)
    #[arg(long, env = "CLIENT_IP_ENCRYPTION_KEY")]
    encryption_key: Option<String>,

    /// Index local documentation on startup
    #[arg(long)]
    index_docs: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_context=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = Args::parse();

    // Parse transport type
    let transport_type: TransportType = args
        .transport
        .parse()
        .map_err(|e| anyhow::anyhow!("{}", e))?;

    // Validate transport-specific arguments
    if transport_type == TransportType::Http || transport_type == TransportType::Sse {
        if args.api_key.is_some() {
            eprintln!(
                "Error: --api-key flag is not allowed when using --transport {}. \
                 Use header-based auth at the HTTP layer instead.",
                args.transport
            );
            std::process::exit(1);
        }
    }

    if transport_type == TransportType::Stdio && env::args().any(|arg| arg == "--port") {
        eprintln!("Error: --port flag is not allowed when using --transport stdio.");
        std::process::exit(1);
    }

    // Build server configuration
    let config = ServerConfig {
        api_key: args.api_key.clone(),
        local_docs_path: args.local_docs_path.clone(),
        enable_local_cache: args.enable_local_cache,
        encryption_key: args.encryption_key.clone(),
    };

    // Index local documentation if requested
    if args.index_docs {
        if let Some(docs_path) = &args.local_docs_path {
            index_local_documentation(docs_path, &args.local_docs_index).await?;
            return Ok(());
        } else {
            eprintln!("Error: --local-docs-path must be specified when using --index-docs");
            std::process::exit(1);
        }
    }

    // Start the server based on transport type
    match transport_type {
        TransportType::Stdio => {
            run_stdio_server(config, &args.local_docs_index).await?;
        }
        TransportType::Http | TransportType::Sse => {
            run_http_server(config, args.port, transport_type, &args.local_docs_index).await?;
        }
    }

    Ok(())
}

#[cfg(feature = "local-docs")]
async fn index_local_documentation(docs_path: &str, index_path: &str) -> Result<()> {
    use local::LocalDocIndexer;
    use std::path::Path;

    tracing::info!("Indexing local documentation from: {}", docs_path);

    let mut indexer = LocalDocIndexer::new(Path::new(index_path))?;
    let count = indexer.index_directory(Path::new(docs_path))?;

    tracing::info!("Successfully indexed {} documents", count);
    Ok(())
}

#[cfg(not(feature = "local-docs"))]
async fn index_local_documentation(_docs_path: &str, _index_path: &str) -> Result<()> {
    anyhow::bail!("Local documentation indexing is not enabled. Enable the 'local-docs' feature.");
}

async fn run_stdio_server(_config: ServerConfig, _index_path: &str) -> Result<()> {
    tracing::info!("Starting stdio MCP server...");

    // Note: Full MCP SDK integration will be completed when the Rust SDK is stable
    // For now, this is a placeholder that demonstrates the structure

    eprintln!("Note: Full MCP SDK integration is pending. The Rust MCP SDK is still in development.");
    eprintln!("This server will use a simplified stdio protocol for now.");

    // TODO: Implement full MCP stdio transport when SDK is ready
    // let server = create_mcp_server(config, index_path)?;
    // server.run_stdio().await?;

    Ok(())
}

async fn run_http_server(
    _config: ServerConfig,
    port: u16,
    transport_type: TransportType,
    _index_path: &str,
) -> Result<()> {
    let transport_name = match transport_type {
        TransportType::Http => "HTTP",
        TransportType::Sse => "SSE",
        _ => unreachable!(),
    };

    tracing::info!(
        "Starting {} MCP server on port {}...",
        transport_name,
        port
    );

    // Note: Full MCP SDK integration will be completed when the Rust SDK is stable
    // For now, this is a placeholder that demonstrates the structure

    eprintln!("Note: Full MCP SDK integration is pending. The Rust MCP SDK is still in development.");
    eprintln!("This server will use a simplified HTTP protocol for now.");

    // TODO: Implement full MCP HTTP/SSE transport when SDK is ready
    // let app = create_mcp_http_server(config, index_path)?;
    // let addr = SocketAddr::from(([0, 0, 0, 0], port));
    // axum::Server::bind(&addr)
    //     .serve(app.into_make_service())
    //     .await?;

    Ok(())
}
