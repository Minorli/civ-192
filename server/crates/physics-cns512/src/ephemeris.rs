//! Fog-of-Astrophysics Finite-Bit Surface Ephemeris Calendar Predictor.
//!
//! Reproduces the canonical asymmetric architecture (`docs/CHAOS_ENGINE_AND_PARALLEL_CIVS.md`
//! Section 1.2): the authoritative cosmos evolves in 512-bit arbitrary precision, whereas
//! ground civilizations reconstruct an approximate N-body ephemeris strictly from noisy
//! topocentric optical observations (`azimuth_rad`, `elevation_rad`, `angular_diameter_rad`,
//! `apparent_magnitude`, `transverse_angular_vel`) and integrate forward with finite-bit
//! fixed-point arithmetic (`8`, `16`, `32`, or `64` bits).
//!
//! Any star occluded behind a foreground solar disc (or within `1.5 * foreground_angular_diameter`)
//! triggers `eclipse_blind_spot_risk = true` and is omitted completely from the civilization's
//! gravitational and radiative forecast model, naturally reproducing Civ #184's calendar failure.

use crate::integrator::{
    AU_METERS_F64, PLANET_SIDEREAL_DAY_SECS_F64, SOLAR_RADIUS_METERS_F64, YEAR_SECONDS_F64,
};
use crate::projection::{
    global_equilibrium_temp_kelvin, DEEP_SPACE_BG_TEMP_K, EFFECTIVE_IR_EMISSIVITY,
    PLANETARY_HEAT_CAPACITY_J_M2_K, SOLAR_CONSTANT_1AU_WM2, STEFAN_BOLTZMANN,
};
use protocol_wire::{
    CalendarForecastSnapshot, EraClassification, PolarizationState, SkyObservationSnapshot,
    StellarOpticalBody,
};

/// Canonical ephemeris forecast window in Trisolaran days.
pub const FORECAST_HORIZON_DAYS: f32 = 30.0;

/// Number of surface temperature samples recorded across `FORECAST_HORIZON_DAYS`.
pub const FORECAST_SAMPLE_COUNT: usize = 12;

/// Velocity-Verlet substeps per temperature sample.
const VERLET_SUBSTEPS_PER_SAMPLE: usize = 2;

/// Gravitational constant G in AU^3 / (M_sun * yr^2) = 4 * pi^2 (approx).
const G_ASTRO_F64: f64 = 39.478_417_604_357_43;

/// Standard solar radius in AU assumed by ground astronomers.
const STD_SOLAR_CORONA_RADIUS_AU: f64 = SOLAR_RADIUS_METERS_F64 / AU_METERS_F64;

/// Standard collapsed flying-star core radius in AU assumed by ground astronomers.
const STD_FLYING_STAR_CORE_RADIUS_AU: f64 = 0.036 * STD_SOLAR_CORONA_RADIUS_AU;

/// Nominal planetary mass in solar masses used in the civilizational N-body model.
const NOMINAL_PLANET_MASS_SOLAR: f64 = 3.003_489_596_32e-6;

/// Nominal civilizational planetary Bond albedo estimate.
const NOMINAL_ALBEDO: f64 = 0.30;

/// Softening length (AU) in the finite-bit civilizational Velocity-Verlet predictor.
const CIVILIZATION_SOFTENING_AU: f64 = 0.06;

/// Register saturation bound on acceleration components (AU/yr^2) in finite-bit arithmetic.
const MAX_REGISTER_ACCEL_AU_YR2: f64 = 2_000.0;

/// Habitable Stable Era lower temperature threshold (K).
const STABLE_TEMP_MIN_K: f32 = 250.0;

/// Habitable Stable Era upper temperature threshold (K).
const STABLE_TEMP_MAX_K: f32 = 335.0;

/// Normalizes an arbitrary requested precision width into the four canonical tiers:
/// - `8`: King Wen manual trigrams & gnomon tables
/// - `16`: Mozi geared universe / Qin-1 30-million-soldier fixed-point computer
/// - `32`: Early vacuum-tube computer
/// - `64`: Civ #192 electronic supercomputer
pub const fn normalize_precision_bits(bits: u8) -> u8 {
    if bits <= 8 {
        8
    } else if bits <= 16 {
        16
    } else if bits <= 32 {
        32
    } else {
        64
    }
}

#[inline]
fn az_el_to_enu(azimuth_rad: f64, elevation_rad: f64) -> [f64; 3] {
    let cos_el = elevation_rad.cos();
    [
        cos_el * azimuth_rad.sin(),
        cos_el * azimuth_rad.cos(),
        elevation_rad.sin(),
    ]
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

/// Quantizes `val` onto a uniform grid with step `step`.
#[inline]
fn quantize_step(val: f64, step: f64) -> f64 {
    if !val.is_finite() || step <= 0.0 {
        return val;
    }
    (val / step).round() * step
}

/// Quantizes a scalar with relative precision `rel_q` (power-of-two binade rounding).
#[inline]
fn quantize_rel(val: f64, rel_q: f64) -> f64 {
    if !val.is_finite() || val == 0.0 || rel_q <= 0.0 {
        return val;
    }
    let binade = 2.0_f64.powf(val.abs().log2().floor());
    let step = (binade * rel_q).max(1e-15);
    (val / step).round() * step
}

/// Quantizes an intermediate dynamical register value to fixed-point precision (`8`/`16`/`32`
/// fractional bits) or leaves native IEEE-754 double precision intact for `64`-bit supercomputers.
#[inline]
fn quantize_fixed(val: f64, precision_bits: u8) -> f64 {
    if !val.is_finite() || precision_bits >= 64 {
        return val;
    }
    let scale = 2.0_f64.powi(precision_bits as i32);
    let clamped = val.clamp(-MAX_REGISTER_ACCEL_AU_YR2, MAX_REGISTER_ACCEL_AU_YR2);
    (clamped * scale).round() / scale
}

#[inline]
fn quantize_vec3(v: [f64; 3], precision_bits: u8) -> [f64; 3] {
    [
        quantize_fixed(v[0], precision_bits),
        quantize_fixed(v[1], precision_bits),
        quantize_fixed(v[2], precision_bits),
    ]
}

/// Returns true when optical observables indicate `fg` lies strictly in front of `bg`.
fn is_optically_foreground(fg: &StellarOpticalBody, bg: &StellarOpticalBody) -> bool {
    match (fg.polarization_state, bg.polarization_state) {
        (PolarizationState::SolarCorona, PolarizationState::FlyingStar) => true,
        (PolarizationState::FlyingStar, PolarizationState::SolarCorona) => false,
        _ => {
            if (fg.angular_diameter_rad - bg.angular_diameter_rad).abs() > 1e-7 {
                fg.angular_diameter_rad > bg.angular_diameter_rad
            } else {
                fg.apparent_magnitude < bg.apparent_magnitude
            }
        }
    }
}

/// Approximate body inside the civilization's reconstructed N-body ephemeris model.
#[derive(Clone, Debug)]
struct CivilizationalBody {
    pos_au: [f64; 3],
    vel_au_yr: [f64; 3],
    mass_solar: f64,
    luminosity_solar: f64,
}

/// Computes mutual Newtonian gravitational accelerations for the civilization's reconstructed
/// `(1 + N_visible)`-body model with every component quantized to `precision_bits`.
fn compute_civilizational_accel(
    bodies: &[CivilizationalBody],
    precision_bits: u8,
) -> Vec<[f64; 3]> {
    let n = bodies.len();
    let mut acc = vec![[0.0; 3]; n];
    let soft_sq = CIVILIZATION_SOFTENING_AU * CIVILIZATION_SOFTENING_AU;

    for i in 0..n {
        for j in (i + 1)..n {
            let dr = sub3(bodies[j].pos_au, bodies[i].pos_au);
            let r2 = dot3(dr, dr) + soft_sq;
            let inv_r3 = 1.0 / (r2 * r2.sqrt());
            let g_inv_r3 = G_ASTRO_F64 * inv_r3;

            let a_i = scale3(dr, g_inv_r3 * bodies[j].mass_solar);
            let a_j = scale3(dr, -g_inv_r3 * bodies[i].mass_solar);

            acc[i] = add3(acc[i], a_i);
            acc[j] = add3(acc[j], a_j);
        }
    }

    for a in &mut acc {
        *a = quantize_vec3(
            [
                a[0].clamp(-MAX_REGISTER_ACCEL_AU_YR2, MAX_REGISTER_ACCEL_AU_YR2),
                a[1].clamp(-MAX_REGISTER_ACCEL_AU_YR2, MAX_REGISTER_ACCEL_AU_YR2),
                a[2].clamp(-MAX_REGISTER_ACCEL_AU_YR2, MAX_REGISTER_ACCEL_AU_YR2),
            ],
            precision_bits,
        );
    }

    acc
}

/// Interpolates a prior forecast's temperature curve at `elapsed_days` since its generation.
fn interpolate_prior_temp(prior: &CalendarForecastSnapshot, elapsed_days: f64) -> Option<f64> {
    let curve = &prior.predicted_temp_kelvin_curve;
    let n = curve.len();
    if n == 0 || prior.horizon_days <= 0.0 || !elapsed_days.is_finite() || elapsed_days < 0.0 {
        return None;
    }
    if n == 1 {
        return Some(curve[0] as f64);
    }
    // Curve sample index k (0..n) corresponds to elapsed day (k + 1) * (horizon_days / n).
    let sample_pos = (elapsed_days / (prior.horizon_days as f64)) * (n as f64) - 1.0;
    let clamped = sample_pos.clamp(0.0, (n - 1) as f64);
    let idx_lo = (clamped.floor() as usize).min(n - 1);
    let idx_hi = (idx_lo + 1).min(n - 1);
    let frac = clamped - (idx_lo as f64);
    Some((curve[idx_lo] as f64) * (1.0 - frac) + (curve[idx_hi] as f64) * frac)
}

/// Compiles a Fog-of-Astrophysics finite-bit calendar forecast strictly from surface-observable
/// optical telemetry (`SkyObservationSnapshot`), never accessing 512-bit Cartesian phase space.
pub fn compile_surface_ephemeris_forecast(
    observation: &SkyObservationSnapshot,
    global_temp_kelvin: f64,
    precision_bits: u8,
    prior_forecast: Option<&CalendarForecastSnapshot>,
    local_lyapunov_estimate: f64,
) -> CalendarForecastSnapshot {
    let norm_bits = normalize_precision_bits(precision_bits);
    let astrom_q = 2.0_f64.powi(-(norm_bits.min(24) as i32));

    // Step 1: Detect Civ #184 Eclipse Blind Spot from topocentric optical geometry.
    let raw_dirs: [[f64; 3]; 3] = std::array::from_fn(|i| {
        az_el_to_enu(
            observation.stars[i].azimuth_rad as f64,
            observation.stars[i].elevation_rad as f64,
        )
    });

    let mut occluded = [false; 3];
    for i in 0..3 {
        if observation.stars[i].eclipsed {
            occluded[i] = true;
            continue;
        }
        for j in 0..3 {
            if i == j {
                continue;
            }
            if is_optically_foreground(&observation.stars[j], &observation.stars[i]) {
                let cos_sep = dot3(raw_dirs[i], raw_dirs[j]).clamp(-1.0, 1.0);
                let ang_sep = cos_sep.acos();
                let blind_spot_threshold = 1.5 * (observation.stars[j].angular_diameter_rad as f64);
                if ang_sep < blind_spot_threshold {
                    occluded[i] = true;
                    break;
                }
            }
        }
    }
    let eclipse_blind_spot_risk = occluded.iter().any(|&flag| flag);

    // Step 2: Reconstruct an approximate civilizational N-body system strictly from
    // non-occluded surface optical measurements with astrometric quantization noise.
    // Index 0 is the planet at the local ENU origin; indices 1.. are visible stars only.
    let mut bodies = Vec::with_capacity(4);
    bodies.push(CivilizationalBody {
        pos_au: [0.0, 0.0, 0.0],
        vel_au_yr: [0.0, 0.0, 0.0],
        mass_solar: NOMINAL_PLANET_MASS_SOLAR,
        luminosity_solar: 0.0,
    });

    for (i, star) in observation.stars.iter().enumerate() {
        if occluded[i] {
            // Canonical Civ #184 rule: occluded hidden star is completely omitted from the
            // civilization's gravitational and radiative forecast model.
            continue;
        }

        let az_q = quantize_step(star.azimuth_rad as f64, astrom_q);
        let el_q = quantize_step(star.elevation_rad as f64, astrom_q).clamp(
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::FRAC_PI_2,
        );
        let ang_diam_q = quantize_rel(star.angular_diameter_rad as f64, astrom_q).max(1e-7);
        let mag_q = quantize_step(star.apparent_magnitude as f64, astrom_q);
        let omega_t_q = quantize_rel(star.transverse_angular_vel as f64, astrom_q).max(0.0);

        let (r_ref_au, pol_mag_offset) = match star.polarization_state {
            PolarizationState::SolarCorona => (STD_SOLAR_CORONA_RADIUS_AU, 0.0),
            PolarizationState::FlyingStar => (STD_FLYING_STAR_CORE_RADIUS_AU, 14.5),
        };

        let sin_half = (0.5 * ang_diam_q).sin().clamp(1e-9, 0.999_999);
        let d_ang = (r_ref_au / sin_half).clamp(0.02, 25.0);
        let d_mag = 10.0_f64
            .powf((mag_q - pol_mag_offset + 26.74) / 5.0)
            .clamp(0.02, 25.0);
        let d_est = quantize_rel((d_ang * d_mag).sqrt().clamp(0.02, 25.0), astrom_q);

        // Estimate luminosity & mass purely from surface brightness ratio (d_est / d_mag)^2.
        let lum_est = quantize_rel((d_est / d_mag.max(1e-4)).powi(2).clamp(0.35, 2.2), astrom_q);
        let mass_est = quantize_rel(lum_est.powf(0.28).clamp(0.65, 1.45), astrom_q);

        let u_hat = az_el_to_enu(az_q, el_q);
        let mut tangent = cross3([0.0, 0.0, 1.0], u_hat);
        if norm3(tangent) < 1e-6 {
            tangent = cross3([1.0, 0.0, 0.0], u_hat);
        }
        let t_hat = scale3(tangent, 1.0 / norm3(tangent).max(1e-12));

        let v_trans = (omega_t_q * d_est * YEAR_SECONDS_F64).min(30.0);
        let v_rad = if star.stationary_omen { -2.5 } else { 0.0 };

        let pos_au = quantize_vec3(scale3(u_hat, d_est), norm_bits);
        let vel_au_yr = quantize_vec3(
            add3(scale3(t_hat, v_trans), scale3(u_hat, v_rad)),
            norm_bits,
        );

        bodies.push(CivilizationalBody {
            pos_au,
            vel_au_yr,
            mass_solar: mass_est,
            luminosity_solar: lum_est,
        });
    }

    // Step 3: 12-sample Velocity-Verlet finite-bit ephemeris forecast across 30.0 Trisolaran days.
    let lat_rad = (observation.observer_lat_deg as f64)
        .clamp(-90.0, 90.0)
        .to_radians();
    // Mild latitude daily-mean insolation factor (1.0 at equator, ~0.88 at poles) so
    // midnight/noon diurnal swings do not falsely corrupt a 30-day multi-day calendar forecast.
    let lat_insolation_factor = 0.88 + 0.12 * lat_rad.cos();
    let lat_temp_scale = lat_insolation_factor.powf(0.25);

    let dt_sample_days = (FORECAST_HORIZON_DAYS as f64) / (FORECAST_SAMPLE_COUNT as f64);
    let dt_sample_secs = dt_sample_days * PLANET_SIDEREAL_DAY_SECS_F64;
    let dt_sub_yr = (dt_sample_secs / YEAR_SECONDS_F64) / (VERLET_SUBSTEPS_PER_SAMPLE as f64);

    let mut acc = compute_civilizational_accel(&bodies, norm_bits);
    let mut pred_temp_k =
        (global_temp_kelvin * lat_temp_scale).clamp(DEEP_SPACE_BG_TEMP_K, 25_000.0);
    let mut predicted_temp_kelvin_curve = Vec::with_capacity(FORECAST_SAMPLE_COUNT);

    for _sample in 0..FORECAST_SAMPLE_COUNT {
        for _sub in 0..VERLET_SUBSTEPS_PER_SAMPLE {
            let mut v_half = Vec::with_capacity(bodies.len());
            for (idx, body) in bodies.iter_mut().enumerate() {
                let vh = quantize_vec3(
                    add3(body.vel_au_yr, scale3(acc[idx], 0.5 * dt_sub_yr)),
                    norm_bits,
                );
                body.pos_au = quantize_vec3(
                    add3(body.pos_au, scale3(vh, dt_sub_yr)),
                    norm_bits,
                );
                v_half.push(vh);
            }

            let acc_next = compute_civilizational_accel(&bodies, norm_bits);
            for (idx, body) in bodies.iter_mut().enumerate() {
                body.vel_au_yr = quantize_vec3(
                    add3(v_half[idx], scale3(acc_next[idx], 0.5 * dt_sub_yr)),
                    norm_bits,
                );
            }
            acc = acc_next;
        }

        // Reconstructed bolometric flux at the planet from visible (non-occluded) stars only.
        let p_pos = bodies[0].pos_au;
        let mut total_flux_wm2 = 0.0;
        for star in bodies.iter().skip(1) {
            let d_au = norm3(sub3(star.pos_au, p_pos)).max(0.02);
            total_flux_wm2 += SOLAR_CONSTANT_1AU_WM2 * star.luminosity_solar / (d_au * d_au);
        }

        let t_eq = global_equilibrium_temp_kelvin(
            total_flux_wm2 * lat_insolation_factor,
            NOMINAL_ALBEDO,
        );
        let t_ref = pred_temp_k.max(t_eq).max(40.0);
        let k_rad = 4.0 * EFFECTIVE_IR_EMISSIVITY * STEFAN_BOLTZMANN * t_ref.powi(3);
        let tau_secs = (PLANETARY_HEAT_CAPACITY_J_M2_K / k_rad).max(600.0);
        let decay = (-dt_sample_secs / tau_secs).exp();
        pred_temp_k = (t_eq + (pred_temp_k - t_eq) * decay).clamp(DEEP_SPACE_BG_TEMP_K, 25_000.0);
        predicted_temp_kelvin_curve.push(pred_temp_k as f32);
    }

    // Step 4: Era classification over the 12-sample horizon.
    let all_habitable = predicted_temp_kelvin_curve
        .iter()
        .all(|&t| (STABLE_TEMP_MIN_K..=STABLE_TEMP_MAX_K).contains(&t));
    let predicted_era = if all_habitable && !eclipse_blind_spot_risk {
        EraClassification::StableEra
    } else {
        EraClassification::ChaoticEra
    };

    // Step 5: Compute chaos_divergence_index combining:
    // (a) empirical temperature deviation against prior_forecast
    // (b) positive Lyapunov amplification indicator when precision_bits >= 32
    let actual_site_daily_temp_k =
        (global_temp_kelvin * lat_temp_scale).clamp(DEEP_SPACE_BG_TEMP_K, 25_000.0);
    let empirical_div = if let Some(prior) = prior_forecast {
        let elapsed_days = (observation.sim_time_years - prior.generated_sim_time_years) * 365.25;
        if let Some(t_pred) = interpolate_prior_temp(prior, elapsed_days) {
            ((actual_site_daily_temp_k - t_pred).abs() / 45.0) as f32
        } else {
            0.0
        }
    } else {
        0.0
    };

    let lyapunov_indicator = if norm_bits >= 32
        && local_lyapunov_estimate.is_finite()
        && local_lyapunov_estimate > 0.0
    {
        // Dimensionless Lyapunov divergence amplification Gamma = exp(lambda * tau_proof) - 1
        // over a numerical proof horizon (0.75 yr for 32-bit, 1.40 yr for 64-bit supercomputer).
        let tau_proof_yr = if norm_bits >= 64 { 1.40 } else { 0.75 };
        let exponent = (local_lyapunov_estimate * tau_proof_yr).min(10.0);
        ((exponent.exp() - 1.0).clamp(0.0, 10.0)) as f32
    } else {
        0.0
    };

    let chaos_divergence_index = (empirical_div + lyapunov_indicator).clamp(0.0, 20.0);

    CalendarForecastSnapshot {
        precision_bits: norm_bits,
        horizon_days: FORECAST_HORIZON_DAYS,
        predicted_era,
        predicted_temp_kelvin_curve,
        eclipse_blind_spot_risk,
        chaos_divergence_index,
        generated_sim_time_years: observation.sim_time_years,
    }
}
