//! Authoritative 10 Hz universe runtime bridging the 512-bit 4-body chaos core,
//! epoch/civilization state machine, and SQLite Shared Heritage Vault.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use epoch_engine::{EpochEngineError, EpochTickOutcome, EpochWorldEngine, EnvironmentSample};
use heritage_vault::{
    ArchivedSeasonSummary, ChronicleRecord, HeritageVault, MonolithRecord, PioneerRecord,
    UniverseCheckpoint,
};
use physics_cns512::{ChaosEngine512, ObserverSite, PhaseSpaceArchiveBlob};
use protocol_wire::{
    format_civ_label, AtmosphericSnowPhase, CalendarForecastSnapshot, CatastropheKind,
    CircuitEvalSummary, ClientRole, CommandPayload, EpochEventNotice, EraClassification,
    GameProgressionLevel, ServerFrame, SettlementStateSnapshot, SkyObservationSnapshot,
};
use serde::Serialize;
use tokio::sync::{broadcast, Mutex};
use tokio::task::JoinHandle;
use tracing::{error, info, warn};

/// Default continental settlement subscribed when a client omits `settlement_id`.
pub const DEFAULT_SETTLEMENT_ID: &str = "east-basin";

/// Authoritative simulation tick cadence (10 Hz = 100 ms).
pub const TICK_INTERVAL_MS: u64 = 100;

/// Simulation delta in real seconds per 10 Hz tick.
pub const TICK_DT_REAL_SECS: f64 = 0.1;

/// Base rate in `1.0x` Stable Era: ~30 Trisolaran days per real hour (~0.0821355 yr/hr,
/// i.e. ~2.2815e-5 yr/sec, or ~2.2815e-6 yr per 100 ms tick), dynamically scaled by
/// `1.0x` / `12.0x` / `120.0x` hourglass time compression.
pub const BASE_YEARS_PER_REAL_SEC: f64 = (30.0 / 365.25) / 3600.0;

/// Broadcast `SettlementUpdate` every 5 ticks (2 Hz at 10 Hz simulation rate).
const SETTLEMENT_BROADCAST_DIVISOR: u64 = 5;

/// Persist `UniverseCheckpoint` to SQLite every 50 ticks (5 seconds at 10 Hz).
const CHECKPOINT_SAVE_DIVISOR: u64 = 50;

/// Maximum cached idempotency responses retained per epoch before pruning.
const MAX_IDEMPOTENCY_CACHE_LEN: usize = 2_048;

/// Broadcast payload containing all continental `SkyObservationSnapshot` projections for one tick.
pub type SkyTickBroadcast = Arc<HashMap<String, SkyObservationSnapshot>>;

/// Runtime configuration for `civ192-server`.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub bind_addr: String,
    pub db_path: PathBuf,
    pub static_dir: Option<PathBuf>,
    pub updates_dir: Option<PathBuf>,
    pub updates_max_mbps: Option<f64>,
    pub seed_override_hex: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "0.0.0.0:9192".to_string(),
            db_path: PathBuf::from("./data/universe.db"),
            static_dir: None,
            updates_dir: None,
            updates_max_mbps: None,
            seed_override_hex: None,
        }
    }
}

/// Public read-only status snapshot returned by `GET /api/status` (Fog-of-Astrophysics clean).
#[derive(Debug, Clone, Serialize)]
pub struct PublicStatusSnapshot {
    pub season_id: u64,
    pub epoch_id: u64,
    pub civ_number: u64,
    pub current_civ_label: String,
    pub civ_label: String,
    pub progression_level: GameProgressionLevel,
    pub era: EraClassification,
    pub active_catastrophe: CatastropheKind,
    pub snow_phase: AtmosphericSnowPhase,
    pub surface_temp_kelvin: f32,
    pub surface_radiative_flux_wm2: f32,
    pub giant_moon_present: bool,
    pub time_compression_factor: f64,
    pub exit_portal_active: bool,
    pub exodus_ships_completed: u16,
    pub exodus_fleet_ignited: bool,
    pub discovered_monolith_count: u32,
    pub unexcavated_monolith_count: u32,
    pub watchers_online: usize,
    pub operators_online: usize,
    pub settlements_alive: usize,
    pub sim_time_years: f64,
    pub settlements: Vec<SettlementStateSnapshot>,
}

/// Public chronicle dataset loaded from `HeritageVault` for `GET /api/chronicle`.
#[derive(Debug, Clone)]
pub struct PublicChronicleData {
    pub season_id: u64,
    pub species_memory_baseline: f32,
    pub chronicles: Vec<ChronicleRecord>,
    pub monoliths: Vec<MonolithRecord>,
    pub pioneers: Vec<PioneerRecord>,
    pub archived_seasons: Vec<ArchivedSeasonSummary>,
}

/// Handshake state assembled when a client sends `ClientHello`.
#[derive(Debug, Clone)]
pub struct HandshakeBundle {
    pub resolved_settlement_id: String,
    pub welcome: ServerFrame,
    pub settlements_frame: ServerFrame,
    pub initial_sky: Option<SkyObservationSnapshot>,
}

#[derive(Debug, Clone)]
struct CachedCommandResult {
    accepted: bool,
    code: String,
    message: String,
    circuit_eval: Option<CircuitEvalSummary>,
    calendar_forecast: Option<CalendarForecastSnapshot>,
}

struct UniverseCore {
    season_id: u64,
    species_memory_baseline: f32,
    epoch_start_sim_years: f64,
    tick_counter: u64,
    current_era: EraClassification,
    current_catastrophe: CatastropheKind,
    current_snow_phase: AtmosphericSnowPhase,
    current_time_compression: f64,
    exit_portal_active: bool,
    physics: ChaosEngine512,
    epoch: EpochWorldEngine,
    vault: HeritageVault,
    latest_skies: HashMap<String, SkyObservationSnapshot>,
    idempotency_cache: HashMap<String, CachedCommandResult>,
}

impl UniverseCore {
    fn project_all_sites(&mut self) -> Vec<(String, EnvironmentSample)> {
        let sites = self.epoch.observer_sites();
        let settlements = self.epoch.settlements_snapshot();
        let epoch_id = self.epoch.epoch_id();
        let global_civ = self.epoch.global_civ_counter();

        let mut env_samples = Vec::with_capacity(sites.len());
        let mut next_skies = HashMap::with_capacity(sites.len());

        for (settlement_id, lat, lon) in sites {
            let site_civ = settlements
                .iter()
                .find(|s| s.settlement_id == settlement_id)
                .map(|s| s.civ_number)
                .unwrap_or(global_civ);

            let site = ObserverSite {
                settlement_id: settlement_id.clone(),
                latitude_deg: lat,
                longitude_deg: lon,
            };

            let (mut snap, diag) = self.physics.project_sky(
                epoch_id,
                site_civ,
                &site,
                self.current_era,
                self.current_catastrophe,
                self.current_snow_phase,
                self.current_time_compression,
                self.exit_portal_active,
            );
            snap.exodus_ships_completed = self.epoch.exodus_ships_completed();
            snap.exodus_fleet_ignited = self.epoch.exodus_fleet_ignited();
            snap.discovered_monolith_count = self.epoch.discovered_monolith_count();
            snap.unexcavated_monolith_count = self.epoch.unexcavated_monolith_count();
            snap.calendar_forecast = self.epoch.latest_calendar_forecast(&snap.settlement_id);

            let sample = EnvironmentSample {
                sim_time_years: snap.sim_time_years,
                surface_temp_kelvin: snap.surface_temp_kelvin,
                surface_radiative_flux_wm2: snap.surface_radiative_flux_wm2,
                effective_gravity_vec: snap.effective_gravity_vec,
                near_sun_count: diag.near_sun_count,
                flying_star_count: diag.flying_star_count,
                eclipsed_count: diag.eclipsed_count,
                max_colinearity_cos: diag.max_colinearity_cos,
                roche_ratio_max: diag.roche_ratio_max,
                stationary_omen: diag.stationary_flying_star_detected,
                local_lyapunov_estimate: diag.local_lyapunov_estimate,
            };

            next_skies.insert(settlement_id.clone(), snap);
            env_samples.push((settlement_id, sample));
        }

        self.latest_skies = next_skies;
        env_samples
    }

    fn sync_sky_metadata(&mut self) {
        let epoch_id = self.epoch.epoch_id();
        let giant_moon_present = self.epoch.giant_moon_present();
        let settlements = self.epoch.settlements_snapshot();
        let global_civ = self.epoch.global_civ_counter();
        let exodus_ships_completed = self.epoch.exodus_ships_completed();
        let exodus_fleet_ignited = self.epoch.exodus_fleet_ignited();
        let discovered_monolith_count = self.epoch.discovered_monolith_count();
        let unexcavated_monolith_count = self.epoch.unexcavated_monolith_count();

        for (site_id, snap) in self.latest_skies.iter_mut() {
            snap.epoch_id = epoch_id;
            snap.civ_number = settlements
                .iter()
                .find(|s| &s.settlement_id == site_id)
                .map(|s| s.civ_number)
                .unwrap_or(global_civ);
            snap.era = self.current_era;
            snap.active_catastrophe = self.current_catastrophe;
            snap.snow_phase = self.current_snow_phase;
            snap.time_compression_factor = self.current_time_compression;
            snap.exit_portal_active = self.exit_portal_active;
            snap.giant_moon_present = giant_moon_present;
            snap.exodus_ships_completed = exodus_ships_completed;
            snap.exodus_fleet_ignited = exodus_fleet_ignited;
            snap.discovered_monolith_count = discovered_monolith_count;
            snap.unexcavated_monolith_count = unexcavated_monolith_count;
            snap.calendar_forecast = self.epoch.latest_calendar_forecast(site_id);
        }
    }

    fn save_current_checkpoint(&self) -> Result<()> {
        let blob = self.physics.export_archive();
        let blob_json = serde_json::to_string(&blob)
            .context("failed to serialize 512-bit archive blob for checkpoint")?;

        let cp = UniverseCheckpoint {
            season_id: self.season_id,
            epoch_id: self.epoch.epoch_id(),
            global_civ_counter: self.epoch.global_civ_counter(),
            progression_level: self.epoch.progression_level(),
            giant_moon_present: self.epoch.giant_moon_present(),
            species_memory_baseline: self.species_memory_baseline,
            phase_space_blob_json: Some(blob_json),
            exodus_ships_completed: self.epoch.exodus_ships_completed(),
            exodus_fleet_ignited: self.epoch.exodus_fleet_ignited(),
        };
        self.vault
            .save_checkpoint(&cp)
            .context("failed to persist UniverseCheckpoint")?;
        Ok(())
    }

    fn settlement_civ_number(&self, settlement_id: &str) -> u64 {
        self.epoch
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == settlement_id)
            .map(|s| s.civ_number)
            .unwrap_or_else(|| self.epoch.global_civ_counter())
    }

    fn refresh_monolith_counts(&mut self) {
        match self.vault.count_monoliths_by_discovery(self.season_id) {
            Ok((disc, unexc)) => self.epoch.set_monolith_counts(disc, unexc),
            Err(err) => {
                error!(error = %err, "Failed to refresh deep-crust monolith discovery counts");
            }
        }
    }

    fn resolve_settlement_id(&self, requested: Option<&str>) -> String {
        if let Some(req) = requested.map(str::trim).filter(|s| !s.is_empty()) {
            if self.latest_skies.contains_key(req)
                || self.epoch.observer_sites().iter().any(|(id, _, _)| id == req)
            {
                return req.to_string();
            }
        }
        DEFAULT_SETTLEMENT_ID.to_string()
    }
}

/// Shared authoritative application state passed to Axum routes and the 10 Hz runtime loop.
pub struct AppState {
    core: Mutex<UniverseCore>,
    pub sky_tx: broadcast::Sender<SkyTickBroadcast>,
    pub settlement_tx: broadcast::Sender<Arc<ServerFrame>>,
    pub event_tx: broadcast::Sender<Arc<ServerFrame>>,
    watchers_online: AtomicUsize,
    operators_online: AtomicUsize,
    static_dir: Option<PathBuf>,
    updates_dir: PathBuf,
    updates_max_mbps: Option<f64>,
}

impl AppState {
    /// Opens SQLite persistence, restores or initializes the 512-bit 4-body engine and
    /// `EpochWorldEngine`, and prepares broadcast channels for the single-port server.
    pub fn initialize(config: ServerConfig) -> Result<Arc<Self>> {
        let vault = HeritageVault::open(&config.db_path).with_context(|| {
            format!(
                "failed to open HeritageVault at {}",
                config.db_path.display()
            )
        })?;
        let resolved_static_dir = detect_static_dir(config.static_dir.as_deref());
        let resolved_updates_dir =
            crate::cli::resolve_updates_dir(&config.db_path, config.updates_dir.as_deref());
        Self::from_vault(
            vault,
            resolved_static_dir,
            resolved_updates_dir,
            config.updates_max_mbps,
            config.seed_override_hex.as_deref(),
        )
    }

    /// Initializes an ephemeral in-memory server instance (useful for isolated tests).
    pub fn initialize_in_memory(
        static_dir: Option<PathBuf>,
        seed_override_hex: Option<&str>,
    ) -> Result<Arc<Self>> {
        let vault = HeritageVault::open_in_memory().context("failed to open in-memory vault")?;
        let resolved_static_dir = detect_static_dir(static_dir.as_deref());
        let resolved_updates_dir = std::env::var_os("CIV192_UPDATES_DIR")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| PathBuf::from("./data/updates"));
        Self::from_vault(
            vault,
            resolved_static_dir,
            resolved_updates_dir,
            None,
            seed_override_hex,
        )
    }

    fn from_vault(
        vault: HeritageVault,
        static_dir: Option<PathBuf>,
        updates_dir: PathBuf,
        updates_max_mbps: Option<f64>,
        seed_override_hex: Option<&str>,
    ) -> Result<Arc<Self>> {
        let mut checkpoint = vault
            .load_checkpoint()
            .context("failed to load UniverseCheckpoint")?;

        let (mut physics, needs_checkpoint_save) = match checkpoint.phase_space_blob_json.as_deref()
        {
            Some(raw_json) => match serde_json::from_str::<PhaseSpaceArchiveBlob>(raw_json)
                .ok()
                .and_then(|blob| ChaosEngine512::from_archive(&blob).ok())
            {
                Some(restored) => {
                    info!(
                        season_id = checkpoint.season_id,
                        epoch_id = checkpoint.epoch_id,
                        civ = %format_civ_label(checkpoint.global_civ_counter),
                        "Restored 512-bit 4-body phase-space state from SQLite checkpoint"
                    );
                    (restored, false)
                }
                None => {
                    warn!(
                        "Checkpoint phase_space_blob_json did not match PhaseSpaceArchiveBlob v1; initializing fresh 512-bit state"
                    );
                    (init_fresh_physics(seed_override_hex)?, true)
                }
            },
            None => {
                info!(
                    season_id = checkpoint.season_id,
                    civ = %format_civ_label(checkpoint.global_civ_counter),
                    "Genesis Zero initialization: creating fresh 512-bit 4-body chaos engine"
                );
                (init_fresh_physics(seed_override_hex)?, true)
            }
        };

        if checkpoint.giant_moon_present && !physics.giant_moon_present() {
            physics.mark_giant_moon_formed();
        }

        if needs_checkpoint_save {
            let blob = physics.export_archive();
            let blob_json = serde_json::to_string(&blob)
                .context("failed to serialize initial 512-bit archive blob")?;
            checkpoint.phase_space_blob_json = Some(blob_json);
            vault
                .save_checkpoint(&checkpoint)
                .context("failed to persist initial 512-bit checkpoint")?;
        }

        let mut epoch = EpochWorldEngine::new_genesis_zero(checkpoint.species_memory_baseline);
        let (disc_monoliths, unexc_monoliths) = vault
            .count_monoliths_by_discovery(checkpoint.season_id)
            .context("failed to count deep-crust monoliths by discovery status")?;
        epoch.set_monolith_counts(disc_monoliths, unexc_monoliths);
        epoch.restore_metadata(
            checkpoint.epoch_id,
            checkpoint.global_civ_counter,
            checkpoint.progression_level,
            checkpoint.giant_moon_present,
            checkpoint.species_memory_baseline,
        );
        epoch.restore_exodus_state(
            checkpoint.exodus_ships_completed,
            checkpoint.exodus_fleet_ignited,
        );

        let initial_sim_years = physics.sim_time_years();
        let mut core = UniverseCore {
            season_id: checkpoint.season_id,
            species_memory_baseline: checkpoint.species_memory_baseline,
            epoch_start_sim_years: initial_sim_years,
            tick_counter: 0,
            current_era: EraClassification::StableEra,
            current_catastrophe: CatastropheKind::None,
            current_snow_phase: AtmosphericSnowPhase::None,
            current_time_compression: 1.0,
            exit_portal_active: false,
            physics,
            epoch,
            vault,
            latest_skies: HashMap::new(),
            idempotency_cache: HashMap::new(),
        };

        // Populate initial projected sky snapshots across all three continents immediately.
        let _ = core.project_all_sites();

        let (sky_tx, _) = broadcast::channel(64);
        let (settlement_tx, _) = broadcast::channel(32);
        let (event_tx, _) = broadcast::channel(128);

        let normalized_max_mbps = updates_max_mbps.filter(|&v| v.is_finite() && v > 0.0);

        Ok(Arc::new(Self {
            core: Mutex::new(core),
            sky_tx,
            settlement_tx,
            event_tx,
            watchers_online: AtomicUsize::new(0),
            operators_online: AtomicUsize::new(0),
            static_dir,
            updates_dir,
            updates_max_mbps: normalized_max_mbps,
        }))
    }

    /// Returns the resolved static bundle directory for `client-observatory/dist`, if available.
    pub fn static_dir(&self) -> Option<&Path> {
        self.static_dir.as_deref()
    }

    /// Returns the configured directory for locally hosted client update artifacts.
    pub fn updates_dir(&self) -> &Path {
        &self.updates_dir
    }

    /// Returns the optional bandwidth cap in Mbps for streaming `/updates/*` packages.
    pub fn updates_max_mbps(&self) -> Option<f64> {
        self.updates_max_mbps
    }

    /// Spawns the authoritative 10 Hz (`100 ms`) Tokio universe simulation loop.
    pub fn spawn_simulation_loop(self: &Arc<Self>) -> JoinHandle<()> {
        let state = Arc::clone(self);
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(TICK_INTERVAL_MS));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            loop {
                interval.tick().await;
                if let Err(err) = state.step_simulation_tick(TICK_DT_REAL_SECS).await {
                    error!(error = %err, "Authoritative 10 Hz simulation tick failed");
                }
            }
        })
    }

    /// Advances the authoritative 512-bit chaos engine and epoch state machine by one tick.
    pub async fn step_simulation_tick(&self, dt_real_secs: f64) -> Result<EpochTickOutcome> {
        self.step_simulation_with_env(dt_real_secs, None).await
    }

    /// Advances the simulation using either live 512-bit sky projections (`None`) or explicit
    /// per-site environment samples (`Some`), exercising the exact same production epoch-wipe,
    /// SQLite persistence, and broadcast pipeline.
    pub async fn step_simulation_with_env(
        &self,
        dt_real_secs: f64,
        override_env: Option<Vec<(String, EnvironmentSample)>>,
    ) -> Result<EpochTickOutcome> {
        let (outcome, sky_broadcast, settlement_frame, broadcast_events) = {
            let mut core = self.core.lock().await;
            core.tick_counter = core.tick_counter.saturating_add(1);

            let delta_years =
                BASE_YEARS_PER_REAL_SEC * dt_real_secs.max(0.0) * core.current_time_compression;
            core.physics
                .step_years(delta_years)
                .context("512-bit chaos integration step failed")?;

            let projected_env = core.project_all_sites();
            let env_for_epoch = override_env.unwrap_or(projected_env);

            let outcome = core.epoch.tick(dt_real_secs, &env_for_epoch);

            core.current_era = outcome.era;
            core.current_catastrophe = outcome.active_catastrophe;
            core.current_snow_phase = outcome.snow_phase;
            core.current_time_compression = outcome.recommended_time_compression;
            core.exit_portal_active = outcome.exit_portal_active;

            let mut events_to_broadcast: Vec<EpochEventNotice> = Vec::new();
            let mut force_reproject = false;

            if outcome.giant_moon_newly_formed {
                core.physics.mark_giant_moon_formed();
                force_reproject = true;
            }

            let season_id = core.season_id;
            for ev in &outcome.events {
                if let Err(err) = core.vault.append_chronicle(season_id, ev) {
                    error!(error = %err, event_code = %ev.event_code, "Failed to persist chronicle event");
                }
                events_to_broadcast.push(ev.clone());
            }

            if outcome.epoch_wiped {
                let blob = core.physics.export_archive();
                let blob_json = serde_json::to_string(&blob)
                    .context("failed to export 512-bit phase-space archive during Epoch Wipe")?;

                let next_epoch_id = core.epoch.epoch_id().saturating_add(1);
                let next_civ_counter = core.epoch.global_civ_counter().saturating_add(1);
                let survival_years =
                    (core.physics.sim_time_years() - core.epoch_start_sim_years).max(0.0);

                let new_baseline = core
                    .vault
                    .record_epoch_wipe(
                        next_epoch_id,
                        next_civ_counter,
                        outcome.peak_temp_kelvin,
                        outcome.peak_roche_ratio,
                        survival_years,
                        &blob_json,
                    )
                    .context("failed to record Epoch Wipe in HeritageVault")?;

                core.species_memory_baseline = new_baseline;
                let reborn_event = core.epoch.begin_next_epoch_after_wipe(new_baseline);
                core.refresh_monolith_counts();
                core.epoch_start_sim_years = core.physics.sim_time_years();
                core.idempotency_cache.clear();
                core.current_era = EraClassification::StableEra;
                core.current_catastrophe = CatastropheKind::None;
                core.current_snow_phase = AtmosphericSnowPhase::None;
                core.current_time_compression = 1.0;
                core.exit_portal_active = false;
                force_reproject = true;

                if let Err(err) = core.vault.append_chronicle(season_id, &reborn_event) {
                    error!(error = %err, "Failed to persist EPOCH_REBORN chronicle event");
                }
                if let Err(err) = core.save_current_checkpoint() {
                    error!(error = %err, "Failed to persist post-wipe checkpoint");
                }
                info!(
                    season_id,
                    epoch_id = core.epoch.epoch_id(),
                    civ = %format_civ_label(core.epoch.global_civ_counter()),
                    baseline = new_baseline,
                    exodus_ships = core.epoch.exodus_ships_completed(),
                    "Epoch Wipe completed; orbital continuity preserved"
                );
                events_to_broadcast.push(reborn_event);
            }

            if force_reproject {
                let _ = core.project_all_sites();
            } else {
                core.sync_sky_metadata();
            }

            if core.tick_counter % CHECKPOINT_SAVE_DIVISOR == 0 {
                if let Err(err) = core.save_current_checkpoint() {
                    error!(error = %err, "Periodic UniverseCheckpoint persistence failed");
                }
            }

            let sky_map = Arc::new(core.latest_skies.clone());
            let should_send_settlements = core.tick_counter % SETTLEMENT_BROADCAST_DIVISOR == 0
                || outcome.epoch_wiped
                || !events_to_broadcast.is_empty();
            let settlement_frame = if should_send_settlements {
                Some(Arc::new(ServerFrame::SettlementUpdate {
                    epoch_id: core.epoch.epoch_id(),
                    settlements: core.epoch.settlements_snapshot(),
                }))
            } else {
                None
            };

            (outcome, sky_map, settlement_frame, events_to_broadcast)
        };

        let _ = self.sky_tx.send(sky_broadcast);
        if let Some(frame) = settlement_frame {
            let _ = self.settlement_tx.send(frame);
        }
        for ev in broadcast_events {
            let _ = self.event_tx.send(Arc::new(ServerFrame::EpochEvent(ev)));
        }

        Ok(outcome)
    }

    /// Registers a newly connected client role in the online gauges.
    pub fn register_role(&self, role: ClientRole) {
        match role {
            ClientRole::ObservatoryWatcher => {
                self.watchers_online.fetch_add(1, Ordering::Relaxed);
            }
            ClientRole::SettlementOperator => {
                self.operators_online.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Unregisters a disconnected client role from the online gauges.
    pub fn unregister_role(&self, role: ClientRole) {
        let counter = match role {
            ClientRole::ObservatoryWatcher => &self.watchers_online,
            ClientRole::SettlementOperator => &self.operators_online,
        };
        let mut current = counter.load(Ordering::Relaxed);
        while current > 0 {
            match counter.compare_exchange_weak(
                current,
                current - 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(next) => current = next,
            }
        }
    }

    /// Handles a `ClientHello` handshake (initial or mid-session update), rehydrating
    /// returning `SettlementOperator` offline rolls when applicable.
    pub async fn handle_client_hello(
        &self,
        role: ClientRole,
        player_handle: Option<&str>,
        requested_settlement: Option<&str>,
        last_known_epoch_id: Option<u64>,
    ) -> HandshakeBundle {
        let core = self.core.lock().await;
        let current_epoch_id = core.epoch.epoch_id();
        let resolved_settlement_id = core.resolve_settlement_id(requested_settlement);
        let current_civ = core.settlement_civ_number(&resolved_settlement_id);
        let clean_handle = player_handle.map(str::trim).filter(|h| !h.is_empty());

        let epoch_wiped_since_client = last_known_epoch_id
            .map(|last| current_epoch_id > last)
            .unwrap_or(false);

        let wakeup_chronicle_log = if role == ClientRole::SettlementOperator {
            if let Some(handle) = clean_handle {
                match core.vault.rehydrate_returning_player(
                    core.season_id,
                    handle,
                    current_civ,
                    core.physics.sim_time_years(),
                ) {
                    Ok(log) => log,
                    Err(err) => {
                        error!(
                            error = %err,
                            player_handle = handle,
                            "Failed to rehydrate returning operator roll"
                        );
                        None
                    }
                }
            } else {
                None
            }
        } else {
            None
        };

        let pioneer_greeting = if let Some(handle) = clean_handle {
            match core
                .vault
                .lookup_pioneer_greeting(core.season_id, handle, current_civ)
            {
                Ok(greeting) => greeting,
                Err(err) => {
                    error!(
                        error = %err,
                        player_handle = handle,
                        "Failed to query pioneer Hall of Fame greeting"
                    );
                    None
                }
            }
        } else {
            None
        };

        let welcome = ServerFrame::ServerWelcome {
            protocol_version: protocol_wire::PROTOCOL_VERSION_V1,
            assigned_role: role,
            season_id: core.season_id,
            epoch_id: current_epoch_id,
            current_civ_label: format_civ_label(current_civ),
            epoch_wiped_since_client,
            wakeup_chronicle_log,
            progression_level: core.epoch.progression_level(),
            giant_moon_present: core.epoch.giant_moon_present(),
            heartbeat_interval_secs: protocol_wire::HEARTBEAT_INTERVAL_SECS,
            pioneer_greeting,
            exodus_ships_completed: core.epoch.exodus_ships_completed(),
            exodus_fleet_ignited: core.epoch.exodus_fleet_ignited(),
        };

        let settlements_frame = ServerFrame::SettlementUpdate {
            epoch_id: current_epoch_id,
            settlements: core.epoch.settlements_snapshot(),
        };

        let initial_sky = core
            .latest_skies
            .get(&resolved_settlement_id)
            .or_else(|| core.latest_skies.get(DEFAULT_SETTLEMENT_ID))
            .or_else(|| core.latest_skies.values().next())
            .cloned();

        HandshakeBundle {
            resolved_settlement_id,
            welcome,
            settlements_frame,
            initial_sky,
        }
    }

    /// Executes an authenticated `SettlementOperator` command with idempotency protection,
    /// persisting engraved/excavated monoliths, Pioneer Hall of Fame milestones, surface
    /// ephemeris forecasts, Exodus shipyard progress, and physical micro-perturbations.
    pub async fn execute_operator_command(
        &self,
        client_seq: u64,
        idempotency_key: &str,
        player_handle: Option<&str>,
        payload: CommandPayload,
    ) -> ServerFrame {
        let clean_handle = player_handle.map(str::trim).filter(|h| !h.is_empty());

        let (ack, sky_update, settlement_update, broadcast_events) = {
            let mut core = self.core.lock().await;

            let clean_key = idempotency_key.trim();
            if !clean_key.is_empty() {
                if let Some(cached) = core.idempotency_cache.get(clean_key).cloned() {
                    return ServerFrame::CommandAck {
                        client_seq,
                        accepted: cached.accepted,
                        code: cached.code,
                        message: cached.message,
                        circuit_eval: cached.circuit_eval,
                        calendar_forecast: cached.calendar_forecast,
                    };
                }
            }

            let season_id = core.season_id;
            let prev_progression = core.epoch.progression_level();

            // Pre-resolve ExcavateMonolith against SQLite crust records before mutating epoch state.
            let effective_payload = match &payload {
                CommandPayload::ExcavateMonolith {
                    settlement_id,
                    monolith_id,
                } => {
                    let monoliths = match core.vault.list_monoliths(season_id) {
                        Ok(list) => list,
                        Err(err) => {
                            error!(error = %err, "Failed to query monoliths for excavation");
                            return ServerFrame::CommandAck {
                                client_seq,
                                accepted: false,
                                code: "ERR_VAULT_READ".to_string(),
                                message: format!("Failed to query monoliths: {err}"),
                                circuit_eval: None,
                                calendar_forecast: None,
                            };
                        }
                    };

                    let resolved_id = if *monolith_id > 0
                        && monoliths.iter().any(|m| {
                            m.id == *monolith_id
                                && !m.discovered_in_current_epoch
                                && m.weathering_integrity > 0.0
                        }) {
                        Some(*monolith_id)
                    } else {
                        monoliths
                            .iter()
                            .filter(|m| {
                                !m.discovered_in_current_epoch && m.weathering_integrity > 0.0
                            })
                            .min_by_key(|m| m.id)
                            .map(|m| m.id)
                    };

                    let Some(target_monolith_id) = resolved_id else {
                        let code = "ERR_NO_UNEXCAVATED_MONOLITH".to_string();
                        let message = "当前地壳暂无待发掘的远古石碑".to_string();
                        if !clean_key.is_empty() {
                            if core.idempotency_cache.len() >= MAX_IDEMPOTENCY_CACHE_LEN {
                                core.idempotency_cache.clear();
                            }
                            core.idempotency_cache.insert(
                                clean_key.to_string(),
                                CachedCommandResult {
                                    accepted: false,
                                    code: code.clone(),
                                    message: message.clone(),
                                    circuit_eval: None,
                                    calendar_forecast: None,
                                },
                            );
                        }
                        return ServerFrame::CommandAck {
                            client_seq,
                            accepted: false,
                            code,
                            message,
                            circuit_eval: None,
                            calendar_forecast: None,
                        };
                    };

                    // Ensure the settlement is eligible before mutating SQLite monolith discovery state.
                    let settlement_eligible = core
                        .epoch
                        .settlements_snapshot()
                        .into_iter()
                        .find(|s| &s.settlement_id == settlement_id)
                        .map(|s| s.alive && s.awake_population > 0)
                        .unwrap_or(false);

                    if settlement_eligible {
                        match core.vault.excavate_monolith(target_monolith_id) {
                            Ok(true) => {}
                            Ok(false) => {
                                return ServerFrame::CommandAck {
                                    client_seq,
                                    accepted: false,
                                    code: "ERR_NO_UNEXCAVATED_MONOLITH".to_string(),
                                    message: "当前地壳暂无待发掘的远古石碑".to_string(),
                                    circuit_eval: None,
                                    calendar_forecast: None,
                                };
                            }
                            Err(err) => {
                                error!(error = %err, "Failed to mark monolith excavated in vault");
                                return ServerFrame::CommandAck {
                                    client_seq,
                                    accepted: false,
                                    code: "ERR_VAULT_WRITE".to_string(),
                                    message: format!("Failed to excavate monolith: {err}"),
                                    circuit_eval: None,
                                    calendar_forecast: None,
                                };
                            }
                        }
                    }

                    CommandPayload::ExcavateMonolith {
                        settlement_id: settlement_id.clone(),
                        monolith_id: target_monolith_id,
                    }
                }
                _ => payload.clone(),
            };

            let result = core.epoch.apply_command(&effective_payload);
            match result {
                Ok((message, circuit_eval, mut events)) => {
                    let mut calendar_forecast: Option<CalendarForecastSnapshot> = None;
                    let mut needs_sky_broadcast = false;
                    let mut needs_checkpoint_save = false;

                    match &effective_payload {
                        CommandPayload::EngraveMonolith {
                            settlement_id,
                            stratum_tier,
                            title,
                            inscription_payload,
                            coords_lat_deg,
                            coords_lon_deg,
                        } => {
                            let origin_civ = core.settlement_civ_number(settlement_id);

                            if let Err(err) = core.vault.engrave_monolith(
                                season_id,
                                origin_civ,
                                settlement_id,
                                *stratum_tier,
                                title,
                                inscription_payload,
                                *coords_lat_deg,
                                *coords_lon_deg,
                            ) {
                                error!(error = %err, "Failed to persist engraved monolith");
                                return ServerFrame::CommandAck {
                                    client_seq,
                                    accepted: false,
                                    code: "ERR_VAULT_WRITE".to_string(),
                                    message: format!("Failed to persist monolith: {err}"),
                                    circuit_eval: None,
                                    calendar_forecast: None,
                                };
                            }
                            core.refresh_monolith_counts();
                            if let Some(handle) = clean_handle {
                                if let Err(err) = core.vault.record_pioneer_achievement(
                                    season_id,
                                    handle,
                                    "深层碑林铭刻先驱",
                                    "MONOLITH_ENGRAVER",
                                    origin_civ,
                                ) {
                                    error!(error = %err, "Failed to record monolith engraver pioneer");
                                }
                            }
                            needs_sky_broadcast = true;
                        }
                        CommandPayload::ExcavateMonolith { settlement_id, .. } => {
                            let origin_civ = core.settlement_civ_number(settlement_id);
                            core.refresh_monolith_counts();
                            if let Some(handle) = clean_handle {
                                if let Err(err) = core.vault.record_pioneer_achievement(
                                    season_id,
                                    handle,
                                    "远古地壳碑林破译者",
                                    "MONOLITH_EXCAVATOR",
                                    origin_civ,
                                ) {
                                    error!(error = %err, "Failed to record monolith excavator pioneer");
                                }
                            }
                            needs_sky_broadcast = true;
                        }
                        CommandPayload::RunEphemerisForecast {
                            settlement_id,
                            precision_bits,
                        } => {
                            let origin_civ = core.settlement_civ_number(settlement_id);
                            let site = core
                                .epoch
                                .observer_sites()
                                .into_iter()
                                .find(|(id, _, _)| id == settlement_id)
                                .map(|(id, lat, lon)| ObserverSite {
                                    settlement_id: id,
                                    latitude_deg: lat,
                                    longitude_deg: lon,
                                })
                                .unwrap_or_else(|| ObserverSite {
                                    settlement_id: settlement_id.clone(),
                                    latitude_deg: 34.2,
                                    longitude_deg: 108.9,
                                });

                            let prior = core.epoch.latest_calendar_forecast(settlement_id);
                            let forecast = core.physics.compile_surface_ephemeris_forecast(
                                &site,
                                *precision_bits,
                                prior.as_ref(),
                            );
                            let extra_events = core
                                .epoch
                                .record_calendar_forecast(settlement_id, forecast.clone());
                            let pivot_unlocked = extra_events
                                .iter()
                                .any(|e| e.event_code == "PROGRESSION_PIVOT_192")
                                || (prev_progression
                                    < GameProgressionLevel::Pivot192ChaosUnsolvable
                                    && core.epoch.progression_level()
                                        >= GameProgressionLevel::Pivot192ChaosUnsolvable);

                            if pivot_unlocked {
                                if let Some(handle) = clean_handle {
                                    if let Err(err) = core.vault.record_pioneer_achievement(
                                        season_id,
                                        handle,
                                        "第192号三体混沌证伪先贤",
                                        "PIVOT_192_CHAOS_PROOF",
                                        origin_civ,
                                    ) {
                                        error!(error = %err, "Failed to record Pivot #192 pioneer");
                                    }
                                }
                                needs_checkpoint_save = true;
                            }

                            events.extend(extra_events);
                            calendar_forecast = Some(forecast);
                            needs_sky_broadcast = true;
                        }
                        CommandPayload::BuildExodusShips { settlement_id, .. } => {
                            let origin_civ = core.settlement_civ_number(settlement_id);
                            if let Err(err) = core.vault.save_exodus_progress(
                                core.epoch.exodus_ships_completed(),
                                core.epoch.exodus_fleet_ignited(),
                            ) {
                                error!(error = %err, "Failed to persist Exodus shipyard progress");
                            }
                            if let Some(handle) = clean_handle {
                                if let Err(err) = core.vault.record_pioneer_achievement(
                                    season_id,
                                    handle,
                                    "同步轨道远征造舰师",
                                    "EXODUS_SHIPBUILDER",
                                    origin_civ,
                                ) {
                                    error!(error = %err, "Failed to record Exodus shipbuilder pioneer");
                                }
                            }
                            needs_sky_broadcast = true;
                        }
                        CommandPayload::IgniteExodusFleet { settlement_id } => {
                            let origin_civ = core.settlement_civ_number(settlement_id);
                            if let Err(err) = core.vault.save_exodus_progress(
                                core.epoch.exodus_ships_completed(),
                                core.epoch.exodus_fleet_ignited(),
                            ) {
                                error!(error = %err, "Failed to persist Exodus fleet ignition");
                            }
                            if let Some(handle) = clean_handle {
                                if let Err(err) = core.vault.record_pioneer_achievement(
                                    season_id,
                                    handle,
                                    "千舰正方形星阵远征领航员",
                                    "EXODUS_FLEET_NAVIGATOR",
                                    origin_civ,
                                ) {
                                    error!(error = %err, "Failed to record Exodus fleet navigator pioneer");
                                }
                            }
                            needs_checkpoint_save = true;
                            needs_sky_broadcast = true;
                        }
                        CommandPayload::MicroPerturbation {
                            kind,
                            intensity_tier,
                            ..
                        } => {
                            core.physics.apply_perturbation(*kind, *intensity_tier);
                        }
                        CommandPayload::Dehydrate { .. }
                        | CommandPayload::Rehydrate { .. }
                        | CommandPayload::CommitCircuit { .. }
                        | CommandPayload::UpgradeVault { .. } => {}
                    }

                    if core.epoch.progression_level() != prev_progression {
                        needs_checkpoint_save = true;
                    }

                    for ev in &events {
                        if let Err(err) = core.vault.append_chronicle(season_id, ev) {
                            error!(error = %err, "Failed to append command chronicle event");
                        }
                    }

                    if needs_checkpoint_save {
                        if let Err(err) = core.save_current_checkpoint() {
                            error!(error = %err, "Failed to persist checkpoint after progression/Exodus command");
                        }
                    }

                    let sky_update = if needs_sky_broadcast {
                        core.sync_sky_metadata();
                        Some(Arc::new(core.latest_skies.clone()))
                    } else {
                        None
                    };

                    if !clean_key.is_empty() {
                        if core.idempotency_cache.len() >= MAX_IDEMPOTENCY_CACHE_LEN {
                            core.idempotency_cache.clear();
                        }
                        core.idempotency_cache.insert(
                            clean_key.to_string(),
                            CachedCommandResult {
                                accepted: true,
                                code: "OK".to_string(),
                                message: message.clone(),
                                circuit_eval: circuit_eval.clone(),
                                calendar_forecast: calendar_forecast.clone(),
                            },
                        );
                    }

                    let ack = ServerFrame::CommandAck {
                        client_seq,
                        accepted: true,
                        code: "OK".to_string(),
                        message,
                        circuit_eval,
                        calendar_forecast,
                    };

                    let settlement_update = Arc::new(ServerFrame::SettlementUpdate {
                        epoch_id: core.epoch.epoch_id(),
                        settlements: core.epoch.settlements_snapshot(),
                    });

                    (ack, sky_update, Some(settlement_update), events)
                }
                Err(err) => {
                    let code = map_engine_error_code(&err).to_string();
                    let message = err.to_string();
                    if !clean_key.is_empty() {
                        if core.idempotency_cache.len() >= MAX_IDEMPOTENCY_CACHE_LEN {
                            core.idempotency_cache.clear();
                        }
                        core.idempotency_cache.insert(
                            clean_key.to_string(),
                            CachedCommandResult {
                                accepted: false,
                                code: code.clone(),
                                message: message.clone(),
                                circuit_eval: None,
                                calendar_forecast: None,
                            },
                        );
                    }

                    let ack = ServerFrame::CommandAck {
                        client_seq,
                        accepted: false,
                        code,
                        message,
                        circuit_eval: None,
                        calendar_forecast: None,
                    };
                    (ack, None, None, Vec::new())
                }
            }
        };

        if let Some(sky_map) = sky_update {
            let _ = self.sky_tx.send(sky_map);
        }
        if let Some(frame) = settlement_update {
            let _ = self.settlement_tx.send(frame);
        }
        for ev in broadcast_events {
            let _ = self.event_tx.send(Arc::new(ServerFrame::EpochEvent(ev)));
        }

        ack
    }

    /// Automatically folds a disconnecting authenticated `SettlementOperator` into their
    /// settlement's subterranean dry vault so they can awaken across intervening civilizations.
    pub async fn handle_operator_disconnect(&self, player_handle: &str, settlement_id: &str) {
        let trimmed = player_handle.trim();
        if trimmed.is_empty() {
            return;
        }

        let settlement_update = {
            let mut core = self.core.lock().await;
            let dehydrated_civ = core
                .epoch
                .dehydrate_disconnecting_player(trimmed, Some(settlement_id));
            let season_id = core.season_id;
            let sim_time_years = core.physics.sim_time_years();

            if let Err(err) = core.vault.store_offline_player_roll(
                season_id,
                trimmed,
                settlement_id,
                dehydrated_civ,
                sim_time_years,
            ) {
                error!(
                    error = %err,
                    player_handle = trimmed,
                    settlement_id,
                    "Failed to store offline operator leather roll"
                );
            }

            Arc::new(ServerFrame::SettlementUpdate {
                epoch_id: core.epoch.epoch_id(),
                settlements: core.epoch.settlements_snapshot(),
            })
        };

        let _ = self.settlement_tx.send(settlement_update);
    }

    /// Builds a Fog-of-Astrophysics-compliant public status snapshot for `GET /api/status`.
    pub async fn public_status(&self) -> PublicStatusSnapshot {
        let core = self.core.lock().await;
        let settlements = core.epoch.settlements_snapshot();
        let settlements_alive = settlements.iter().filter(|s| s.alive).count();
        let civ_number = core.epoch.global_civ_counter();
        let civ_label = format_civ_label(civ_number);

        let primary_sky = core
            .latest_skies
            .get(DEFAULT_SETTLEMENT_ID)
            .or_else(|| core.latest_skies.values().next());

        let (surface_temp_kelvin, surface_radiative_flux_wm2) = primary_sky
            .map(|s| (s.surface_temp_kelvin, s.surface_radiative_flux_wm2))
            .unwrap_or((288.15, 1361.0));

        PublicStatusSnapshot {
            season_id: core.season_id,
            epoch_id: core.epoch.epoch_id(),
            civ_number,
            current_civ_label: civ_label.clone(),
            civ_label,
            progression_level: core.epoch.progression_level(),
            era: core.current_era,
            active_catastrophe: core.current_catastrophe,
            snow_phase: core.current_snow_phase,
            surface_temp_kelvin,
            surface_radiative_flux_wm2,
            giant_moon_present: core.epoch.giant_moon_present(),
            time_compression_factor: core.current_time_compression,
            exit_portal_active: core.exit_portal_active,
            exodus_ships_completed: core.epoch.exodus_ships_completed(),
            exodus_fleet_ignited: core.epoch.exodus_fleet_ignited(),
            discovered_monolith_count: core.epoch.discovered_monolith_count(),
            unexcavated_monolith_count: core.epoch.unexcavated_monolith_count(),
            watchers_online: self.watchers_online.load(Ordering::Relaxed),
            operators_online: self.operators_online.load(Ordering::Relaxed),
            settlements_alive,
            sim_time_years: core.physics.sim_time_years(),
            settlements,
        }
    }

    /// Reads the public chronicle, monolith strata, pioneer Hall of Fame, and archived
    /// season summaries from SQLite.
    pub async fn public_chronicle(&self, limit: usize) -> Result<PublicChronicleData> {
        let core = self.core.lock().await;
        let season_id = core.season_id;
        let chronicles = core
            .vault
            .list_chronicles(season_id, limit)
            .context("failed to query chronicle events")?;
        let monoliths = core
            .vault
            .list_monoliths(season_id)
            .context("failed to query monoliths")?;
        let pioneers = core
            .vault
            .list_pioneers(season_id)
            .context("failed to query pioneer Hall of Fame")?;
        let archived_seasons = core
            .vault
            .list_archived_seasons()
            .context("failed to query archived seasons")?;

        Ok(PublicChronicleData {
            season_id,
            species_memory_baseline: core.species_memory_baseline,
            chronicles,
            monoliths,
            pioneers,
            archived_seasons,
        })
    }
}

/// Returns current UNIX epoch milliseconds for `HeartbeatAck.server_timestamp_ms`.
pub fn now_unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn init_fresh_physics(seed_override_hex: Option<&str>) -> Result<ChaosEngine512> {
    match seed_override_hex {
        Some(raw) => {
            let trimmed = raw.trim();
            let cleaned = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
                .unwrap_or(trimmed);
            ChaosEngine512::from_seed_hex(cleaned)
                .with_context(|| format!("invalid seed hex '{raw}'"))
        }
        None => Ok(ChaosEngine512::from_entropy()),
    }
}

fn detect_static_dir(explicit: Option<&Path>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::with_capacity(4);
    if let Some(dir) = explicit {
        candidates.push(dir.to_path_buf());
    }
    candidates.push(PathBuf::from("./client-observatory/dist"));
    candidates.push(PathBuf::from("../client-observatory/dist"));
    candidates.push(PathBuf::from("/usr/share/civ192/observatory-dist"));

    for candidate in candidates {
        if candidate.is_dir() && candidate.join("index.html").is_file() {
            if let Ok(canon) = std::fs::canonicalize(&candidate) {
                info!(path = %canon.display(), "Serving compiled client-observatory static assets");
                return Some(canon);
            }
            return Some(candidate);
        }
    }

    info!("No compiled client-observatory/dist directory detected; serving embedded fallback observatory page");
    None
}

fn map_engine_error_code(err: &EpochEngineError) -> &'static str {
    match err {
        EpochEngineError::UnknownSettlement { .. } => "ERR_UNKNOWN_SETTLEMENT",
        EpochEngineError::SettlementWiped { .. } => "ERR_SETTLEMENT_WIPED",
        EpochEngineError::InvalidDehydrationRatio { .. } => "ERR_INVALID_DEHYDRATION_RATIO",
        EpochEngineError::NoAwakePopulation { .. } => "ERR_NO_AWAKE_POPULATION",
        EpochEngineError::VaultCapacityExceeded { .. } => "ERR_VAULT_CAPACITY_EXCEEDED",
        EpochEngineError::NoDehydratedRollsAvailable { .. } => "ERR_NO_DEHYDRATED_ROLLS",
        EpochEngineError::LakeFrozenForRehydration { .. } => "ERR_LAKE_FROZEN",
        EpochEngineError::LakeBoilingForRehydration { .. } => "ERR_LAKE_BOILING",
        EpochEngineError::InsufficientWaterReserves { .. } => "ERR_INSUFFICIENT_WATER",
        EpochEngineError::InvalidCircuitNetlist(_) => "ERR_INVALID_CIRCUIT",
        EpochEngineError::InvalidCommandParameter(_) => "ERR_INVALID_PARAMETER",
        EpochEngineError::ProgressionLocked(_) => "ERR_PROGRESSION_LOCKED",
    }
}
