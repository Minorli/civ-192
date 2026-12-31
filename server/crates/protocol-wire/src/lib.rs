//! Binary WebSocket wire contract for Civilization No. 192 (`civ-192`).
//!
//! Strictly enforces the Fog-of-Astrophysics boundary (`protocol/PROTOCOL_SPEC.md`):
//! 512-bit Cartesian phase-space positions, velocities, stellar masses, and integrator
//! internals must never appear in any type exported by this crate.
//!
//! v0.2.0 Phase 3 & Phase 4 extensions retain `PROTOCOL_VERSION_V1 = 1` with `#[serde(default)]`
//! on all newly introduced telemetry fields so v0.1.0 clients remain wire-compatible.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Current binary wire protocol version negotiated during `ClientHello`.
pub const PROTOCOL_VERSION_V1: u16 = 1;

/// Default bidirectional keepalive heartbeat period in seconds (Lucky / NAT safe).
pub const HEARTBEAT_INTERVAL_SECS: u16 = 15;

/// Canonical synchronous-orbit starship count for the `30 x 30` + escort square star array.
pub const EXODUS_FLEET_TARGET_SHIPS: u16 = 1_000;

#[derive(Debug, Error)]
pub enum WireCodecError {
    #[error("failed to encode binary MessagePack frame: {0}")]
    Encode(#[from] rmp_serde::encode::Error),
    #[error("failed to decode binary MessagePack frame: {0}")]
    Decode(#[from] rmp_serde::decode::Error),
    #[error("unsupported protocol version {got} (expected {PROTOCOL_VERSION_V1})")]
    UnsupportedVersion { got: u16 },
}

/// Client permission role declared in `ClientHello`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientRole {
    /// Full settlement operator capable of issuing governance and circuit decrees.
    SettlementOperator,
    /// Read-only watchman observatory subscribed to sky telemetry and chronicles.
    ObservatoryWatcher,
}

/// Atmospheric polarization optical state (`Visible Suns + Flying Stars = 3` outside eclipses).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PolarizationState {
    /// Near-field solar state ($d \le R_c$): gaseous envelope visible as continuous solar disc.
    SolarCorona,
    /// Far-field flying star state ($d > R_c$): outer envelope transparent, collapsed core point.
    FlyingStar,
}

/// Instantaneous surface era classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EraClassification {
    StableEra,
    ChaoticEra,
}

/// Six canonical civilization-ending catastrophes from the Three-Body game chapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CatastropheKind {
    None,
    /// Three flying stars: all three suns recede into deep space (e.g. Civ #137 48-year night).
    EternalNight,
    /// Extreme perihelion passage near a single giant sun (e.g. Civ #141 Mozi inferno).
    GiantSunInferno,
    /// Two suns simultaneously hover in close orbit (e.g. Civ #192 Dual-Sun destruction).
    DualSunZenith,
    /// Zero flying stars: all three suns converge in close orbit (e.g. Civ #183 magma sea).
    TriSolarZenith,
    /// Three suns align colinearly with the planet; tidal lift overcomes surface gravity (Civ #184).
    TriSolarSyzygy,
    /// Roche-limit graze tearing 1/4 planetary rock into the Giant Moon (Civ #191).
    GreatRip,
}

/// Three-stage atmospheric condensation snow profile during an Eternal Night.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AtmosphericSnowPhase {
    None,
    /// Stage 1: ordinary water-vapor snow (< 273.15 K).
    WaterSnow,
    /// Stage 2: heavy dark carbon-dioxide dry-ice snow (< 194.65 K).
    DryIceSnow,
    /// Stage 3: translucent pale-blue mica flakes of solidified oxygen and nitrogen (< 63.15 K).
    SolidOxygenNitrogenSnow,
}

/// Canonical three-stage progression ladder of the Three-Body game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GameProgressionLevel {
    /// Level 1: blind exploration of cosmic structure & flying-star identity (Civ #000 -> #183).
    #[default]
    Level1CosmicStructure,
    /// Level 2: calculus, Qin-1 30-million-soldier human computer & orbital prediction (#184 -> #191).
    Level2MechanicsAndComputation,
    /// Civ #192 Pivot: Giant Pendulum monument & mathematical proof of three-body chaos unsolvability.
    Pivot192ChaosUnsolvable,
    /// Finale ("Three-Body: Expedition"): 30x30 (1,000-starship) synchronous-orbit square star array ignition.
    Exodus30x30StarArray,
}

/// Nine canonical civilizational technology and cultural eras across the Three-Body game chapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CivilizationTechEra {
    /// Civ #000 Tabula Rasa: primitive bonfire and wood/stone gnomon.
    #[default]
    BonfireGnomon,
    /// Civ #137 Warring States: Zhaoge double-layered pyramid, bronze cauldron, King Wen trigrams.
    WarringStatesBronze,
    /// Civ #141 Eastern Han: Mozi's 2-meter double-shell geared bronze universe machine.
    EasternHanCelestialSphere,
    /// Civ #139 Steam Industrial: steam locomotive rail & baseline parallax astrometry.
    SteamRailParallax,
    /// Civ #183 Renaissance / Medieval: Gothic spire dry vaults & Copernicus cosmic football model.
    RenaissanceGothicSpire,
    /// Civ #184 Scientific Revolution x Qin Empire: calculus & 30-million-soldier Qin-1 computer.
    QinEmpireHumanComputer,
    /// Civ #191 Modern Industrial: global radio telegraphy & astronomical monitoring network.
    ModernGlobalNetwork,
    /// Civ #192 Atomic & Information Era: Giant Metal Pendulum monument & electronic supercomputing.
    AtomicInformationPendulum,
    /// Post-#192 Exodus Era: multi-generation synchronous-orbit 30x30 (1,000-ship) shipyard.
    InterstellarExodusShipyard,
}

/// Finite-precision calendar forecast computed strictly from noisy surface optical observations.
///
/// Reproduces canonical calendar failures (e.g. Civ #184 missing an eclipsed dark sun + fixed-point
/// truncation divergence $e^{\lambda t}$ near chaotic saddle points) without leaking 512-bit truth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalendarForecastSnapshot {
    /// Effective fixed-point arithmetic bit width (`8`, `16`, `32`, or `64`).
    pub precision_bits: u8,
    /// Forecast horizon in Trisolaran days.
    pub horizon_days: f32,
    /// Predicted era over the immediate forecast window.
    pub predicted_era: EraClassification,
    /// 12-point predicted surface temperature curve (Kelvin) across `horizon_days`.
    pub predicted_temp_kelvin_curve: Vec<f32>,
    /// True if one or more stars were occluded/near-collinear during observation, risking hidden sun error.
    pub eclipse_blind_spot_risk: bool,
    /// Accumulated divergence index between recent predictions and observed sky (`>= 1.0` proves chaos).
    pub chaos_divergence_index: f32,
    /// Simulation timestamp (years) when this forecast was compiled.
    pub generated_sim_time_years: f64,
}

/// Ground-projected optical telemetry of a single sun in observer topocentric coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StellarOpticalBody {
    /// Opaque star index `0..=2` (never sorted by true stellar mass).
    pub star_index: u8,
    /// Topocentric azimuth in radians `[0, 2*pi)` clockwise from local north.
    pub azimuth_rad: f32,
    /// Topocentric elevation in radians `[-pi/2, pi/2]` (negative = below horizon).
    pub elevation_rad: f32,
    /// Apparent visual angular diameter in radians (collapses across $R_c$ into flying star core).
    pub angular_diameter_rad: f32,
    /// Apparent visual magnitude governing sky luminance and glare.
    pub apparent_magnitude: f32,
    /// Atmospheric polarization optical regime (`SOLAR_CORONA` vs `FLYING_STAR`).
    pub polarization_state: PolarizationState,
    /// Transverse angular speed on the celestial sphere $\omega_t$ (`rad/s`).
    pub transverse_angular_vel: f32,
    /// True if occluded behind another nearer solar disc along line of sight (eclipse blind spot).
    pub eclipsed: bool,
    /// True when a flying star exhibits near-zero transverse angular motion while approaching ("飞星不动").
    pub stationary_omen: bool,
}

/// Downlink optical & thermodynamic surface projection broadcast at 5-10 Hz.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkyObservationSnapshot {
    pub epoch_id: u64,
    pub civ_number: u64,
    pub server_tick: u64,
    pub sim_time_years: f64,
    pub settlement_id: String,
    pub observer_lat_deg: f32,
    pub observer_lon_deg: f32,
    pub surface_radiative_flux_wm2: f32,
    pub surface_temp_kelvin: f32,
    pub effective_gravity_vec: [f32; 3],
    pub stars: [StellarOpticalBody; 3],
    pub era: EraClassification,
    pub active_catastrophe: CatastropheKind,
    pub snow_phase: AtmosphericSnowPhase,
    pub giant_moon_present: bool,
    pub giant_moon_azimuth_rad: f32,
    pub giant_moon_elevation_rad: f32,
    pub time_compression_factor: f64,
    pub exit_portal_active: bool,
    /// Number of starships (`0..=1000`) assembled in synchronous orbit across generations.
    #[serde(default)]
    pub exodus_ships_completed: u16,
    /// True when the `30 x 30` (1,000-starship) square array has ignited into 1,000 miniature suns.
    #[serde(default)]
    pub exodus_fleet_ignited: bool,
    /// Latest finite-bit civilizational calendar forecast for this settlement, if computed.
    #[serde(default)]
    pub calendar_forecast: Option<CalendarForecastSnapshot>,
    /// Count of excavated deep-crust monoliths shared across the current epoch.
    #[serde(default)]
    pub discovered_monolith_count: u32,
    /// Count of ancestral monoliths buried in the planetary crust awaiting archaeological excavation.
    #[serde(default)]
    pub unexcavated_monolith_count: u32,
}

/// Canonical Qin-1 (秦一号) human-formation logic gate types (white flag = 0, black flag = 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LogicGateKind {
    /// 2-soldier gate: 1 input observer, 1 output flagger raising inverted color.
    Not,
    /// 3-soldier gate: 2 input observers, 1 output flagger.
    And,
    Or,
    Nand,
    Nor,
    Xor,
    Xnor,
    /// 3-soldier tri-state bus driver `[data_in, enable_in] -> bus_out`.
    TriState,
}

impl LogicGateKind {
    /// Canonical soldier headcount per gate from Chapter 18 (Von Neumann's demonstration).
    pub const fn soldier_count(self) -> u32 {
        match self {
            Self::Not => 2,
            Self::And
            | Self::Or
            | Self::Nand
            | Self::Nor
            | Self::Xor
            | Self::Xnor
            | Self::TriState => 3,
        }
    }
}

/// Signal reference inside a submitted Qin-1 gate netlist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "src", content = "idx", rename_all = "snake_case")]
pub enum SignalRef {
    PrimaryInput(u16),
    GateOutput(u16),
    ConstBit(u8),
}

/// Single logic gate instance in a Qin-1 formation netlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogicGateSpec {
    pub gate_id: u16,
    pub kind: LogicGateKind,
    pub inputs: Vec<SignalRef>,
    pub is_output: bool,
}

/// Player/civilization macro-actions coupling physical micro-perturbations into the 512-bit integrator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PerturbationKind {
    /// Mass rehydration, canal irrigation, or glacier melt altering planetary albedo (Yarkovsky recoil).
    IrrigationAlbedoShift,
    /// Steam/industrial greenhouse and thermal exhaust asymmetry.
    IndustrialThermalExhaust,
    /// Deep-crust nuclear detonation test imparting direct momentum micro-impulse.
    DeepNuclearTest,
    /// Mega-scale pendulum or orbital launch impulse.
    MegascaleMonumentImpulse,
}

/// Client-to-server authoritative command variants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CommandPayload {
    Dehydrate {
        settlement_id: String,
        population_ratio: f32,
    },
    Rehydrate {
        settlement_id: String,
        vault_batch_id: Option<String>,
    },
    EngraveMonolith {
        settlement_id: String,
        stratum_tier: u8,
        title: String,
        inscription_payload: String,
        coords_lat_deg: f32,
        coords_lon_deg: f32,
    },
    CommitCircuit {
        settlement_id: String,
        formation_id: String,
        register_width: u8,
        primary_inputs: Vec<u8>,
        gates: Vec<LogicGateSpec>,
        eval_cycles: u32,
    },
    MicroPerturbation {
        settlement_id: String,
        kind: PerturbationKind,
        intensity_tier: u8,
    },
    /// Phase 3: Archaeological excavation of an ancestral deep-crust monolith, unlocking its tech globally.
    ExcavateMonolith {
        settlement_id: String,
        monolith_id: i64,
    },
    /// Phase 3: Reinforce and deepen subterranean survival vaults (`vault_depth_tier` `1 -> 9`).
    UpgradeVault {
        settlement_id: String,
    },
    /// Phase 3: Compile a finite-precision (`8/16/32/64`-bit) calendar forecast from surface astrometry.
    RunEphemerisForecast {
        settlement_id: String,
        precision_bits: u8,
    },
    /// Phase 4: Launch starship hulls into the synchronous-orbit `30 x 30` (1,000-ship) square array.
    BuildExodusShips {
        settlement_id: String,
        ship_batch: u16,
    },
    /// Phase 4 Finale ("Three-Body: Expedition"): Ignite all 1,000 starships into 1,000 miniature suns.
    IgniteExodusFleet {
        settlement_id: String,
    },
}

/// Uplink frames sent by `client-native` or `client-observatory` over `/ws` Binary Frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientFrame {
    ClientHello {
        protocol_version: u16,
        role: ClientRole,
        player_handle: Option<String>,
        settlement_id: Option<String>,
        last_known_epoch_id: Option<u64>,
    },
    ClientCommand {
        client_seq: u64,
        idempotency_key: String,
        payload: CommandPayload,
    },
    Heartbeat {
        client_timestamp_ms: u64,
        echo_nonce: u64,
    },
}

/// Summary of an active continental settlement broadcast to connected operators/watchers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettlementStateSnapshot {
    pub settlement_id: String,
    pub continent_name: String,
    pub civ_number: u64,
    pub civ_label: String,
    pub latitude_deg: f32,
    pub longitude_deg: f32,
    pub awake_population: u64,
    pub dehydrated_rolls: u64,
    pub vault_capacity: u64,
    pub water_reserves: f32,
    pub food_reserves: f32,
    pub dehydration_window_remaining_secs: Option<f32>,
    pub vault_fire_risk: f32,
    pub surface_temp_kelvin: f32,
    pub alive: bool,
    #[serde(default)]
    pub tech_era: CivilizationTechEra,
    #[serde(default)]
    pub active_sage_persona: String,
    #[serde(default = "default_vault_tier")]
    pub vault_depth_tier: u8,
    #[serde(default)]
    pub radio_unlocked: bool,
}

const fn default_vault_tier() -> u8 {
    3
}

/// Result summary of executing a Qin-1 human-formation logic circuit on the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CircuitEvalSummary {
    pub formation_id: String,
    pub gate_count: u32,
    pub total_soldiers: u32,
    pub output_bits: Vec<u8>,
    pub output_unsigned_value: u64,
    pub soldier_faults_corrected: u32,
}

/// Major historical event broadcast across the planetary network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EpochEventNotice {
    pub epoch_id: u64,
    pub civ_number: u64,
    pub event_code: String,
    pub headline: String,
    pub detail: String,
    pub sim_time_years: f64,
}

/// Downlink frames sent by `civ192-server` over `/ws` Binary Frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServerFrame {
    ServerWelcome {
        protocol_version: u16,
        assigned_role: ClientRole,
        season_id: u64,
        epoch_id: u64,
        current_civ_label: String,
        epoch_wiped_since_client: bool,
        wakeup_chronicle_log: Option<String>,
        progression_level: GameProgressionLevel,
        giant_moon_present: bool,
        heartbeat_interval_secs: u16,
        #[serde(default)]
        pioneer_greeting: Option<String>,
        #[serde(default)]
        exodus_ships_completed: u16,
        #[serde(default)]
        exodus_fleet_ignited: bool,
    },
    SkyObservation(SkyObservationSnapshot),
    SettlementUpdate {
        epoch_id: u64,
        settlements: Vec<SettlementStateSnapshot>,
    },
    CommandAck {
        client_seq: u64,
        accepted: bool,
        code: String,
        message: String,
        circuit_eval: Option<CircuitEvalSummary>,
        #[serde(default)]
        calendar_forecast: Option<CalendarForecastSnapshot>,
    },
    EpochEvent(EpochEventNotice),
    HeartbeatAck {
        client_timestamp_ms: u64,
        server_timestamp_ms: u64,
        echo_nonce: u64,
    },
}

/// Formats a civilization number using the canonical 3-digit zero-padded notation (`Civ #000`).
pub fn format_civ_label(civ_number: u64) -> String {
    format!("Civ #{civ_number:03}")
}

/// Encodes a `ServerFrame` into a named MessagePack binary payload for WebSocket Opcode `0x02`.
pub fn encode_server_frame(frame: &ServerFrame) -> Result<Vec<u8>, WireCodecError> {
    Ok(rmp_serde::to_vec_named(frame)?)
}

/// Decodes a `ServerFrame` from a MessagePack binary WebSocket frame.
pub fn decode_server_frame(bytes: &[u8]) -> Result<ServerFrame, WireCodecError> {
    Ok(rmp_serde::from_slice(bytes)?)
}

/// Encodes a `ClientFrame` into a named MessagePack binary payload for WebSocket Opcode `0x02`.
pub fn encode_client_frame(frame: &ClientFrame) -> Result<Vec<u8>, WireCodecError> {
    Ok(rmp_serde::to_vec_named(frame)?)
}

/// Decodes a `ClientFrame` from a MessagePack binary WebSocket frame.
pub fn decode_client_frame(bytes: &[u8]) -> Result<ClientFrame, WireCodecError> {
    Ok(rmp_serde::from_slice(bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_sky_observation_msgpack_and_verify_fog_of_astrophysics() {
        let forecast = CalendarForecastSnapshot {
            precision_bits: 16,
            horizon_days: 30.0,
            predicted_era: EraClassification::StableEra,
            predicted_temp_kelvin_curve: vec![288.0, 289.2, 290.5, 291.0],
            eclipse_blind_spot_risk: true,
            chaos_divergence_index: 0.42,
            generated_sim_time_years: 0.125,
        };
        let snap = SkyObservationSnapshot {
            epoch_id: 0,
            civ_number: 0,
            server_tick: 42,
            sim_time_years: 0.125,
            settlement_id: "east-basin".to_string(),
            observer_lat_deg: 34.2,
            observer_lon_deg: 108.9,
            surface_radiative_flux_wm2: 1361.0,
            surface_temp_kelvin: 288.15,
            effective_gravity_vec: [0.0, 0.0, -9.81],
            stars: [
                StellarOpticalBody {
                    star_index: 0,
                    azimuth_rad: 1.57,
                    elevation_rad: 0.78,
                    angular_diameter_rad: 0.0093,
                    apparent_magnitude: -26.7,
                    polarization_state: PolarizationState::SolarCorona,
                    transverse_angular_vel: 0.000072,
                    eclipsed: false,
                    stationary_omen: false,
                },
                StellarOpticalBody {
                    star_index: 1,
                    azimuth_rad: 3.10,
                    elevation_rad: 0.45,
                    angular_diameter_rad: 0.0001,
                    apparent_magnitude: -8.4,
                    polarization_state: PolarizationState::FlyingStar,
                    transverse_angular_vel: 0.0012,
                    eclipsed: false,
                    stationary_omen: false,
                },
                StellarOpticalBody {
                    star_index: 2,
                    azimuth_rad: 5.20,
                    elevation_rad: 0.22,
                    angular_diameter_rad: 0.0001,
                    apparent_magnitude: -7.9,
                    polarization_state: PolarizationState::FlyingStar,
                    transverse_angular_vel: 0.0009,
                    eclipsed: false,
                    stationary_omen: false,
                },
            ],
            era: EraClassification::StableEra,
            active_catastrophe: CatastropheKind::None,
            snow_phase: AtmosphericSnowPhase::None,
            giant_moon_present: false,
            giant_moon_azimuth_rad: 0.0,
            giant_moon_elevation_rad: 0.0,
            time_compression_factor: 1.0,
            exit_portal_active: false,
            exodus_ships_completed: 340,
            exodus_fleet_ignited: false,
            calendar_forecast: Some(forecast),
            discovered_monolith_count: 2,
            unexcavated_monolith_count: 3,
        };

        let frame = ServerFrame::SkyObservation(snap);
        let encoded = encode_server_frame(&frame).expect("encode binary msgpack");
        let decoded = decode_server_frame(&encoded).expect("decode binary msgpack");
        assert_eq!(frame, decoded);

        let serialized_json = serde_json::to_string(&frame).expect("inspect schema keys");
        for forbidden_key in [
            "pos_x",
            "pos_y",
            "pos_z",
            "vel_x",
            "vel_y",
            "vel_z",
            "stellar_mass",
            "lyapunov",
            "phase_space",
        ] {
            assert!(
                !serialized_json.contains(forbidden_key),
                "Fog of Astrophysics violation: leaked {forbidden_key}"
            );
        }
    }

    #[test]
    fn canonical_civ_label_and_qin1_gate_soldier_counts() {
        assert_eq!(format_civ_label(0), "Civ #000");
        assert_eq!(format_civ_label(137), "Civ #137");
        assert_eq!(format_civ_label(192), "Civ #192");
        assert_eq!(EXODUS_FLEET_TARGET_SHIPS, 1_000);
        assert_eq!(LogicGateKind::Not.soldier_count(), 2);
        assert_eq!(LogicGateKind::And.soldier_count(), 3);
        assert_eq!(LogicGateKind::Xor.soldier_count(), 3);
        assert_eq!(LogicGateKind::TriState.soldier_count(), 3);
    }
}
