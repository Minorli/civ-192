//! Single-port (`:9192`) authoritative HTTP + Binary WebSocket server crate for
//! Civilization No. 192 (`civ-192`).

pub mod cli;
pub mod http_ws;
pub mod runtime;

pub use cli::{run_admin_reset, AdminAction, AdminResetArgs, Cli, Commands};
pub use http_ws::build_router;
pub use runtime::{
    AppState, PublicChronicleData, PublicStatusSnapshot, ServerConfig, SkyTickBroadcast,
    BASE_YEARS_PER_REAL_SEC, DEFAULT_SETTLEMENT_ID, TICK_DT_REAL_SECS, TICK_INTERVAL_MS,
};
