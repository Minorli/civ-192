//! Authoritative era adjudication, six extinction catastrophes, multi-continent
//! parallel settlements, Qin-1 human-formation computer simulator, and canonical
//! three-stage progression & Exodus finale engine for Civilization No. 192 (`civ-192`).

pub mod catastrophe;
pub mod progression;
pub mod qin_computer;
pub mod settlement;

use std::collections::{HashMap, HashSet};

use protocol_wire::{
    format_civ_label, AtmosphericSnowPhase, CalendarForecastSnapshot, CatastropheKind,
    CircuitEvalSummary, CivilizationTechEra, CommandPayload, EpochEventNotice, EraClassification,
    GameProgressionLevel, SettlementStateSnapshot, EXODUS_FLEET_TARGET_SHIPS,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use crate::catastrophe::{
    adjudicate_site, classify_catastrophe, classify_snow_phase, EnvironmentSample,
    DRY_ICE_FREEZING_KELVIN, GREAT_RIP_ROCHE_THRESHOLD, SNOW_PHASE_HYSTERESIS_KELVIN,
    SOLID_O2_N2_FREEZING_KELVIN, WATER_FREEZING_KELVIN,
};
pub use crate::qin_computer::simulate_qin1_circuit;
pub use crate::settlement::{
    canonical_sage_persona, tech_era_cap_for_progression, ContinentalSettlement,
    AUTONOMOUS_DEHYDRATE_COLD_KELVIN, AUTONOMOUS_DEHYDRATE_HEAT_KELVIN,
    AUTONOMOUS_REHYDRATE_STABLE_SECS, DEFAULT_VAULT_DEPTH_TIER, DEHYDRATION_WINDOW_SECS,
    MAX_VAULT_DEPTH_TIER, REHYDRATE_MAX_TEMP_KELVIN, REHYDRATE_MIN_TEMP_KELVIN,
    TIME_COMPRESSION_BARREN_COOLING, TIME_COMPRESSION_DEHYDRATED_HOURGLASS,
    TIME_COMPRESSION_NORMAL, VAULT_UPGRADE_CAPACITY_BONUS,
};

use crate::catastrophe::{
    max_catastrophe, max_snow_phase, AtmosphericSnowTracker, SiteAdjudication,
};
use crate::progression::ProgressionTracker;
use crate::settlement::{LocalStepContext, CONTINENT_SPECS};

const MAX_EXODUS_SHIP_BATCH: u16 = 250;

#[derive(Debug, Error)]
pub enum EpochEngineError {
    #[error("unknown settlement id '{settlement_id}'")]
    UnknownSettlement { settlement_id: String },

    #[error("settlement '{settlement_id}' has already been extinguished")]
    SettlementWiped { settlement_id: String },

    #[error("invalid dehydration population_ratio {ratio} (expected finite value in (0.0, 1.0])")]
    InvalidDehydrationRatio { ratio: f32 },

    #[error("settlement '{settlement_id}' has no awake population available")]
    NoAwakePopulation { settlement_id: String },

    #[error("settlement '{settlement_id}' dry vaults are at full capacity ({capacity})")]
    VaultCapacityExceeded {
        settlement_id: String,
        capacity: u64,
    },

    #[error("settlement '{settlement_id}' has no dehydrated rolls stored in vaults")]
    NoDehydratedRollsAvailable { settlement_id: String },

    #[error("rehydration rejected for '{settlement_id}': lake frozen at {temp_kelvin:.2} K (<= 273.15 K)")]
    LakeFrozenForRehydration {
        settlement_id: String,
        temp_kelvin: f32,
    },

    #[error("rehydration rejected for '{settlement_id}': lake boiling at {temp_kelvin:.2} K (>= 368.0 K)")]
    LakeBoilingForRehydration {
        settlement_id: String,
        temp_kelvin: f32,
    },

    #[error("rehydration rejected for '{settlement_id}': insufficient water reserves ({available:.1})")]
    InsufficientWaterReserves {
        settlement_id: String,
        available: f32,
    },

    #[error("invalid Qin-1 circuit netlist: {0}")]
    InvalidCircuitNetlist(String),

    #[error("invalid command parameter: {0}")]
    InvalidCommandParameter(String),

    #[error("progression locked: {0}")]
    ProgressionLocked(String),
}

/// Authoritative output produced on every simulation step of `EpochWorldEngine::tick`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochTickOutcome {
    pub era: EraClassification,
    pub active_catastrophe: CatastropheKind,
    pub snow_phase: AtmosphericSnowPhase,
    pub recommended_time_compression: f64,
    pub exit_portal_active: bool,
    pub epoch_wiped: bool,
    pub giant_moon_newly_formed: bool,
    pub progression_level: GameProgressionLevel,
    pub peak_temp_kelvin: f32,
    pub peak_roche_ratio: f32,
    pub events: Vec<EpochEventNotice>,
}

/// Top-level authoritative gameplay and canon state machine for `civ192-server`.
#[derive(Debug, Clone)]
pub struct EpochWorldEngine {
    epoch_id: u64,
    global_civ_counter: u64,
    giant_moon_present: bool,
    species_memory_baseline: f32,
    sim_time_years: f64,
    last_lyapunov_estimate: f64,
    exit_portal_active: bool,
    wipe_recovery_emitted: bool,
    last_stationary_omen: bool,
    exodus_ships_completed: u16,
    exodus_fleet_ignited: bool,
    discovered_monolith_count: u32,
    unexcavated_monolith_count: u32,
    latest_forecasts: HashMap<String, CalendarForecastSnapshot>,
    emitted_epoch_milestones: HashSet<String>,
    snow_tracker: AtmosphericSnowTracker,
    progression: ProgressionTracker,
    settlements: Vec<ContinentalSettlement>,
}

impl EpochWorldEngine {
    /// Initializes a clean Genesis Zero (`epoch_id = 0`) world state with distinct
    /// parallel continental civilization numbers (`east-basin = Civ #000`,
    /// `west-rift = Civ #001`, `polar-abyss = Civ #002`, `global_civ_counter = 2`).
    pub fn new_genesis_zero(species_memory_baseline: f32) -> Self {
        let clamped_baseline = species_memory_baseline.clamp(0.0, 1.0);
        let level = GameProgressionLevel::Level1CosmicStructure;
        let settlements =
            ContinentalSettlement::initial_continents(0, clamped_baseline, level, 0);
        let highest_civ = (CONTINENT_SPECS.len() as u64).saturating_sub(1);
        Self {
            epoch_id: 0,
            global_civ_counter: highest_civ,
            giant_moon_present: false,
            species_memory_baseline: clamped_baseline,
            sim_time_years: 0.0,
            last_lyapunov_estimate: 0.0,
            exit_portal_active: false,
            wipe_recovery_emitted: false,
            last_stationary_omen: false,
            exodus_ships_completed: 0,
            exodus_fleet_ignited: false,
            discovered_monolith_count: 0,
            unexcavated_monolith_count: 0,
            latest_forecasts: HashMap::new(),
            emitted_epoch_milestones: HashSet::new(),
            snow_tracker: AtmosphericSnowTracker::new(),
            progression: ProgressionTracker::new(level),
            settlements,
        }
    }

    /// Restores durable cross-restart universe metadata from `heritage-vault`,
    /// assigning distinct sequential civilization numbers to all three continents
    /// so restarts remain idempotent and no two continents ever share a `Civ #NNN`.
    pub fn restore_metadata(
        &mut self,
        epoch_id: u64,
        global_civ_counter: u64,
        progression_level: GameProgressionLevel,
        giant_moon_present: bool,
        species_memory_baseline: f32,
    ) {
        let span = (CONTINENT_SPECS.len() as u64).saturating_sub(1);
        let base_civ = global_civ_counter.saturating_sub(span);
        let highest_civ = base_civ.saturating_add(span);

        self.epoch_id = epoch_id;
        self.global_civ_counter = highest_civ;
        self.progression.level = progression_level;
        self.giant_moon_present = giant_moon_present;
        self.species_memory_baseline = species_memory_baseline.clamp(0.0, 1.0);
        self.settlements = ContinentalSettlement::initial_continents(
            base_civ,
            self.species_memory_baseline,
            progression_level,
            self.discovered_monolith_count,
        );
        self.exit_portal_active = false;
        self.wipe_recovery_emitted = false;
        self.last_stationary_omen = false;
        self.latest_forecasts.clear();
        self.emitted_epoch_milestones.clear();
        self.snow_tracker.reset();
    }

    pub fn epoch_id(&self) -> u64 {
        self.epoch_id
    }

    pub fn global_civ_counter(&self) -> u64 {
        self.global_civ_counter
    }

    pub fn progression_level(&self) -> GameProgressionLevel {
        self.progression.level
    }

    pub fn giant_moon_present(&self) -> bool {
        self.giant_moon_present
    }

    pub fn exodus_ships_completed(&self) -> u16 {
        self.exodus_ships_completed
    }

    pub fn exodus_fleet_ignited(&self) -> bool {
        self.exodus_fleet_ignited
    }

    /// Restores synchronous-orbit Exodus shipyard progress from durable persistence.
    pub fn restore_exodus_state(&mut self, ships_completed: u16, fleet_ignited: bool) {
        self.exodus_ships_completed = ships_completed.min(EXODUS_FLEET_TARGET_SHIPS);
        self.exodus_fleet_ignited = fleet_ignited;
        if fleet_ignited && self.progression.level < GameProgressionLevel::Exodus30x30StarArray {
            self.progression.level = GameProgressionLevel::Exodus30x30StarArray;
        }
    }

    /// Synchronizes excavated vs unexcavated deep-crust monolith counts with `heritage-vault`.
    pub fn set_monolith_counts(&mut self, discovered: u32, unexcavated: u32) {
        self.discovered_monolith_count = discovered;
        self.unexcavated_monolith_count = unexcavated;
    }

    pub fn discovered_monolith_count(&self) -> u32 {
        self.discovered_monolith_count
    }

    pub fn unexcavated_monolith_count(&self) -> u32 {
        self.unexcavated_monolith_count
    }

    /// Stores the latest surface-astrometry calendar forecast for `settlement_id`.
    ///
    /// If the universe is at `Level2MechanicsAndComputation` and a high-precision
    /// (`>= 32`-bit) forecast exhibits severe chaotic divergence (`>= 0.85`), organically
    /// advances progression to `Pivot192ChaosUnsolvable` and emits the Civ #192 Giant
    /// Pendulum Chaos Unsolvability milestone event.
    pub fn record_calendar_forecast(
        &mut self,
        settlement_id: &str,
        forecast: CalendarForecastSnapshot,
    ) -> Vec<EpochEventNotice> {
        let mut events = Vec::new();
        let civ_number = self
            .settlements
            .iter()
            .find(|s| s.settlement_id == settlement_id)
            .map(|s| s.civ_number)
            .unwrap_or(self.global_civ_counter);

        self.latest_forecasts
            .insert(settlement_id.to_string(), forecast.clone());

        if let Some(pivot_event) = self.progression.evaluate_ephemeris_forecast(
            &forecast,
            self.epoch_id,
            civ_number,
            self.sim_time_years,
        ) {
            if let Some(settlement) = self
                .settlements
                .iter_mut()
                .find(|s| s.settlement_id == settlement_id && s.alive)
            {
                if settlement.tech_era < CivilizationTechEra::AtomicInformationPendulum {
                    settlement.set_tech_era(CivilizationTechEra::AtomicInformationPendulum);
                }
            }
            events.push(pivot_event);
        }

        events
    }

    /// Returns the most recently compiled finite-precision calendar forecast for `settlement_id`.
    pub fn latest_calendar_forecast(
        &self,
        settlement_id: &str,
    ) -> Option<CalendarForecastSnapshot> {
        self.latest_forecasts.get(settlement_id).cloned()
    }

    /// Returns `(settlement_id, latitude_deg, longitude_deg)` for all three continental sites.
    pub fn observer_sites(&self) -> Vec<(String, f64, f64)> {
        self.settlements
            .iter()
            .map(|s| {
                (
                    s.settlement_id.clone(),
                    s.latitude_deg as f64,
                    s.longitude_deg as f64,
                )
            })
            .collect()
    }

    /// Returns current snapshots of all three continental settlements.
    pub fn settlements_snapshot(&self) -> Vec<SettlementStateSnapshot> {
        self.settlements.iter().map(|s| s.to_snapshot()).collect()
    }

    /// Steps planetary catastrophes, freezing snow evolution, inter-continental radio
    /// telegraphy, autonomous watchman instincts, continental survival, hourglass time
    /// compression, and Red `EXIT` portal epoch-wipe adjudication.
    pub fn tick(
        &mut self,
        dt_real_secs: f64,
        per_site_env: &[(String, EnvironmentSample)],
    ) -> EpochTickOutcome {
        let dt = dt_real_secs.max(0.0);
        let mut events = Vec::new();

        if per_site_env.is_empty() {
            return EpochTickOutcome {
                era: EraClassification::StableEra,
                active_catastrophe: CatastropheKind::None,
                snow_phase: self.snow_tracker.last_phase(),
                recommended_time_compression: self.compute_time_compression(),
                exit_portal_active: self.exit_portal_active,
                epoch_wiped: false,
                giant_moon_newly_formed: false,
                progression_level: self.progression.level,
                peak_temp_kelvin: 288.15,
                peak_roche_ratio: 0.0,
                events,
            };
        }

        // Compute planetary envelope metrics and elapsed simulation time delta.
        let mut new_sim_time = self.sim_time_years;
        let mut peak_temp_kelvin = f32::NEG_INFINITY;
        let mut min_temp_kelvin = f32::INFINITY;
        let mut min_flux_wm2 = f32::INFINITY;
        let mut peak_roche_ratio: f32 = 0.0;
        let mut any_stationary_omen = false;
        let mut any_habitable_site = false;

        for (_, sample) in per_site_env {
            if sample.sim_time_years > new_sim_time {
                new_sim_time = sample.sim_time_years;
            }
            if sample.surface_temp_kelvin > peak_temp_kelvin {
                peak_temp_kelvin = sample.surface_temp_kelvin;
            }
            if sample.surface_temp_kelvin < min_temp_kelvin {
                min_temp_kelvin = sample.surface_temp_kelvin;
            }
            if sample.surface_radiative_flux_wm2 < min_flux_wm2 {
                min_flux_wm2 = sample.surface_radiative_flux_wm2;
            }
            if (sample.roche_ratio_max as f32) > peak_roche_ratio {
                peak_roche_ratio = sample.roche_ratio_max as f32;
            }
            if sample.stationary_omen {
                any_stationary_omen = true;
            }
            self.last_lyapunov_estimate = sample.local_lyapunov_estimate;
        }

        let dt_sim_years = (new_sim_time - self.sim_time_years).max(0.0);
        self.sim_time_years = new_sim_time;

        // First-pass adjudication across all provided sites to aggregate planetary catastrophe.
        let mut planetary_catastrophe = CatastropheKind::None;
        let mut planetary_era = EraClassification::StableEra;
        let mut site_adjudications: Vec<(String, SiteAdjudication, EnvironmentSample)> =
            Vec::with_capacity(per_site_env.len());

        for (site_id, sample) in per_site_env {
            let adj = adjudicate_site(sample, self.snow_tracker.cold_duration_days());
            planetary_catastrophe = max_catastrophe(planetary_catastrophe, adj.catastrophe);
            if adj.era == EraClassification::ChaoticEra {
                planetary_era = EraClassification::ChaoticEra;
            }
            if adj.catastrophe == CatastropheKind::None
                && sample.surface_temp_kelvin >= 260.0
                && sample.surface_temp_kelvin <= 330.0
            {
                any_habitable_site = true;
            }
            site_adjudications.push((site_id.clone(), adj, sample.clone()));
        }

        // Update 3-stage atmospheric snow tracker with warming hysteresis.
        // Keep `planetary_snow` accurate for real-time visual rendering even during ordinary
        // nocturnal frost, BUT strictly gate chronicle events to true Eternal Night (all 3 stars
        // in FlyingStar state, near_sun_count == 0) and deduplicate per epoch!
        let is_true_eternal_night = planetary_catastrophe == CatastropheKind::EternalNight
            && per_site_env.iter().all(|(_, s)| s.near_sun_count == 0);
        let (tracked_snow, _snow_transitioned) = self.snow_tracker.update(
            min_temp_kelvin,
            min_flux_wm2,
            is_true_eternal_night,
            dt_sim_years,
            dt,
        );
        let mut planetary_snow = tracked_snow;
        for (_, adj, _) in &site_adjudications {
            planetary_snow = max_snow_phase(planetary_snow, adj.snow_phase);
        }

        if is_true_eternal_night && planetary_snow != AtmosphericSnowPhase::None {
            let (code, headline, detail) = match planetary_snow {
                AtmosphericSnowPhase::WaterSnow => (
                    "SNOW_PHASE_WATER",
                    "Eternal Night Phase I: Water Vapor Snowfall",
                    format!(
                        "Surface cooled to {:.1} K under three flying stars; ordinary white snow blankets the plains.",
                        min_temp_kelvin
                    ),
                ),
                AtmosphericSnowPhase::DryIceSnow => (
                    "SNOW_PHASE_DRY_ICE",
                    "Eternal Night Phase II: Carbon-Dioxide Dry-Ice Snow",
                    format!(
                        "Surface plunged to {:.1} K; heavy dark carbon-dioxide flakes fall like condensed darkness.",
                        min_temp_kelvin
                    ),
                ),
                AtmosphericSnowPhase::SolidOxygenNitrogenSnow => (
                    "SNOW_PHASE_SOLID_O2_N2",
                    "Eternal Night Phase III: Solidified Oxygen & Nitrogen Snow",
                    format!(
                        "Surface fell to {:.1} K; pale-blue translucent mica flakes of solid oxygen and nitrogen precipitate as the atmosphere collapses.",
                        min_temp_kelvin
                    ),
                ),
                AtmosphericSnowPhase::None => unreachable!(),
            };
            if self.emitted_epoch_milestones.insert(code.to_string()) {
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number: self.global_civ_counter,
                    event_code: code.to_string(),
                    headline: headline.to_string(),
                    detail,
                    sim_time_years: self.sim_time_years,
                });
            }
        }

        // Emit deduplicated Stationary Flying Star omen notice on rising edge ("飞星不动").
        if any_stationary_omen
            && !self.last_stationary_omen
            && self
                .emitted_epoch_milestones
                .insert("STATIONARY_FLYING_STAR_OMEN".to_string())
        {
            events.push(EpochEventNotice {
                epoch_id: self.epoch_id,
                civ_number: self.global_civ_counter,
                event_code: "STATIONARY_FLYING_STAR_OMEN".to_string(),
                headline: "Omen Detected: Stationary Flying Star".to_string(),
                detail: "A distant flying star exhibits near-zero transverse angular velocity, indicating a direct radial approach toward the planet.".to_string(),
                sim_time_years: self.sim_time_years,
            });
        }
        self.last_stationary_omen = any_stationary_omen;

        // Civ #191 Great Rip permanently tears 1/4 planetary crust into the Giant Moon.
        let mut giant_moon_newly_formed = false;
        if planetary_catastrophe == CatastropheKind::GreatRip && !self.giant_moon_present {
            self.giant_moon_present = true;
            giant_moon_newly_formed = true;
            events.push(EpochEventNotice {
                epoch_id: self.epoch_id,
                civ_number: self.global_civ_counter,
                event_code: "GIANT_MOON_FORMED".to_string(),
                headline: "Great Rip: Giant Moon Torn From Planetary Crust".to_string(),
                detail: format!(
                    "Roche limit breached (ratio {:.2}); one quarter of the planetary lithosphere was sheared into a permanent Giant Moon occupying a quarter of the sky.",
                    peak_roche_ratio
                ),
                sim_time_years: self.sim_time_years,
            });
        }

        // Inter-Continental Radio Telegraphy:
        // If any alive settlement with `radio_unlocked == true` observes a stationary flying
        // star omen, GiantSunInferno, or DualSunZenith, broadcast a deduplicated warning and
        // immediately initiate precautionary dehydration on sister continents!
        let radio_broadcaster: Option<(String, u64)> = self.settlements.iter().find_map(|s| {
            if !s.alive || !s.radio_unlocked {
                return None;
            }
            let (_, local_adj, local_sample) = site_adjudications
                .iter()
                .find(|(id, _, _)| id == &s.settlement_id)
                .unwrap_or(&site_adjudications[0]);
            let critical_omen = local_sample.stationary_omen
                || matches!(
                    local_adj.catastrophe,
                    CatastropheKind::GiantSunInferno | CatastropheKind::DualSunZenith
                );
            if critical_omen {
                Some((s.settlement_id.clone(), s.civ_number))
            } else {
                None
            }
        });

        if let Some((sender_id, sender_civ)) = radio_broadcaster {
            if self
                .emitted_epoch_milestones
                .insert("RADIO_TELEGRAPH_WARNING".to_string())
            {
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number: sender_civ,
                    event_code: "RADIO_TELEGRAPH_WARNING".to_string(),
                    headline: format!(
                        "{} 跨洲无线电预警广播",
                        format_civ_label(sender_civ)
                    ),
                    detail: "跨洲无线电预警：远端大陆观测到灭世天象，切勿盲目浸泡，立即封闭干仓！"
                        .to_string(),
                    sim_time_years: self.sim_time_years,
                });
            }

            let epoch_id = self.epoch_id;
            let sim_time = self.sim_time_years;
            for sister in &mut self.settlements {
                if sister.settlement_id != sender_id {
                    if let Some(notice) =
                        sister.trigger_precautionary_dehydration(epoch_id, sim_time)
                    {
                        events.push(notice);
                    }
                }
            }
        }

        // Step each continental settlement under its own local environment sample.
        let mut resettlements_ready: Vec<usize> = Vec::new();
        let any_alive_before = self.settlements.iter().any(|s| s.alive);
        let current_progression = self.progression.level;
        let discovered_monoliths = self.discovered_monolith_count;

        for (idx, settlement) in self.settlements.iter_mut().enumerate() {
            let matched = site_adjudications
                .iter()
                .find(|(id, _, _)| id == &settlement.settlement_id)
                .unwrap_or(&site_adjudications[0]);
            let (_, local_adj, local_sample) = matched;

            let ready_for_parallel_resettle = settlement.step_local(
                LocalStepContext {
                    dt_real_secs: dt,
                    dt_sim_years,
                    sample: local_sample,
                    local_era: local_adj.era,
                    local_catastrophe: local_adj.catastrophe,
                    epoch_id: self.epoch_id,
                    species_memory_baseline: self.species_memory_baseline,
                    progression_level: current_progression,
                    discovered_monolith_count: discovered_monoliths,
                },
                &mut events,
            );
            if ready_for_parallel_resettle && any_alive_before {
                resettlements_ready.push(idx);
            }
        }

        // Re-ignite recovered wiped continents with the next global atomic Civ #N while
        // surviving sister continents continue uninterrupted under their original Civ #M.
        let still_has_alive = self.settlements.iter().any(|s| s.alive);
        if still_has_alive {
            for idx in resettlements_ready {
                self.global_civ_counter = self.global_civ_counter.saturating_add(1);
                let new_civ = self.global_civ_counter;
                self.settlements[idx].resettle_with_civ(
                    new_civ,
                    self.species_memory_baseline,
                    self.progression.level,
                    self.discovered_monolith_count,
                );
                let s = &self.settlements[idx];
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number: new_civ,
                    event_code: "PARALLEL_CIV_IGNITED".to_string(),
                    headline: format!(
                        "{} Ignited in {}",
                        format_civ_label(new_civ),
                        s.continent_name
                    ),
                    detail: format!(
                        "After regional cooling, pioneers rekindled {} in {} in parallel with surviving continental civilizations.",
                        format_civ_label(new_civ),
                        s.settlement_id
                    ),
                    sim_time_years: self.sim_time_years,
                });
            }
        }

        // Dynamic Hourglass Time Compression & Red EXIT Portal adjudication.
        let mut epoch_wiped = false;
        let all_wiped = self.settlements.iter().all(|s| !s.alive);

        if all_wiped {
            if !self.exit_portal_active {
                self.exit_portal_active = true;
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number: self.global_civ_counter,
                    event_code: "EXIT_PORTAL_LIT".to_string(),
                    headline: "Red EXIT Portal Illuminated Over the Great Hall".to_string(),
                    detail: "All surface civilizations have perished. The crimson EXIT archway ignites while barren planetary cooling accelerates at 120.0x.".to_string(),
                    sim_time_years: self.sim_time_years,
                });
            }

            if any_habitable_site
                && planetary_catastrophe == CatastropheKind::None
                && peak_roche_ratio < GREAT_RIP_ROCHE_THRESHOLD as f32
            {
                epoch_wiped = true;
                if !self.wipe_recovery_emitted {
                    self.wipe_recovery_emitted = true;
                    events.push(EpochEventNotice {
                        epoch_id: self.epoch_id,
                        civ_number: self.global_civ_counter,
                        event_code: "EPOCH_WIPE_COMPLETE".to_string(),
                        headline: format!(
                            "Epoch {} Cooling Complete: Ready for {}",
                            self.epoch_id,
                            format_civ_label(self.global_civ_counter + 1)
                        ),
                        detail: "Planetary surface temperatures have returned to habitable bounds; surviving deep vaults and monolith strata await the next civilization.".to_string(),
                        sim_time_years: self.sim_time_years,
                    });
                }
            }
        } else {
            self.exit_portal_active = false;
            self.wipe_recovery_emitted = false;
        }

        EpochTickOutcome {
            era: planetary_era,
            active_catastrophe: planetary_catastrophe,
            snow_phase: planetary_snow,
            recommended_time_compression: self.compute_time_compression(),
            exit_portal_active: self.exit_portal_active,
            epoch_wiped,
            giant_moon_newly_formed,
            progression_level: self.progression.level,
            peak_temp_kelvin,
            peak_roche_ratio,
            events,
        }
    }

    /// Transitions the world into `Epoch #(E+1)` and allocates distinct sequential
    /// atomic civilization numbers across all three continents after a full surface wipe,
    /// while preserving 512-bit orbital continuity, Giant Moon, progression level, and
    /// synchronous-orbit Exodus starship construction (`exodus_ships_completed`).
    pub fn begin_next_epoch_after_wipe(
        &mut self,
        updated_species_memory_baseline: f32,
    ) -> EpochEventNotice {
        self.epoch_id = self.epoch_id.saturating_add(1);
        let first_new_civ = self.global_civ_counter.saturating_add(1);
        let span = (CONTINENT_SPECS.len() as u64).saturating_sub(1);
        self.global_civ_counter = first_new_civ.saturating_add(span);

        self.species_memory_baseline = updated_species_memory_baseline.clamp(0.0, 1.0);
        self.exit_portal_active = false;
        self.wipe_recovery_emitted = false;
        self.last_stationary_omen = false;
        self.latest_forecasts.clear();
        self.emitted_epoch_milestones.clear();
        self.snow_tracker.reset();

        // Previously excavated monoliths return to planetary crust heritage for the new epoch
        // unless overridden by HeritageVault synchronization.
        self.unexcavated_monolith_count = self
            .unexcavated_monolith_count
            .saturating_add(self.discovered_monolith_count);
        self.discovered_monolith_count = 0;

        self.settlements = ContinentalSettlement::initial_continents(
            first_new_civ,
            self.species_memory_baseline,
            self.progression.level,
            self.discovered_monolith_count,
        );

        let first_label = format_civ_label(first_new_civ);
        let last_label = format_civ_label(self.global_civ_counter);
        EpochEventNotice {
            epoch_id: self.epoch_id,
            civ_number: first_new_civ,
            event_code: "EPOCH_REBORN".to_string(),
            headline: format!("{first_label}..{last_label} Awaken Across the Three Continents"),
            detail: format!(
                "Epoch {} initialized with parallel civilizations {first_label}..{last_label} (species memory baseline {:.2}). Deep-crust monoliths, surviving subterranean vaults, and {}/{} orbital Exodus starships remain intact.",
                self.epoch_id,
                self.species_memory_baseline,
                self.exodus_ships_completed,
                EXODUS_FLEET_TARGET_SHIPS
            ),
            sim_time_years: self.sim_time_years,
        }
    }

    /// Applies an authoritative client command (`DEHYDRATE`, `REHYDRATE`, `ENGRAVE_MONOLITH`,
    /// `COMMIT_CIRCUIT`, `MICRO_PERTURBATION`, `EXCAVATE_MONOLITH`, `UPGRADE_VAULT`,
    /// `RUN_EPHEMERIS_FORECAST`, `BUILD_EXODUS_SHIPS`, or `IGNITE_EXODUS_FLEET`).
    pub fn apply_command(
        &mut self,
        cmd: &CommandPayload,
    ) -> Result<(String, Option<CircuitEvalSummary>, Vec<EpochEventNotice>), EpochEngineError> {
        let mut events = Vec::new();

        match cmd {
            CommandPayload::Dehydrate {
                settlement_id,
                population_ratio,
            } => {
                let epoch_id = self.epoch_id;
                let sim_time = self.sim_time_years;
                let settlement = self.settlement_mut(settlement_id)?;
                let (msg, notice) =
                    settlement.start_dehydration(*population_ratio, epoch_id, sim_time)?;
                events.push(notice);
                Ok((msg, None, events))
            }
            CommandPayload::Rehydrate {
                settlement_id,
                vault_batch_id,
            } => {
                let epoch_id = self.epoch_id;
                let sim_time = self.sim_time_years;
                let settlement = self.settlement_mut(settlement_id)?;
                let (msg, notice) = settlement.execute_rehydration(
                    vault_batch_id.as_deref(),
                    epoch_id,
                    sim_time,
                )?;
                events.push(notice);
                Ok((msg, None, events))
            }
            CommandPayload::EngraveMonolith {
                settlement_id,
                stratum_tier,
                title,
                inscription_payload,
                coords_lat_deg,
                coords_lon_deg,
            } => {
                if *stratum_tier == 0 || *stratum_tier > 9 {
                    return Err(EpochEngineError::InvalidCommandParameter(format!(
                        "stratum_tier must be in 1..=9, got {stratum_tier}"
                    )));
                }
                if title.trim().is_empty() || inscription_payload.trim().is_empty() {
                    return Err(EpochEngineError::InvalidCommandParameter(
                        "monolith title and inscription_payload must not be empty".to_string(),
                    ));
                }
                if !coords_lat_deg.is_finite()
                    || !coords_lon_deg.is_finite()
                    || *coords_lat_deg < -90.0
                    || *coords_lat_deg > 90.0
                    || *coords_lon_deg < -180.0
                    || *coords_lon_deg > 180.0
                {
                    return Err(EpochEngineError::InvalidCommandParameter(
                        "monolith coordinates out of geographic bounds".to_string(),
                    ));
                }

                let settlement = self.settlement_ref(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }
                let civ_number = settlement.civ_number;
                let civ_label = format_civ_label(civ_number);

                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number,
                    event_code: "MONOLITH_ENGRAVED".to_string(),
                    headline: format!("{civ_label} Engraved Stratum {stratum_tier} Monolith"),
                    detail: format!(
                        "'{}' carved into deep bedrock near ({:.2}, {:.2}) by {}.",
                        title, coords_lat_deg, coords_lon_deg, settlement_id
                    ),
                    sim_time_years: self.sim_time_years,
                });

                if let Some(prog_event) = self.progression.evaluate_monolith(
                    title,
                    inscription_payload,
                    self.epoch_id,
                    civ_number,
                    self.sim_time_years,
                ) {
                    events.push(prog_event);
                }

                let msg = format!(
                    "Monolith '{}' engraved in stratum tier {} by {} ({}).",
                    title, stratum_tier, settlement_id, civ_label
                );
                Ok((msg, None, events))
            }
            CommandPayload::CommitCircuit {
                settlement_id,
                formation_id,
                register_width,
                primary_inputs,
                gates,
                eval_cycles,
            } => {
                let settlement = self.settlement_ref(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }
                let civ_number = settlement.civ_number;

                let summary = simulate_qin1_circuit(
                    formation_id,
                    *register_width,
                    primary_inputs,
                    gates,
                    *eval_cycles,
                )?;

                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number,
                    event_code: "QIN1_CIRCUIT_EXECUTED".to_string(),
                    headline: format!(
                        "{} Qin-1 Formation '{}' Evaluated",
                        format_civ_label(civ_number),
                        summary.formation_id
                    ),
                    detail: format!(
                        "{} gates ({} flag-soldiers) executed over {} cycles -> value {} ({} reserve-troop fault corrections).",
                        summary.gate_count,
                        summary.total_soldiers,
                        eval_cycles,
                        summary.output_unsigned_value,
                        summary.soldier_faults_corrected
                    ),
                    sim_time_years: self.sim_time_years,
                });

                if let Some(prog_event) = self.progression.evaluate_circuit(
                    &summary,
                    self.epoch_id,
                    civ_number,
                    self.sim_time_years,
                ) {
                    events.push(prog_event);
                }

                let msg = format!(
                    "Qin-1 circuit '{}' evaluated: {} soldiers across {} gates -> output={}.",
                    summary.formation_id,
                    summary.total_soldiers,
                    summary.gate_count,
                    summary.output_unsigned_value
                );
                Ok((msg, Some(summary), events))
            }
            CommandPayload::MicroPerturbation {
                settlement_id,
                kind,
                intensity_tier,
            } => {
                if *intensity_tier == 0 || *intensity_tier > 10 {
                    return Err(EpochEngineError::InvalidCommandParameter(format!(
                        "intensity_tier must be in 1..=10, got {intensity_tier}"
                    )));
                }
                let settlement = self.settlement_ref(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }
                let civ_number = settlement.civ_number;
                let civ_label = format_civ_label(civ_number);

                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number,
                    event_code: "MICRO_PERTURBATION_APPLIED".to_string(),
                    headline: format!("{civ_label} Coupled Physical Micro-Perturbation"),
                    detail: format!(
                        "{} applied {:?} (tier {}) into the 512-bit planetary trajectory.",
                        settlement_id, kind, intensity_tier
                    ),
                    sim_time_years: self.sim_time_years,
                });

                if let Some(prog_event) = self.progression.evaluate_perturbation(
                    *kind,
                    *intensity_tier,
                    self.epoch_id,
                    civ_number,
                    self.sim_time_years,
                ) {
                    events.push(prog_event);
                }

                let msg = format!(
                    "Micro-perturbation {:?} (tier {}) registered for {} ({}).",
                    kind, intensity_tier, settlement_id, civ_label
                );
                Ok((msg, None, events))
            }
            CommandPayload::ExcavateMonolith {
                settlement_id,
                monolith_id,
            } => {
                if *monolith_id < 0 {
                    return Err(EpochEngineError::InvalidCommandParameter(format!(
                        "monolith_id must be non-negative, got {monolith_id}"
                    )));
                }
                let era_cap = tech_era_cap_for_progression(self.progression.level);
                let settlement = self.settlement_mut(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }

                let new_era = settlement.advance_tech_era_one_step(era_cap);
                let new_sage = settlement.active_sage_persona.clone();
                let civ_number = settlement.civ_number;
                let civ_label = format_civ_label(civ_number);

                self.discovered_monolith_count = self.discovered_monolith_count.saturating_add(1);
                self.unexcavated_monolith_count =
                    self.unexcavated_monolith_count.saturating_sub(1);

                let detail = format!(
                    "{} ({}) excavated deep-crust monolith #{} (discovered: {}); settlement technology advanced to {:?} ({}).",
                    settlement_id,
                    civ_label,
                    monolith_id,
                    self.discovered_monolith_count,
                    new_era,
                    new_sage
                );
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number,
                    event_code: "MONOLITH_EXCAVATED".to_string(),
                    headline: format!("{civ_label} Excavated Ancestral Monolith #{monolith_id}"),
                    detail: detail.clone(),
                    sim_time_years: self.sim_time_years,
                });

                Ok((detail, None, events))
            }
            CommandPayload::UpgradeVault { settlement_id } => {
                let epoch_id = self.epoch_id;
                let sim_time = self.sim_time_years;
                let settlement = self.settlement_mut(settlement_id)?;
                let (msg, notice) = settlement.upgrade_vault(epoch_id, sim_time)?;
                events.push(notice);
                Ok((msg, None, events))
            }
            CommandPayload::RunEphemerisForecast {
                settlement_id,
                precision_bits,
            } => {
                if !matches!(precision_bits, 8 | 16 | 32 | 64) {
                    return Err(EpochEngineError::InvalidCommandParameter(format!(
                        "precision_bits must be one of {{8, 16, 32, 64}}, got {precision_bits}"
                    )));
                }
                let settlement = self.settlement_ref(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }
                let civ_label = format_civ_label(settlement.civ_number);
                let msg = format!(
                    "Surface ephemeris forecast ({}-bit fixed-point astrometry) authorized for {} ({}).",
                    precision_bits, settlement_id, civ_label
                );
                Ok((msg, None, events))
            }
            CommandPayload::BuildExodusShips {
                settlement_id,
                ship_batch,
            } => {
                if self.progression.level < GameProgressionLevel::Pivot192ChaosUnsolvable {
                    return Err(EpochEngineError::ProgressionLocked(
                        "synchronous-orbit Exodus shipbuilding requires Pivot192ChaosUnsolvable (prove three-body chaos unsolvability first)".to_string(),
                    ));
                }
                if self.exodus_fleet_ignited {
                    return Err(EpochEngineError::InvalidCommandParameter(
                        "Exodus 1,000-starship square array has already ignited".to_string(),
                    ));
                }
                if self.exodus_ships_completed >= EXODUS_FLEET_TARGET_SHIPS {
                    return Err(EpochEngineError::InvalidCommandParameter(format!(
                        "all {} synchronous-orbit starships are already completed; issue IGNITE_EXODUS_FLEET",
                        EXODUS_FLEET_TARGET_SHIPS
                    )));
                }

                let clamped_batch = (*ship_batch).clamp(1, MAX_EXODUS_SHIP_BATCH);
                let prev_total = self.exodus_ships_completed;
                let new_total = prev_total
                    .saturating_add(clamped_batch)
                    .min(EXODUS_FLEET_TARGET_SHIPS);
                let built = new_total.saturating_sub(prev_total);

                let settlement = self.settlement_mut(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }

                settlement.set_tech_era(CivilizationTechEra::InterstellarExodusShipyard);
                let civ_number = settlement.civ_number;
                let civ_label = format_civ_label(civ_number);

                self.exodus_ships_completed = new_total;

                let detail = format!(
                    "{} ({}) launched {} starship hulls into the synchronous-orbit 30x30 square array ({}/{} completed across generations).",
                    settlement_id, civ_label, built, self.exodus_ships_completed, EXODUS_FLEET_TARGET_SHIPS
                );
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number,
                    event_code: "EXODUS_SHIPYARD_LAUNCH".to_string(),
                    headline: format!(
                        "{civ_label} Orbital Shipyard Launched {built} Starships ({}/{})",
                        self.exodus_ships_completed, EXODUS_FLEET_TARGET_SHIPS
                    ),
                    detail: detail.clone(),
                    sim_time_years: self.sim_time_years,
                });

                Ok((detail, None, events))
            }
            CommandPayload::IgniteExodusFleet { settlement_id } => {
                if self.progression.level < GameProgressionLevel::Pivot192ChaosUnsolvable {
                    return Err(EpochEngineError::ProgressionLocked(
                        "Exodus fleet ignition requires Pivot192ChaosUnsolvable".to_string(),
                    ));
                }
                if self.exodus_ships_completed < EXODUS_FLEET_TARGET_SHIPS {
                    return Err(EpochEngineError::ProgressionLocked(format!(
                        "Exodus fleet ignition requires all {} synchronous-orbit starships (currently {}/{})",
                        EXODUS_FLEET_TARGET_SHIPS,
                        self.exodus_ships_completed,
                        EXODUS_FLEET_TARGET_SHIPS
                    )));
                }
                if self.exodus_fleet_ignited {
                    return Err(EpochEngineError::InvalidCommandParameter(
                        "Exodus 1,000-starship array has already ignited".to_string(),
                    ));
                }

                let settlement = self.settlement_mut(settlement_id)?;
                if !settlement.alive {
                    return Err(EpochEngineError::SettlementWiped {
                        settlement_id: settlement_id.clone(),
                    });
                }
                if settlement.awake_population == 0 {
                    return Err(EpochEngineError::NoAwakePopulation {
                        settlement_id: settlement_id.clone(),
                    });
                }

                settlement.set_tech_era(CivilizationTechEra::InterstellarExodusShipyard);
                let civ_number = settlement.civ_number;
                let civ_label = format_civ_label(civ_number);

                self.exodus_fleet_ignited = true;
                self.progression.level = GameProgressionLevel::Exodus30x30StarArray;

                let detail = format!(
                    "Under the cold dawn of {} ({}), all {} starships arranged in the synchronous-orbit 30x30 square star array ignite simultaneously into one thousand miniature suns, illuminating the Trisolaran sky as the fleet departs toward a stable single-star system.",
                    settlement_id, civ_label, EXODUS_FLEET_TARGET_SHIPS
                );
                events.push(EpochEventNotice {
                    epoch_id: self.epoch_id,
                    civ_number,
                    event_code: "EXODUS_1000_SUNS_IGNITION".to_string(),
                    headline: format!(
                        "{civ_label} Expedition Finale: 1,000 Starships Ignite as 1,000 Suns"
                    ),
                    detail: detail.clone(),
                    sim_time_years: self.sim_time_years,
                });

                Ok((detail, None, events))
            }
        }
    }

    /// Automatically folds a disconnecting player into their settlement's subterranean dry vault
    /// and returns the civilization number (`dehydrated_at_civ`) where the leather roll was stored.
    pub fn dehydrate_disconnecting_player(
        &mut self,
        player_handle: &str,
        settlement_id: Option<&str>,
    ) -> u64 {
        if let Some(target_id) = settlement_id {
            if let Some(settlement) = self
                .settlements
                .iter_mut()
                .find(|s| s.settlement_id == target_id)
            {
                return settlement.dehydrate_offline_player(player_handle);
            }
        }

        if let Some(settlement) = self.settlements.iter_mut().find(|s| s.alive) {
            return settlement.dehydrate_offline_player(player_handle);
        }

        self.global_civ_counter
    }

    fn compute_time_compression(&self) -> f64 {
        let alive: Vec<&ContinentalSettlement> =
            self.settlements.iter().filter(|s| s.alive).collect();
        if alive.is_empty() {
            return TIME_COMPRESSION_BARREN_COOLING;
        }
        if alive
            .iter()
            .all(|s| s.is_majority_dehydrated_for_hourglass())
        {
            return TIME_COMPRESSION_DEHYDRATED_HOURGLASS;
        }
        TIME_COMPRESSION_NORMAL
    }

    fn settlement_ref(&self, id: &str) -> Result<&ContinentalSettlement, EpochEngineError> {
        self.settlements
            .iter()
            .find(|s| s.settlement_id == id)
            .ok_or_else(|| EpochEngineError::UnknownSettlement {
                settlement_id: id.to_string(),
            })
    }

    fn settlement_mut(&mut self, id: &str) -> Result<&mut ContinentalSettlement, EpochEngineError> {
        self.settlements
            .iter_mut()
            .find(|s| s.settlement_id == id)
            .ok_or_else(|| EpochEngineError::UnknownSettlement {
                settlement_id: id.to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol_wire::{LogicGateKind, LogicGateSpec, PerturbationKind, SignalRef};

    fn stable_sample(sim_time_years: f64, temp_k: f32) -> EnvironmentSample {
        EnvironmentSample {
            sim_time_years,
            surface_temp_kelvin: temp_k,
            surface_radiative_flux_wm2: 1361.0,
            effective_gravity_vec: [0.0, 0.0, -9.81],
            near_sun_count: 1,
            flying_star_count: 2,
            eclipsed_count: 0,
            max_colinearity_cos: 0.2,
            roche_ratio_max: 0.01,
            stationary_omen: false,
            local_lyapunov_estimate: 0.04,
        }
    }

    fn all_sites(sample: EnvironmentSample) -> Vec<(String, EnvironmentSample)> {
        vec![
            ("east-basin".to_string(), sample.clone()),
            ("west-rift".to_string(), sample.clone()),
            ("polar-abyss".to_string(), sample),
        ]
    }

    #[test]
    fn six_catastrophes_three_stage_snow_and_great_rip_giant_moon() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        assert_eq!(engine.epoch_id(), 0);
        assert_eq!(engine.global_civ_counter(), 2);
        assert!(!engine.giant_moon_present());

        // Verify distinct Genesis Zero parallel continental Civ #000 / #001 / #002.
        let initial = engine.settlements_snapshot();
        assert_eq!(initial[0].settlement_id, "east-basin");
        assert_eq!(initial[0].civ_number, 0);
        assert_eq!(initial[0].civ_label, "Civ #000");
        assert_eq!(initial[0].tech_era, CivilizationTechEra::BonfireGnomon);
        assert_eq!(initial[0].active_sage_persona, "拓荒守夜人");
        assert_eq!(initial[0].vault_depth_tier, 3);
        assert!(!initial[0].radio_unlocked);
        assert_eq!(initial[1].settlement_id, "west-rift");
        assert_eq!(initial[1].civ_number, 1);
        assert_eq!(initial[1].civ_label, "Civ #001");
        assert_eq!(initial[2].settlement_id, "polar-abyss");
        assert_eq!(initial[2].civ_number, 2);
        assert_eq!(initial[2].civ_label, "Civ #002");

        // Stable Era baseline: 1 near sun + 2 flying stars + moderate temperature.
        let stable = engine.tick(1.0, &all_sites(stable_sample(0.01, 288.15)));
        assert_eq!(stable.era, EraClassification::StableEra);
        assert_eq!(stable.active_catastrophe, CatastropheKind::None);
        assert_eq!(stable.snow_phase, AtmosphericSnowPhase::None);

        // 1. Eternal Night + 3-stage atmospheric freezing snow profile:
        //    WaterSnow (< 273.15 K) -> DryIceSnow (< 194.65 K) -> SolidOxygenNitrogenSnow (< 63.15 K)
        let mut cold = stable_sample(0.02, 260.0);
        cold.near_sun_count = 0;
        cold.flying_star_count = 3;
        cold.surface_radiative_flux_wm2 = 8.0;
        let night_1 = engine.tick(1.0, &all_sites(cold.clone()));
        assert_eq!(night_1.era, EraClassification::ChaoticEra);
        assert_eq!(night_1.active_catastrophe, CatastropheKind::EternalNight);
        assert_eq!(night_1.snow_phase, AtmosphericSnowPhase::WaterSnow);
        assert!(night_1
            .events
            .iter()
            .any(|e| e.event_code == "SNOW_PHASE_WATER"));

        cold.sim_time_years = 0.05;
        cold.surface_temp_kelvin = 185.0;
        let night_2 = engine.tick(1.0, &all_sites(cold.clone()));
        assert_eq!(night_2.active_catastrophe, CatastropheKind::EternalNight);
        assert_eq!(night_2.snow_phase, AtmosphericSnowPhase::DryIceSnow);
        assert!(night_2
            .events
            .iter()
            .any(|e| e.event_code == "SNOW_PHASE_DRY_ICE"));

        cold.sim_time_years = 0.10;
        cold.surface_temp_kelvin = 54.0;
        let night_3 = engine.tick(1.0, &all_sites(cold));
        assert_eq!(night_3.active_catastrophe, CatastropheKind::EternalNight);
        assert_eq!(
            night_3.snow_phase,
            AtmosphericSnowPhase::SolidOxygenNitrogenSnow
        );
        assert!(night_3
            .events
            .iter()
            .any(|e| e.event_code == "SNOW_PHASE_SOLID_O2_N2"));

        // 2. Giant Sun Inferno (Civ #141): 1 near sun at scorching perihelion.
        let mut giant_sun = stable_sample(0.11, 460.0);
        giant_sun.surface_radiative_flux_wm2 = 9500.0;
        let inferno = engine.tick(1.0, &all_sites(giant_sun));
        assert_eq!(inferno.era, EraClassification::ChaoticEra);
        assert_eq!(inferno.active_catastrophe, CatastropheKind::GiantSunInferno);

        // 3. Dual-Sun Zenith (Civ #192): 2 near suns + 1 flying star.
        let mut dual = stable_sample(0.12, 430.0);
        dual.near_sun_count = 2;
        dual.flying_star_count = 1;
        dual.surface_radiative_flux_wm2 = 6200.0;
        let dual_out = engine.tick(1.0, &all_sites(dual));
        assert_eq!(dual_out.active_catastrophe, CatastropheKind::DualSunZenith);

        // 4. Tri-Solar Zenith (Civ #183): 3 near suns, 0 flying stars.
        let mut tri = stable_sample(0.13, 920.0);
        tri.near_sun_count = 3;
        tri.flying_star_count = 0;
        tri.surface_radiative_flux_wm2 = 24_000.0;
        let tri_out = engine.tick(1.0, &all_sites(tri));
        assert_eq!(tri_out.active_catastrophe, CatastropheKind::TriSolarZenith);

        // 5. Tri-Solar Syzygy (Civ #184): colinear alignment + tidal gravity uplift.
        let mut syzygy = stable_sample(0.14, 310.0);
        syzygy.max_colinearity_cos = 0.996;
        syzygy.eclipsed_count = 2;
        syzygy.effective_gravity_vec = [0.0, 0.0, 1.2];
        let syzygy_out = engine.tick(1.0, &all_sites(syzygy));
        assert_eq!(
            syzygy_out.active_catastrophe,
            CatastropheKind::TriSolarSyzygy
        );

        // 6. Great Rip (Civ #191): Roche ratio >= 1.0 permanently forms the Giant Moon.
        let mut rip = stable_sample(0.15, 340.0);
        rip.roche_ratio_max = 1.12;
        let rip_out = engine.tick(1.0, &all_sites(rip.clone()));
        assert_eq!(rip_out.active_catastrophe, CatastropheKind::GreatRip);
        assert!(rip_out.giant_moon_newly_formed);
        assert!(engine.giant_moon_present());
        assert!(rip_out
            .events
            .iter()
            .any(|e| e.event_code == "GIANT_MOON_FORMED"));

        // Subsequent Great Rip tick does not report giant_moon_newly_formed a second time,
        // while giant_moon_present remains true permanently.
        rip.sim_time_years = 0.16;
        let rip_again = engine.tick(1.0, &all_sites(rip));
        assert!(!rip_again.giant_moon_newly_formed);
        assert!(engine.giant_moon_present());
    }

    #[test]
    fn nocturnal_frost_never_spams_chronicle_and_eternal_night_deduplicates_per_epoch() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);

        // Ordinary planetary night rotation: 1 near sun (day hemisphere warm, night hemisphere < 273.15 K).
        // Visual `snow_phase` accurately reflects `WaterSnow`, but ZERO chronicle snow events may fire!
        for cycle in 0..20 {
            let t = 0.001 * (cycle as f64 + 1.0);
            let day_site = stable_sample(t, 294.0);
            let mut night_site = stable_sample(t, if cycle % 2 == 0 { 268.0 } else { 278.0 });
            night_site.surface_radiative_flux_wm2 = 40.0;

            let out = engine.tick(
                20.0,
                &[
                    ("east-basin".to_string(), day_site.clone()),
                    ("west-rift".to_string(), night_site),
                    ("polar-abyss".to_string(), day_site),
                ],
            );
            assert_eq!(out.active_catastrophe, CatastropheKind::None);
            if cycle % 2 == 0 {
                assert_eq!(out.snow_phase, AtmosphericSnowPhase::WaterSnow);
            }
            assert!(
                !out.events
                    .iter()
                    .any(|e| e.event_code.starts_with("SNOW_PHASE_")),
                "ordinary nocturnal frost must never emit SNOW_PHASE chronicle spam"
            );
        }

        // Now enter true Eternal Night (all 3 stars are FlyingStar, near_sun_count == 0).
        // Oscillating across 273.15 K multiple times must emit SNOW_PHASE_WATER strictly ONCE!
        let mut snow_water_count = 0usize;
        for step in 0..10 {
            let temp = if step % 2 == 0 { 265.0 } else { 277.0 };
            let mut eternal = stable_sample(0.03 + step as f64 * 0.001, temp);
            eternal.near_sun_count = 0;
            eternal.flying_star_count = 3;
            eternal.surface_radiative_flux_wm2 = 5.0;
            let out = engine.tick(10.0, &all_sites(eternal));
            snow_water_count += out
                .events
                .iter()
                .filter(|e| e.event_code == "SNOW_PHASE_WATER")
                .count();
        }
        assert_eq!(
            snow_water_count, 1,
            "SNOW_PHASE_WATER must fire strictly once per epoch under true Eternal Night"
        );

        // After Epoch Wipe, milestone deduplication resets so the next epoch can record its own Eternal Night.
        engine.begin_next_epoch_after_wipe(0.05);
        let mut next_epoch_night = stable_sample(0.10, 260.0);
        next_epoch_night.near_sun_count = 0;
        next_epoch_night.flying_star_count = 3;
        next_epoch_night.surface_radiative_flux_wm2 = 4.0;
        let reborn_night = engine.tick(5.0, &all_sites(next_epoch_night));
        assert_eq!(
            reborn_night
                .events
                .iter()
                .filter(|e| e.event_code == "SNOW_PHASE_WATER")
                .count(),
            1
        );
    }

    #[test]
    fn parallel_continental_survival_east_basin_wipes_while_west_rift_dehydrates() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        assert_eq!(engine.observer_sites().len(), 3);

        // West Rift operator sees the horizon flare on the night side and issues DEHYDRATE
        // with 95% population (leaving 5% watchmen to prevent dry-vault spontaneous combustion).
        let (_, _, start_events) = engine
            .apply_command(&CommandPayload::Dehydrate {
                settlement_id: "west-rift".to_string(),
                population_ratio: 0.95,
            })
            .expect("west-rift dehydration accepted");
        assert_eq!(start_events[0].event_code, "DEHYDRATION_STARTED");
        assert_eq!(start_events[0].civ_number, 1);

        // Daylight-side East Basin & Polar Abyss are hit by scorching Giant Sun Inferno (960 K),
        // while night-side West Rift enjoys a 10+ minute thermal lag at 318 K.
        let mut scorching = stable_sample(0.05, 960.0);
        scorching.surface_radiative_flux_wm2 = 22_000.0;
        let night_lag = stable_sample(0.05, 318.0);

        for step in 1..=6 {
            let mut hot = scorching.clone();
            hot.sim_time_years = 0.05 + step as f64 * 0.001;
            let mut lag = night_lag.clone();
            lag.sim_time_years = hot.sim_time_years;
            let out = engine.tick(
                100.0,
                &[
                    ("east-basin".to_string(), hot.clone()),
                    ("west-rift".to_string(), lag),
                    ("polar-abyss".to_string(), hot),
                ],
            );
            assert_eq!(out.active_catastrophe, CatastropheKind::GiantSunInferno);
            assert!(!out.epoch_wiped);
        }

        // After 600s, East Basin is completely wiped while West Rift completed dehydration into
        // Dry Vaults and survives even when the heat wave reaches 560 K!
        let mut west_heat = stable_sample(0.08, 560.0);
        west_heat.surface_radiative_flux_wm2 = 8500.0;
        let post_wave = engine.tick(
            30.0,
            &[
                ("east-basin".to_string(), scorching.clone()),
                ("west-rift".to_string(), west_heat),
                ("polar-abyss".to_string(), scorching),
            ],
        );
        assert!(!post_wave.epoch_wiped);
        assert!(!post_wave.exit_portal_active);
        // Surviving settlement is >90% dehydrated -> 12.0x hourglass time acceleration!
        assert_eq!(
            post_wave.recommended_time_compression,
            TIME_COMPRESSION_DEHYDRATED_HOURGLASS
        );

        let snaps = engine.settlements_snapshot();
        let east = snaps
            .iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        let west = snaps
            .iter()
            .find(|s| s.settlement_id == "west-rift")
            .unwrap();
        assert!(!east.alive);
        assert!(west.alive);
        assert_eq!(west.civ_number, 1);
        assert_eq!(west.civ_label, "Civ #001");
        assert!(west.dehydrated_rolls >= 9_000);

        // Once Stable Era returns, West Rift rehydrates with its original Civ #001 intact,
        // and East Basin & Polar Abyss re-ignite in parallel with distinct atomic Civ #003 & #004.
        let cool = stable_sample(0.12, 292.0);
        engine.tick(150.0, &all_sites(cool));
        let west_before_rehydrate = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "west-rift")
            .unwrap();
        if west_before_rehydrate.dehydrated_rolls > 0 {
            engine
                .apply_command(&CommandPayload::Rehydrate {
                    settlement_id: "west-rift".to_string(),
                    vault_batch_id: None,
                })
                .expect("west-rift rehydrates in liquid lake");
        }

        let snaps_after = engine.settlements_snapshot();
        let east_reborn = snaps_after
            .iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        let west_awake = snaps_after
            .iter()
            .find(|s| s.settlement_id == "west-rift")
            .unwrap();
        let polar_reborn = snaps_after
            .iter()
            .find(|s| s.settlement_id == "polar-abyss")
            .unwrap();
        assert!(east_reborn.alive);
        assert!(polar_reborn.alive);
        assert_eq!(west_awake.civ_number, 1);
        assert_eq!(east_reborn.civ_number, 3);
        assert_eq!(polar_reborn.civ_number, 4);
        assert!(west_awake.awake_population >= 9_000);
    }

    #[test]
    fn frozen_and_boiling_lake_reject_rehydrate_and_red_exit_portal_drives_epoch_wipe() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);

        // Dehydrate East Basin over exact 10-minute (600.0s) window.
        engine
            .apply_command(&CommandPayload::Dehydrate {
                settlement_id: "east-basin".to_string(),
                population_ratio: 0.95,
            })
            .expect("start dehydration");

        // Halfway through (300s), window is still counting down and rolls are not yet stored.
        engine.tick(300.0, &all_sites(stable_sample(0.01, 285.0)));
        let mid_east = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        assert_eq!(mid_east.dehydration_window_remaining_secs, Some(300.0));
        assert_eq!(mid_east.dehydrated_rolls, 0);

        // Complete the remaining 300s -> 600s total completes dehydration.
        let done_tick = engine.tick(300.0, &all_sites(stable_sample(0.02, 285.0)));
        assert!(done_tick
            .events
            .iter()
            .any(|e| e.event_code == "DEHYDRATION_COMPLETE"));

        // Freeze the lake (265 K <= 273.15 K) -> premature REHYDRATE must be rejected.
        let mut frozen = stable_sample(0.03, 265.0);
        frozen.near_sun_count = 0;
        frozen.flying_star_count = 3;
        frozen.surface_radiative_flux_wm2 = 15.0;
        engine.tick(1.0, &all_sites(frozen));
        let frozen_err = engine
            .apply_command(&CommandPayload::Rehydrate {
                settlement_id: "east-basin".to_string(),
                vault_batch_id: None,
            })
            .unwrap_err();
        assert!(matches!(
            frozen_err,
            EpochEngineError::LakeFrozenForRehydration { .. }
        ));

        // Boil the lake (385 K >= 368.0 K) -> REHYDRATE must also be rejected.
        let mut boiling = stable_sample(0.04, 385.0);
        boiling.surface_radiative_flux_wm2 = 5200.0;
        engine.tick(1.0, &all_sites(boiling));
        let boiling_err = engine
            .apply_command(&CommandPayload::Rehydrate {
                settlement_id: "east-basin".to_string(),
                vault_batch_id: None,
            })
            .unwrap_err();
        assert!(matches!(
            boiling_err,
            EpochEngineError::LakeBoilingForRehydration { .. }
        ));

        // Now trigger full planetary wipe via Tri-Solar Zenith magma sea (1200 K).
        let mut magma = stable_sample(0.05, 1200.0);
        magma.near_sun_count = 3;
        magma.flying_star_count = 0;
        magma.surface_radiative_flux_wm2 = 35_000.0;
        let wipe_out = engine.tick(20.0, &all_sites(magma));
        assert!(wipe_out.exit_portal_active);
        assert_eq!(
            wipe_out.recommended_time_compression,
            TIME_COMPRESSION_BARREN_COOLING
        );
        assert!(!wipe_out.epoch_wiped);
        assert!(wipe_out
            .events
            .iter()
            .any(|e| e.event_code == "EXIT_PORTAL_LIT"));

        // Surface cools back into habitable range -> epoch_wiped becomes true!
        let cool_out = engine.tick(10.0, &all_sites(stable_sample(0.20, 290.0)));
        assert!(cool_out.exit_portal_active);
        assert!(cool_out.epoch_wiped);

        // Advance to next epoch -> distinct atomic Civ #003 / #004 / #005 awakened!
        let reborn = engine.begin_next_epoch_after_wipe(0.15);
        assert_eq!(engine.epoch_id(), 1);
        assert_eq!(engine.global_civ_counter(), 5);
        assert_eq!(reborn.civ_number, 3);
        assert_eq!(reborn.event_code, "EPOCH_REBORN");
        let reborn_snaps = engine.settlements_snapshot();
        assert!(reborn_snaps.iter().all(|s| s.alive));
        assert_eq!(reborn_snaps[0].civ_number, 3);
        assert_eq!(reborn_snaps[1].civ_number, 4);
        assert_eq!(reborn_snaps[2].civ_number, 5);
    }

    #[test]
    fn autonomous_watchman_council_survives_cold_snap_and_auto_rehydrates() {
        // Species memory >= 0.02 activates Autonomous Watchman Council instinct.
        let mut engine = EpochWorldEngine::new_genesis_zero(0.05);
        let initial = engine.settlements_snapshot();
        assert_eq!(initial[0].tech_era, CivilizationTechEra::WarringStatesBronze);
        assert_eq!(initial[0].active_sage_persona, "周文王");

        // Sub-228 K cold snap triggers emergency 0.82 dehydration automatically.
        let mut cold_snap = stable_sample(0.01, 224.0);
        cold_snap.near_sun_count = 0;
        cold_snap.flying_star_count = 3;
        cold_snap.surface_radiative_flux_wm2 = 12.0;

        let start = engine.tick(10.0, &all_sites(cold_snap.clone()));
        assert!(start
            .events
            .iter()
            .any(|e| e.event_code == "DEHYDRATION_STARTED"));

        // Finish the 600s dehydration window while cold deepens.
        cold_snap.sim_time_years = 0.02;
        cold_snap.surface_temp_kelvin = 180.0;
        let sealed = engine.tick(600.0, &all_sites(cold_snap));
        assert!(sealed
            .events
            .iter()
            .any(|e| e.event_code == "DEHYDRATION_COMPLETE"));

        let dehydrated = engine.settlements_snapshot();
        assert!(dehydrated.iter().all(|s| s.alive && s.dehydrated_rolls > 0));

        // Return to safe liquid-water Stable Era [279 K, 316 K] for >= 60s -> autonomous REHYDRATE!
        let thaw = engine.tick(
            AUTONOMOUS_REHYDRATE_STABLE_SECS + 5.0,
            &all_sites(stable_sample(0.03, 294.0)),
        );
        assert!(thaw
            .events
            .iter()
            .any(|e| e.event_code == "LAKE_REHYDRATION"));
        let awake = engine.settlements_snapshot();
        assert!(awake
            .iter()
            .all(|s| s.alive && s.dehydrated_rolls == 0 && s.awake_population > 5_000));
    }

    #[test]
    fn intercontinental_radio_telegraphy_warns_and_dehydrates_sister_continents() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        engine.restore_metadata(
            12,
            191,
            GameProgressionLevel::Level2MechanicsAndComputation,
            false,
            0.50,
        );
        // Excavate monoliths on polar-abyss until it reaches ModernGlobalNetwork (radio_unlocked = true).
        engine.set_monolith_counts(0, 5);
        for mid in 1..=3 {
            engine
                .apply_command(&CommandPayload::ExcavateMonolith {
                    settlement_id: "polar-abyss".to_string(),
                    monolith_id: mid,
                })
                .expect("excavate monolith");
        }
        let polar_before = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "polar-abyss")
            .unwrap();
        assert_eq!(polar_before.tech_era, CivilizationTechEra::ModernGlobalNetwork);
        assert_eq!(polar_before.active_sage_persona, "全球观星台长");
        assert!(polar_before.radio_unlocked);
        assert_eq!(engine.discovered_monolith_count(), 3);
        assert_eq!(engine.unexcavated_monolith_count(), 2);

        // Polar Abyss detects a Stationary Flying Star omen while sister continents still enjoy calm skies.
        let calm = stable_sample(0.05, 290.0);
        let mut omen = stable_sample(0.05, 290.0);
        omen.stationary_omen = true;

        let out = engine.tick(
            5.0,
            &[
                ("east-basin".to_string(), calm.clone()),
                ("west-rift".to_string(), calm),
                ("polar-abyss".to_string(), omen),
            ],
        );

        let radio_events: Vec<&EpochEventNotice> = out
            .events
            .iter()
            .filter(|e| e.event_code == "RADIO_TELEGRAPH_WARNING")
            .collect();
        assert_eq!(radio_events.len(), 1);
        assert!(radio_events[0]
            .detail
            .contains("跨洲无线电预警：远端大陆观测到灭世天象，切勿盲目浸泡，立即封闭干仓！"));

        // Sister continents immediately started precautionary dehydration!
        let snaps = engine.settlements_snapshot();
        let east = snaps
            .iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        let west = snaps
            .iter()
            .find(|s| s.settlement_id == "west-rift")
            .unwrap();
        assert!(east.dehydration_window_remaining_secs.is_some());
        assert!(west.dehydration_window_remaining_secs.is_some());

        // Subsequent tick with the same omen does NOT duplicate RADIO_TELEGRAPH_WARNING.
        let mut omen2 = stable_sample(0.06, 290.0);
        omen2.stationary_omen = true;
        let out2 = engine.tick(
            5.0,
            &[
                ("east-basin".to_string(), stable_sample(0.06, 290.0)),
                ("west-rift".to_string(), stable_sample(0.06, 290.0)),
                ("polar-abyss".to_string(), omen2),
            ],
        );
        assert!(!out2
            .events
            .iter()
            .any(|e| e.event_code == "RADIO_TELEGRAPH_WARNING"));
    }

    #[test]
    fn upgrade_vault_strengthens_dual_sun_resilience_and_boosts_capacity() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);

        let before = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        assert_eq!(before.vault_depth_tier, 3);

        let (_, _, up_events) = engine
            .apply_command(&CommandPayload::UpgradeVault {
                settlement_id: "east-basin".to_string(),
            })
            .expect("upgrade vault succeeds");
        assert_eq!(up_events[0].event_code, "VAULT_UPGRADED");

        let after = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        assert_eq!(after.vault_depth_tier, 4);
        assert_eq!(
            after.vault_capacity,
            before.vault_capacity + VAULT_UPGRADE_CAPACITY_BONUS
        );

        // Dehydrate both east-basin (tier 4) and west-rift (shallow tier 3).
        engine
            .apply_command(&CommandPayload::Dehydrate {
                settlement_id: "east-basin".to_string(),
                population_ratio: 0.90,
            })
            .unwrap();
        engine
            .apply_command(&CommandPayload::Dehydrate {
                settlement_id: "west-rift".to_string(),
                population_ratio: 0.90,
            })
            .unwrap();
        engine.tick(600.0, &all_sites(stable_sample(0.01, 290.0)));

        // Expose both to a severe 680 K Dual-Sun Zenith wave: tier-4 East Basin vaults survive
        // intact while shallow tier-3 West Rift vaults take thermal attrition!
        let mut dual_hot = stable_sample(0.02, 680.0);
        dual_hot.near_sun_count = 2;
        dual_hot.flying_star_count = 1;
        dual_hot.surface_radiative_flux_wm2 = 12_000.0;
        engine.tick(10.0, &all_sites(dual_hot));

        let post = engine.settlements_snapshot();
        let east_post = post
            .iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        let west_post = post
            .iter()
            .find(|s| s.settlement_id == "west-rift")
            .unwrap();
        assert_eq!(east_post.dehydrated_rolls, 10_800);
        assert!(west_post.dehydrated_rolls < 9_000);
    }

    #[test]
    fn ephemeris_forecast_triggers_pivot192_and_orbital_exodus_survives_epoch_wipe() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        engine.restore_metadata(
            18,
            192,
            GameProgressionLevel::Level2MechanicsAndComputation,
            true,
            0.35,
        );

        // Building Exodus ships before Pivot192 must return ProgressionLocked.
        let locked = engine
            .apply_command(&CommandPayload::BuildExodusShips {
                settlement_id: "east-basin".to_string(),
                ship_batch: 100,
            })
            .unwrap_err();
        assert!(matches!(locked, EpochEngineError::ProgressionLocked(_)));

        // Validate RunEphemerisForecast bit-width guardrails.
        assert!(matches!(
            engine.apply_command(&CommandPayload::RunEphemerisForecast {
                settlement_id: "east-basin".to_string(),
                precision_bits: 12,
            }),
            Err(EpochEngineError::InvalidCommandParameter(_))
        ));
        let (ack_msg, _, _) = engine
            .apply_command(&CommandPayload::RunEphemerisForecast {
                settlement_id: "east-basin".to_string(),
                precision_bits: 64,
            })
            .expect("64-bit forecast authorized");
        assert!(ack_msg.contains("64-bit"));

        // Recording a 64-bit forecast with chaos_divergence_index >= 0.85 organically
        // advances Level 2 -> Pivot192ChaosUnsolvable and elevates Einstein persona!
        let forecast = CalendarForecastSnapshot {
            precision_bits: 64,
            horizon_days: 30.0,
            predicted_era: EraClassification::ChaoticEra,
            predicted_temp_kelvin_curve: vec![290.0; 12],
            eclipse_blind_spot_risk: false,
            chaos_divergence_index: 0.94,
            generated_sim_time_years: 2.5,
        };
        let pivot_events = engine.record_calendar_forecast("east-basin", forecast.clone());
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Pivot192ChaosUnsolvable
        );
        assert!(pivot_events
            .iter()
            .any(|e| e.event_code == "PROGRESSION_PIVOT_192"));
        assert_eq!(
            engine.latest_calendar_forecast("east-basin"),
            Some(forecast)
        );
        let east_after_pivot = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        assert_eq!(
            east_after_pivot.tech_era,
            CivilizationTechEra::AtomicInformationPendulum
        );
        assert_eq!(east_after_pivot.active_sage_persona, "爱因斯坦");

        // Launch 600 starships in Epoch 18 (clamped per batch to 250).
        let (_, _, b1) = engine
            .apply_command(&CommandPayload::BuildExodusShips {
                settlement_id: "east-basin".to_string(),
                ship_batch: 999, // clamped to 250
            })
            .expect("batch 1");
        assert_eq!(engine.exodus_ships_completed(), 250);
        assert_eq!(b1[0].event_code, "EXODUS_SHIPYARD_LAUNCH");

        engine
            .apply_command(&CommandPayload::BuildExodusShips {
                settlement_id: "east-basin".to_string(),
                ship_batch: 250,
            })
            .expect("batch 2");
        engine
            .apply_command(&CommandPayload::BuildExodusShips {
                settlement_id: "west-rift".to_string(),
                ship_batch: 100,
            })
            .expect("batch 3");
        assert_eq!(engine.exodus_ships_completed(), 600);
        assert!(!engine.exodus_fleet_ignited());

        // Premature IgniteExodusFleet before 1,000 ships must be rejected with ProgressionLocked!
        let premature = engine
            .apply_command(&CommandPayload::IgniteExodusFleet {
                settlement_id: "east-basin".to_string(),
            })
            .unwrap_err();
        assert!(matches!(premature, EpochEngineError::ProgressionLocked(_)));

        // Surface civilization wipes and Epoch 19 begins: synchronous-orbit starships MUST SURVIVE!
        let reborn = engine.begin_next_epoch_after_wipe(0.45);
        assert_eq!(engine.epoch_id(), 19);
        assert_eq!(engine.exodus_ships_completed(), 600);
        assert!(!engine.exodus_fleet_ignited());
        assert!(reborn.detail.contains("600/1000"));

        // Epoch 19 completes the remaining 400 starships and ignites the 1,000-ship star array!
        engine
            .apply_command(&CommandPayload::BuildExodusShips {
                settlement_id: "east-basin".to_string(),
                ship_batch: 250,
            })
            .expect("batch 4");
        engine
            .apply_command(&CommandPayload::BuildExodusShips {
                settlement_id: "east-basin".to_string(),
                ship_batch: 250, // caps cleanly at 1000
            })
            .expect("batch 5");
        assert_eq!(engine.exodus_ships_completed(), EXODUS_FLEET_TARGET_SHIPS);

        let (_, _, finale_events) = engine
            .apply_command(&CommandPayload::IgniteExodusFleet {
                settlement_id: "east-basin".to_string(),
            })
            .expect("1,000-starship ignition succeeds");
        assert!(engine.exodus_fleet_ignited());
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Exodus30x30StarArray
        );
        assert!(finale_events
            .iter()
            .any(|e| e.event_code == "EXODUS_1000_SUNS_IGNITION"));

        let east_finale = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "east-basin")
            .unwrap();
        assert_eq!(
            east_finale.tech_era,
            CivilizationTechEra::InterstellarExodusShipyard
        );
        assert_eq!(east_finale.active_sage_persona, "远征舰队总指挥");

        // Verify restore_exodus_state clamps cleanly and preserves state.
        let mut restored = EpochWorldEngine::new_genesis_zero(0.0);
        restored.restore_exodus_state(1500, true);
        assert_eq!(restored.exodus_ships_completed(), EXODUS_FLEET_TARGET_SHIPS);
        assert!(restored.exodus_fleet_ignited());
        assert_eq!(
            restored.progression_level(),
            GameProgressionLevel::Exodus30x30StarArray
        );
    }

    #[test]
    fn qin1_full_adder_and_4bit_ripple_carry_adder_exact_soldiers_and_sum() {
        // 1. Single-bit full adder + inverter probe (verifying 2-soldier NOT & 3-soldier AND/OR/XOR):
        // Inputs: [A=1, B=1, Cin=1] -> Sum=1, Cout=1 (value = 3), plus NOT(Cin)=0 checked separately.
        let full_adder_gates = vec![
            // g0 = A XOR B (3 soldiers)
            LogicGateSpec {
                gate_id: 0,
                kind: LogicGateKind::Xor,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: false,
            },
            // g1 = g0 XOR Cin = SUM (3 soldiers)
            LogicGateSpec {
                gate_id: 1,
                kind: LogicGateKind::Xor,
                inputs: vec![SignalRef::GateOutput(0), SignalRef::PrimaryInput(2)],
                is_output: true,
            },
            // g2 = A AND B (3 soldiers)
            LogicGateSpec {
                gate_id: 2,
                kind: LogicGateKind::And,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: false,
            },
            // g3 = g0 AND Cin (3 soldiers)
            LogicGateSpec {
                gate_id: 3,
                kind: LogicGateKind::And,
                inputs: vec![SignalRef::GateOutput(0), SignalRef::PrimaryInput(2)],
                is_output: false,
            },
            // g4 = g2 OR g3 = COUT (3 soldiers)
            LogicGateSpec {
                gate_id: 4,
                kind: LogicGateKind::Or,
                inputs: vec![SignalRef::GateOutput(2), SignalRef::GateOutput(3)],
                is_output: true,
            },
            // g5 = NOT(Cin) (2 soldiers, non-output internal gate to confirm exact 2-soldier headcount)
            LogicGateSpec {
                gate_id: 5,
                kind: LogicGateKind::Not,
                inputs: vec![SignalRef::PrimaryInput(2)],
                is_output: false,
            },
        ];

        // 5 three-soldier gates (15) + 1 two-soldier NOT gate (2) = 17 soldiers.
        let fa_res = simulate_qin1_circuit("qin1-full-adder", 4, &[1, 1, 1], &full_adder_gates, 4)
            .expect("full adder evaluates");
        assert_eq!(fa_res.gate_count, 6);
        assert_eq!(fa_res.total_soldiers, 17);
        assert_eq!(fa_res.output_bits, vec![1, 1]);
        assert_eq!(fa_res.output_unsigned_value, 3);
        assert!(fa_res.soldier_faults_corrected >= 1);

        // 2. 4-bit ripple-carry adder computing A=11 (1011b) + B=6 (0110b) = 17 (10001b).
        // Primary inputs: a0..a3 (indices 0..4), b0..b3 (indices 4..8).
        let primary_inputs = vec![1, 1, 0, 1, 0, 1, 1, 0];
        let mut rca_gates = Vec::new();
        let mut next_gid: u16 = 0;
        let mut carry_sig = SignalRef::ConstBit(0);

        for bit in 0..4u16 {
            let a = SignalRef::PrimaryInput(bit);
            let b = SignalRef::PrimaryInput(4 + bit);

            let g_xor1 = next_gid;
            next_gid += 1;
            let g_sum = next_gid;
            next_gid += 1;
            let g_and1 = next_gid;
            next_gid += 1;
            let g_and2 = next_gid;
            next_gid += 1;
            let g_cout = next_gid;
            next_gid += 1;

            rca_gates.push(LogicGateSpec {
                gate_id: g_xor1,
                kind: LogicGateKind::Xor,
                inputs: vec![a, b],
                is_output: false,
            });
            rca_gates.push(LogicGateSpec {
                gate_id: g_sum,
                kind: LogicGateKind::Xor,
                inputs: vec![SignalRef::GateOutput(g_xor1), carry_sig],
                is_output: true,
            });
            rca_gates.push(LogicGateSpec {
                gate_id: g_and1,
                kind: LogicGateKind::And,
                inputs: vec![a, b],
                is_output: false,
            });
            rca_gates.push(LogicGateSpec {
                gate_id: g_and2,
                kind: LogicGateKind::And,
                inputs: vec![SignalRef::GateOutput(g_xor1), carry_sig],
                is_output: false,
            });
            rca_gates.push(LogicGateSpec {
                gate_id: g_cout,
                kind: LogicGateKind::Or,
                inputs: vec![
                    SignalRef::GateOutput(g_and1),
                    SignalRef::GateOutput(g_and2),
                ],
                is_output: bit == 3,
            });

            carry_sig = SignalRef::GateOutput(g_cout);
        }

        // 4 stages * 5 gates/stage = 20 gates * 3 soldiers = 60 soldiers.
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        let (_, summary_opt, _) = engine
            .apply_command(&CommandPayload::CommitCircuit {
                settlement_id: "east-basin".to_string(),
                formation_id: "qin1-4bit-rca".to_string(),
                register_width: 8,
                primary_inputs,
                gates: rca_gates,
                eval_cycles: 2,
            })
            .expect("4-bit RCA executes");
        let rca = summary_opt.expect("circuit summary returned");
        assert_eq!(rca.gate_count, 20);
        assert_eq!(rca.total_soldiers, 60);
        assert_eq!(rca.output_bits, vec![1, 0, 0, 0, 1]);
        assert_eq!(rca.output_unsigned_value, 17);
    }

    #[test]
    fn canonical_progression_ladder_level1_to_level2_to_pivot192_to_exodus_30x30() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Level1CosmicStructure
        );

        // Unrelated monolith does not advance Level 1.
        engine
            .apply_command(&CommandPayload::EngraveMonolith {
                settlement_id: "east-basin".to_string(),
                stratum_tier: 2,
                title: "Harvest Almanac".to_string(),
                inscription_payload: "Millet yields in Zhaoge plain.".to_string(),
                coords_lat_deg: 34.2,
                coords_lon_deg: 108.9,
            })
            .expect("unrelated monolith engraved");
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Level1CosmicStructure
        );

        // Step 1 -> Level 2: Copernicus discovers Three-Body + Flying-Star Polarization law.
        let (_, _, lv2_events) = engine
            .apply_command(&CommandPayload::EngraveMonolith {
                settlement_id: "east-basin".to_string(),
                stratum_tier: 4,
                title: "Copernicus Three-Body Law".to_string(),
                inscription_payload:
                    "Three suns execute irregular three-body motion; beyond critical radius their atmosphere turns transparent via flying-star polarization.".to_string(),
                coords_lat_deg: 34.2,
                coords_lon_deg: 108.9,
            })
            .expect("level 2 monolith engraved");
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Level2MechanicsAndComputation
        );
        assert!(lv2_events
            .iter()
            .any(|e| e.event_code == "PROGRESSION_LEVEL_2"));

        // Step 2 -> Pivot 192: Proving positive Lyapunov chaos unsolvability.
        let (_, _, p192_events) = engine
            .apply_command(&CommandPayload::EngraveMonolith {
                settlement_id: "east-basin".to_string(),
                stratum_tier: 6,
                title: "Giant Pendulum Chaos Proof".to_string(),
                inscription_payload:
                    "Positive Lyapunov exponent proves the three-body problem is mathematically unsolvable.".to_string(),
                coords_lat_deg: 34.2,
                coords_lon_deg: 108.9,
            })
            .expect("pivot 192 monolith engraved");
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Pivot192ChaosUnsolvable
        );
        assert!(p192_events.iter().any(|e| {
            e.event_code == "PROGRESSION_PIVOT_192"
                && e.detail.contains("游戏最终目标变更为：飞向宇宙，寻找新的家园")
        }));

        // Step 3 -> Exodus 30x30 Star Array: Stellar fleet launch preparation.
        let (_, _, exodus_events) = engine
            .apply_command(&CommandPayload::MicroPerturbation {
                settlement_id: "east-basin".to_string(),
                kind: PerturbationKind::MegascaleMonumentImpulse,
                intensity_tier: 5,
            })
            .expect("exodus fleet launch impulse");
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Exodus30x30StarArray
        );
        assert!(exodus_events
            .iter()
            .any(|e| e.event_code == "PROGRESSION_EXODUS_30X30"));
    }

    #[test]
    fn offline_disconnect_auto_dehydrates_and_watchman_deficit_raises_vault_fire_risk() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);

        let stored_civ = engine.dehydrate_disconnecting_player("wang-miao", Some("west-rift"));
        assert_eq!(stored_civ, 1);
        let west = engine
            .settlements_snapshot()
            .into_iter()
            .find(|s| s.settlement_id == "west-rift")
            .unwrap();
        assert_eq!(west.dehydrated_rolls, 1);
        assert_eq!(west.awake_population, 9_999);

        // Dehydrate 100% of East Basin (zero awake watchmen) and expose to elevated heat (355 K)
        // -> vault_fire_risk must rise and eventually trigger blue-green spontaneous combustion!
        engine
            .apply_command(&CommandPayload::Dehydrate {
                settlement_id: "east-basin".to_string(),
                population_ratio: 1.0,
            })
            .expect("100% dehydration");
        engine.tick(600.0, &all_sites(stable_sample(0.01, 290.0)));

        let mut hot_chaotic = stable_sample(0.02, 355.0);
        hot_chaotic.near_sun_count = 2;
        hot_chaotic.flying_star_count = 1;
        let mut ignited = false;
        for step in 1..=20 {
            hot_chaotic.sim_time_years = 0.02 + step as f64 * 0.001;
            let out = engine.tick(100.0, &all_sites(hot_chaotic.clone()));
            if out
                .events
                .iter()
                .any(|e| e.event_code == "VAULT_SPONTANEOUS_COMBUSTION")
            {
                ignited = true;
                break;
            }
        }
        assert!(
            ignited,
            "zero-watchman dry vault under elevated heat must trigger blue-green spontaneous combustion"
        );
    }

    #[test]
    fn qin1_tristate_sequential_feedback_and_validation_guardrails() {
        // Tri-State bus driver: [data=1, enable=0] -> Hi-Z (0); [data=1, enable=1] -> 1.
        let tri_gates = vec![
            LogicGateSpec {
                gate_id: 10,
                kind: LogicGateKind::TriState,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: true,
            },
            LogicGateSpec {
                gate_id: 11,
                kind: LogicGateKind::TriState,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(2)],
                is_output: true,
            },
        ];
        let res = simulate_qin1_circuit("bus-driver", 4, &[1, 0, 1], &tri_gates, 1)
            .expect("tri-state evaluates");
        assert_eq!(res.total_soldiers, 6);
        assert_eq!(res.output_bits, vec![0, 1]);
        assert_eq!(res.output_unsigned_value, 2);

        // Sequential ring inverter: NOT gate feeding back into itself toggles every cycle.
        // Initial state = 0 -> cycle 1 = 1 -> cycle 2 = 0 -> cycle 3 = 1.
        let seq_gates = vec![LogicGateSpec {
            gate_id: 0,
            kind: LogicGateKind::Not,
            inputs: vec![SignalRef::GateOutput(0)],
            is_output: true,
        }];
        let c1 = simulate_qin1_circuit("ring-osc", 1, &[], &seq_gates, 1).unwrap();
        let c2 = simulate_qin1_circuit("ring-osc", 1, &[], &seq_gates, 2).unwrap();
        let c3 = simulate_qin1_circuit("ring-osc", 1, &[], &seq_gates, 3).unwrap();
        assert_eq!(c1.total_soldiers, 2);
        assert_eq!(c1.output_bits, vec![1]);
        assert_eq!(c2.output_bits, vec![0]);
        assert_eq!(c3.output_bits, vec![1]);

        // Validation rejects invalid arity (NOT with 2 inputs), dangling ref, and no outputs.
        let bad_arity = vec![LogicGateSpec {
            gate_id: 0,
            kind: LogicGateKind::Not,
            inputs: vec![SignalRef::ConstBit(0), SignalRef::ConstBit(1)],
            is_output: true,
        }];
        assert!(matches!(
            simulate_qin1_circuit("bad", 1, &[], &bad_arity, 1),
            Err(EpochEngineError::InvalidCircuitNetlist(_))
        ));

        let dangling = vec![LogicGateSpec {
            gate_id: 0,
            kind: LogicGateKind::Not,
            inputs: vec![SignalRef::GateOutput(99)],
            is_output: true,
        }];
        assert!(matches!(
            simulate_qin1_circuit("dangling", 1, &[], &dangling, 1),
            Err(EpochEngineError::InvalidCircuitNetlist(_))
        ));
    }

    #[test]
    fn restore_metadata_and_watchman_ration_dilemma_during_chaotic_era() {
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        engine.restore_metadata(
            191,
            192,
            GameProgressionLevel::Level2MechanicsAndComputation,
            true,
            0.42,
        );
        assert_eq!(engine.epoch_id(), 191);
        assert_eq!(engine.global_civ_counter(), 192);
        assert_eq!(
            engine.progression_level(),
            GameProgressionLevel::Level2MechanicsAndComputation
        );
        assert!(engine.giant_moon_present());

        let restored_snaps = engine.settlements_snapshot();
        assert_eq!(restored_snaps[0].civ_label, "Civ #190");
        assert_eq!(restored_snaps[1].civ_label, "Civ #191");
        assert_eq!(restored_snaps[2].civ_label, "Civ #192");

        // Awake watchmen drain food and water during Chaotic Era, while Stable Era replenishes them.
        let mut chaotic_mild = stable_sample(1.0, 310.0);
        chaotic_mild.near_sun_count = 2;
        chaotic_mild.flying_star_count = 1;
        engine.tick(200.0, &all_sites(chaotic_mild));
        let drained = &engine.settlements_snapshot()[0];
        assert!(drained.food_reserves < 100.0);
        assert!(drained.water_reserves < 100.0);

        engine.tick(400.0, &all_sites(stable_sample(1.05, 290.0)));
        let recovered = &engine.settlements_snapshot()[0];
        assert!(recovered.food_reserves > drained.food_reserves);
        assert!(recovered.water_reserves > drained.water_reserves);
    }

    #[test]
    fn canonical_sage_personas_organic_tech_advancement_and_vault_tier_cap() {
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::BonfireGnomon),
            "拓荒守夜人"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::WarringStatesBronze),
            "周文王"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::EasternHanCelestialSphere),
            "墨子"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::SteamRailParallax),
            "蒸汽司炉长"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::RenaissanceGothicSpire),
            "哥白尼"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::QinEmpireHumanComputer),
            "冯·诺伊曼"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::ModernGlobalNetwork),
            "全球观星台长"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::AtomicInformationPendulum),
            "爱因斯坦"
        );
        assert_eq!(
            canonical_sage_persona(CivilizationTechEra::InterstellarExodusShipyard),
            "远征舰队总指挥"
        );

        // Fresh Genesis Zero restore_metadata(0, 0, ...) preserves Civ #000/#001/#002 distinctly.
        let mut engine = EpochWorldEngine::new_genesis_zero(0.0);
        engine.restore_metadata(0, 0, GameProgressionLevel::Level1CosmicStructure, false, 0.0);
        assert_eq!(engine.global_civ_counter(), 2);
        let snaps = engine.settlements_snapshot();
        assert_eq!(snaps[0].civ_number, 0);
        assert_eq!(snaps[1].civ_number, 1);
        assert_eq!(snaps[2].civ_number, 2);

        // Organic awake survival advances tech_era up to Level 1 cap (RenaissanceGothicSpire).
        engine.set_monolith_counts(2, 0);
        engine.tick(10.0, &all_sites(stable_sample(0.60, 290.0)));
        let advanced = engine.settlements_snapshot();
        assert_eq!(
            advanced[0].tech_era,
            CivilizationTechEra::RenaissanceGothicSpire
        );
        assert_eq!(advanced[0].active_sage_persona, "哥白尼");
        assert!(!advanced[0].radio_unlocked);

        // UpgradeVault increments tier 3 -> 9 and rejects further upgrades past tier 9.
        for expected_tier in 4..=MAX_VAULT_DEPTH_TIER {
            engine
                .apply_command(&CommandPayload::UpgradeVault {
                    settlement_id: "east-basin".to_string(),
                })
                .expect("vault upgrade succeeds");
            let east = engine
                .settlements_snapshot()
                .into_iter()
                .find(|s| s.settlement_id == "east-basin")
                .unwrap();
            assert_eq!(east.vault_depth_tier, expected_tier);
        }
        assert!(matches!(
            engine.apply_command(&CommandPayload::UpgradeVault {
                settlement_id: "east-basin".to_string(),
            }),
            Err(EpochEngineError::InvalidCommandParameter(_))
        ));
    }
}
