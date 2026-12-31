//! Canonical era adjudication, six extinction catastrophes, and three-stage
//! atmospheric condensation snow evolution for Civilization No. 192 (`civ-192`).

use protocol_wire::{AtmosphericSnowPhase, CatastropheKind, EraClassification};
use serde::{Deserialize, Serialize};

/// Freezing point of water vapor under standard surface pressure (0 C).
pub const WATER_FREEZING_KELVIN: f32 = 273.15;
/// Deposition threshold of heavy dark carbon-dioxide dry-ice snow (-78.5 C).
pub const DRY_ICE_FREEZING_KELVIN: f32 = 194.65;
/// Solidification threshold of pale-blue translucent oxygen/nitrogen snow (-210 C).
pub const SOLID_O2_N2_FREEZING_KELVIN: f32 = 63.15;
/// Temperature hysteresis band (K) preventing snow-phase boundary chattering during warming.
pub const SNOW_PHASE_HYSTERESIS_KELVIN: f32 = 2.5;

/// Moderate surface temperature window eligible for a Stable Era.
pub const STABLE_TEMP_MIN_KELVIN: f32 = 265.0;
pub const STABLE_TEMP_MAX_KELVIN: f32 = 330.0;
/// Maximum radiative flux compatible with a Stable Era (W/m^2).
pub const STABLE_MAX_FLUX_WM2: f32 = 3200.0;

/// Single-sun perihelion thresholds triggering Giant Sun Inferno (Civ #141).
pub const GIANT_SUN_INFERNO_TEMP_KELVIN: f32 = 380.0;
pub const GIANT_SUN_INFERNO_FLUX_WM2: f32 = 4500.0;

/// Colinearity cosine threshold for Tri-Solar Syzygy (Civ #184).
pub const SYZYGY_COLINEARITY_COS: f64 = 0.985;
/// Roche limit ratio threshold triggering the Great Rip and Giant Moon formation (Civ #191).
pub const GREAT_RIP_ROCHE_THRESHOLD: f64 = 1.0;

/// Elapsed cold duration thresholds (in simulated days) for Eternal Night snow progression.
pub const DRY_ICE_COLD_DURATION_DAYS: f64 = 10.0;
pub const SOLID_O2_N2_COLD_DURATION_DAYS: f64 = 20.0;

const DAYS_PER_SIM_YEAR: f64 = 365.25;
const SECS_PER_DAY: f64 = 86_400.0;

/// Per-site physical environment sample projected from the 512-bit chaos core.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentSample {
    pub sim_time_years: f64,
    pub surface_temp_kelvin: f32,
    pub surface_radiative_flux_wm2: f32,
    pub effective_gravity_vec: [f32; 3],
    pub near_sun_count: u8,
    pub flying_star_count: u8,
    pub eclipsed_count: u8,
    pub max_colinearity_cos: f64,
    pub roche_ratio_max: f64,
    pub stationary_omen: bool,
    pub local_lyapunov_estimate: f64,
}

/// Instantaneous adjudication result for a single continental observation site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiteAdjudication {
    pub era: EraClassification,
    pub catastrophe: CatastropheKind,
    pub snow_phase: AtmosphericSnowPhase,
}

/// Tracks continuous sub-zero cold exposure during an Eternal Night across ticks.
#[derive(Debug, Clone)]
pub struct AtmosphericSnowTracker {
    eternal_night_cold_days: f64,
    last_phase: AtmosphericSnowPhase,
}

impl Default for AtmosphericSnowTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl AtmosphericSnowTracker {
    pub fn new() -> Self {
        Self {
            eternal_night_cold_days: 0.0,
            last_phase: AtmosphericSnowPhase::None,
        }
    }

    pub fn reset(&mut self) {
        self.eternal_night_cold_days = 0.0;
        self.last_phase = AtmosphericSnowPhase::None;
    }

    pub fn cold_duration_days(&self) -> f64 {
        self.eternal_night_cold_days
    }

    pub fn last_phase(&self) -> AtmosphericSnowPhase {
        self.last_phase
    }

    /// Updates elapsed sub-zero cold exposure and computes the active three-stage snow phase
    /// with upward-warming hysteresis to prevent threshold chattering.
    pub fn update(
        &mut self,
        min_surface_temp_kelvin: f32,
        min_flux_wm2: f32,
        is_eternal_night: bool,
        dt_sim_years: f64,
        dt_real_secs: f64,
    ) -> (AtmosphericSnowPhase, bool) {
        if min_surface_temp_kelvin < WATER_FREEZING_KELVIN && is_eternal_night {
            let delta_days = if dt_sim_years > 0.0 {
                dt_sim_years * DAYS_PER_SIM_YEAR
            } else {
                dt_real_secs.max(0.0) / SECS_PER_DAY
            };
            self.eternal_night_cold_days += delta_days;
        } else if min_surface_temp_kelvin >= WATER_FREEZING_KELVIN + SNOW_PHASE_HYSTERESIS_KELVIN {
            self.eternal_night_cold_days = 0.0;
        }

        let raw_phase = classify_snow_phase(
            min_surface_temp_kelvin,
            min_flux_wm2,
            is_eternal_night,
            self.eternal_night_cold_days,
        );

        // Apply warming hysteresis so minor fluctuations around phase boundaries
        // (273.15 K, 194.65 K, 63.15 K) do not flap between phases.
        let phase = if snow_phase_severity(raw_phase) < snow_phase_severity(self.last_phase) {
            match self.last_phase {
                AtmosphericSnowPhase::WaterSnow
                    if min_surface_temp_kelvin
                        < WATER_FREEZING_KELVIN + SNOW_PHASE_HYSTERESIS_KELVIN =>
                {
                    AtmosphericSnowPhase::WaterSnow
                }
                AtmosphericSnowPhase::DryIceSnow
                    if min_surface_temp_kelvin
                        < DRY_ICE_FREEZING_KELVIN + SNOW_PHASE_HYSTERESIS_KELVIN =>
                {
                    AtmosphericSnowPhase::DryIceSnow
                }
                AtmosphericSnowPhase::SolidOxygenNitrogenSnow
                    if min_surface_temp_kelvin
                        < SOLID_O2_N2_FREEZING_KELVIN + SNOW_PHASE_HYSTERESIS_KELVIN =>
                {
                    AtmosphericSnowPhase::SolidOxygenNitrogenSnow
                }
                _ => raw_phase,
            }
        } else {
            raw_phase
        };

        let transitioned = phase != self.last_phase;
        self.last_phase = phase;
        (phase, transitioned)
    }
}

/// Classifies the three-stage atmospheric freezing snow phase from temperature and cold duration.
pub fn classify_snow_phase(
    surface_temp_kelvin: f32,
    surface_flux_wm2: f32,
    is_eternal_night: bool,
    cold_duration_days: f64,
) -> AtmosphericSnowPhase {
    if surface_temp_kelvin >= WATER_FREEZING_KELVIN {
        return AtmosphericSnowPhase::None;
    }

    if surface_temp_kelvin < SOLID_O2_N2_FREEZING_KELVIN {
        return AtmosphericSnowPhase::SolidOxygenNitrogenSnow;
    }

    if is_eternal_night
        && cold_duration_days >= SOLID_O2_N2_COLD_DURATION_DAYS
        && surface_temp_kelvin <= 90.2
        && surface_flux_wm2 <= 25.0
    {
        return AtmosphericSnowPhase::SolidOxygenNitrogenSnow;
    }

    if surface_temp_kelvin < DRY_ICE_FREEZING_KELVIN {
        return AtmosphericSnowPhase::DryIceSnow;
    }

    if is_eternal_night
        && cold_duration_days >= DRY_ICE_COLD_DURATION_DAYS
        && surface_temp_kelvin <= 216.55
        && surface_flux_wm2 <= 50.0
    {
        return AtmosphericSnowPhase::DryIceSnow;
    }

    AtmosphericSnowPhase::WaterSnow
}

/// Adjudicates era classification, canonical catastrophe, and local snow phase for a site.
pub fn adjudicate_site(sample: &EnvironmentSample, cold_duration_days: f64) -> SiteAdjudication {
    let catastrophe = classify_catastrophe(sample);

    let era = if catastrophe == CatastropheKind::None
        && sample.near_sun_count == 1
        && sample.flying_star_count == 2
        && sample.eclipsed_count == 0
        && !sample.stationary_omen
        && sample.roche_ratio_max < 0.35
        && sample.surface_temp_kelvin >= STABLE_TEMP_MIN_KELVIN
        && sample.surface_temp_kelvin <= STABLE_TEMP_MAX_KELVIN
        && sample.surface_radiative_flux_wm2 <= STABLE_MAX_FLUX_WM2
    {
        EraClassification::StableEra
    } else {
        EraClassification::ChaoticEra
    };

    let snow_phase = classify_snow_phase(
        sample.surface_temp_kelvin,
        sample.surface_radiative_flux_wm2,
        catastrophe == CatastropheKind::EternalNight,
        cold_duration_days,
    );

    SiteAdjudication {
        era,
        catastrophe,
        snow_phase,
    }
}

/// Classifies the active canonical catastrophe in strict physical severity priority order.
pub fn classify_catastrophe(sample: &EnvironmentSample) -> CatastropheKind {
    // 1. Civ #191 Great Rip: planetary Roche limit breached -> tears 1/4 rock into the Giant Moon.
    if sample.roche_ratio_max >= GREAT_RIP_ROCHE_THRESHOLD {
        return CatastropheKind::GreatRip;
    }

    // 2. Civ #184 Tri-Solar Syzygy: all three suns align colinearly, lifting surface objects.
    let g = sample.effective_gravity_vec;
    let g_mag = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    let tidal_uplift = g[2] > -4.5 || g_mag < 6.0 || sample.roche_ratio_max >= 0.50;
    if sample.max_colinearity_cos >= SYZYGY_COLINEARITY_COS
        && (tidal_uplift || sample.eclipsed_count >= 1 || sample.max_colinearity_cos >= 0.995)
    {
        return CatastropheKind::TriSolarSyzygy;
    }

    // 3. Civ #183 Tri-Solar Zenith: zero flying stars, all three suns close in solar-corona state.
    if sample.near_sun_count >= 3
        || (sample.flying_star_count == 0
            && sample.near_sun_count.saturating_add(sample.eclipsed_count) >= 3)
    {
        return CatastropheKind::TriSolarZenith;
    }

    // 4. Civ #192 Dual-Sun Zenith: two suns simultaneously hover in close solar-corona orbit.
    if sample.near_sun_count == 2 {
        return CatastropheKind::DualSunZenith;
    }

    // 5. Civ #141 Giant Sun Inferno: single sun at extreme perihelion scorching the surface.
    if sample.near_sun_count == 1
        && (sample.surface_temp_kelvin >= GIANT_SUN_INFERNO_TEMP_KELVIN
            || sample.surface_radiative_flux_wm2 >= GIANT_SUN_INFERNO_FLUX_WM2)
    {
        return CatastropheKind::GiantSunInferno;
    }

    // 6. Civ #137 Eternal Night: three flying stars receding into deep space with sub-zero freeze.
    if sample.near_sun_count == 0
        && (sample.flying_star_count >= 3
            || sample.surface_temp_kelvin < WATER_FREEZING_KELVIN
            || sample.surface_radiative_flux_wm2 < 60.0)
    {
        return CatastropheKind::EternalNight;
    }

    CatastropheKind::None
}

/// Severity ranking used when aggregating catastrophes across continental sites.
pub const fn catastrophe_severity(kind: CatastropheKind) -> u8 {
    match kind {
        CatastropheKind::None => 0,
        CatastropheKind::EternalNight => 1,
        CatastropheKind::GiantSunInferno => 2,
        CatastropheKind::DualSunZenith => 3,
        CatastropheKind::TriSolarZenith => 4,
        CatastropheKind::TriSolarSyzygy => 5,
        CatastropheKind::GreatRip => 6,
    }
}

/// Severity ranking used when aggregating atmospheric snow phases across sites.
pub const fn snow_phase_severity(phase: AtmosphericSnowPhase) -> u8 {
    match phase {
        AtmosphericSnowPhase::None => 0,
        AtmosphericSnowPhase::WaterSnow => 1,
        AtmosphericSnowPhase::DryIceSnow => 2,
        AtmosphericSnowPhase::SolidOxygenNitrogenSnow => 3,
    }
}

/// Returns the canonical severity-dominant catastrophe between two candidates.
pub const fn max_catastrophe(a: CatastropheKind, b: CatastropheKind) -> CatastropheKind {
    if catastrophe_severity(b) > catastrophe_severity(a) {
        b
    } else {
        a
    }
}

/// Returns the deeper freezing snow phase between two candidates.
pub const fn max_snow_phase(
    a: AtmosphericSnowPhase,
    b: AtmosphericSnowPhase,
) -> AtmosphericSnowPhase {
    if snow_phase_severity(b) > snow_phase_severity(a) {
        b
    } else {
        a
    }
}
