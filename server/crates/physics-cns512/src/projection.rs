//! Fog-of-Astrophysics topocentric celestial projector, atmospheric polarization
//! collapse law (`Visible Suns + Flying Stars = 3`), solar occultation detector,
//! thermal inertia surface model, and 3D quadrupolar tidal gravity tensor.

use crate::fp512::{Fp512, Vec3};
use crate::integrator::{
    tables, NBodyState512, AU_METERS_F64, PLANET_IDX, PLANET_RADIUS_METERS_F64,
    PLANET_SIDEREAL_DAY_SECS_F64, SOLAR_LUMINOSITY_WATTS_F64,
};
use crate::{ObserverSite, SurfacePhysicsDiagnostics};
use protocol_wire::{
    AtmosphericSnowPhase, CatastropheKind, EraClassification, PolarizationState,
    SkyObservationSnapshot, StellarOpticalBody,
};

/// Critical atmospheric polarization distance R_c in AU.
/// Beyond R_c, the outer gaseous solar corona becomes optically transparent and the star
/// collapses into a point-like Flying Star core.
pub const CRITICAL_POLARIZATION_DISTANCE_AU: f64 = 1.85;

/// Critical transverse angular velocity (rad/s) below which an approaching Flying Star
/// triggers the "stationary flying star" ("飞星不动") radial-impact omen.
pub const STATIONARY_OMEN_OMEGA_T_RAD_S: f64 = 2.0e-8;

/// Minimum radial approach speed (m/s) required to flag `stationary_omen`.
pub const STATIONARY_OMEN_MIN_APPROACH_M_S: f64 = 500.0;

/// Stefan-Boltzmann constant (W m^-2 K^-4).
pub(crate) const STEFAN_BOLTZMANN: f64 = 5.670_374_419e-8;

/// Cosmic microwave background deep-space radiative floor (K).
pub(crate) const DEEP_SPACE_BG_TEMP_K: f64 = 2.725;

/// Effective infrared emissivity calibrated so 1361 W/m^2 at albedo 0.30 yields ~288.15 K.
pub(crate) const EFFECTIVE_IR_EMISSIVITY: f64 = 0.612;

/// Planetary surface thermal heat capacity per unit area (J m^-2 K^-1).
/// Gives ~18-day thermal inertia timescale for the global ocean-crust reservoir.
pub(crate) const PLANETARY_HEAT_CAPACITY_J_M2_K: f64 = 1.8e8;

/// Standard planetary surface gravity magnitude (m/s^2).
const PLANET_SURFACE_GRAVITY_M_S2: f64 = 9.81;

/// Solar constant at 1 AU for L = 1 L_sun (W/m^2).
pub(crate) const SOLAR_CONSTANT_1AU_WM2: f64 =
    SOLAR_LUMINOSITY_WATTS_F64 / (4.0 * std::f64::consts::PI * AU_METERS_F64 * AU_METERS_F64);

/// Standard gravitational parameter G * M_sun (m^3 / s^2).
const GM_SUN_SI: f64 = 1.327_124_4e20;

/// Computes total instantaneous bolometric irradiance arriving at the planet (W/m^2).
pub fn planetary_total_irradiance_wm2(state: &NBodyState512) -> f64 {
    let p_pos = &state.pos[PLANET_IDX];
    let mut total = 0.0;
    for i in 0..3 {
        let d_au = state.pos[i].sub(p_pos).norm().to_f64().max(1e-4);
        let l_sol = state.stars[i].luminosity_solar.to_f64();
        total += SOLAR_CONSTANT_1AU_WM2 * l_sol / (d_au * d_au);
    }
    total
}

/// Computes global radiative equilibrium temperature (K) for a given total irradiance and albedo.
pub fn global_equilibrium_temp_kelvin(total_irradiance_wm2: f64, albedo: f64) -> f64 {
    let absorbed = 0.25 * (1.0 - albedo.clamp(0.0, 0.98)) * total_irradiance_wm2.max(0.0);
    let t4 = DEEP_SPACE_BG_TEMP_K.powi(4) + absorbed / (EFFECTIVE_IR_EMISSIVITY * STEFAN_BOLTZMANN);
    t4.powf(0.25).max(DEEP_SPACE_BG_TEMP_K)
}

/// Advances the planetary global thermal reservoir temperature across `delta_years` using an
/// unconditionally stable semi-implicit radiative relaxation step.
pub fn step_global_temperature_kelvin(
    current_temp_k: f64,
    state: &NBodyState512,
    delta_years: f64,
) -> f64 {
    if delta_years <= 0.0 || !delta_years.is_finite() {
        return current_temp_k.max(DEEP_SPACE_BG_TEMP_K);
    }
    let dt_secs = delta_years * crate::integrator::YEAR_SECONDS_F64;
    let total_flux = planetary_total_irradiance_wm2(state);
    let albedo = state.planet_albedo.to_f64();
    let t_eq = global_equilibrium_temp_kelvin(total_flux, albedo);

    // Linearized radiative relaxation time tau = C / (4 * eps * sigma * T_ref^3)
    let t_ref = current_temp_k.max(t_eq).max(40.0);
    let k_rad = 4.0 * EFFECTIVE_IR_EMISSIVITY * STEFAN_BOLTZMANN * t_ref.powi(3);
    let tau_secs = (PLANETARY_HEAT_CAPACITY_J_M2_K / k_rad).max(600.0);

    // Exact exponential relaxation toward instantaneous equilibrium: never overshoots or goes NaN.
    let decay = (-dt_secs / tau_secs).exp();
    let next = t_eq + (current_temp_k - t_eq) * decay;
    next.clamp(DEEP_SPACE_BG_TEMP_K, 25_000.0)
}

/// Builds the local topocentric right-handed ENU (East, North, Up) basis in inertial 512-bit coords.
fn build_topocentric_enu(state: &NBodyState512, site: &ObserverSite) -> (Vec3, Vec3, Vec3) {
    let tab = tables();
    let p_hat = &tab.spin_axis;

    // Reference equatorial axis x0 = (1, 0, 0) is orthogonal to p_hat = (0, sin(eps), cos(eps)).
    let x0 = Vec3::new(Fp512::one(), Fp512::zero(), Fp512::zero());
    let y0 = p_hat.cross(&x0);

    let spin = &state.spin_angle_rad;
    let cos_s = spin.cos();
    let sin_s = spin.sin();

    // Rotating body-fixed equatorial axes (e1 = prime meridian, e2 = 90 deg East).
    let e1 = x0.scale(&cos_s).add_scaled(&y0, &sin_s);
    let e2 = x0.scale(&(-&sin_s)).add_scaled(&y0, &cos_s);

    let deg_to_rad = &Fp512::pi() / &Fp512::from_u64(180);
    let lat = &Fp512::from_f64(site.latitude_deg.clamp(-90.0, 90.0)) * &deg_to_rad;
    let lon = &Fp512::from_f64(site.longitude_deg) * &deg_to_rad;

    let cos_lat = lat.cos();
    let sin_lat = lat.sin();
    let cos_lon = lon.cos();
    let sin_lon = lon.sin();

    let up = e1
        .scale(&(&cos_lat * &cos_lon))
        .add_scaled(&e2, &(&cos_lat * &sin_lon))
        .add_scaled(p_hat, &sin_lat);

    let east = e1.scale(&(-&sin_lon)).add_scaled(&e2, &cos_lon);
    let north = up.cross(&east);

    (east, north, up)
}

/// Projects a unit direction vector onto `(azimuth_rad, elevation_rad)` in local ENU coordinates.
fn direction_to_az_el(dir_hat: &Vec3, east: &Vec3, north: &Vec3, up: &Vec3) -> (f32, f32, f64, f64, f64) {
    let e = dir_hat.dot(east).to_f64();
    let n = dir_hat.dot(north).to_f64();
    let u = dir_hat.dot(up).to_f64().clamp(-1.0, 1.0);

    let el = u.asin();
    let mut az = e.atan2(n);
    if az < 0.0 {
        az += std::f64::consts::TAU;
    }
    (az as f32, el as f32, e, n, u)
}

/// Projects the internal 512-bit 4-body celestial state into a Fog-of-Astrophysics
/// `SkyObservationSnapshot` and server-internal `SurfacePhysicsDiagnostics`.
#[allow(clippy::too_many_arguments)]
pub fn project_sky_observation(
    state: &NBodyState512,
    global_temp_kelvin: f64,
    giant_moon_present: bool,
    giant_moon_phase_rad: f64,
    epoch_id: u64,
    civ_number: u64,
    server_tick: u64,
    site: &ObserverSite,
    era: EraClassification,
    active_catastrophe: CatastropheKind,
    snow_phase: AtmosphericSnowPhase,
    time_compression_factor: f64,
    exit_portal_active: bool,
) -> (SkyObservationSnapshot, SurfacePhysicsDiagnostics) {
    let tab = tables();
    let (east, north, up) = build_topocentric_enu(state, site);

    let p_pos = &state.pos[PLANET_IDX];
    let p_vel = &state.vel[PLANET_IDX];
    let planet_mass_solar = state.masses[PLANET_IDX].to_f64();

    let mut dir_hats: [Vec3; 3] = std::array::from_fn(|_| Vec3::zero());
    let mut dists_au = [0.0f64; 3];
    let mut ang_diams = [0.0f64; 3];
    let mut enu_comps = [(0.0f64, 0.0f64, 0.0f64); 3];
    let mut az_els = [(0.0f32, 0.0f32); 3];
    let mut pol_states = [PolarizationState::FlyingStar; 3];
    let mut apparent_mags = [0.0f32; 3];
    let mut omega_ts = [0.0f32; 3];
    let mut stationary_omens = [false; 3];

    let mut min_star_distance_au = f64::INFINITY;
    let mut near_sun_count: u8 = 0;
    let mut flying_star_count: u8 = 0;
    let mut roche_ratio_max = 0.0f64;

    for i in 0..3 {
        let rel_pos = state.pos[i].sub(p_pos);
        let d_fp = rel_pos.norm();
        let d_au = d_fp.to_f64().max(1e-7);
        let d_m = d_au * AU_METERS_F64;
        dists_au[i] = d_au;
        min_star_distance_au = min_star_distance_au.min(d_au);

        let inv_d = &Fp512::one() / &d_fp.max(&Fp512::from_str_dec("1e-12").expect("d floor"));
        let s_hat = rel_pos.scale(&inv_d);
        let (az, el, e, n, u) = direction_to_az_el(&s_hat, &east, &north, &up);
        dir_hats[i] = s_hat.clone();
        enu_comps[i] = (e, n, u);
        az_els[i] = (az, el);

        // Flying Star Polarization Collapse Law across R_c = 1.85 AU.
        let (pol, radius_au, pol_mag_offset) = if d_au <= CRITICAL_POLARIZATION_DISTANCE_AU {
            near_sun_count += 1;
            (
                PolarizationState::SolarCorona,
                state.stars[i].corona_radius_au.to_f64(),
                0.0,
            )
        } else {
            flying_star_count += 1;
            (
                PolarizationState::FlyingStar,
                state.stars[i].core_radius_au.to_f64(),
                // Transparent outer gaseous envelope drops apparent visual brilliance into
                // point-like Flying Star brightness while preserving inverse-square scaling.
                14.5,
            )
        };
        pol_states[i] = pol;

        let sin_half = (radius_au / d_au).clamp(1e-9, 0.999_999);
        let ang_diam = 2.0 * sin_half.asin();
        ang_diams[i] = ang_diam;

        let l_sol = state.stars[i].luminosity_solar.to_f64().max(1e-6);
        let flux_ratio = l_sol / (d_au * d_au);
        let mag = -26.74 - 2.5 * flux_ratio.log10() + pol_mag_offset;
        apparent_mags[i] = mag as f32;

        // Transverse angular velocity omega_t = ||v_perp|| / d_m (rad/s) and radial velocity.
        let rel_vel_au_yr = state.vel[i].sub(p_vel);
        let rel_vel_m_s = rel_vel_au_yr.scale(&tab.au_per_yr_to_m_per_s);
        let v_rad_m_s = rel_vel_m_s.dot(&s_hat).to_f64();
        let v_perp = rel_vel_m_s.add_scaled(&s_hat, &Fp512::from_f64(-v_rad_m_s));
        let v_perp_m_s = v_perp.norm().to_f64();
        let omega_t = v_perp_m_s / d_m;
        omega_ts[i] = omega_t as f32;

        // Stationary Flying Star omen ("飞星不动"): approaching while angular motion freezes.
        stationary_omens[i] = pol == PolarizationState::FlyingStar
            && v_rad_m_s < -STATIONARY_OMEN_MIN_APPROACH_M_S
            && omega_t < STATIONARY_OMEN_OMEGA_T_RAD_S;

        // Exact Roche limit d_Roche = 2.44 * R_p * (M_star / M_planet)^(1/3).
        let star_mass_solar = state.masses[i].to_f64();
        let d_roche_m =
            2.44 * PLANET_RADIUS_METERS_F64 * (star_mass_solar / planet_mass_solar).cbrt();
        let d_roche_au = d_roche_m / AU_METERS_F64;
        roche_ratio_max = roche_ratio_max.max(d_roche_au / d_au);
    }

    // Detect solar occultation/eclipse (Civ #184 eclipse blind spot).
    let mut eclipsed = [false; 3];
    for i in 0..3 {
        for j in 0..3 {
            if i == j || dists_au[j] >= dists_au[i] {
                continue;
            }
            let cos_sep = dir_hats[i].dot(&dir_hats[j]).to_f64().clamp(-1.0, 1.0);
            let ang_sep = cos_sep.acos();
            if ang_sep < 0.5 * ang_diams[j] {
                eclipsed[i] = true;
                break;
            }
        }
    }
    let eclipsed_count = eclipsed.iter().filter(|&&e| e).count() as u8;

    // Tri-solar colinearity cosine: approaches 1.0 if and only if all 3 suns align along
    // a single straight line through the planet.
    let c01 = dir_hats[0].dot(&dir_hats[1]).to_f64().abs().clamp(0.0, 1.0);
    let c02 = dir_hats[0].dot(&dir_hats[2]).to_f64().abs().clamp(0.0, 1.0);
    let c12 = dir_hats[1].dot(&dir_hats[2]).to_f64().abs().clamp(0.0, 1.0);
    let max_colinearity_cos = c01.min(c02).min(c12);

    // Local surface radiative flux (W/m^2), accounting for elevation cosine and eclipse shadowing.
    let mut local_flux_wm2 = 0.0f64;
    for i in 0..3 {
        let sin_el = enu_comps[i].2;
        if sin_el > 0.0 {
            let l_sol = state.stars[i].luminosity_solar.to_f64();
            let d_au = dists_au[i];
            let eclipse_factor = if eclipsed[i] { 0.08 } else { 1.0 };
            local_flux_wm2 +=
                SOLAR_CONSTANT_1AU_WM2 * l_sol / (d_au * d_au) * sin_el * eclipse_factor;
        }
    }

    // Local site temperature blends global thermal reservoir with local diurnal insolation.
    let albedo = state.planet_albedo.to_f64();
    let local_absorbed = (1.0 - albedo.clamp(0.0, 0.98)) * local_flux_wm2;
    let local_diurnal_eq = (DEEP_SPACE_BG_TEMP_K.powi(4)
        + local_absorbed / (EFFECTIVE_IR_EMISSIVITY * STEFAN_BOLTZMANN))
        .powf(0.25);
    let local_temp_kelvin =
        (0.68 * global_temp_kelvin + 0.32 * local_diurnal_eq).clamp(DEEP_SPACE_BG_TEMP_K, 25_000.0);

    // 3D effective gravity in local ENU frame:
    // planetary gravity + rotational centrifugal + exact 3D quadrupolar stellar tidal tensor.
    let lat_rad = site.latitude_deg.clamp(-90.0, 90.0).to_radians();
    let omega_spin = std::f64::consts::TAU / PLANET_SIDEREAL_DAY_SECS_F64;
    let cent_base = omega_spin * omega_spin * PLANET_RADIUS_METERS_F64;

    let mut g_east = 0.0f64;
    let mut g_north = -cent_base * lat_rad.cos() * lat_rad.sin();
    let mut g_up = -PLANET_SURFACE_GRAVITY_M_S2 + cent_base * lat_rad.cos() * lat_rad.cos();

    for i in 0..3 {
        let m_sol = state.masses[i].to_f64();
        let d_m = dists_au[i] * AU_METERS_F64;
        let tidal_coeff = (GM_SUN_SI * m_sol * PLANET_RADIUS_METERS_F64) / (d_m * d_m * d_m);
        let (e, n, u) = enu_comps[i];
        // a_tidal = (GM R_p / d^3) * (3 * (U . s_hat) * s_hat - U)
        g_east += tidal_coeff * (3.0 * u * e);
        g_north += tidal_coeff * (3.0 * u * n);
        g_up += tidal_coeff * (3.0 * u * u - 1.0);
    }

    // Giant Moon topocentric coordinates (formed after Civ #191 Great Rip).
    let (giant_moon_azimuth_rad, giant_moon_elevation_rad) = if giant_moon_present {
        let p_hat = &tab.spin_axis;
        let x0 = Vec3::new(Fp512::one(), Fp512::zero(), Fp512::zero());
        let y0 = p_hat.cross(&x0);
        // Slightly inclined prograde equatorial orbit around the planet.
        let inc = Fp512::from_f64(0.12);
        let phi = Fp512::from_f64(giant_moon_phase_rad);
        let moon_dir = x0
            .scale(&phi.cos())
            .add_scaled(&y0, &(&phi.sin() * &inc.cos()))
            .add_scaled(p_hat, &(&phi.sin() * &inc.sin()));
        let moon_hat = moon_dir.normalize().unwrap_or(x0);
        let (maz, mel, _, _, _) = direction_to_az_el(&moon_hat, &east, &north, &up);
        (maz, mel)
    } else {
        (0.0, 0.0)
    };

    let stars = std::array::from_fn(|i| StellarOpticalBody {
        star_index: i as u8,
        azimuth_rad: az_els[i].0,
        elevation_rad: az_els[i].1,
        angular_diameter_rad: ang_diams[i] as f32,
        apparent_magnitude: apparent_mags[i],
        polarization_state: pol_states[i],
        transverse_angular_vel: omega_ts[i],
        eclipsed: eclipsed[i],
        stationary_omen: stationary_omens[i],
    });

    let snapshot = SkyObservationSnapshot {
        epoch_id,
        civ_number,
        server_tick,
        sim_time_years: state.sim_time_yr.to_f64(),
        settlement_id: site.settlement_id.clone(),
        observer_lat_deg: site.latitude_deg as f32,
        observer_lon_deg: site.longitude_deg as f32,
        surface_radiative_flux_wm2: local_flux_wm2 as f32,
        surface_temp_kelvin: local_temp_kelvin as f32,
        effective_gravity_vec: [g_east as f32, g_north as f32, g_up as f32],
        stars,
        era,
        active_catastrophe,
        snow_phase,
        giant_moon_present,
        giant_moon_azimuth_rad,
        giant_moon_elevation_rad,
        time_compression_factor,
        exit_portal_active,
        exodus_ships_completed: 0,
        exodus_fleet_ignited: false,
        calendar_forecast: None,
        discovered_monolith_count: 0,
        unexcavated_monolith_count: 0,
    };

    let diagnostics = SurfacePhysicsDiagnostics {
        min_star_distance_au,
        near_sun_count,
        flying_star_count,
        eclipsed_count,
        max_colinearity_cos,
        roche_ratio_max,
        stationary_flying_star_detected: stationary_omens.iter().any(|&b| b),
        local_lyapunov_estimate: state.local_lyapunov_estimate,
    };

    (snapshot, diagnostics)
}
