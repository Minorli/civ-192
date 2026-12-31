//! `civ192-server` entry point: single-port (`:9192`) HTTP + Binary WebSocket authoritative
//! universe gateway and `admin reset` CLI.

use anyhow::{Context, Result};
use clap::Parser;
use net_ws::cli::{run_admin_reset, AdminAction, Cli, Commands};
use net_ws::{build_router, AppState, ServerConfig};
use tracing::info;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let env_filter =
        EnvFilter::try_new(&cli.rust_log).unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .init();

    match cli.command.unwrap_or(Commands::Serve) {
        Commands::Serve => {
            let config = ServerConfig {
                bind_addr: cli.bind_addr.clone(),
                db_path: cli.db_path.clone(),
                static_dir: cli.static_dir.clone(),
                updates_dir: cli.updates_dir.clone(),
                updates_max_mbps: cli.updates_max_mbps,
                seed_override_hex: None,
            };

            let state = AppState::initialize(config)?;
            let sim_handle = state.spawn_simulation_loop();
            let app = build_router(state);

            let listener = tokio::net::TcpListener::bind(&cli.bind_addr)
                .await
                .with_context(|| format!("failed to bind civ192-server on {}", cli.bind_addr))?;

            info!(
                bind_addr = %cli.bind_addr,
                db_path = %cli.db_path.display(),
                version = env!("CARGO_PKG_VERSION"),
                "civ192-server single-port HTTP + Binary WebSocket gateway listening"
            );

            let serve_res = axum::serve(listener, app)
                .with_graceful_shutdown(shutdown_signal())
                .await
                .context("HTTP/WebSocket server terminated with error");

            sim_handle.abort();
            serve_res?;
            Ok(())
        }
        Commands::Admin { action } => match action {
            AdminAction::Reset(args) => {
                let report = run_admin_reset(&cli.db_path, &args)?;
                let json = serde_json::to_string_pretty(&report)
                    .context("failed to format admin reset report")?;
                println!("{json}");
                Ok(())
            }
        },
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sigterm) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sigterm.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
    info!("Shutdown signal received; stopping civ192-server");
}
