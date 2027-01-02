use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;

use clap::Parser;
use kaio_daemon::{DEFAULT_PORT, DaemonConfig, default_allowed_origins, run_server};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[derive(Debug, Parser)]
#[command(name = "kaio-daemon", about = "Kaio Code local-first daemon")]
struct Cli {
    #[arg(long, env = "KAIO_DAEMON_PORT", default_value_t = DEFAULT_PORT)]
    port: u16,

    #[arg(long, env = "KAIO_DB_PATH", default_value = "kaio-code.db")]
    db_path: PathBuf,

    #[arg(long, env = "KAIO_DAEMON_TOKEN")]
    token: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cli = Cli::parse();
    let auth_token = cli.token.unwrap_or_else(|| Uuid::new_v4().to_string());

    let config = DaemonConfig {
        host: IpAddr::V4(Ipv4Addr::LOCALHOST),
        port: cli.port,
        db_path: cli.db_path,
        auth_token,
        allowed_origins: default_allowed_origins(),
    };

    run_server(config).await?;
    Ok(())
}
