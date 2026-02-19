mod brp;
mod error;
mod server;
mod targets;

use clap::Parser;
use rmcp::{ServiceExt, transport::stdio};
use tracing_subscriber::EnvFilter;

#[derive(Parser, Debug)]
#[command(name = "bevy_mcp", about = "MCP server for Bevy Remote Protocol")]
struct Cli {
    /// Target Bevy instances in the format name=host:port (repeatable).
    /// Default: default=localhost:15702
    #[arg(long = "target", value_name = "NAME=HOST:PORT")]
    targets: Vec<String>,
}

fn parse_target(s: &str) -> Result<(String, String, u16), String> {
    let (name, addr) = s
        .split_once('=')
        .ok_or_else(|| format!("invalid target format '{s}', expected name=host:port"))?;
    let (host, port_str) = addr
        .rsplit_once(':')
        .ok_or_else(|| format!("invalid address format '{addr}', expected host:port"))?;
    let port: u16 = port_str
        .parse()
        .map_err(|_| format!("invalid port '{port_str}'"))?;
    Ok((name.to_string(), host.to_string(), port))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let cli = Cli::parse();

    let mut parsed_targets = Vec::new();
    for t in &cli.targets {
        parsed_targets.push(parse_target(t).map_err(|e| anyhow::anyhow!(e))?);
    }

    if parsed_targets.is_empty() {
        parsed_targets.push(("default".to_string(), "localhost".to_string(), 15702));
    }

    let target_manager = targets::TargetManager::new(parsed_targets, None);
    let server = server::BevyMcp::new(target_manager);

    tracing::info!("Starting bevy_mcp server");

    let service = server.serve(stdio()).await.inspect_err(|e| {
        tracing::error!("serving error: {:?}", e);
    })?;

    service.waiting().await?;
    Ok(())
}
