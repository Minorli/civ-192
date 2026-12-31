//! Command-line interface and administrative universe reset orchestration for `civ192-server`.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use clap::{Parser, Subcommand};
use heritage_vault::{HeritageVault, ResetOptions, ResetReport};
use physics_cns512::ChaosEngine512;

/// Top-level CLI arguments for `civ192-server`.
#[derive(Debug, Clone, Parser)]
#[command(
    name = "civ192-server",
    version,
    about = "Civilization No. 192 (civ-192) single-port authoritative server and universe administration CLI"
)]
pub struct Cli {
    /// Socket address to bind the single-port HTTP + Binary WebSocket server.
    #[arg(
        long,
        env = "CIV192_BIND_ADDR",
        default_value = "0.0.0.0:9192",
        global = true
    )]
    pub bind_addr: String,

    /// Path to the persistent SQLite Shared Heritage Vault database.
    #[arg(
        long,
        env = "CIV192_DB_PATH",
        default_value = "./data/universe.db",
        global = true
    )]
    pub db_path: PathBuf,

    /// Optional path to compiled `client-observatory/dist` static bundle.
    #[arg(long, env = "CIV192_STATIC_DIR", global = true)]
    pub static_dir: Option<PathBuf>,

    /// Optional directory hosting local client update artifacts served under `GET /updates/*path`
    /// (defaults to `<parent_of_db_path>/updates`).
    #[arg(long, env = "CIV192_UPDATES_DIR", global = true)]
    pub updates_dir: Option<PathBuf>,

    /// Optional bandwidth cap in Mbps for streaming `GET /updates/*` client packages
    /// (unset or `<= 0.0` = unlimited for gigabit LAN; e.g. `20.0` for home-broadband WAN).
    #[arg(long, env = "CIV192_UPDATES_MAX_MBPS", global = true)]
    pub updates_max_mbps: Option<f64>,

    /// Tracing log filter directive (e.g. `info`, `net_ws=debug,info`).
    #[arg(long, env = "CIV192_RUST_LOG", default_value = "info", global = true)]
    pub rust_log: String,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// Available top-level subcommands.
#[derive(Debug, Clone, Subcommand)]
pub enum Commands {
    /// Start the single-port (:9192) HTTP + Binary WebSocket authoritative server (default).
    Serve,
    /// Administrative universe lifecycle commands.
    Admin {
        #[command(subcommand)]
        action: AdminAction,
    },
}

/// Administrative subcommands under `civ192-server admin`.
#[derive(Debug, Clone, Subcommand)]
pub enum AdminAction {
    /// Archive the outgoing season chronicle and hard-reset the universe back to Civ #000.
    Reset(AdminResetArgs),
}

/// Arguments for `civ192-server admin reset`.
#[derive(Debug, Clone, Parser)]
pub struct AdminResetArgs {
    /// Mandatory confirmation flag required to perform a destructive hard season reset.
    #[arg(long, default_value_t = false)]
    pub hard: bool,

    /// Optional deterministic hex seed for initializing the new 512-bit 4-body universe.
    #[arg(long)]
    pub seed: Option<String>,

    /// Bury a hidden deep-crust stratum-9 summary relic from the outgoing season into Civ #000.
    #[arg(long, default_value_t = false)]
    pub keep_relic: bool,

    /// Directory where `chronicle-season-<K>.json` is written (defaults to `<db_dir>/archives`).
    #[arg(long)]
    pub archive_dir: Option<PathBuf>,
}

/// Resolves the default archive directory next to `db_path` when `--archive-dir` is omitted.
pub fn resolve_archive_dir(db_path: &Path, explicit: Option<&Path>) -> PathBuf {
    if let Some(dir) = explicit {
        return dir.to_path_buf();
    }
    let base = db_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    base.join("archives")
}

/// Resolves the default local client updates directory next to `db_path` when `--updates-dir`
/// / `CIV192_UPDATES_DIR` is omitted (e.g. `./data/updates` or `/var/lib/civ192/updates`).
pub fn resolve_updates_dir(db_path: &Path, explicit: Option<&Path>) -> PathBuf {
    if let Some(dir) = explicit.filter(|p| !p.as_os_str().is_empty()) {
        return dir.to_path_buf();
    }
    let base = db_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    base.join("updates")
}

/// Executes `civ192-server admin reset --hard [--seed <HEX>] [--keep-relic] [--archive-dir <DIR>]`.
///
/// Opens the SQLite `HeritageVault`, initializes a fresh 512-bit `ChaosEngine512` (either
/// deterministically from `--seed` or from OS hardware entropy), serializes its 512-bit phase-space
/// archive, and delegates atomic archiving + Civ #000 reset to `HeritageVault::execute_admin_reset`.
pub fn run_admin_reset(db_path: &Path, args: &AdminResetArgs) -> Result<ResetReport> {
    if !args.hard {
        return Err(anyhow!(
            "admin universe reset requires --hard confirmation flag"
        ));
    }

    let vault = HeritageVault::open(db_path)
        .with_context(|| format!("failed to open HeritageVault at {}", db_path.display()))?;

    let engine = match args.seed.as_deref() {
        Some(raw_seed) => {
            let trimmed = raw_seed.trim();
            let cleaned = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
                .unwrap_or(trimmed);
            ChaosEngine512::from_seed_hex(cleaned)
                .with_context(|| format!("failed to initialize 512-bit universe from seed '{raw_seed}'"))?
        }
        None => ChaosEngine512::from_entropy(),
    };

    let archive_blob = engine.export_archive();
    let blob_json = serde_json::to_string(&archive_blob)
        .context("failed to serialize initial 512-bit phase-space archive")?;

    let archive_dir = resolve_archive_dir(db_path, args.archive_dir.as_deref());
    let opts = ResetOptions {
        hard: args.hard,
        seed_hex: args.seed.clone(),
        keep_relic: args.keep_relic,
        archive_dir,
    };

    let report = vault
        .execute_admin_reset(&opts, Some(&blob_json))
        .context("admin universe reset failed")?;

    Ok(report)
}
