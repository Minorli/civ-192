//! 512-bit Arbitrary-Precision 4-Body Chaos Engine (IAS15) & Fog-of-Astrophysics Projector
//! for Civilization No. 192 (`civ-192`).
//!
//! All celestial coordinates, velocities, stellar masses, and variational tangent vectors
//! remain strictly encapsulated inside `ChaosEngine512` in 512-bit precision (`MANTISSA_BITS = 512`).
//! Clients only ever receive topocentric surface projections (`SkyObservationSnapshot`).

mod ephemeris;
mod fp512;
mod integrator;
mod projection;

pub use ephemeris::normalize_precision_bits;
pub use fp512::MANTISSA_BITS;
pub use integrator::{CONFINEMENT_ESCAPE_GUARD_AU, CONFINEMENT_INNER_RADIUS_AU};

use fp512::{Fp512, Vec3};
use integrator::{
    integrate_years, recenter_barycenter, tables, total_angular_momentum, total_linear_momentum,
    total_mechanical_energy, variational_norm, NBodyState512, StarBodyParams, AU_METERS_F64,
    NUM_BODIES, PLANET_IDX, PLANET_MASS_SOLAR_STR, PLANET_SIDEREAL_DAY_SECS_F64,
    SOLAR_RADIUS_METERS_F64, YEAR_SECONDS_F64,
};
use projection::{
    global_equilibrium_temp_kelvin, planetary_total_irradiance_wm2, project_sky_observation,
    step_global_temperature_kelvin,
};
use protocol_wire::{
    AtmosphericSnowPhase, CalendarForecastSnapshot, CatastropheKind, EraClassification,
    PerturbationKind, SkyObservationSnapshot,
};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Archive schema version for `PhaseSpaceArchiveBlob`.
const ARCHIVE_VERSION_V1: u16 = 1;

/// Orbital angular speed of the Giant Moon after a Civ #191 Great Rip (14-hour orbital period).
const GIANT_MOON_ORBITAL_RAD_PER_YR: f64 =
    std::f64::consts::TAU * (YEAR_SECONDS_F64 / (14.0 * 3600.0));

#[derive(Debug, Error)]
pub enum PhysicsError {
    #[error("invalid seed hex string: {0}")]
    InvalidSeedHex(String),
    #[error("unsupported archive version {got} (expected {expected})")]
    UnsupportedArchiveVersion { got: u16, expected: u16 },
    #[error("invalid phase-space archive payload: {0}")]
    InvalidArchive(String),
    #[error("invalid integration step duration: {0} years")]
    InvalidTimeStep(f64),
    #[error("numerical instability during 512-bit integration: {0}")]
    NumericalInstability(String),
    #[error("failed to parse 512-bit scalar: {0}")]
    ParseFloat(String),
}

/// Topocentric observer site on the Trisolaran planetary surface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObserverSite {
    pub settlement_id: String,
    pub latitude_deg: f64,
    pub longitude_deg: f64,
}

/// Lossless 512-bit phase-space archive snapshot persisted across `Epoch Wipe` transitions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhaseSpaceArchiveBlob {
    pub version: u16,
    pub seed_fingerprint_hex: String,
    pub payload_json: String,
}

/// Server-internal physical diagnostics paired with each projected `SkyObservationSnapshot`.
/// Never serialized directly to untrusted clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurfacePhysicsDiagnostics {
    pub min_star_distance_au: f64,
    pub near_sun_count: u8,
    pub flying_star_count: u8,
    pub eclipsed_count: u8,
    pub max_colinearity_cos: f64,
    pub roche_ratio_max: f64,
    pub stationary_flying_star_detected: bool,
    pub local_lyapunov_estimate: f64,
}

/// Server-internal 512-bit dynamical conservation invariants for integrator diagnostics.
/// Exposes only scalar invariant magnitudes and never leaks Cartesian phase-space vectors.
#[derive(Debug, Clone, PartialEq)]
pub struct ConservationDiagnostics {
    pub mechanical_energy: f64,
    pub linear_momentum_norm: f64,
    pub angular_momentum_norm: f64,
}

#[derive(Serialize, Deserialize)]
struct StarArchiveEntry {
    mass_solar: String,
    luminosity_solar: String,
    corona_radius_au: String,
    core_radius_au: String,
}

#[derive(Serialize, Deserialize)]
struct ArchivePayloadV1 {
    mantissa_bits: u32,
    pos: [[String; 3]; NUM_BODIES],
    vel: [[String; 3]; NUM_BODIES],
    masses: [String; NUM_BODIES],
    stars: [StarArchiveEntry; 3],
    planet_albedo: String,
    thermal_lag_rad: String,
    yarkovsky_enabled: bool,
    spin_angle_rad: String,
    spin_rate_rad_per_yr: String,
    dt_hint_yr: String,
    var_pos: [[String; 3]; NUM_BODIES],
    var_vel: [[String; 3]; NUM_BODIES],
    local_lyapunov_estimate: f64,
    lyapunov_log_sum: f64,
    lyapunov_elapsed_yr: f64,
    sim_time_yr: String,
    global_temp_kelvin: f64,
    giant_moon_present: bool,
    giant_moon_phase_rad: f64,
    server_tick: u64,
}

/// Authoritative server-side 512-bit 4-body Chaos Engine.
pub struct ChaosEngine512 {
    seed_fingerprint_hex: String,
    state: NBodyState512,
    global_temp_kelvin: f64,
    giant_moon_present: bool,
    giant_moon_phase_rad: f64,
    server_tick: u64,
}

/// Deterministic SHA-256 counter-mode PRNG for reproducible 512-bit initial conditions.
struct SeedStream {
    key: [u8; 32],
    counter: u64,
}

impl SeedStream {
    fn new(seed_bytes: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(b"civ-192::chaos-engine-512::v1::");
        hasher.update(seed_bytes);
        let digest = hasher.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&digest);
        Self { key, counter: 0 }
    }

    fn next_u64(&mut self) -> u64 {
        let mut hasher = Sha256::new();
        hasher.update(self.key);
        hasher.update(self.counter.to_le_bytes());
        self.counter += 1;
        let out = hasher.finalize();
        u64::from_le_bytes(out[0..8].try_into().expect("8 bytes"))
    }

    /// Uniform float in `[0, 1)`.
    fn next_unit_f64(&mut self) -> f64 {
        let bits = self.next_u64() >> 11;
        (bits as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    /// Uniform float in `[lo, hi]`.
    fn next_range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_unit_f64()
    }
}

impl ChaosEngine512 {
    /// Initializes a new chaotic universe from OS hardware entropy (`Universe RESET`).
    pub fn from_entropy() -> Self {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let seed_hex = hex::encode(bytes);
        Self::from_seed_hex(&seed_hex).expect("valid 32-byte entropy hex")
    }

    /// Deterministically initializes a 512-bit 4-body chaotic Alpha Centauri-like system
    /// from an arbitrary hex seed string.
    pub fn from_seed_hex(seed_hex: &str) -> Result<Self, PhysicsError> {
        let trimmed = seed_hex.trim();
        if trimmed.is_empty() {
            return Err(PhysicsError::InvalidSeedHex(
                "seed hex must not be empty".to_string(),
            ));
        }
        let seed_bytes = hex::decode(trimmed)
            .map_err(|e| PhysicsError::InvalidSeedHex(format!("malformed hex: {e}")))?;
        let mut fp_hasher = Sha256::new();
        fp_hasher.update(&seed_bytes);
        let seed_fingerprint_hex = hex::encode(fp_hasher.finalize());

        let tab = tables();
        let mut rng = SeedStream::new(&seed_bytes);

        // Alpha Centauri-inspired triple star catalog with seed variation.
        let r_sun_au = SOLAR_RADIUS_METERS_F64 / AU_METERS_F64;
        let mut base_stars = [
            StarBodyParams {
                mass_solar: Fp512::from_f64(rng.next_range(1.04, 1.14)),
                luminosity_solar: Fp512::from_f64(rng.next_range(1.18, 1.42)),
                corona_radius_au: Fp512::from_f64(1.16 * r_sun_au),
                core_radius_au: Fp512::from_f64(0.042 * r_sun_au),
            },
            StarBodyParams {
                mass_solar: Fp512::from_f64(rng.next_range(0.88, 0.98)),
                luminosity_solar: Fp512::from_f64(rng.next_range(0.72, 0.94)),
                corona_radius_au: Fp512::from_f64(0.94 * r_sun_au),
                core_radius_au: Fp512::from_f64(0.036 * r_sun_au),
            },
            StarBodyParams {
                mass_solar: Fp512::from_f64(rng.next_range(0.78, 0.88)),
                luminosity_solar: Fp512::from_f64(rng.next_range(0.48, 0.68)),
                corona_radius_au: Fp512::from_f64(0.84 * r_sun_au),
                core_radius_au: Fp512::from_f64(0.032 * r_sun_au),
            },
        ];

        // Permute star indices so `star_index` never leaks true mass ordering.
        let perm = (rng.next_u64() % 6) as usize;
        let order: [usize; 3] = match perm {
            0 => [0, 1, 2],
            1 => [0, 2, 1],
            2 => [1, 0, 2],
            3 => [1, 2, 0],
            4 => [2, 0, 1],
            _ => [2, 1, 0],
        };
        let stars = [
            base_stars[order[0]].clone(),
            base_stars[order[1]].clone(),
            base_stars[order[2]].clone(),
        ];
        // Pick host star for Civ #000 initial quasi-stable Era.
        let host_idx = (rng.next_u64() % 3) as usize;
        let other_a = (host_idx + 1) % 3;
        let other_b = (host_idx + 2) % 3;
        let _ = &mut base_stars;

        let planet_mass = Fp512::from_str_dec(PLANET_MASS_SOLAR_STR)
            .map_err(PhysicsError::ParseFloat)?;
        let masses = [
            stars[0].mass_solar.clone(),
            stars[1].mass_solar.clone(),
            stars[2].mass_solar.clone(),
            planet_mass,
        ];

        let mut pos: [Vec3; NUM_BODIES] = std::array::from_fn(|_| Vec3::zero());
        let mut vel: [Vec3; NUM_BODIES] = std::array::from_fn(|_| Vec3::zero());

        // Construct a genuinely 3D, bounded, strongly chaotic 3-star configuration:
        // Host star near origin-offset, stars A and B on mutually inclined eccentric 3D orbits
        // outside R_c = 1.85 AU so Civ #000 begins with 1 near sun + 2 flying stars and soon
        // undergoes chaotic three-body gravitational scattering.
        let g = tab.g_astro.to_f64();
        let m_host = masses[host_idx].to_f64();
        let m_a = masses[other_a].to_f64();
        let m_b = masses[other_b].to_f64();

        // Place host star at origin temporarily; star A at ~3.1 AU; star B at ~4.4 AU.
        let r_a = rng.next_range(2.85, 3.45);
        let theta_a = rng.next_range(0.0, std::f64::consts::TAU);
        let phi_a = rng.next_range(-0.35, 0.35);
        let pos_a = [
            r_a * phi_a.cos() * theta_a.cos(),
            r_a * phi_a.cos() * theta_a.sin(),
            r_a * phi_a.sin(),
        ];
        // Sub-circular eccentric speed around host + A so strong chaotic encounters happen.
        let v_circ_a = (g * (m_host + m_a) / r_a).sqrt();
        let v_a_mag = v_circ_a * rng.next_range(0.68, 0.84);
        let vel_a = [
            -v_a_mag * theta_a.sin(),
            v_a_mag * theta_a.cos() * 0.92,
            v_a_mag * rng.next_range(-0.28, 0.28),
        ];

        let r_b = rng.next_range(3.95, 4.95);
        let theta_b = theta_a + rng.next_range(1.65, 2.75);
        let phi_b = rng.next_range(0.22, 0.55) * if rng.next_u64() % 2 == 0 { 1.0 } else { -1.0 };
        let pos_b = [
            r_b * phi_b.cos() * theta_b.cos(),
            r_b * phi_b.cos() * theta_b.sin(),
            r_b * phi_b.sin(),
        ];
        let v_circ_b = (g * (m_host + m_a + m_b) / r_b).sqrt();
        let v_b_mag = v_circ_b * rng.next_range(0.62, 0.78);
        let vel_b = [
            -v_b_mag * theta_b.sin() * 0.88,
            v_b_mag * theta_b.cos() * 0.88,
            -v_b_mag * phi_b.sin() * 0.65,
        ];

        pos[host_idx] = Vec3::zero();
        vel[host_idx] = Vec3::zero();
        pos[other_a] = Vec3::new(
            Fp512::from_f64(pos_a[0]),
            Fp512::from_f64(pos_a[1]),
            Fp512::from_f64(pos_a[2]),
        );
        vel[other_a] = Vec3::new(
            Fp512::from_f64(vel_a[0]),
            Fp512::from_f64(vel_a[1]),
            Fp512::from_f64(vel_a[2]),
        );
        pos[other_b] = Vec3::new(
            Fp512::from_f64(pos_b[0]),
            Fp512::from_f64(pos_b[1]),
            Fp512::from_f64(pos_b[2]),
        );
        vel[other_b] = Vec3::new(
            Fp512::from_f64(vel_b[0]),
            Fp512::from_f64(vel_b[1]),
            Fp512::from_f64(vel_b[2]),
        );

        // Place surviving 12th planet in initial near-habitable orbit around host star
        // (1.02 - 1.18 AU, safely inside R_c = 1.85 AU so Civ #000 starts with 1 sun + 2 flying stars).
        let r_p = rng.next_range(1.02, 1.18);
        let theta_p = rng.next_range(0.0, std::f64::consts::TAU);
        let inc_p = rng.next_range(-0.12, 0.12);
        let v_p = (g * m_host / r_p).sqrt() * rng.next_range(0.96, 1.04);

        pos[PLANET_IDX] = Vec3::new(
            Fp512::from_f64(r_p * theta_p.cos()),
            Fp512::from_f64(r_p * theta_p.sin() * inc_p.cos()),
            Fp512::from_f64(r_p * theta_p.sin() * inc_p.sin()),
        );
        vel[PLANET_IDX] = Vec3::new(
            Fp512::from_f64(-v_p * theta_p.sin()),
            Fp512::from_f64(v_p * theta_p.cos() * inc_p.cos()),
            Fp512::from_f64(v_p * theta_p.cos() * inc_p.sin()),
        );

        // Deterministic initial Benettin variational tangent vector normalized to delta_0 = 1e-30.
        let mut var_pos: [Vec3; NUM_BODIES] = std::array::from_fn(|_| {
            Vec3::new(
                Fp512::from_f64(rng.next_range(-1.0, 1.0)),
                Fp512::from_f64(rng.next_range(-1.0, 1.0)),
                Fp512::from_f64(rng.next_range(-1.0, 1.0)),
            )
        });
        let mut var_vel: [Vec3; NUM_BODIES] = std::array::from_fn(|_| {
            Vec3::new(
                Fp512::from_f64(rng.next_range(-1.0, 1.0)),
                Fp512::from_f64(rng.next_range(-1.0, 1.0)),
                Fp512::from_f64(rng.next_range(-1.0, 1.0)),
            )
        });
        let vnorm = variational_norm(&var_pos, &var_vel);
        let vscale = &tab.var_norm_target / &vnorm;
        for i in 0..NUM_BODIES {
            var_pos[i] = var_pos[i].scale(&vscale);
            var_vel[i] = var_vel[i].scale(&vscale);
        }

        let spin_rate = &Fp512::two_pi()
            * &(&Fp512::from_f64(YEAR_SECONDS_F64)
                / &Fp512::from_f64(PLANET_SIDEREAL_DAY_SECS_F64));

        let mut state = NBodyState512 {
            pos,
            vel,
            masses,
            stars,
            planet_albedo: Fp512::from_str_dec("0.30").expect("default albedo"),
            thermal_lag_rad: Fp512::from_str_dec("0.2617993877991494").expect("15 deg thermal lag"),
            yarkovsky_enabled: true,
            spin_angle_rad: Fp512::from_f64(rng.next_range(0.0, std::f64::consts::TAU)),
            spin_rate_rad_per_yr: spin_rate,
            dt_hint_yr: Fp512::from_str_dec("0.005").expect("initial dt"),
            b_prev: std::array::from_fn(|_| std::array::from_fn(|_| Vec3::zero())),
            has_b_prev: false,
            var_pos,
            var_vel,
            local_lyapunov_estimate: 0.0,
            lyapunov_log_sum: 0.0,
            lyapunov_elapsed_yr: 0.0,
            sim_time_yr: Fp512::zero(),
        };

        recenter_barycenter(&mut state);

        let init_flux = planetary_total_irradiance_wm2(&state);
        let global_temp_kelvin =
            global_equilibrium_temp_kelvin(init_flux, state.planet_albedo.to_f64());

        Ok(Self {
            seed_fingerprint_hex,
            state,
            global_temp_kelvin,
            giant_moon_present: false,
            giant_moon_phase_rad: 0.0,
            server_tick: 0,
        })
    }

    /// Restores a bit-for-bit identical 512-bit universe state from a persisted archive blob
    /// (preserving orbital continuity across `Epoch Wipe` and server restarts).
    pub fn from_archive(blob: &PhaseSpaceArchiveBlob) -> Result<Self, PhysicsError> {
        if blob.version != ARCHIVE_VERSION_V1 {
            return Err(PhysicsError::UnsupportedArchiveVersion {
                got: blob.version,
                expected: ARCHIVE_VERSION_V1,
            });
        }
        let payload: ArchivePayloadV1 = serde_json::from_str(&blob.payload_json)
            .map_err(|e| PhysicsError::InvalidArchive(e.to_string()))?;

        if payload.mantissa_bits != MANTISSA_BITS {
            return Err(PhysicsError::InvalidArchive(format!(
                "mantissa bit mismatch: archive has {}, engine requires {}",
                payload.mantissa_bits, MANTISSA_BITS
            )));
        }

        let parse_vec3 = |arr: &[String; 3]| -> Result<Vec3, PhysicsError> {
            Vec3::from_strings_exact(arr).map_err(PhysicsError::ParseFloat)
        };
        let parse_fp = |s: &str| -> Result<Fp512, PhysicsError> {
            Fp512::from_str_dec(s).map_err(PhysicsError::ParseFloat)
        };

        let pos = [
            parse_vec3(&payload.pos[0])?,
            parse_vec3(&payload.pos[1])?,
            parse_vec3(&payload.pos[2])?,
            parse_vec3(&payload.pos[3])?,
        ];
        let vel = [
            parse_vec3(&payload.vel[0])?,
            parse_vec3(&payload.vel[1])?,
            parse_vec3(&payload.vel[2])?,
            parse_vec3(&payload.vel[3])?,
        ];
        let masses = [
            parse_fp(&payload.masses[0])?,
            parse_fp(&payload.masses[1])?,
            parse_fp(&payload.masses[2])?,
            parse_fp(&payload.masses[3])?,
        ];
        let stars = [
            StarBodyParams {
                mass_solar: parse_fp(&payload.stars[0].mass_solar)?,
                luminosity_solar: parse_fp(&payload.stars[0].luminosity_solar)?,
                corona_radius_au: parse_fp(&payload.stars[0].corona_radius_au)?,
                core_radius_au: parse_fp(&payload.stars[0].core_radius_au)?,
            },
            StarBodyParams {
                mass_solar: parse_fp(&payload.stars[1].mass_solar)?,
                luminosity_solar: parse_fp(&payload.stars[1].luminosity_solar)?,
                corona_radius_au: parse_fp(&payload.stars[1].corona_radius_au)?,
                core_radius_au: parse_fp(&payload.stars[1].core_radius_au)?,
            },
            StarBodyParams {
                mass_solar: parse_fp(&payload.stars[2].mass_solar)?,
                luminosity_solar: parse_fp(&payload.stars[2].luminosity_solar)?,
                corona_radius_au: parse_fp(&payload.stars[2].corona_radius_au)?,
                core_radius_au: parse_fp(&payload.stars[2].core_radius_au)?,
            },
        ];
        let var_pos = [
            parse_vec3(&payload.var_pos[0])?,
            parse_vec3(&payload.var_pos[1])?,
            parse_vec3(&payload.var_pos[2])?,
            parse_vec3(&payload.var_pos[3])?,
        ];
        let var_vel = [
            parse_vec3(&payload.var_vel[0])?,
            parse_vec3(&payload.var_vel[1])?,
            parse_vec3(&payload.var_vel[2])?,
            parse_vec3(&payload.var_vel[3])?,
        ];

        let state = NBodyState512 {
            pos,
            vel,
            masses,
            stars,
            planet_albedo: parse_fp(&payload.planet_albedo)?,
            thermal_lag_rad: parse_fp(&payload.thermal_lag_rad)?,
            yarkovsky_enabled: payload.yarkovsky_enabled,
            spin_angle_rad: parse_fp(&payload.spin_angle_rad)?,
            spin_rate_rad_per_yr: parse_fp(&payload.spin_rate_rad_per_yr)?,
            dt_hint_yr: parse_fp(&payload.dt_hint_yr)?,
            b_prev: std::array::from_fn(|_| std::array::from_fn(|_| Vec3::zero())),
            has_b_prev: false,
            var_pos,
            var_vel,
            local_lyapunov_estimate: payload.local_lyapunov_estimate,
            lyapunov_log_sum: payload.lyapunov_log_sum,
            lyapunov_elapsed_yr: payload.lyapunov_elapsed_yr,
            sim_time_yr: parse_fp(&payload.sim_time_yr)?,
        };

        Ok(Self {
            seed_fingerprint_hex: blob.seed_fingerprint_hex.clone(),
            state,
            global_temp_kelvin: payload.global_temp_kelvin,
            giant_moon_present: payload.giant_moon_present,
            giant_moon_phase_rad: payload.giant_moon_phase_rad,
            server_tick: payload.server_tick,
        })
    }

    /// Exports the full 512-bit phase-space and thermodynamic state to a lossless archive blob.
    pub fn export_archive(&self) -> PhaseSpaceArchiveBlob {
        let s = &self.state;
        let payload = ArchivePayloadV1 {
            mantissa_bits: MANTISSA_BITS,
            pos: std::array::from_fn(|i| s.pos[i].to_strings_exact()),
            vel: std::array::from_fn(|i| s.vel[i].to_strings_exact()),
            masses: std::array::from_fn(|i| s.masses[i].to_string_exact()),
            stars: std::array::from_fn(|i| StarArchiveEntry {
                mass_solar: s.stars[i].mass_solar.to_string_exact(),
                luminosity_solar: s.stars[i].luminosity_solar.to_string_exact(),
                corona_radius_au: s.stars[i].corona_radius_au.to_string_exact(),
                core_radius_au: s.stars[i].core_radius_au.to_string_exact(),
            }),
            planet_albedo: s.planet_albedo.to_string_exact(),
            thermal_lag_rad: s.thermal_lag_rad.to_string_exact(),
            yarkovsky_enabled: s.yarkovsky_enabled,
            spin_angle_rad: s.spin_angle_rad.to_string_exact(),
            spin_rate_rad_per_yr: s.spin_rate_rad_per_yr.to_string_exact(),
            dt_hint_yr: s.dt_hint_yr.to_string_exact(),
            var_pos: std::array::from_fn(|i| s.var_pos[i].to_strings_exact()),
            var_vel: std::array::from_fn(|i| s.var_vel[i].to_strings_exact()),
            local_lyapunov_estimate: s.local_lyapunov_estimate,
            lyapunov_log_sum: s.lyapunov_log_sum,
            lyapunov_elapsed_yr: s.lyapunov_elapsed_yr,
            sim_time_yr: s.sim_time_yr.to_string_exact(),
            global_temp_kelvin: self.global_temp_kelvin,
            giant_moon_present: self.giant_moon_present,
            giant_moon_phase_rad: self.giant_moon_phase_rad,
            server_tick: self.server_tick,
        };

        let payload_json =
            serde_json::to_string(&payload).expect("archive payload serialization is infallible");

        PhaseSpaceArchiveBlob {
            version: ARCHIVE_VERSION_V1,
            seed_fingerprint_hex: self.seed_fingerprint_hex.clone(),
            payload_json,
        }
    }

    /// Advances the 512-bit 4-body chaos engine forward by `delta_years` Julian years.
    pub fn step_years(&mut self, delta_years: f64) -> Result<(), PhysicsError> {
        if !delta_years.is_finite() || delta_years < 0.0 {
            return Err(PhysicsError::InvalidTimeStep(delta_years));
        }
        if delta_years > 0.0 {
            let dt_fp = Fp512::from_f64(delta_years);
            integrate_years(&mut self.state, &dt_fp)
                .map_err(PhysicsError::NumericalInstability)?;
            self.global_temp_kelvin =
                step_global_temperature_kelvin(self.global_temp_kelvin, &self.state, delta_years);
            if self.giant_moon_present {
                self.giant_moon_phase_rad = (self.giant_moon_phase_rad
                    + delta_years * GIANT_MOON_ORBITAL_RAD_PER_YR)
                    .rem_euclid(std::f64::consts::TAU);
            }
        }
        self.server_tick += 1;
        Ok(())
    }

    /// Couples a civilization macro-action into the 512-bit phase-space dynamics via
    /// planetary albedo shifts (Yarkovsky recoil) and exact 512-bit momentum micro-impulses
    /// ($10^{-21} \sim 10^{-15}\text{ m/s}$) that never underflow.
    pub fn apply_perturbation(&mut self, kind: PerturbationKind, intensity_tier: u8) {
        let tier = intensity_tier.min(10) as i32;
        let tab = tables();
        // Scale factor 10^(tier/2) approximated cleanly in 512-bit using sqrt(10)^tier.
        let ten = Fp512::from_u64(10);
        let sqrt_ten = ten.sqrt();
        let mut scale = Fp512::one();
        for _ in 0..tier {
            scale = &scale * &sqrt_ten;
        }

        // Determine unit direction for the planetary micro-impulse (prograde velocity direction).
        let dir = self.state.vel[PLANET_IDX]
            .normalize()
            .unwrap_or_else(|| Vec3::new(Fp512::one(), Fp512::zero(), Fp512::zero()));

        let dv_m_per_s = match kind {
            PerturbationKind::IrrigationAlbedoShift => {
                // Darkening/brightening surface via irrigation shifts Bond albedo in 512-bit.
                let delta_a = &Fp512::from_str_dec("0.0005").expect("albedo step")
                    * &Fp512::from_i64((tier + 1) as i64);
                let lo = Fp512::from_str_dec("0.05").expect("albedo min");
                let hi = Fp512::from_str_dec("0.90").expect("albedo max");
                self.state.planet_albedo = (&self.state.planet_albedo - &delta_a).clamp(&lo, &hi);
                // Hydrological mass redistribution micro-impulse ~ 1e-21 * scale m/s.
                &Fp512::from_str_dec("1e-21").expect("base dv") * &scale
            }
            PerturbationKind::IndustrialThermalExhaust => {
                // Greenhouse asymmetry alters Yarkovsky thermal lag phase angle.
                let delta_lag = &Fp512::from_str_dec("0.002").expect("lag step")
                    * &Fp512::from_i64((tier + 1) as i64);
                let max_lag = Fp512::from_str_dec("1.2").expect("max lag");
                self.state.thermal_lag_rad =
                    (&self.state.thermal_lag_rad + &delta_lag).min(&max_lag);
                // Asymmetric thermal exhaust impulse ~ 1e-19 * scale m/s.
                &Fp512::from_str_dec("1e-19").expect("base dv") * &scale
            }
            PerturbationKind::DeepNuclearTest => {
                // Direct lithospheric nuclear shock micro-impulse ~ 1e-18 * scale m/s
                // (up to 1e-13 m/s at tier 10, 1e-18 .. 1e-15 m/s across standard tiers 0..6).
                &Fp512::from_str_dec("1e-18").expect("base dv") * &scale
            }
            PerturbationKind::MegascaleMonumentImpulse => {
                // Giant pendulum / orbital launch recoil ~ 1e-20 * scale m/s + tiny spin shift.
                let spin_delta = &Fp512::from_str_dec("1e-18").expect("spin delta") * &scale;
                self.state.spin_rate_rad_per_yr = &self.state.spin_rate_rad_per_yr + &spin_delta;
                &Fp512::from_str_dec("1e-20").expect("base dv") * &scale
            }
        };

        let dv_au_per_yr = &dv_m_per_s * &tab.m_per_s_to_au_per_yr;
        self.state.vel[PLANET_IDX] = self.state.vel[PLANET_IDX].add_scaled(&dir, &dv_au_per_yr);
        // Reset IAS15 polynomial predictor so the impulse enters cleanly on the next step.
        self.state.has_b_prev = false;
    }

    /// Marks the Giant Moon as formed (triggered after a Civ #191 Great Rip event).
    pub fn mark_giant_moon_formed(&mut self) {
        self.giant_moon_present = true;
    }

    /// Returns true if the Great Rip Giant Moon is currently orbiting the planet.
    pub fn giant_moon_present(&self) -> bool {
        self.giant_moon_present
    }

    /// Current cumulative simulation time in Julian years.
    pub fn sim_time_years(&self) -> f64 {
        self.state.sim_time_yr.to_f64()
    }

    /// Current authoritative server logic tick count.
    pub fn server_tick(&self) -> u64 {
        self.server_tick
    }

    /// Computes server-internal scalar conservation diagnostics (`E`, `|P|`, `|L|`)
    /// directly in 512-bit precision before projecting down to `f64` telemetry.
    pub fn conservation_diagnostics(&self) -> ConservationDiagnostics {
        let energy = total_mechanical_energy(&self.state);
        let linear_momentum = total_linear_momentum(&self.state);
        let angular_momentum = total_angular_momentum(&self.state);
        ConservationDiagnostics {
            mechanical_energy: energy.to_f64(),
            linear_momentum_norm: linear_momentum.norm().to_f64(),
            angular_momentum_norm: angular_momentum.norm().to_f64(),
        }
    }

    /// Projects the hidden 512-bit 4-body celestial state into a topocentric surface observation
    /// (`SkyObservationSnapshot`) and server-internal physical diagnostics.
    #[allow(clippy::too_many_arguments)]
    pub fn project_sky(
        &self,
        epoch_id: u64,
        civ_number: u64,
        site: &ObserverSite,
        era: EraClassification,
        active_catastrophe: CatastropheKind,
        snow_phase: AtmosphericSnowPhase,
        time_compression_factor: f64,
        exit_portal_active: bool,
    ) -> (SkyObservationSnapshot, SurfacePhysicsDiagnostics) {
        project_sky_observation(
            &self.state,
            self.global_temp_kelvin,
            self.giant_moon_present,
            self.giant_moon_phase_rad,
            epoch_id,
            civ_number,
            self.server_tick,
            site,
            era,
            active_catastrophe,
            snow_phase,
            time_compression_factor,
            exit_portal_active,
        )
    }

    /// Compiles a Fog-of-Astrophysics finite-precision (`8`, `16`, `32`, or `64`-bit)
    /// civilizational calendar forecast over the next 30 Trisolaran days strictly from
    /// surface-observable optical measurements at `site`.
    ///
    /// Any star occluded behind a foreground solar disc (or within `1.5 * foreground_angular_diameter`)
    /// is omitted from the reconstructed civilizational model (`eclipse_blind_spot_risk = true`),
    /// reproducing Civ #184's calendar failure purely from orbital geometry.
    pub fn compile_surface_ephemeris_forecast(
        &self,
        site: &ObserverSite,
        precision_bits: u8,
        prior_forecast: Option<&CalendarForecastSnapshot>,
    ) -> CalendarForecastSnapshot {
        let (observation, _diag) = project_sky_observation(
            &self.state,
            self.global_temp_kelvin,
            self.giant_moon_present,
            self.giant_moon_phase_rad,
            0,
            0,
            self.server_tick,
            site,
            EraClassification::ChaoticEra,
            CatastropheKind::None,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );
        ephemeris::compile_surface_ephemeris_forecast(
            &observation,
            self.global_temp_kelvin,
            precision_bits,
            prior_forecast,
            self.state.local_lyapunov_estimate,
        )
    }

    #[cfg(test)]
    fn planet_pos_fp512(&self) -> &Vec3 {
        &self.state.pos[PLANET_IDX]
    }

    #[cfg(test)]
    fn planet_vel_fp512(&self) -> &Vec3 {
        &self.state.vel[PLANET_IDX]
    }

    #[cfg(test)]
    fn set_yarkovsky_enabled(&mut self, enabled: bool) {
        self.state.yarkovsky_enabled = enabled;
        self.state.has_b_prev = false;
    }

    #[cfg(test)]
    fn state_ref(&self) -> &NBodyState512 {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrator::{
        total_angular_momentum, total_linear_momentum, total_mechanical_energy,
    };
    use protocol_wire::PolarizationState;

    const TEST_SEED_HEX: &str =
        "0192deadbeefcafe1371411831841911920000112233445566778899aabbccdd";

    #[test]
    fn micro_perturbation_1e20_m_per_s_retains_512bit_precision_and_diverges() {
        let mut base = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        let mut perturbed = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");

        // Prove f64 completely underflows a 1e-20 m/s micro-impulse on planetary orbital speed.
        let v_x_f64 = base.planet_vel_fp512().x.to_f64();
        let dv_au_yr_f64 = 1e-20 * tables().m_per_s_to_au_per_yr.to_f64();
        assert_eq!(
            v_x_f64 + dv_au_yr_f64,
            v_x_f64,
            "f64 must underflow a 1e-20 m/s impulse on orbital velocity"
        );

        // Apply 1e-20 m/s micro-perturbation (MegascaleMonumentImpulse tier 0) in 512-bit.
        let v_before = perturbed.planet_vel_fp512().clone();
        perturbed.apply_perturbation(PerturbationKind::MegascaleMonumentImpulse, 0);
        let dv_vec = perturbed.planet_vel_fp512().sub(&v_before);
        let dv_m_s = (&dv_vec.norm() * &tables().au_per_yr_to_m_per_s).to_f64();
        assert!(
            (dv_m_s - 1e-20).abs() < 1e-24,
            "512-bit velocity must retain exact 1e-20 m/s micro-impulse, got {dv_m_s:e}"
        );

        // Integrate both universes through 1.5 years of chaotic 4-body motion.
        let total_years = 1.5;
        let steps = 15;
        let dt = total_years / (steps as f64);
        for _ in 0..steps {
            base.step_years(dt).expect("base step");
            perturbed.step_years(dt).expect("perturbed step");
        }

        let pos_diff_au = perturbed
            .planet_pos_fp512()
            .sub(base.planet_pos_fp512())
            .norm()
            .to_f64();
        let pos_diff_m = pos_diff_au * AU_METERS_F64;
        // Ballistic linear drift would be only 1e-20 m/s * 1.5 yr = 4.73e-13 m.
        // Chaotic gravitational encounters amplify this divergence measurably beyond ballistic drift.
        let ballistic_m = 1e-20 * total_years * YEAR_SECONDS_F64;
        assert!(
            pos_diff_m > ballistic_m * 1.5,
            "expected chaotic divergence > 1.5x ballistic drift ({ballistic_m:e} m), got {pos_diff_m:e} m"
        );
    }

    #[test]
    fn barycentric_energy_and_momentum_conservation_over_multi_orbit_integration() {
        let mut engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        // Disable non-conservative Yarkovsky photon recoil to verify exact conservative
        // gravitational 4-body conservation of the IAS15 512-bit integrator.
        engine.set_yarkovsky_enabled(false);

        let e0 = total_mechanical_energy(engine.state_ref());
        let p0 = total_linear_momentum(engine.state_ref());
        let l0 = total_angular_momentum(engine.state_ref());
        let l0_norm = l0.norm();

        // Check system starts genuinely gravitationally bound (E < 0).
        assert!(
            e0.to_f64() < 0.0,
            "initial 4-body system must be bound (E < 0), got {}",
            e0.to_f64()
        );

        // Integrate across 2.0 years (multiple planetary orbits + stellar chaotic interaction).
        for _ in 0..20 {
            engine.step_years(0.1).expect("integrate 0.1 yr");
        }

        let e1 = total_mechanical_energy(engine.state_ref());
        let p1 = total_linear_momentum(engine.state_ref());
        let l1 = total_angular_momentum(engine.state_ref());

        let rel_energy_err = (&(&e1 - &e0).abs() / &e0.abs()).to_f64();
        let lin_mom_drift = p1.sub(&p0).norm().to_f64();
        let rel_ang_mom_err = (&l1.sub(&l0).norm() / &l0_norm).to_f64();

        assert!(
            rel_energy_err < 1e-20,
            "relative energy drift {rel_energy_err:e} exceeded 1e-20"
        );
        assert!(
            lin_mom_drift < 1e-22,
            "barycentric linear momentum drift {lin_mom_drift:e} exceeded 1e-22"
        );
        assert!(
            rel_ang_mom_err < 1e-20,
            "relative angular momentum drift {rel_ang_mom_err:e} exceeded 1e-20"
        );

        // Verify server-internal conservation diagnostics agree with exact 512-bit invariants.
        let diag_cons = engine.conservation_diagnostics();
        assert!(diag_cons.mechanical_energy < 0.0);
        assert!(diag_cons.linear_momentum_norm < 1e-22);
        assert!(diag_cons.angular_momentum_norm > 0.0);

        // Verify Benettin variational tracker yields finite positive Lyapunov estimate.
        let site = ObserverSite {
            settlement_id: "east-basin".to_string(),
            latitude_deg: 30.0,
            longitude_deg: 110.0,
        };
        let (_snap, diag) = engine.project_sky(
            0,
            0,
            &site,
            EraClassification::ChaoticEra,
            CatastropheKind::None,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );
        assert!(
            diag.local_lyapunov_estimate.is_finite() && diag.local_lyapunov_estimate > 0.0,
            "expected positive chaotic Lyapunov estimate, got {}",
            diag.local_lyapunov_estimate
        );
    }

    #[test]
    fn archive_roundtrip_preserves_bit_for_bit_512bit_state_continuity() {
        let mut engine_a = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        engine_a.step_years(0.25).expect("step 0.25 yr");
        engine_a.apply_perturbation(PerturbationKind::DeepNuclearTest, 2);
        engine_a.mark_giant_moon_formed();
        engine_a.step_years(0.15).expect("step 0.15 yr");

        let archive = engine_a.export_archive();
        let mut engine_b = ChaosEngine512::from_archive(&archive).expect("restore archive");

        assert_eq!(engine_a.server_tick(), engine_b.server_tick());
        assert_eq!(engine_a.giant_moon_present(), engine_b.giant_moon_present());
        assert!(engine_b.giant_moon_present());

        // Exact 512-bit equality of all 24 phase-space scalars immediately after restore.
        for i in 0..NUM_BODIES {
            assert_eq!(engine_a.state_ref().pos[i], engine_b.state_ref().pos[i]);
            assert_eq!(engine_a.state_ref().vel[i], engine_b.state_ref().vel[i]);
        }

        // Advance both engines identically (simulating continuous orbit across Epoch Wipe)
        // and verify trajectories remain bit-for-bit identical in 512-bit.
        engine_a.state.has_b_prev = false;
        engine_a.step_years(0.2).expect("step A");
        engine_b.step_years(0.2).expect("step B");

        for i in 0..NUM_BODIES {
            assert_eq!(
                engine_a.state_ref().pos[i],
                engine_b.state_ref().pos[i],
                "body {i} position diverged after archive round-trip"
            );
            assert_eq!(
                engine_a.state_ref().vel[i],
                engine_b.state_ref().vel[i],
                "body {i} velocity diverged after archive round-trip"
            );
        }
    }

    #[test]
    fn topocentric_east_vs_west_hemisphere_projection_and_flying_star_identity() {
        let engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");

        // Equatorial antipodal sites: 0 deg N, 0 deg E vs 0 deg N, 180 deg E.
        // At equator, antipodal zenith vectors satisfy U_west = -U_east exactly,
        // so every star's elevation must be strictly negated (opposite day/night hemispheres).
        let east_site = ObserverSite {
            settlement_id: "east-basin".to_string(),
            latitude_deg: 0.0,
            longitude_deg: 30.0,
        };
        let west_site = ObserverSite {
            settlement_id: "west-rift".to_string(),
            latitude_deg: 0.0,
            longitude_deg: -150.0,
        };

        let (east_snap, east_diag) = engine.project_sky(
            0,
            0,
            &east_site,
            EraClassification::StableEra,
            CatastropheKind::None,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );
        let (west_snap, west_diag) = engine.project_sky(
            0,
            0,
            &west_site,
            EraClassification::StableEra,
            CatastropheKind::None,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );

        // Canonical Flying Star conservation law: Visible Suns + Flying Stars = 3.
        assert_eq!(east_diag.near_sun_count + east_diag.flying_star_count, 3);
        assert_eq!(west_diag.near_sun_count + west_diag.flying_star_count, 3);
        assert_eq!(east_diag.near_sun_count, 1, "Civ #000 starts with 1 near sun");
        assert_eq!(
            east_diag.flying_star_count, 2,
            "Civ #000 starts with 2 flying stars"
        );

        // Verify antipodal opposite elevations and distinct day/night radiative flux.
        for i in 0..3 {
            let sum_el = east_snap.stars[i].elevation_rad + west_snap.stars[i].elevation_rad;
            assert!(
                sum_el.abs() < 1e-5,
                "antipodal equatorial elevations for star {i} must cancel, got {} and {}",
                east_snap.stars[i].elevation_rad,
                west_snap.stars[i].elevation_rad
            );
            assert!(east_snap.stars[i].azimuth_rad >= 0.0);
            assert!(east_snap.stars[i].azimuth_rad <= std::f32::consts::TAU + 1e-5);
        }

        // Verify SolarCorona disc angular diameter is far larger than collapsed FlyingStar core.
        let near_star = east_snap
            .stars
            .iter()
            .find(|s| s.polarization_state == PolarizationState::SolarCorona)
            .expect("one near sun");
        let flying_star = east_snap
            .stars
            .iter()
            .find(|s| s.polarization_state == PolarizationState::FlyingStar)
            .expect("one flying star");
        assert!(
            near_star.angular_diameter_rad > flying_star.angular_diameter_rad * 20.0,
            "Flying Star angular diameter must collapse across R_c"
        );

        // Effective gravity downward component near -9.81 m/s^2 (reduced slightly at equator
        // by centrifugal force ~0.034 m/s^2).
        assert!(
            (east_snap.effective_gravity_vec[2] - (-9.776)).abs() < 0.1,
            "unexpected equatorial gravity Z: {}",
            east_snap.effective_gravity_vec[2]
        );
    }

    #[test]
    fn tri_solar_syzygy_tidal_lift_and_eclipse_blind_spot() {
        let mut engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        // Arrange a synthetic close Tri-Solar Syzygy aligned directly along the planet's zenith
        // to verify exact 3D quadrupolar tidal lift and Civ #184 solar eclipse detection.
        engine.state.pos[PLANET_IDX] = Vec3::zero();
        engine.state.spin_angle_rad = Fp512::zero();

        // Site at lat=0, lon=0 -> Up = x0 = (1, 0, 0).
        let site = ObserverSite {
            settlement_id: "syzygy-test".to_string(),
            latitude_deg: 0.0,
            longitude_deg: 0.0,
        };

        // Place all 3 stars along +X (directly overhead!) near Roche range:
        // Star 0 at 0.015 AU, Star 1 at 0.030 AU (eclipsed behind Star 0!), Star 2 at 0.050 AU.
        engine.state.pos[0] = Vec3::new(Fp512::from_f64(0.015), Fp512::zero(), Fp512::zero());
        engine.state.pos[1] = Vec3::new(Fp512::from_f64(0.030), Fp512::zero(), Fp512::zero());
        engine.state.pos[2] = Vec3::new(Fp512::from_f64(0.050), Fp512::zero(), Fp512::zero());

        let (snap, diag) = engine.project_sky(
            184,
            184,
            &site,
            EraClassification::ChaoticEra,
            CatastropheKind::TriSolarSyzygy,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );

        assert!(
            diag.max_colinearity_cos > 0.999999,
            "collinear syzygy must yield colinearity cos ~ 1.0, got {}",
            diag.max_colinearity_cos
        );
        assert_eq!(
            diag.eclipsed_count, 2,
            "both rear stars in exact syzygy must be occluded behind the foreground sun"
        );
        assert!(!snap.stars[0].eclipsed);
        assert!(snap.stars[1].eclipsed);
        assert!(snap.stars[2].eclipsed);

        // Downward gravity must be visibly reduced by constructive quadrupolar tidal lift!
        assert!(
            snap.effective_gravity_vec[2] > -9.65,
            "expected strong upward tidal lift during close Tri-Solar Syzygy, got g_z = {}",
            snap.effective_gravity_vec[2]
        );
    }

    #[test]
    fn stationary_flying_star_omen_detection() {
        let mut engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        engine.state.pos[PLANET_IDX] = Vec3::zero();
        engine.state.vel[PLANET_IDX] = Vec3::zero();

        // Place Star 0 beyond R_c (3.0 AU along +X) rushing radially straight at the planet
        // with zero transverse velocity ("飞星不动").
        engine.state.pos[0] = Vec3::new(Fp512::from_f64(3.0), Fp512::zero(), Fp512::zero());
        engine.state.vel[0] = Vec3::new(Fp512::from_f64(-8.0), Fp512::zero(), Fp512::zero());

        let site = ObserverSite {
            settlement_id: "watch-tower".to_string(),
            latitude_deg: 20.0,
            longitude_deg: 10.0,
        };
        let (snap, diag) = engine.project_sky(
            191,
            191,
            &site,
            EraClassification::ChaoticEra,
            CatastropheKind::GreatRip,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );

        assert_eq!(snap.stars[0].polarization_state, PolarizationState::FlyingStar);
        assert!(snap.stars[0].stationary_omen);
        assert!(diag.stationary_flying_star_detected);
        assert!(snap.stars[0].transverse_angular_vel < 1e-12);
    }

    #[test]
    fn from_entropy_produces_distinct_valid_universes() {
        let u1 = ChaosEngine512::from_entropy();
        let u2 = ChaosEngine512::from_entropy();
        assert_ne!(u1.seed_fingerprint_hex, u2.seed_fingerprint_hex);
        assert_ne!(u1.planet_pos_fp512(), u2.planet_pos_fp512());
    }

    #[test]
    fn projection_initializes_v020_default_telemetry_fields() {
        let engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        let site = ObserverSite {
            settlement_id: "east-basin".to_string(),
            latitude_deg: 34.2,
            longitude_deg: 108.9,
        };
        let (snap, _diag) = engine.project_sky(
            0,
            0,
            &site,
            EraClassification::StableEra,
            CatastropheKind::None,
            AtmosphericSnowPhase::None,
            1.0,
            false,
        );
        assert_eq!(snap.exodus_ships_completed, 0);
        assert!(!snap.exodus_fleet_ignited);
        assert!(snap.calendar_forecast.is_none());
        assert_eq!(snap.discovered_monolith_count, 0);
        assert_eq!(snap.unexcavated_monolith_count, 0);
    }

    #[test]
    fn ephemeris_forecast_precision_tiers_8_16_32_64_and_curve_length() {
        assert_eq!(normalize_precision_bits(4), 8);
        assert_eq!(normalize_precision_bits(8), 8);
        assert_eq!(normalize_precision_bits(12), 16);
        assert_eq!(normalize_precision_bits(16), 16);
        assert_eq!(normalize_precision_bits(24), 32);
        assert_eq!(normalize_precision_bits(32), 32);
        assert_eq!(normalize_precision_bits(48), 64);
        assert_eq!(normalize_precision_bits(64), 64);

        let engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        let site = ObserverSite {
            settlement_id: "zhaoge-gnomon".to_string(),
            latitude_deg: 34.2,
            longitude_deg: 108.9,
        };

        let f8 = engine.compile_surface_ephemeris_forecast(&site, 8, None);
        let f16 = engine.compile_surface_ephemeris_forecast(&site, 16, None);
        let f32 = engine.compile_surface_ephemeris_forecast(&site, 32, None);
        let f64_ref = engine.compile_surface_ephemeris_forecast(&site, 64, None);

        for (bits, fc) in [(8, &f8), (16, &f16), (32, &f32), (64, &f64_ref)] {
            assert_eq!(fc.precision_bits, bits);
            assert!((fc.horizon_days - 30.0).abs() < 1e-6);
            assert_eq!(fc.predicted_temp_kelvin_curve.len(), 12);
            assert!(fc.chaos_divergence_index.is_finite());
            assert!(fc.chaos_divergence_index >= 0.0);
            assert!(!fc.eclipse_blind_spot_risk);
            assert_eq!(fc.predicted_era, EraClassification::StableEra);
            for &t in &fc.predicted_temp_kelvin_curve {
                assert!(
                    t.is_finite() && (250.0..=335.0).contains(&t),
                    "Civ #000 {bits}-bit forecast temperature {t} K left habitable band"
                );
            }
        }

        // 8-bit fixed-point quantization must deviate noticeably more from 64-bit than 32-bit does.
        let diff_8_vs_64: f32 = f8
            .predicted_temp_kelvin_curve
            .iter()
            .zip(f64_ref.predicted_temp_kelvin_curve.iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        let diff_32_vs_64: f32 = f32
            .predicted_temp_kelvin_curve
            .iter()
            .zip(f64_ref.predicted_temp_kelvin_curve.iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        assert!(
            diff_8_vs_64 > diff_32_vs_64,
            "8-bit forecast drift ({diff_8_vs_64}) must exceed 32-bit drift ({diff_32_vs_64})"
        );
    }

    #[test]
    fn ephemeris_forecast_civ184_eclipse_blind_spot_omits_hidden_star() {
        let mut engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        engine.state.pos[PLANET_IDX] = Vec3::zero();
        engine.state.vel[PLANET_IDX] = Vec3::zero();
        engine.state.spin_angle_rad = Fp512::zero();
        engine.global_temp_kelvin = 290.0;

        let site = ObserverSite {
            settlement_id: "xianyang-qin1".to_string(),
            latitude_deg: 0.0,
            longitude_deg: 0.0,
        };

        // Place Star 0 at 0.65 AU along +X, Star 1 directly behind it at 0.78 AU (exact eclipse),
        // and Star 2 far away as a Flying Star at 4.2 AU along +Y.
        engine.state.pos[0] = Vec3::new(Fp512::from_f64(0.65), Fp512::zero(), Fp512::zero());
        engine.state.pos[1] = Vec3::new(Fp512::from_f64(0.78), Fp512::zero(), Fp512::zero());
        engine.state.pos[2] = Vec3::new(Fp512::zero(), Fp512::from_f64(4.20), Fp512::zero());
        engine.state.vel[0] = Vec3::new(Fp512::zero(), Fp512::from_f64(7.6), Fp512::zero());
        engine.state.vel[1] = Vec3::new(Fp512::zero(), Fp512::from_f64(6.9), Fp512::zero());
        engine.state.vel[2] = Vec3::new(Fp512::from_f64(-2.5), Fp512::zero(), Fp512::zero());

        let fc_eclipsed = engine.compile_surface_ephemeris_forecast(&site, 16, None);
        assert!(
            fc_eclipsed.eclipse_blind_spot_risk,
            "exact eclipse must trigger Civ #184 blind spot risk"
        );
        assert_eq!(fc_eclipsed.predicted_era, EraClassification::ChaoticEra);

        // Near-collinear blind spot: offset Star 1 by 1.0 * foreground_ang_diam (~0.015 rad),
        // outside the exact eclipse disc (0.5 * ang_diam) yet inside 1.5 * ang_diam glare zone.
        let near_offset_y = 0.78 * 0.014;
        engine.state.pos[1] = Vec3::new(
            Fp512::from_f64((0.78_f64 * 0.78 - near_offset_y * near_offset_y).sqrt()),
            Fp512::from_f64(near_offset_y),
            Fp512::zero(),
        );
        let fc_near_collinear = engine.compile_surface_ephemeris_forecast(&site, 16, None);
        assert!(
            fc_near_collinear.eclipse_blind_spot_risk,
            "near-collinear star within 1.5 * foreground angular diameter must trigger blind spot"
        );

        // Now move Star 1 cleanly out of the blind spot (10 deg off-axis at the exact same 0.78 AU).
        let clear_angle = 10.0_f64.to_radians();
        engine.state.pos[1] = Vec3::new(
            Fp512::from_f64(0.78 * clear_angle.cos()),
            Fp512::from_f64(0.78 * clear_angle.sin()),
            Fp512::zero(),
        );
        let fc_clear = engine.compile_surface_ephemeris_forecast(&site, 16, None);
        assert!(
            !fc_clear.eclipse_blind_spot_risk,
            "well-separated star must not trigger eclipse blind spot"
        );

        // Because the occluded forecast omitted Star 1's radiative flux & gravity, the clear
        // 3-star forecast must predict a substantially hotter terminal temperature!
        let eclipsed_end_t = *fc_eclipsed.predicted_temp_kelvin_curve.last().expect("12 pts");
        let clear_end_t = *fc_clear.predicted_temp_kelvin_curve.last().expect("12 pts");
        assert!(
            clear_end_t > eclipsed_end_t + 10.0,
            "omitting hidden star should predict cooler sky ({eclipsed_end_t} K) than clear 2-sun sky ({clear_end_t} K)"
        );
    }

    #[test]
    fn ephemeris_forecast_chaos_divergence_index_and_lyapunov_proof() {
        let mut engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        // Integrate through 0.5 years of chaotic 4-body motion so Benettin FTLE > 0.
        for _ in 0..5 {
            engine.step_years(0.1).expect("integrate chaotic arc");
        }
        let site = ObserverSite {
            settlement_id: "civ192-pendulum".to_string(),
            latitude_deg: 28.0,
            longitude_deg: 115.0,
        };

        // Construct a prior forecast from 15 days ago that predicted 288 K while current sky
        // deviated by 67.5 K (normalized empirical divergence = 67.5 / 45.0 = 1.5).
        let actual_site_t = engine.global_temp_kelvin
            * (0.88 + 0.12 * 28.0_f64.to_radians().cos()).powf(0.25);
        let stale_prior = CalendarForecastSnapshot {
            precision_bits: 16,
            horizon_days: 30.0,
            predicted_era: EraClassification::StableEra,
            predicted_temp_kelvin_curve: vec![(actual_site_t - 67.5) as f32; 12],
            eclipse_blind_spot_risk: false,
            chaos_divergence_index: 0.0,
            generated_sim_time_years: engine.sim_time_years() - 15.0 / 365.25,
        };

        // 16-bit forecast sees ONLY empirical divergence (~1.5), not the Lyapunov proof term.
        let fc16_with_prior =
            engine.compile_surface_ephemeris_forecast(&site, 16, Some(&stale_prior));
        assert!(
            (fc16_with_prior.chaos_divergence_index - 1.5).abs() < 0.05,
            "expected ~1.5 empirical divergence, got {}",
            fc16_with_prior.chaos_divergence_index
        );

        let fc16_no_prior = engine.compile_surface_ephemeris_forecast(&site, 16, None);
        assert_eq!(fc16_no_prior.chaos_divergence_index, 0.0);

        // 64-bit supercomputer forecast across chaotic encounters registers Lyapunov amplification
        // >= 1.0 even without a stale prior forecast, proving three-body chaos (lambda > 0).
        let fc64 = engine.compile_surface_ephemeris_forecast(&site, 64, None);
        assert!(
            fc64.chaos_divergence_index >= 1.0,
            "expected 64-bit chaotic forecast divergence >= 1.0 (lambda = {}), got {}",
            engine.state.local_lyapunov_estimate,
            fc64.chaos_divergence_index
        );
    }

    #[test]
    fn long_horizon_confinement_guard_turns_back_hyperbolic_excursion_and_conserves_invariants() {
        let mut engine = ChaosEngine512::from_seed_hex(TEST_SEED_HEX).expect("seed init");
        engine.set_yarkovsky_enabled(false);

        // Launch the planet outward past 12 AU at strong hyperbolic escape speed (8.0 AU/yr,
        // far above Newtonian escape speed ~4.4 AU/yr at 12 AU) so without the confinement guard
        // it would flee past 28+ AU and eventually 100 AU Eternal Night forever.
        engine.state.pos[PLANET_IDX] =
            Vec3::new(Fp512::from_f64(12.0), Fp512::from_f64(1.0), Fp512::zero());
        engine.state.vel[PLANET_IDX] =
            Vec3::new(Fp512::from_f64(8.0), Fp512::from_f64(1.5), Fp512::zero());
        recenter_barycenter(&mut engine.state);
        engine.state.has_b_prev = false;

        let e0 = total_mechanical_energy(engine.state_ref());
        let p0 = total_linear_momentum(engine.state_ref());
        let l0 = total_angular_momentum(engine.state_ref());
        let l0_norm = l0.norm();

        let mut max_planet_r = 0.0f64;
        let mut turned_back_inside_14 = false;
        let mut reached_outer_zone = false;

        for _ in 0..25 {
            engine.step_years(0.1).expect("integrate confined excursion");
            let r = engine.planet_pos_fp512().norm().to_f64();
            max_planet_r = max_planet_r.max(r);
            if r > CONFINEMENT_INNER_RADIUS_AU {
                reached_outer_zone = true;
            }
            if reached_outer_zone && r < CONFINEMENT_INNER_RADIUS_AU {
                turned_back_inside_14 = true;
            }
        }

        assert!(
            reached_outer_zone,
            "hyperbolic planet should cross 14 AU boundary, max_r = {max_planet_r}"
        );
        assert!(
            max_planet_r < 21.0,
            "smooth confinement guard must curb hyperbolic ejection near 18 AU, got max_r = {max_planet_r}"
        );
        assert!(
            turned_back_inside_14,
            "hyperbolic planet must smoothly curve back inside 14 AU toward the triple-star arena"
        );

        // Verify exact 512-bit conservation of Energy, Linear Momentum, and Angular Momentum
        // across the C^3 boundary transition!
        let e1 = total_mechanical_energy(engine.state_ref());
        let p1 = total_linear_momentum(engine.state_ref());
        let l1 = total_angular_momentum(engine.state_ref());

        let rel_energy_err = (&(&e1 - &e0).abs() / &e0.abs()).to_f64();
        let lin_mom_drift = p1.sub(&p0).norm().to_f64();
        let rel_ang_mom_err = (&l1.sub(&l0).norm() / &l0_norm).to_f64();

        assert!(
            rel_energy_err < 1e-18,
            "confinement energy drift {rel_energy_err:e} exceeded 1e-18"
        );
        assert!(
            lin_mom_drift < 1e-22,
            "confinement linear momentum drift {lin_mom_drift:e} exceeded 1e-22"
        );
        assert!(
            rel_ang_mom_err < 1e-18,
            "confinement angular momentum drift {rel_ang_mom_err:e} exceeded 1e-18"
        );
    }
}
