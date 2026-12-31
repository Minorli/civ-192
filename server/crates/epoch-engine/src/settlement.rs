//! Multi-continent parallel settlements, 10-minute dehydration window,
//! awake watchman ration dilemma, autonomous watchman council instinct,
//! lake rehydration gating, technology era progression, and hourglass time compression.

use protocol_wire::{
    format_civ_label, CatastropheKind, CivilizationTechEra, EpochEventNotice, EraClassification,
    GameProgressionLevel, SettlementStateSnapshot,
};

use crate::catastrophe::EnvironmentSample;
use crate::EpochEngineError;

/// Canonical 10-minute physiological dehydration window (600.0 seconds).
pub const DEHYDRATION_WINDOW_SECS: f32 = 600.0;

/// Minimum liquid-lake temperature permitting Rehydration (> 0 C).
pub const REHYDRATE_MIN_TEMP_KELVIN: f32 = 273.15;
/// Maximum lake temperature permitting Rehydration (< 94.85 C, below boiling inferno).
pub const REHYDRATE_MAX_TEMP_KELVIN: f32 = 368.0;

/// Minimum water reserves required to soak dehydrated leather rolls.
pub const REHYDRATE_MIN_WATER_RESERVES: f32 = 5.0;

/// Default and maximum subterranean survival vault depth tiers (`1..=9`).
pub const DEFAULT_VAULT_DEPTH_TIER: u8 = 3;
pub const MAX_VAULT_DEPTH_TIER: u8 = 9;
/// Additional dry-vault roll capacity gained per `UpgradeVault` tier.
pub const VAULT_UPGRADE_CAPACITY_BONUS: u64 = 5_000;

/// Base subterranean dry-vault thermal limit at default tier 3 before structural incineration (K).
pub const BASE_VAULT_MAX_TEMP_KELVIN: f32 = 760.0;

/// Surface temperature above which awake populations suffer rapid thermal death (K).
pub const AWAKE_HEAT_LETHAL_KELVIN: f32 = 365.0;
/// Surface temperature below which awake populations suffer cryogenic freezing (K).
pub const AWAKE_COLD_LETHAL_KELVIN: f32 = 220.0;

/// Autonomous Watchman Council emergency dehydration triggers (K) & ratio.
pub const AUTONOMOUS_DEHYDRATE_COLD_KELVIN: f32 = 228.0;
pub const AUTONOMOUS_DEHYDRATE_HEAT_KELVIN: f32 = 348.0;
pub const AUTONOMOUS_DEHYDRATE_RATIO: f32 = 0.82;
/// Minimum species memory baseline enabling Autonomous Watchman Council instinct in tier 0.
pub const AUTONOMOUS_MEMORY_BASELINE_MIN: f32 = 0.02;
/// Autonomous Watchman Council safe lake rehydration window (K) & sustained duration (real secs).
pub const AUTONOMOUS_REHYDRATE_MIN_KELVIN: f32 = 279.0;
pub const AUTONOMOUS_REHYDRATE_MAX_KELVIN: f32 = 316.0;
pub const AUTONOMOUS_REHYDRATE_STABLE_SECS: f64 = 60.0;

/// Watchman-to-rolls ratio below which vault spontaneous combustion risk climbs under heat.
pub const SAFE_WATCHMAN_RATIO: f32 = 0.05;

/// Hourglass time compression multipliers.
pub const TIME_COMPRESSION_NORMAL: f64 = 1.0;
pub const TIME_COMPRESSION_DEHYDRATED_HOURGLASS: f64 = 12.0;
pub const TIME_COMPRESSION_BARREN_COOLING: f64 = 120.0;

/// Recovery window (real seconds) in habitable Stable Era before a wiped continent
/// re-ignites a new parallel settlement with the next global atomic Civ #N.
pub const PARALLEL_RESETTLE_RECOVERY_SECS: f64 = 120.0;

/// Canonical continental geography definitions on the shared rotating planet.
pub const CONTINENT_SPECS: [(&str, &str, f32, f32, u64, u64); 3] = [
    (
        "east-basin",
        "Eastern Basin (Zhaoge Plain)",
        34.2,
        108.9,
        12_000,
        24_000,
    ),
    (
        "west-rift",
        "Western Rift Valley",
        -12.5,
        -68.4,
        10_000,
        22_000,
    ),
    (
        "polar-abyss",
        "Polar Subterranean Abyss",
        71.0,
        25.0,
        8_000,
        20_000,
    ),
];

/// Maps each canonical Three-Body game technology era to its Book-1 sage persona.
pub const fn canonical_sage_persona(era: CivilizationTechEra) -> &'static str {
    match era {
        CivilizationTechEra::BonfireGnomon => "拓荒守夜人",
        CivilizationTechEra::WarringStatesBronze => "周文王",
        CivilizationTechEra::EasternHanCelestialSphere => "墨子",
        CivilizationTechEra::SteamRailParallax => "蒸汽司炉长",
        CivilizationTechEra::RenaissanceGothicSpire => "哥白尼",
        CivilizationTechEra::QinEmpireHumanComputer => "冯·诺伊曼",
        CivilizationTechEra::ModernGlobalNetwork => "全球观星台长",
        CivilizationTechEra::AtomicInformationPendulum => "爱因斯坦",
        CivilizationTechEra::InterstellarExodusShipyard => "远征舰队总指挥",
    }
}

/// Advances a `CivilizationTechEra` by one canonical tier, saturating at `InterstellarExodusShipyard`.
pub const fn next_tech_era(era: CivilizationTechEra) -> CivilizationTechEra {
    match era {
        CivilizationTechEra::BonfireGnomon => CivilizationTechEra::WarringStatesBronze,
        CivilizationTechEra::WarringStatesBronze => CivilizationTechEra::EasternHanCelestialSphere,
        CivilizationTechEra::EasternHanCelestialSphere => CivilizationTechEra::SteamRailParallax,
        CivilizationTechEra::SteamRailParallax => CivilizationTechEra::RenaissanceGothicSpire,
        CivilizationTechEra::RenaissanceGothicSpire => CivilizationTechEra::QinEmpireHumanComputer,
        CivilizationTechEra::QinEmpireHumanComputer => CivilizationTechEra::ModernGlobalNetwork,
        CivilizationTechEra::ModernGlobalNetwork => CivilizationTechEra::AtomicInformationPendulum,
        CivilizationTechEra::AtomicInformationPendulum => {
            CivilizationTechEra::InterstellarExodusShipyard
        }
        CivilizationTechEra::InterstellarExodusShipyard => {
            CivilizationTechEra::InterstellarExodusShipyard
        }
    }
}

/// Returns the highest technology era reachable under a given canonical game progression level.
pub const fn tech_era_cap_for_progression(level: GameProgressionLevel) -> CivilizationTechEra {
    match level {
        GameProgressionLevel::Level1CosmicStructure => CivilizationTechEra::RenaissanceGothicSpire,
        GameProgressionLevel::Level2MechanicsAndComputation => {
            CivilizationTechEra::AtomicInformationPendulum
        }
        GameProgressionLevel::Pivot192ChaosUnsolvable
        | GameProgressionLevel::Exodus30x30StarArray => {
            CivilizationTechEra::InterstellarExodusShipyard
        }
    }
}

/// Effective awake survival years required to organically enter each technology era.
pub const fn tech_era_threshold_years(era: CivilizationTechEra) -> f64 {
    match era {
        CivilizationTechEra::BonfireGnomon => 0.0,
        CivilizationTechEra::WarringStatesBronze => 0.05,
        CivilizationTechEra::EasternHanCelestialSphere => 0.15,
        CivilizationTechEra::SteamRailParallax => 0.30,
        CivilizationTechEra::RenaissanceGothicSpire => 0.50,
        CivilizationTechEra::QinEmpireHumanComputer => 0.75,
        CivilizationTechEra::ModernGlobalNetwork => 1.05,
        CivilizationTechEra::AtomicInformationPendulum => 1.40,
        CivilizationTechEra::InterstellarExodusShipyard => 1.80,
    }
}

fn clamp_tech_era(era: CivilizationTechEra, cap: CivilizationTechEra) -> CivilizationTechEra {
    if era > cap {
        cap
    } else {
        era
    }
}

/// Derives a newly awakened settlement's starting technology era from inherited species memory
/// and excavated monolith heritage, clamped to the current progression level cap.
pub fn initial_tech_era_for_heritage(
    species_memory_baseline: f32,
    discovered_monolith_count: u32,
    progression_level: GameProgressionLevel,
) -> CivilizationTechEra {
    let baseline = species_memory_baseline.clamp(0.0, 1.0);
    let mut era = if baseline >= 0.65 {
        CivilizationTechEra::RenaissanceGothicSpire
    } else if baseline >= 0.40 {
        CivilizationTechEra::SteamRailParallax
    } else if baseline >= 0.20 {
        CivilizationTechEra::EasternHanCelestialSphere
    } else if baseline >= 0.05 {
        CivilizationTechEra::WarringStatesBronze
    } else {
        CivilizationTechEra::BonfireGnomon
    };

    let monolith_steps = discovered_monolith_count.min(4);
    for _ in 0..monolith_steps {
        era = next_tech_era(era);
    }

    let cap = tech_era_cap_for_progression(progression_level);
    clamp_tech_era(era, cap)
}

/// Authoritative state of a continental settlement sharing the planet's chaotic sky.
#[derive(Debug, Clone)]
pub struct ContinentalSettlement {
    pub settlement_id: String,
    pub continent_name: String,
    pub civ_number: u64,
    pub latitude_deg: f32,
    pub longitude_deg: f32,
    pub awake_population: u64,
    pub dehydrated_rolls: u64,
    pub vault_capacity: u64,
    pub water_reserves: f32,
    pub food_reserves: f32,
    pub dehydration_window_remaining_secs: Option<f32>,
    pub pending_dehydration_target: u64,
    pub vault_fire_risk: f32,
    pub surface_temp_kelvin: f32,
    pub alive: bool,
    pub tech_era: CivilizationTechEra,
    pub active_sage_persona: String,
    pub vault_depth_tier: u8,
    pub radio_unlocked: bool,
    pub offline_player_rolls: Vec<String>,
    habitable_recovery_secs: f64,
    tech_progress_years: f64,
    safe_rehydrate_secs: f64,
}

/// Local physical and epoch context passed to `ContinentalSettlement::step_local`.
#[derive(Debug, Clone, Copy)]
pub struct LocalStepContext<'a> {
    pub dt_real_secs: f64,
    pub dt_sim_years: f64,
    pub sample: &'a EnvironmentSample,
    pub local_era: EraClassification,
    pub local_catastrophe: CatastropheKind,
    pub epoch_id: u64,
    pub species_memory_baseline: f32,
    pub progression_level: GameProgressionLevel,
    pub discovered_monolith_count: u32,
}

impl ContinentalSettlement {
    /// Creates all three canonical continental settlements with distinct sequential
    /// atomic civilization numbers (`starting_civ_number`, `+1`, `+2`).
    pub fn initial_continents(
        starting_civ_number: u64,
        species_memory_baseline: f32,
        progression_level: GameProgressionLevel,
        discovered_monolith_count: u32,
    ) -> Vec<Self> {
        let bonus = species_memory_baseline.clamp(0.0, 1.0);
        let initial_era = initial_tech_era_for_heritage(
            bonus,
            discovered_monolith_count,
            progression_level,
        );
        let initial_sage = canonical_sage_persona(initial_era).to_string();
        let radio_unlocked = initial_era >= CivilizationTechEra::ModernGlobalNetwork;
        let initial_progress = tech_era_threshold_years(initial_era);

        CONTINENT_SPECS
            .iter()
            .enumerate()
            .map(|(idx, &(id, name, lat, lon, base_pop, base_cap))| {
                let vault_capacity = ((base_cap as f64) * (1.0 + 0.25 * bonus as f64)) as u64;
                Self {
                    settlement_id: id.to_string(),
                    continent_name: name.to_string(),
                    civ_number: starting_civ_number.saturating_add(idx as u64),
                    latitude_deg: lat,
                    longitude_deg: lon,
                    awake_population: base_pop,
                    dehydrated_rolls: 0,
                    vault_capacity,
                    water_reserves: 100.0,
                    food_reserves: 100.0,
                    dehydration_window_remaining_secs: None,
                    pending_dehydration_target: 0,
                    vault_fire_risk: 0.0,
                    surface_temp_kelvin: 288.15,
                    alive: true,
                    tech_era: initial_era,
                    active_sage_persona: initial_sage.clone(),
                    vault_depth_tier: DEFAULT_VAULT_DEPTH_TIER,
                    radio_unlocked,
                    offline_player_rolls: Vec::new(),
                    habitable_recovery_secs: 0.0,
                    tech_progress_years: initial_progress,
                    safe_rehydrate_secs: 0.0,
                }
            })
            .collect()
    }

    /// Re-ignites a wiped continent with a newly allocated parallel `Civ #N`.
    pub fn resettle_with_civ(
        &mut self,
        new_civ_number: u64,
        species_memory_baseline: f32,
        progression_level: GameProgressionLevel,
        discovered_monolith_count: u32,
    ) {
        let bonus = species_memory_baseline.clamp(0.0, 1.0);
        let base_pop = CONTINENT_SPECS
            .iter()
            .find(|spec| spec.0 == self.settlement_id)
            .map(|spec| spec.4)
            .unwrap_or(10_000);
        let base_cap = CONTINENT_SPECS
            .iter()
            .find(|spec| spec.0 == self.settlement_id)
            .map(|spec| spec.5)
            .unwrap_or(20_000);

        let initial_era = initial_tech_era_for_heritage(
            bonus,
            discovered_monolith_count,
            progression_level,
        );

        self.civ_number = new_civ_number;
        self.awake_population = base_pop;
        self.dehydrated_rolls = 0;
        self.vault_capacity = ((base_cap as f64) * (1.0 + 0.25 * bonus as f64)) as u64;
        self.water_reserves = 90.0 + 10.0 * bonus;
        self.food_reserves = 90.0 + 10.0 * bonus;
        self.dehydration_window_remaining_secs = None;
        self.pending_dehydration_target = 0;
        self.vault_fire_risk = 0.0;
        self.alive = true;
        self.vault_depth_tier = DEFAULT_VAULT_DEPTH_TIER;
        self.habitable_recovery_secs = 0.0;
        self.safe_rehydrate_secs = 0.0;
        self.set_tech_era(initial_era);
    }

    /// Explicitly updates this settlement's technology era, syncing its sage persona,
    /// inter-continental radio unlock flag, and organic research baseline.
    pub fn set_tech_era(&mut self, era: CivilizationTechEra) {
        self.tech_era = era;
        self.active_sage_persona = canonical_sage_persona(era).to_string();
        self.radio_unlocked = era >= CivilizationTechEra::ModernGlobalNetwork;
        let floor = tech_era_threshold_years(era);
        if self.tech_progress_years < floor {
            self.tech_progress_years = floor;
        }
    }

    /// Advances this settlement's technology era by one canonical step up to `cap`.
    pub fn advance_tech_era_one_step(&mut self, cap: CivilizationTechEra) -> CivilizationTechEra {
        let candidate = next_tech_era(self.tech_era);
        let target = clamp_tech_era(candidate, cap);
        if target > self.tech_era {
            self.set_tech_era(target);
        }
        self.tech_era
    }

    /// Deepens and reinforces this settlement's subterranean dry vaults (`vault_depth_tier` `1..=9`),
    /// boosting capacity by `+5,000` and mitigating spontaneous combustion risk.
    pub fn upgrade_vault(
        &mut self,
        epoch_id: u64,
        sim_time_years: f64,
    ) -> Result<(String, EpochEventNotice), EpochEngineError> {
        if !self.alive {
            return Err(EpochEngineError::SettlementWiped {
                settlement_id: self.settlement_id.clone(),
            });
        }
        if self.awake_population == 0 {
            return Err(EpochEngineError::NoAwakePopulation {
                settlement_id: self.settlement_id.clone(),
            });
        }
        if self.vault_depth_tier >= MAX_VAULT_DEPTH_TIER {
            return Err(EpochEngineError::InvalidCommandParameter(format!(
                "settlement '{}' vault_depth_tier is already at maximum tier {}",
                self.settlement_id, MAX_VAULT_DEPTH_TIER
            )));
        }

        self.vault_depth_tier = self.vault_depth_tier.saturating_add(1).min(MAX_VAULT_DEPTH_TIER);
        self.vault_capacity = self.vault_capacity.saturating_add(VAULT_UPGRADE_CAPACITY_BONUS);
        self.vault_fire_risk = (self.vault_fire_risk - 0.25).max(0.0);

        let civ_label = format_civ_label(self.civ_number);
        let msg = format!(
            "{} ({}) deepened subterranean dry vaults to tier {}/{} (capacity {}, fire risk {:.2}).",
            self.settlement_id,
            civ_label,
            self.vault_depth_tier,
            MAX_VAULT_DEPTH_TIER,
            self.vault_capacity,
            self.vault_fire_risk
        );
        let notice = EpochEventNotice {
            epoch_id,
            civ_number: self.civ_number,
            event_code: "VAULT_UPGRADED".to_string(),
            headline: format!(
                "{civ_label} Reinforced Subterranean Vaults to Tier {}",
                self.vault_depth_tier
            ),
            detail: msg.clone(),
            sim_time_years,
        };
        Ok((msg, notice))
    }

    pub fn total_population(&self) -> u64 {
        self.awake_population.saturating_add(self.dehydrated_rolls)
    }

    /// Returns true if >=50% of this settlement's surviving population is already dehydrated.
    pub fn is_already_substantially_dehydrated(&self) -> bool {
        let total = self.total_population();
        if !self.alive || total == 0 {
            return false;
        }
        (self.dehydrated_rolls as f64) / (total as f64) >= 0.50
    }

    /// Returns true if >90% of this settlement's surviving population is stored in Dry Vaults.
    pub fn is_majority_dehydrated_for_hourglass(&self) -> bool {
        let total = self.total_population();
        if !self.alive || total == 0 {
            return false;
        }
        (self.dehydrated_rolls as f64) / (total as f64) > 0.90
    }

    /// Triggers immediate precautionary emergency dehydration (`0.82`) if the settlement is awake
    /// and not already dehydrating or substantially dehydrated.
    pub fn trigger_precautionary_dehydration(
        &mut self,
        epoch_id: u64,
        sim_time_years: f64,
    ) -> Option<EpochEventNotice> {
        if !self.alive
            || self.awake_population == 0
            || self.dehydration_window_remaining_secs.is_some()
            || self.is_already_substantially_dehydrated()
            || self.dehydrated_rolls >= self.vault_capacity
        {
            return None;
        }
        self.start_dehydration(AUTONOMOUS_DEHYDRATE_RATIO, epoch_id, sim_time_years)
            .ok()
            .map(|(_, notice)| notice)
    }

    pub fn to_snapshot(&self) -> SettlementStateSnapshot {
        SettlementStateSnapshot {
            settlement_id: self.settlement_id.clone(),
            continent_name: self.continent_name.clone(),
            civ_number: self.civ_number,
            civ_label: format_civ_label(self.civ_number),
            latitude_deg: self.latitude_deg,
            longitude_deg: self.longitude_deg,
            awake_population: self.awake_population,
            dehydrated_rolls: self.dehydrated_rolls,
            vault_capacity: self.vault_capacity,
            water_reserves: self.water_reserves,
            food_reserves: self.food_reserves,
            dehydration_window_remaining_secs: self.dehydration_window_remaining_secs,
            vault_fire_risk: self.vault_fire_risk,
            surface_temp_kelvin: self.surface_temp_kelvin,
            alive: self.alive,
            tech_era: self.tech_era,
            active_sage_persona: self.active_sage_persona.clone(),
            vault_depth_tier: self.vault_depth_tier,
            radio_unlocked: self.radio_unlocked,
        }
    }

    /// Initiates the canonical 10-minute (600s) physiological dehydration decree.
    pub fn start_dehydration(
        &mut self,
        population_ratio: f32,
        epoch_id: u64,
        sim_time_years: f64,
    ) -> Result<(String, EpochEventNotice), EpochEngineError> {
        if !self.alive {
            return Err(EpochEngineError::SettlementWiped {
                settlement_id: self.settlement_id.clone(),
            });
        }
        if !population_ratio.is_finite() || population_ratio <= 0.0 || population_ratio > 1.0 {
            return Err(EpochEngineError::InvalidDehydrationRatio {
                ratio: population_ratio,
            });
        }
        if self.awake_population == 0 {
            return Err(EpochEngineError::NoAwakePopulation {
                settlement_id: self.settlement_id.clone(),
            });
        }

        let remaining_capacity = self.vault_capacity.saturating_sub(self.dehydrated_rolls);
        if remaining_capacity == 0 {
            return Err(EpochEngineError::VaultCapacityExceeded {
                settlement_id: self.settlement_id.clone(),
                capacity: self.vault_capacity,
            });
        }

        let desired = ((self.awake_population as f64) * (population_ratio as f64)).ceil() as u64;
        let target = desired.min(self.awake_population).min(remaining_capacity).max(1);

        self.pending_dehydration_target = target;
        self.dehydration_window_remaining_secs = Some(DEHYDRATION_WINDOW_SECS);
        self.safe_rehydrate_secs = 0.0;

        let civ_label = format_civ_label(self.civ_number);
        let msg = format!(
            "{} ({}) initiated 10-minute dehydration decree for {} citizens into Dry Vaults.",
            self.settlement_id, civ_label, target
        );
        let notice = EpochEventNotice {
            epoch_id,
            civ_number: self.civ_number,
            event_code: "DEHYDRATION_STARTED".to_string(),
            headline: format!("{civ_label} Dehydration Decree Issued"),
            detail: msg.clone(),
            sim_time_years,
        };
        Ok((msg, notice))
    }

    /// Executes lake rehydration after verifying liquid-water temperature bounds and water supply.
    pub fn execute_rehydration(
        &mut self,
        vault_batch_id: Option<&str>,
        epoch_id: u64,
        sim_time_years: f64,
    ) -> Result<(String, EpochEventNotice), EpochEngineError> {
        if !self.alive {
            return Err(EpochEngineError::SettlementWiped {
                settlement_id: self.settlement_id.clone(),
            });
        }
        if self.dehydrated_rolls == 0 {
            return Err(EpochEngineError::NoDehydratedRollsAvailable {
                settlement_id: self.settlement_id.clone(),
            });
        }

        // Strict canonical lake temperature guardrails.
        if self.surface_temp_kelvin <= REHYDRATE_MIN_TEMP_KELVIN {
            return Err(EpochEngineError::LakeFrozenForRehydration {
                settlement_id: self.settlement_id.clone(),
                temp_kelvin: self.surface_temp_kelvin,
            });
        }
        if self.surface_temp_kelvin >= REHYDRATE_MAX_TEMP_KELVIN {
            return Err(EpochEngineError::LakeBoilingForRehydration {
                settlement_id: self.settlement_id.clone(),
                temp_kelvin: self.surface_temp_kelvin,
            });
        }
        if self.water_reserves < REHYDRATE_MIN_WATER_RESERVES {
            return Err(EpochEngineError::InsufficientWaterReserves {
                settlement_id: self.settlement_id.clone(),
                available: self.water_reserves,
            });
        }

        let to_rehydrate = parse_rehydration_batch_count(vault_batch_id, self.dehydrated_rolls);
        let ratio = (to_rehydrate as f32) / (self.dehydrated_rolls as f32).max(1.0);
        let water_cost = (REHYDRATE_MIN_WATER_RESERVES * ratio)
            .max(1.0)
            .min(self.water_reserves);

        self.dehydrated_rolls = self.dehydrated_rolls.saturating_sub(to_rehydrate);
        self.awake_population = self.awake_population.saturating_add(to_rehydrate);
        self.water_reserves = (self.water_reserves - water_cost).max(0.0);
        self.vault_fire_risk = (self.vault_fire_risk * (1.0 - 0.5 * ratio)).max(0.0);
        self.safe_rehydrate_secs = 0.0;

        let civ_label = format_civ_label(self.civ_number);
        let batch_desc = vault_batch_id.unwrap_or("ALL_VAULTS");
        let msg = format!(
            "{} ({}) soaked {} fibrous rolls ({}) in open lake at {:.1} K.",
            self.settlement_id, civ_label, to_rehydrate, batch_desc, self.surface_temp_kelvin
        );
        let notice = EpochEventNotice {
            epoch_id,
            civ_number: self.civ_number,
            event_code: "LAKE_REHYDRATION".to_string(),
            headline: format!("{civ_label} Lake Rehydration Completed"),
            detail: msg.clone(),
            sim_time_years,
        };
        Ok((msg, notice))
    }

    /// Immediately folds a disconnecting player's avatar into the settlement's dry vault.
    pub fn dehydrate_offline_player(&mut self, player_handle: &str) -> u64 {
        if self.alive && self.awake_population > 0 && self.dehydrated_rolls < self.vault_capacity {
            self.awake_population -= 1;
            self.dehydrated_rolls += 1;
        }
        if !player_handle.is_empty() && !self.offline_player_rolls.iter().any(|h| h == player_handle)
        {
            self.offline_player_rolls.push(player_handle.to_string());
        }
        self.civ_number
    }

    /// Advances this continental settlement under its local thermodynamic and gravitational sample.
    ///
    /// Returns `true` if a wiped settlement has completed habitable recovery and is ready to
    /// receive a newly allocated parallel `Civ #N`.
    pub fn step_local(
        &mut self,
        ctx: LocalStepContext<'_>,
        events: &mut Vec<EpochEventNotice>,
    ) -> bool {
        let LocalStepContext {
            dt_real_secs,
            dt_sim_years,
            sample,
            local_era,
            local_catastrophe,
            epoch_id,
            species_memory_baseline,
            progression_level,
            discovered_monolith_count,
        } = ctx;
        self.surface_temp_kelvin = sample.surface_temp_kelvin;

        if !self.alive {
            if local_era == EraClassification::StableEra
                && local_catastrophe == CatastropheKind::None
                && sample.surface_temp_kelvin >= 268.0
                && sample.surface_temp_kelvin <= 325.0
            {
                self.habitable_recovery_secs += dt_real_secs;
                return self.habitable_recovery_secs >= PARALLEL_RESETTLE_RECOVERY_SECS;
            } else {
                self.habitable_recovery_secs = 0.0;
                return false;
            }
        }

        let dt_f32 = dt_real_secs as f32;
        let memory_bonus = species_memory_baseline.clamp(0.0, 1.0);

        // 0. Organic technology era advancement over awake survival years, accelerated by
        //    inherited species memory baseline and excavated deep-crust monoliths.
        if self.awake_population > 0 && dt_sim_years > 0.0 {
            let research_accel =
                1.0 + 3.0 * (memory_bonus as f64) + 0.5 * (discovered_monolith_count as f64);
            self.tech_progress_years += dt_sim_years * research_accel;

            let era_cap = tech_era_cap_for_progression(progression_level);
            while self.tech_era < era_cap {
                let candidate = next_tech_era(self.tech_era);
                if candidate == self.tech_era {
                    break;
                }
                if self.tech_progress_years >= tech_era_threshold_years(candidate) {
                    self.set_tech_era(candidate);
                } else {
                    break;
                }
            }
        }

        // 0.5. Autonomous Watchman Council Instinct:
        //      Prevents 24/7 unattended universes from trivially freezing every few minutes once
        //      species memory (>= 0.02) or Warring StatesBronze-tier governance is active, while
        //      extreme catastrophes (TriSolarZenith, TriSolarSyzygy, GreatRip, shallow DualSunZenith)
        //      still overwhelm vaults unless deepened.
        let autonomous_capable = memory_bonus >= AUTONOMOUS_MEMORY_BASELINE_MIN
            || self.tech_era >= CivilizationTechEra::WarringStatesBronze;
        if autonomous_capable {
            if self.awake_population > 0
                && self.dehydration_window_remaining_secs.is_none()
                && !self.is_already_substantially_dehydrated()
                && (sample.surface_temp_kelvin < AUTONOMOUS_DEHYDRATE_COLD_KELVIN
                    || sample.surface_temp_kelvin > AUTONOMOUS_DEHYDRATE_HEAT_KELVIN)
            {
                if let Some(notice) =
                    self.trigger_precautionary_dehydration(epoch_id, sample.sim_time_years)
                {
                    events.push(notice);
                }
            } else if self.dehydrated_rolls > 0
                && self.dehydration_window_remaining_secs.is_none()
                && local_catastrophe == CatastropheKind::None
                && sample.surface_temp_kelvin >= AUTONOMOUS_REHYDRATE_MIN_KELVIN
                && sample.surface_temp_kelvin <= AUTONOMOUS_REHYDRATE_MAX_KELVIN
                && self.water_reserves >= REHYDRATE_MIN_WATER_RESERVES
            {
                self.safe_rehydrate_secs += dt_real_secs;
                if self.safe_rehydrate_secs >= AUTONOMOUS_REHYDRATE_STABLE_SECS {
                    if let Ok((_, notice)) =
                        self.execute_rehydration(None, epoch_id, sample.sim_time_years)
                    {
                        events.push(notice);
                    }
                }
            } else {
                self.safe_rehydrate_secs = 0.0;
            }
        }

        // 1. Progress 10-minute (600s) physiological dehydration window.
        if let Some(remaining) = self.dehydration_window_remaining_secs {
            let next = remaining - dt_f32;
            if next <= 0.0 {
                let cap_left = self.vault_capacity.saturating_sub(self.dehydrated_rolls);
                let folded = self
                    .pending_dehydration_target
                    .min(self.awake_population)
                    .min(cap_left);
                self.awake_population = self.awake_population.saturating_sub(folded);
                self.dehydrated_rolls = self.dehydrated_rolls.saturating_add(folded);
                self.dehydration_window_remaining_secs = None;
                self.pending_dehydration_target = 0;

                if folded > 0 {
                    let civ_label = format_civ_label(self.civ_number);
                    events.push(EpochEventNotice {
                        epoch_id,
                        civ_number: self.civ_number,
                        event_code: "DEHYDRATION_COMPLETE".to_string(),
                        headline: format!("{civ_label} Dry Vaults Sealed"),
                        detail: format!(
                            "{} folded {} fibrous leather rolls into subterranean stone vaults ({} watchmen remain awake).",
                            self.settlement_id, folded, self.awake_population
                        ),
                        sim_time_years: sample.sim_time_years,
                    });
                }
            } else {
                self.dehydration_window_remaining_secs = Some(next);
            }
        }

        // 2. Awake Watchman Ration Dilemma: food/water drain vs Stable Era replenishment.
        let awake_scale = (self.awake_population as f32 / 10_000.0).max(0.0);
        let efficiency = 1.0 - 0.25 * memory_bonus;
        match local_era {
            EraClassification::StableEra => {
                if self.awake_population > 0 {
                    let regen = (0.04 * dt_f32 * (0.4 + awake_scale)).min(25.0);
                    self.food_reserves = (self.food_reserves + regen).min(100.0);
                    self.water_reserves = (self.water_reserves + regen).min(100.0);
                }
            }
            EraClassification::ChaoticEra => {
                if self.awake_population > 0 {
                    let heat_water_factor = if sample.surface_temp_kelvin > 325.0 {
                        1.0 + ((sample.surface_temp_kelvin - 325.0) / 80.0).min(3.0)
                    } else {
                        1.0
                    };
                    let food_drain = 0.015 * dt_f32 * awake_scale * efficiency;
                    let water_drain =
                        0.020 * dt_f32 * awake_scale * efficiency * heat_water_factor;
                    self.food_reserves = (self.food_reserves - food_drain).max(0.0);
                    self.water_reserves = (self.water_reserves - water_drain).max(0.0);

                    if self.food_reserves <= 0.0 || self.water_reserves <= 0.0 {
                        let starve_loss = ((self.awake_population as f64)
                            * (0.004 * dt_real_secs).min(0.25))
                        .ceil() as u64;
                        self.awake_population = self.awake_population.saturating_sub(starve_loss);
                    }
                }
            }
        }

        // 3. Vault Fire Risk: too few awake watchmen under elevated heat risks blue-green
        //    organic spontaneous combustion inside the Dry Vaults.
        if self.dehydrated_rolls > 0 {
            let watchman_ratio =
                (self.awake_population as f32) / (self.dehydrated_rolls as f32).max(1.0);
            if watchman_ratio < SAFE_WATCHMAN_RATIO && sample.surface_temp_kelvin > 315.0 {
                let deficit = (SAFE_WATCHMAN_RATIO - watchman_ratio) / SAFE_WATCHMAN_RATIO;
                let heat_excess = ((sample.surface_temp_kelvin - 315.0) / 100.0).max(0.1);
                let depth_mitigation =
                    (1.0 - 0.07 * (self.vault_depth_tier.saturating_sub(DEFAULT_VAULT_DEPTH_TIER) as f32))
                        .clamp(0.45, 1.0);
                let risk_delta = 0.0018 * dt_f32 * deficit * heat_excess * depth_mitigation;
                self.vault_fire_risk = (self.vault_fire_risk + risk_delta).min(1.0);

                if self.vault_fire_risk >= 1.0 {
                    let burned = ((self.dehydrated_rolls as f64) * 0.25).ceil() as u64;
                    self.dehydrated_rolls = self.dehydrated_rolls.saturating_sub(burned);
                    self.vault_fire_risk = 0.55;
                    let civ_label = format_civ_label(self.civ_number);
                    events.push(EpochEventNotice {
                        epoch_id,
                        civ_number: self.civ_number,
                        event_code: "VAULT_SPONTANEOUS_COMBUSTION".to_string(),
                        headline: format!("{civ_label} Dry Vault Spontaneous Combustion"),
                        detail: format!(
                            "Understaffed dry vaults in {} ignited in blue-green organic flames at {:.1} K, consuming {} dehydrated rolls.",
                            self.settlement_id, sample.surface_temp_kelvin, burned
                        ),
                        sim_time_years: sample.sim_time_years,
                    });
                }
            } else {
                let cool_rate = if watchman_ratio >= SAFE_WATCHMAN_RATIO {
                    0.006 * dt_f32
                } else {
                    0.0015 * dt_f32
                };
                self.vault_fire_risk = (self.vault_fire_risk - cool_rate).max(0.0);
            }
        } else {
            self.vault_fire_risk = 0.0;
        }

        // 4. Local thermodynamic and tidal lethality on awake surface citizens vs deep Dry Vaults.
        let depth_temp_bonus = (self.vault_depth_tier.saturating_sub(DEFAULT_VAULT_DEPTH_TIER)
            as f32)
            * 55.0
            - (DEFAULT_VAULT_DEPTH_TIER.saturating_sub(self.vault_depth_tier) as f32) * 120.0;
        let vault_max_temp = BASE_VAULT_MAX_TEMP_KELVIN + depth_temp_bonus + 60.0 * memory_bonus;

        if self.awake_population > 0 {
            let awake_mortality_rate = compute_awake_mortality_rate(sample, local_catastrophe);
            if awake_mortality_rate > 0.0 {
                let frac = (awake_mortality_rate * dt_real_secs).min(1.0);
                let lost = if frac >= 0.999 {
                    self.awake_population
                } else {
                    ((self.awake_population as f64) * frac).ceil() as u64
                };
                self.awake_population = self.awake_population.saturating_sub(lost);
            }
        }

        if self.dehydrated_rolls > 0 {
            let vault_mortality_rate = compute_vault_mortality_rate(
                sample,
                local_catastrophe,
                vault_max_temp,
                self.vault_depth_tier,
            );
            if vault_mortality_rate > 0.0 {
                let frac = (vault_mortality_rate * dt_real_secs).min(1.0);
                let lost = if frac >= 0.999 {
                    self.dehydrated_rolls
                } else {
                    ((self.dehydrated_rolls as f64) * frac).ceil() as u64
                };
                self.dehydrated_rolls = self.dehydrated_rolls.saturating_sub(lost);
            }
        }

        // 5. Settlement extinction adjudication.
        if self.awake_population == 0 && self.dehydrated_rolls == 0 {
            self.alive = false;
            self.dehydration_window_remaining_secs = None;
            self.pending_dehydration_target = 0;
            self.vault_fire_risk = 0.0;
            self.habitable_recovery_secs = 0.0;
            self.safe_rehydrate_secs = 0.0;

            let civ_label = format_civ_label(self.civ_number);
            events.push(EpochEventNotice {
                epoch_id,
                civ_number: self.civ_number,
                event_code: "SETTLEMENT_WIPED".to_string(),
                headline: format!("{civ_label} Extinguished in {}", self.continent_name),
                detail: format!(
                    "Settlement {} ({}) perished under {:?} at {:.1} K.",
                    self.settlement_id, civ_label, local_catastrophe, sample.surface_temp_kelvin
                ),
                sim_time_years: sample.sim_time_years,
            });
        }

        false
    }
}

fn parse_rehydration_batch_count(vault_batch_id: Option<&str>, available_rolls: u64) -> u64 {
    match vault_batch_id {
        None => available_rolls,
        Some(raw) => {
            let trimmed = raw.trim();
            if let Some(rest) = trimmed.strip_prefix("count:") {
                if let Ok(n) = rest.parse::<u64>() {
                    return n.clamp(1, available_rolls);
                }
            }
            if let Some(rest) = trimmed.strip_prefix("ratio:") {
                if let Ok(r) = rest.parse::<f64>() {
                    if r.is_finite() && r > 0.0 {
                        return (((available_rolls as f64) * r.min(1.0)).ceil() as u64)
                            .clamp(1, available_rolls);
                    }
                }
            }
            if trimmed.eq_ignore_ascii_case("half") {
                return (available_rolls / 2).max(1);
            }
            available_rolls
        }
    }
}

fn compute_awake_mortality_rate(sample: &EnvironmentSample, catastrophe: CatastropheKind) -> f64 {
    if catastrophe == CatastropheKind::GreatRip {
        return 1.0;
    }
    if catastrophe == CatastropheKind::TriSolarSyzygy && sample.effective_gravity_vec[2] > -2.5 {
        return 0.35;
    }
    if sample.surface_temp_kelvin >= 450.0 {
        return 0.50;
    }
    if sample.surface_temp_kelvin >= AWAKE_HEAT_LETHAL_KELVIN {
        let excess = (sample.surface_temp_kelvin - AWAKE_HEAT_LETHAL_KELVIN) as f64;
        return 0.02 + (excess / 200.0) * 0.20;
    }
    if sample.surface_temp_kelvin <= 63.15 {
        return 0.45;
    }
    if sample.surface_temp_kelvin <= 194.65 {
        return 0.12;
    }
    if sample.surface_temp_kelvin <= AWAKE_COLD_LETHAL_KELVIN {
        return 0.025;
    }
    0.0
}

fn compute_vault_mortality_rate(
    sample: &EnvironmentSample,
    catastrophe: CatastropheKind,
    vault_max_temp: f32,
    vault_depth_tier: u8,
) -> f64 {
    // Subterranean vaults survive Eternal Night down to absolute zero, but fail under
    // crustal destruction (Great Rip), extreme upward tidal shear, shallow-vault Dual-Sun
    // radiation, or magma-sea heat.
    if catastrophe == CatastropheKind::GreatRip {
        return 0.60;
    }
    if catastrophe == CatastropheKind::TriSolarSyzygy && sample.effective_gravity_vec[2] > 0.5 {
        return 0.35;
    }
    if catastrophe == CatastropheKind::DualSunZenith
        && vault_depth_tier <= DEFAULT_VAULT_DEPTH_TIER
        && sample.surface_temp_kelvin >= 620.0
    {
        let excess = (sample.surface_temp_kelvin - 620.0) as f64;
        return (0.08 + excess / 400.0).min(0.65);
    }
    if sample.surface_temp_kelvin >= vault_max_temp {
        let excess = (sample.surface_temp_kelvin - vault_max_temp) as f64;
        return (0.15 + excess / 300.0).min(1.0);
    }
    0.0
}
