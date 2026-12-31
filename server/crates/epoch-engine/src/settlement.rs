//! Multi-continent parallel settlements, 10-minute dehydration window,
//! awake watchman ration dilemma, lake rehydration gating, and hourglass time compression.

use protocol_wire::{
    format_civ_label, CatastropheKind, EpochEventNotice, EraClassification, SettlementStateSnapshot,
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

/// Base subterranean dry-vault thermal limit before structural incineration (K).
pub const BASE_VAULT_MAX_TEMP_KELVIN: f32 = 760.0;

/// Surface temperature above which awake populations suffer rapid thermal death (K).
pub const AWAKE_HEAT_LETHAL_KELVIN: f32 = 365.0;
/// Surface temperature below which awake populations suffer cryogenic freezing (K).
pub const AWAKE_COLD_LETHAL_KELVIN: f32 = 220.0;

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
    pub offline_player_rolls: Vec<String>,
    habitable_recovery_secs: f64,
}

/// Local physical and epoch context passed to `ContinentalSettlement::step_local`.
#[derive(Debug, Clone, Copy)]
pub struct LocalStepContext<'a> {
    pub dt_real_secs: f64,
    pub sample: &'a EnvironmentSample,
    pub local_era: EraClassification,
    pub local_catastrophe: CatastropheKind,
    pub epoch_id: u64,
    pub species_memory_baseline: f32,
}

impl ContinentalSettlement {
    /// Creates all three canonical continental settlements for a given civilization number.
    pub fn initial_continents(civ_number: u64, species_memory_baseline: f32) -> Vec<Self> {
        let bonus = species_memory_baseline.clamp(0.0, 1.0);
        CONTINENT_SPECS
            .iter()
            .map(|&(id, name, lat, lon, base_pop, base_cap)| {
                let vault_capacity = ((base_cap as f64) * (1.0 + 0.25 * bonus as f64)) as u64;
                Self {
                    settlement_id: id.to_string(),
                    continent_name: name.to_string(),
                    civ_number,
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
                    offline_player_rolls: Vec::new(),
                    habitable_recovery_secs: 0.0,
                }
            })
            .collect()
    }

    /// Re-ignites a wiped continent with a newly allocated parallel `Civ #N`.
    pub fn resettle_with_civ(&mut self, new_civ_number: u64, species_memory_baseline: f32) {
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
        self.habitable_recovery_secs = 0.0;
    }

    pub fn total_population(&self) -> u64 {
        self.awake_population.saturating_add(self.dehydrated_rolls)
    }

    /// Returns true if >90% of this settlement's surviving population is stored in Dry Vaults.
    pub fn is_majority_dehydrated_for_hourglass(&self) -> bool {
        let total = self.total_population();
        if !self.alive || total == 0 {
            return false;
        }
        (self.dehydrated_rolls as f64) / (total as f64) > 0.90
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
        let water_cost = (REHYDRATE_MIN_WATER_RESERVES * ratio).max(1.0).min(self.water_reserves);

        self.dehydrated_rolls = self.dehydrated_rolls.saturating_sub(to_rehydrate);
        self.awake_population = self.awake_population.saturating_add(to_rehydrate);
        self.water_reserves = (self.water_reserves - water_cost).max(0.0);
        self.vault_fire_risk = (self.vault_fire_risk * (1.0 - 0.5 * ratio)).max(0.0);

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
            sample,
            local_era,
            local_catastrophe,
            epoch_id,
            species_memory_baseline,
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
                let risk_delta = 0.0018 * dt_f32 * deficit * heat_excess;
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
        let vault_max_temp = BASE_VAULT_MAX_TEMP_KELVIN + 60.0 * memory_bonus;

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
            let vault_mortality_rate =
                compute_vault_mortality_rate(sample, local_catastrophe, vault_max_temp);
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
) -> f64 {
    // Subterranean vaults survive Eternal Night down to absolute zero, but fail under
    // crustal destruction (Great Rip), extreme upward tidal shear, or magma-sea heat.
    if catastrophe == CatastropheKind::GreatRip {
        return 0.60;
    }
    if catastrophe == CatastropheKind::TriSolarSyzygy && sample.effective_gravity_vec[2] > 0.5 {
        return 0.35;
    }
    if sample.surface_temp_kelvin >= vault_max_temp {
        let excess = (sample.surface_temp_kelvin - vault_max_temp) as f64;
        return (0.15 + excess / 300.0).min(1.0);
    }
    0.0
}
