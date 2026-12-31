//! Unrestricted 4-body 512-bit chaotic gravitational integrator (IAS15 Gauss-Radau)
//! with Yarkovsky anisotropic thermal radiation recoil and Benettin variational
//! Lyapunov tangent tracking.
//!
//! Astronomical unit system used internally (all scalars in 512-bit `Fp512`):
//! - Length: Astronomical Unit (1 AU = 149,597,870,700 m, exact IAU 2012)
//! - Time: Julian Year (1 yr = 31,557,600 s, exact)
//! - Mass: Solar Mass (M_sun; G * M_sun = 1.3271244e20 m^3 s^-2, IAU nominal)

use crate::fp512::{Fp512, Vec3};
use std::sync::OnceLock;

/// Number of gravitating bodies: 3 stars (indices 0..=2) + 1 surviving planet (index 3).
pub const NUM_BODIES: usize = 4;

/// Index of the surviving 12th planet inside the 4-body phase-space arrays.
pub const PLANET_IDX: usize = 3;

/// Exact IAU 2012 Astronomical Unit in meters.
pub const AU_METERS_F64: f64 = 149_597_870_700.0;

/// Exact Julian year in seconds (365.25 * 86,400).
pub const YEAR_SECONDS_F64: f64 = 31_557_600.0;

/// Nominal solar radius in meters (IAU 2015).
pub const SOLAR_RADIUS_METERS_F64: f64 = 695_700_000.0;

/// Nominal solar luminosity in watts (IAU 2015).
pub const SOLAR_LUMINOSITY_WATTS_F64: f64 = 3.828e26;

/// Nominal planetary radius in meters (Earth-class rocky world, g_0 = 9.81 m/s^2).
pub const PLANET_RADIUS_METERS_F64: f64 = 6_371_000.0;

/// Nominal planetary mass in solar masses (1.0 M_earth).
pub const PLANET_MASS_SOLAR_STR: &str = "3.00348959632e-6";

/// Planetary axial obliquity in radians (23.44 degrees).
pub const PLANET_OBLIQUITY_DEG_F64: f64 = 23.44;

/// Planetary sidereal spin period in seconds (24.0 hours).
pub const PLANET_SIDEREAL_DAY_SECS_F64: f64 = 86_400.0;

/// Inner barycentric radius (AU) below which Newtonian 4-body gravity is 100% pure.
pub const CONFINEMENT_INNER_RADIUS_AU: f64 = 14.0;

/// Escape-guard turnaround reference radius (AU) for 24/7 long-horizon orbital richness.
pub const CONFINEMENT_ESCAPE_GUARD_AU: f64 = 18.0;

/// Physical stellar metadata held strictly inside the server 512-bit black box.
#[derive(Clone, Debug)]
pub struct StarBodyParams {
    pub mass_solar: Fp512,
    pub luminosity_solar: Fp512,
    pub corona_radius_au: Fp512,
    pub core_radius_au: Fp512,
}

/// Complete 4-body 512-bit dynamical state plus variational shadow tangent state.
#[derive(Clone, Debug)]
pub struct NBodyState512 {
    pub pos: [Vec3; NUM_BODIES],
    pub vel: [Vec3; NUM_BODIES],
    pub masses: [Fp512; NUM_BODIES],
    pub stars: [StarBodyParams; 3],
    /// Planetary surface Bond albedo (512-bit, coupled into Yarkovsky thermal recoil).
    pub planet_albedo: Fp512,
    /// Planetary thermal lag phase angle in radians (512-bit, modulated by greenhouse exhaust).
    pub thermal_lag_rad: Fp512,
    /// Enables physical Yarkovsky anisotropic thermal radiation recoil on the planet.
    pub yarkovsky_enabled: bool,
    /// Planetary spin angle in radians.
    pub spin_angle_rad: Fp512,
    /// Planetary angular spin rate in rad/yr (can receive tiny monument micro-perturbations).
    pub spin_rate_rad_per_yr: Fp512,
    /// Current adaptive IAS15 substep size in years.
    pub dt_hint_yr: Fp512,
    /// Predicted IAS15 power-basis polynomial coefficients carried across accepted steps.
    pub b_prev: [[Vec3; NUM_BODIES]; 7],
    pub has_b_prev: bool,
    /// Benettin 24-component variational tangent state (positions and velocities).
    pub var_pos: [Vec3; NUM_BODIES],
    pub var_vel: [Vec3; NUM_BODIES],
    /// Running finite-time Lyapunov exponent estimate (1/yr).
    pub local_lyapunov_estimate: f64,
    /// Cumulative logarithmic stretching sum for Benettin FTLE convergence.
    pub lyapunov_log_sum: f64,
    /// Elapsed time accumulated into Lyapunov estimator (yr).
    pub lyapunov_elapsed_yr: f64,
    /// Simulation time in Julian years.
    pub sim_time_yr: Fp512,
}

/// Precomputed 512-bit constants and Gauss-Radau IAS15 quadrature tables.
pub struct Ias15Tables {
    /// 8 Gauss-Radau collocation nodes on [0, 1] with h[0] = 0, exact to 512 bits.
    pub h: [Fp512; 8],
    /// Reciprocal node differences r[n][j] = 1 / (h[n] - h[j]) for j < n.
    pub r_inv: [[Fp512; 8]; 8],
    /// Newton-to-power basis matrix c[j][k] (1 <= k <= j <= 7):
    /// h * prod_{m=1}^{j-1} (h - h_m) = sum_{k=1}^{j} c[j][k] * h^k.
    pub c: [[Fp512; 8]; 8],
    /// Exact binomial coefficients binom(k, m) for 0 <= m <= k <= 7.
    pub binom: [[Fp512; 8]; 8],
    /// Gravitational constant G in AU^3 / (M_sun * yr^2), exact to 512 bits.
    pub g_astro: Fp512,
    /// Conversion factor from m/s to AU/yr, exact to 512 bits.
    pub m_per_s_to_au_per_yr: Fp512,
    /// Conversion factor from AU/yr to m/s, exact to 512 bits.
    pub au_per_yr_to_m_per_s: Fp512,
    /// Physical Yarkovsky acceleration scale at 1 AU for L = 1 L_sun (in AU/yr^2).
    pub yarkovsky_accel_1au: Fp512,
    /// Softening radius threshold in AU (only active deep inside stellar core overlap).
    pub core_softening_au: Fp512,
    /// Planetary spin axis unit vector in barycentric inertial coordinates.
    pub spin_axis: Vec3,
    /// IAS15 step acceptance tolerance on ||b_7||_inf / ||a||_inf.
    pub step_tol: Fp512,
    /// IAS15 predictor-corrector convergence tolerance on ||db_7||_inf / ||a||_inf.
    pub iter_tol: Fp512,
    /// Variational tangent renormalization target norm delta_0 = 1e-30.
    pub var_norm_target: Fp512,
    /// Inner radius R_0 = 14.0 AU where the smooth C^3 bound-orbit confinement turns on.
    pub confinement_inner_au: Fp512,
    /// Quartic confinement stiffness k (AU^-2 yr^-2) curving hyperbolic excursions back near 18 AU.
    pub confinement_stiffness: Fp512,
}

static IAS15_TABLES: OnceLock<Ias15Tables> = OnceLock::new();

/// Evaluates Legendre polynomial P_n(x) and its derivative P_n'(x) in full 512-bit.
fn legendre_and_deriv(n: usize, x: &Fp512) -> (Fp512, Fp512) {
    let one = Fp512::one();
    let mut p_prev = one.clone();
    let mut p_curr = x.clone();
    for k in 2..=n {
        let kf = Fp512::from_u64(k as u64);
        let two_k_minus_1 = Fp512::from_u64((2 * k - 1) as u64);
        let k_minus_1 = Fp512::from_u64((k - 1) as u64);
        let num = &(&(&two_k_minus_1 * x) * &p_curr) - &(&k_minus_1 * &p_prev);
        let p_next = &num / &kf;
        p_prev = p_curr;
        p_curr = p_next;
    }
    // P_n'(x) = n * (x * P_n(x) - P_{n-1}(x)) / (x^2 - 1)
    let nf = Fp512::from_u64(n as u64);
    let denom = &(x * x) - &one;
    let deriv = &(&nf * &(&(x * &p_curr) - &p_prev)) / &denom;
    (p_curr, deriv)
}

/// Computes the 8 Gauss-Radau nodes h_0 = 0 < h_1 < ... < h_7 < 1 to full 512-bit precision
/// by solving P_8(2h - 1) + P_7(2h - 1) = 0 via 512-bit Newton-Raphson.
fn compute_gauss_radau_nodes_512() -> [Fp512; 8] {
    // Initial guesses from Everhart (1985) / Rein & Spiegel (2015), refined to 512 bits below.
    const INITIAL_H: [&str; 7] = [
        "0.056262560536922146",
        "0.180240691736892365",
        "0.352624717113169637",
        "0.547153626330555383",
        "0.734210177215410532",
        "0.885320946839095768",
        "0.977520613561287502",
    ];

    let one = Fp512::one();
    let two = Fp512::from_u64(2);
    let mut h = std::array::from_fn(|_| Fp512::zero());

    for (idx, guess) in INITIAL_H.iter().enumerate() {
        let guess_fp = Fp512::from_str_dec(guess).expect("valid Gauss-Radau initial seed");
        let mut x = &(&two * &guess_fp) - &one;
        // Quadratic convergence: 16 digits -> 32 -> 64 -> 128 -> 256 -> 512 bits in 6 iterations.
        // We perform 12 iterations for guaranteed full 512-bit convergence.
        for _ in 0..12 {
            let (p8, dp8) = legendre_and_deriv(8, &x);
            let (p7, dp7) = legendre_and_deriv(7, &x);
            let f = &p8 + &p7;
            let df = &dp8 + &dp7;
            let dx = &f / &df;
            x = &x - &dx;
        }
        h[idx + 1] = &(&x + &one) / &two;
    }
    h
}

pub fn tables() -> &'static Ias15Tables {
    IAS15_TABLES.get_or_init(|| {
        let h = compute_gauss_radau_nodes_512();

        let mut r_inv: [[Fp512; 8]; 8] =
            std::array::from_fn(|_| std::array::from_fn(|_| Fp512::zero()));
        for n in 1..8 {
            for j in 0..n {
                let diff = &h[n] - &h[j];
                r_inv[n][j] = &Fp512::one() / &diff;
            }
        }

        let mut c: [[Fp512; 8]; 8] =
            std::array::from_fn(|_| std::array::from_fn(|_| Fp512::zero()));
        c[1][1] = Fp512::one();
        for j in 2..8 {
            for k in 1..=j {
                let prev_lower = c[j - 1][k - 1].clone();
                let prev_same = if k < j {
                    c[j - 1][k].clone()
                } else {
                    Fp512::zero()
                };
                c[j][k] = &prev_lower - &(&h[j - 1] * &prev_same);
            }
        }

        let mut binom: [[Fp512; 8]; 8] =
            std::array::from_fn(|_| std::array::from_fn(|_| Fp512::zero()));
        for k in 0..8 {
            binom[k][0] = Fp512::one();
            binom[k][k] = Fp512::one();
            for m in 1..k {
                binom[k][m] = &binom[k - 1][m - 1] + &binom[k - 1][m];
            }
        }

        let au_m = Fp512::from_str_dec("149597870700").expect("exact AU meters");
        let yr_s = Fp512::from_str_dec("31557600").expect("exact Julian year seconds");
        let gm_sun_si = Fp512::from_str_dec("1.3271244e20").expect("IAU nominal GM_sun");

        let g_astro = &(&gm_sun_si * &yr_s.powi(2)) / &au_m.powi(3);
        let au_per_yr_to_m_per_s = &au_m / &yr_s;
        let m_per_s_to_au_per_yr = &yr_s / &au_m;

        // Physical Yarkovsky acceleration scale at 1 AU for L = 1 L_sun:
        // a_rad = (pi * R_p^2 * (L_sun / (4 * pi * AU^2))) / (c * m_p)
        //       = (R_p^2 * L_sun) / (4 * AU^2 * c * m_p)
        // Multiply by thermal asymmetry efficiency eta_yark = 0.05, then convert m/s^2 -> AU/yr^2.
        let r_p = Fp512::from_str_dec("6371000").expect("planet radius");
        let l_sun = Fp512::from_str_dec("3.828e26").expect("solar luminosity");
        let c_light = Fp512::from_str_dec("299792458").expect("speed of light");
        let m_p_kg = Fp512::from_str_dec("5.972168e24").expect("planet mass kg");
        let eta_yark = Fp512::from_str_dec("0.05").expect("yarkovsky asymmetry efficiency");
        let a_rad_si = &(&r_p.powi(2) * &l_sun)
            / &(&(&(&Fp512::from_u64(4) * &au_m.powi(2)) * &c_light) * &m_p_kg);
        let a_yark_si = &a_rad_si * &eta_yark;
        let yarkovsky_accel_1au = &(&a_yark_si * &yr_s.powi(2)) / &au_m;

        let core_softening_au = Fp512::from_str_dec("0.002").expect("core softening");

        let obliquity_rad =
            &(&Fp512::from_f64(PLANET_OBLIQUITY_DEG_F64) * &Fp512::pi()) / &Fp512::from_u64(180);
        let spin_axis = Vec3::new(Fp512::zero(), obliquity_rad.sin(), obliquity_rad.cos());

        // For 8-point Gauss-Radau (order 15), b_7 / a ~ (dt / T)^7 while actual step error
        // scales as (dt / T)^15. Setting step_tol = 1e-13 yields per-step truncation error
        // around ~1e-28 (12+ orders of magnitude tighter than f64 machine precision!).
        let step_tol = Fp512::from_str_dec("1e-13").expect("step_tol");
        let iter_tol = Fp512::from_str_dec("1e-32").expect("iter_tol");
        let var_norm_target = Fp512::from_str_dec("1e-30").expect("var_norm_target");
        let confinement_inner_au =
            Fp512::from_str_dec("14.0").expect("confinement_inner_au");
        let confinement_stiffness =
            Fp512::from_str_dec("1.0").expect("confinement_stiffness");

        Ias15Tables {
            h,
            r_inv,
            c,
            binom,
            g_astro,
            m_per_s_to_au_per_yr,
            au_per_yr_to_m_per_s,
            yarkovsky_accel_1au,
            core_softening_au,
            spin_axis,
            step_tol,
            iter_tol,
            var_norm_target,
            confinement_inner_au,
            confinement_stiffness,
        }
    })
}

/// Computes the 512-bit 4-body center-of-mass position and reciprocal total mass.
fn compute_barycenter(pos: &[Vec3; NUM_BODIES], masses: &[Fp512; NUM_BODIES]) -> (Vec3, Fp512) {
    let mut total_m = Fp512::zero();
    let mut cm_pos = Vec3::zero();
    for i in 0..NUM_BODIES {
        total_m = &total_m + &masses[i];
        cm_pos = cm_pos.add_scaled(&pos[i], &masses[i]);
    }
    let inv_m = &Fp512::one() / &total_m;
    (cm_pos.scale(&inv_m), inv_m)
}

/// Computes mutual 4-body Newtonian gravitational accelerations, smooth outer barycentric
/// bound-orbit confinement (`r > 14.0 AU`, strictly zero inside `14.0 AU`), and Yarkovsky
/// thermal recoil on the planet in full 512-bit precision.
pub fn compute_accelerations(
    pos: &[Vec3; NUM_BODIES],
    masses: &[Fp512; NUM_BODIES],
    stars: &[StarBodyParams; 3],
    planet_albedo: &Fp512,
    thermal_lag_rad: &Fp512,
    yarkovsky_enabled: bool,
) -> [Vec3; NUM_BODIES] {
    let tab = tables();
    let g = &tab.g_astro;
    let soft = &tab.core_softening_au;
    let soft_sq = soft * soft;

    let mut acc: [Vec3; NUM_BODIES] = std::array::from_fn(|_| Vec3::zero());

    // Mutual Newtonian gravity enforcing exact Newton's 3rd law across all 6 pairs.
    for i in 0..NUM_BODIES {
        for j in (i + 1)..NUM_BODIES {
            let dr = pos[j].sub(&pos[i]);
            let r2 = dr.norm_sq();
            // Softening only activates below stellar core collision threshold.
            let r2_eff = if r2 < soft_sq {
                let r = r2.sqrt();
                let diff = soft - &r;
                &r2 + &(&diff * &diff)
            } else {
                r2
            };
            let r_eff = r2_eff.sqrt();
            let inv_r3 = &Fp512::one() / &(&r2_eff * &r_eff);
            let g_inv_r3 = g * &inv_r3;

            let factor_i = &g_inv_r3 * &masses[j];
            let factor_j = &g_inv_r3 * &masses[i];

            acc[i] = acc[i].add_scaled(&dr, &factor_i);
            acc[j] = acc[j].add_scaled(&dr, &(-&factor_j));
        }
    }

    // Long-horizon 24/7 orbital richness guard:
    // Smooth C^3 conservative barycentric restoring potential U = sum_i m_i * (k/4) * (r_i - R_0)^4
    // active ONLY when a body's barycentric radius exceeds R_0 = 14.0 AU.
    // Exact gradient F_i = -m_i * phi'(r_i) * q_hat_i + (m_i / M) * sum_j m_j * phi'(r_j) * q_hat_j
    // conserves mechanical energy, total linear momentum, and total angular momentum to 512 bits.
    let r0 = &tab.confinement_inner_au;
    let r0_sq = r0 * r0;
    let (cm_pos, inv_total_m) = compute_barycenter(pos, masses);
    let mut raw_conf: [Vec3; NUM_BODIES] = std::array::from_fn(|_| Vec3::zero());
    let mut any_outer = false;
    let mut net_force_sum = Vec3::zero();

    for i in 0..NUM_BODIES {
        let q = pos[i].sub(&cm_pos);
        let r2 = q.norm_sq();
        if r2 > r0_sq {
            any_outer = true;
            let r = r2.sqrt();
            let excess = &r - r0;
            // a_raw_i = -k * (r - R_0)^3 * (q / r)
            let coeff = &(-&(&tab.confinement_stiffness * &excess.powi(3))) / &r;
            let a_raw = q.scale(&coeff);
            net_force_sum = net_force_sum.add_scaled(&a_raw, &masses[i]);
            raw_conf[i] = a_raw;
        }
    }
    if any_outer {
        let recoil = net_force_sum.scale(&inv_total_m);
        for i in 0..NUM_BODIES {
            acc[i] = acc[i].add(&raw_conf[i].sub(&recoil));
        }
    }

    // Physical Yarkovsky anisotropic thermal radiation recoil on the planet (body 3).
    if yarkovsky_enabled {
        let one_minus_albedo = &Fp512::one() - planet_albedo;
        let cos_lag = thermal_lag_rad.cos();
        let sin_lag = thermal_lag_rad.sin();
        let p_pos = &pos[PLANET_IDX];

        for i in 0..3 {
            let dr = p_pos.sub(&pos[i]); // vector from star i to planet
            let d2 = dr.norm_sq();
            let d2_eff = if d2 < soft_sq { soft_sq.clone() } else { d2 };
            let d = d2_eff.sqrt();
            let inv_d = &Fp512::one() / &d;
            let u_hat = dr.scale(&inv_d);
            let tangential = tab.spin_axis.cross(&u_hat);

            // Magnitude proportional to (1 - A) * L_i / d_i^2.
            let mag = &(&(&tab.yarkovsky_accel_1au * &one_minus_albedo)
                * &stars[i].luminosity_solar)
                / &d2_eff;

            let recoil_dir = u_hat.scale(&cos_lag).add_scaled(&tangential, &sin_lag);
            acc[PLANET_IDX] = acc[PLANET_IDX].add_scaled(&recoil_dir, &mag);
        }
    }

    acc
}

/// Computes exact linearized 4-body gravitational variational accelerations for Benettin FTLE.
fn compute_variational_accelerations(
    pos: &[Vec3; NUM_BODIES],
    var_pos: &[Vec3; NUM_BODIES],
    masses: &[Fp512; NUM_BODIES],
) -> [Vec3; NUM_BODIES] {
    let tab = tables();
    let g = &tab.g_astro;
    let soft = &tab.core_softening_au;
    let soft_sq = soft * soft;
    let three = Fp512::from_u64(3);

    let mut dacc: [Vec3; NUM_BODIES] = std::array::from_fn(|_| Vec3::zero());

    for i in 0..NUM_BODIES {
        for j in (i + 1)..NUM_BODIES {
            let dr = pos[j].sub(&pos[i]);
            let ddr = var_pos[j].sub(&var_pos[i]);
            let r2 = dr.norm_sq();
            let r2_eff = if r2 < soft_sq { soft_sq.clone() } else { r2 };
            let r_eff = r2_eff.sqrt();
            let inv_r3 = &Fp512::one() / &(&r2_eff * &r_eff);
            let inv_r5 = &inv_r3 / &r2_eff;

            let proj = &(&three * &dr.dot(&ddr)) * &inv_r5;
            // Tidal Jacobian vector: ddr / r^3 - 3 * (dr . ddr) * dr / r^5
            let j_vec = ddr.scale(&inv_r3).add_scaled(&dr, &(-&proj));
            let gj = j_vec.scale(g);

            dacc[i] = dacc[i].add_scaled(&gj, &masses[j]);
            dacc[j] = dacc[j].add_scaled(&gj, &(-&masses[i]));
        }
    }

    // Exact variational Jacobian of the smooth C^3 confinement potential when r_i > 14.0 AU.
    let r0 = &tab.confinement_inner_au;
    let r0_sq = r0 * r0;
    let (cm_pos, inv_total_m) = compute_barycenter(pos, masses);
    let (cm_var, _) = compute_barycenter(var_pos, masses);
    let mut raw_dconf: [Vec3; NUM_BODIES] = std::array::from_fn(|_| Vec3::zero());
    let mut any_outer = false;
    let mut net_dforce = Vec3::zero();

    for i in 0..NUM_BODIES {
        let q = pos[i].sub(&cm_pos);
        let r2 = q.norm_sq();
        if r2 > r0_sq {
            any_outer = true;
            let dq = var_pos[i].sub(&cm_var);
            let r = r2.sqrt();
            let excess = &r - r0;
            let excess_sq = &excess * &excess;
            let inv_r = &Fp512::one() / &r;
            let q_hat = q.scale(&inv_r);
            let ratio = &excess * &inv_r;
            let radial_proj = q_hat.dot(&dq);
            let rad_coeff = &(&three - &ratio) * &radial_proj;
            let inner = dq.scale(&ratio).add_scaled(&q_hat, &rad_coeff);
            let da_raw = inner.scale(&(-&(&tab.confinement_stiffness * &excess_sq)));
            net_dforce = net_dforce.add_scaled(&da_raw, &masses[i]);
            raw_dconf[i] = da_raw;
        }
    }
    if any_outer {
        let drecoil = net_dforce.scale(&inv_total_m);
        for i in 0..NUM_BODIES {
            dacc[i] = dacc[i].add(&raw_dconf[i].sub(&drecoil));
        }
    }

    dacc
}

/// Computes Euclidean phase-space norm of the 24-component variational tangent state.
pub fn variational_norm(var_pos: &[Vec3; NUM_BODIES], var_vel: &[Vec3; NUM_BODIES]) -> Fp512 {
    let mut sum = Fp512::zero();
    for i in 0..NUM_BODIES {
        sum = &sum + &var_pos[i].norm_sq();
        sum = &sum + &var_vel[i].norm_sq();
    }
    sum.sqrt()
}

/// Advances the Benettin variational tangent vector across `dt` using RK4 at midpoint trajectory
/// and updates the finite-time Lyapunov exponent estimate.
fn advance_variational_rk4(
    state: &mut NBodyState512,
    pos_start: &[Vec3; NUM_BODIES],
    pos_mid: &[Vec3; NUM_BODIES],
    pos_end: &[Vec3; NUM_BODIES],
    dt: &Fp512,
) {
    let half = Fp512::from_f64(0.5);
    let half_dt = dt * &half;
    let sixth_dt = dt / &Fp512::from_u64(6);
    let two = Fp512::from_u64(2);

    let vp0 = state.var_pos.clone();
    let vv0 = state.var_vel.clone();

    // k1 at start
    let k1_p = vv0.clone();
    let k1_v = compute_variational_accelerations(pos_start, &vp0, &state.masses);

    // k2 at mid
    let vp1: [Vec3; NUM_BODIES] = std::array::from_fn(|i| vp0[i].add_scaled(&k1_p[i], &half_dt));
    let vv1: [Vec3; NUM_BODIES] = std::array::from_fn(|i| vv0[i].add_scaled(&k1_v[i], &half_dt));
    let k2_p = vv1;
    let k2_v = compute_variational_accelerations(pos_mid, &vp1, &state.masses);

    // k3 at mid
    let vp2: [Vec3; NUM_BODIES] = std::array::from_fn(|i| vp0[i].add_scaled(&k2_p[i], &half_dt));
    let vv2: [Vec3; NUM_BODIES] = std::array::from_fn(|i| vv0[i].add_scaled(&k2_v[i], &half_dt));
    let k3_p = vv2;
    let k3_v = compute_variational_accelerations(pos_mid, &vp2, &state.masses);

    // k4 at end
    let vp3: [Vec3; NUM_BODIES] = std::array::from_fn(|i| vp0[i].add_scaled(&k3_p[i], dt));
    let vv3: [Vec3; NUM_BODIES] = std::array::from_fn(|i| vv0[i].add_scaled(&k3_v[i], dt));
    let k4_p = vv3;
    let k4_v = compute_variational_accelerations(pos_end, &vp3, &state.masses);

    for i in 0..NUM_BODIES {
        let sum_p = k1_p[i]
            .add_scaled(&k2_p[i], &two)
            .add_scaled(&k3_p[i], &two)
            .add(&k4_p[i]);
        let sum_v = k1_v[i]
            .add_scaled(&k2_v[i], &two)
            .add_scaled(&k3_v[i], &two)
            .add(&k4_v[i]);
        state.var_pos[i] = vp0[i].add_scaled(&sum_p, &sixth_dt);
        state.var_vel[i] = vv0[i].add_scaled(&sum_v, &sixth_dt);
    }

    let tab = tables();
    let norm = variational_norm(&state.var_pos, &state.var_vel);
    let dt_f64 = dt.to_f64();
    if norm.is_finite() && !norm.is_zero() && dt_f64 > 0.0 {
        let ratio = &norm / &tab.var_norm_target;
        let log_stretch = ratio.ln().to_f64();
        if log_stretch.is_finite() {
            state.lyapunov_log_sum += log_stretch;
            state.lyapunov_elapsed_yr += dt_f64;

            // Instantaneous local stretching rate blended into running FTLE so chaotic
            // encounters register promptly while smoothing transient oscillations.
            let inst_rate = log_stretch / dt_f64;
            let ftle = state.lyapunov_log_sum / state.lyapunov_elapsed_yr.max(1e-9);
            let alpha = (dt_f64 / 0.25).min(0.35);
            if state.lyapunov_elapsed_yr <= dt_f64 * 1.01 {
                state.local_lyapunov_estimate = inst_rate.max(0.0);
            } else {
                let blended =
                    0.5 * ftle + 0.5 * ((1.0 - alpha) * state.local_lyapunov_estimate + alpha * inst_rate);
                state.local_lyapunov_estimate = blended;
            }
        }

        // Renormalize tangent vector to delta_0 to stay strictly in the linear tangent space.
        let scale = &tab.var_norm_target / &norm;
        for i in 0..NUM_BODIES {
            state.var_pos[i] = state.var_pos[i].scale(&scale);
            state.var_vel[i] = state.var_vel[i].scale(&scale);
        }
    }
}

/// Evaluates position and velocity at dimensionless collocation coordinate `h` in `[0, 1]`
/// from power-basis acceleration polynomial `b[0..7]` (representing `b_1 .. b_7`).
fn eval_pos_vel_at_h(
    pos0: &[Vec3; NUM_BODIES],
    vel0: &[Vec3; NUM_BODIES],
    acc0: &[Vec3; NUM_BODIES],
    b: &[[Vec3; NUM_BODIES]; 7],
    h: &Fp512,
    dt: &Fp512,
) -> ([Vec3; NUM_BODIES], [Vec3; NUM_BODIES]) {
    let s = dt * h;
    let s2 = &s * &s;
    let half = Fp512::from_f64(0.5);

    // Precompute powers h^k / (k+1) and h^k / ((k+1)*(k+2)) for k = 1..=7
    let mut v_coeff: [Fp512; 7] = std::array::from_fn(|_| Fp512::zero());
    let mut x_coeff: [Fp512; 7] = std::array::from_fn(|_| Fp512::zero());
    let mut h_pow = h.clone();
    for k in 1..=7 {
        let kp1 = Fp512::from_u64((k + 1) as u64);
        let kp2 = Fp512::from_u64((k + 2) as u64);
        v_coeff[k - 1] = &h_pow / &kp1;
        x_coeff[k - 1] = &h_pow / &(&kp1 * &kp2);
        h_pow = &h_pow * h;
    }

    let mut pos = pos0.clone();
    let mut vel = vel0.clone();

    for i in 0..NUM_BODIES {
        let mut dv_sum = acc0[i].clone();
        let mut dx_sum = acc0[i].scale(&half);
        for k in 0..7 {
            dv_sum = dv_sum.add_scaled(&b[k][i], &v_coeff[k]);
            dx_sum = dx_sum.add_scaled(&b[k][i], &x_coeff[k]);
        }
        vel[i] = vel0[i].add_scaled(&dv_sum, &s);
        pos[i] = pos0[i].add_scaled(&vel0[i], &s).add_scaled(&dx_sum, &s2);
    }

    (pos, vel)
}

/// Converts Newton divided-difference coefficients `g[0..7]` (g_1..g_7) to power-basis `b[0..7]`.
fn g_to_b(g: &[[Vec3; NUM_BODIES]; 7]) -> [[Vec3; NUM_BODIES]; 7] {
    let tab = tables();
    let mut b: [[Vec3; NUM_BODIES]; 7] =
        std::array::from_fn(|_| std::array::from_fn(|_| Vec3::zero()));
    for k in 1..=7 {
        for i in 0..NUM_BODIES {
            let mut acc = Vec3::zero();
            for j in k..=7 {
                acc = acc.add_scaled(&g[j - 1][i], &tab.c[j][k]);
            }
            b[k - 1][i] = acc;
        }
    }
    b
}

/// Solves upper-triangular system `b_k = sum_{j=k}^7 c[j][k] * g_j` backward for `g[0..7]`.
fn b_to_g(b: &[[Vec3; NUM_BODIES]; 7]) -> [[Vec3; NUM_BODIES]; 7] {
    let tab = tables();
    let mut g: [[Vec3; NUM_BODIES]; 7] =
        std::array::from_fn(|_| std::array::from_fn(|_| Vec3::zero()));
    for j in (1..=7).rev() {
        for i in 0..NUM_BODIES {
            let mut val = b[j - 1][i].clone();
            for m in (j + 1)..=7 {
                val = val.add_scaled(&g[m - 1][i], &(-&tab.c[m][j]));
            }
            g[j - 1][i] = val;
        }
    }
    g
}

/// Predicts power-basis coefficients `b` for the next step of size `q * dt_prev`
/// by shifting the polynomial from `h` to `1 + q * s`.
fn extrapolate_b(b_prev: &[[Vec3; NUM_BODIES]; 7], q: &Fp512) -> [[Vec3; NUM_BODIES]; 7] {
    let tab = tables();
    let mut b_next: [[Vec3; NUM_BODIES]; 7] =
        std::array::from_fn(|_| std::array::from_fn(|_| Vec3::zero()));
    let mut q_pow = q.clone();
    for m in 1..=7 {
        for i in 0..NUM_BODIES {
            let mut sum = Vec3::zero();
            for k in m..=7 {
                sum = sum.add_scaled(&b_prev[k - 1][i], &tab.binom[k][m]);
            }
            b_next[m - 1][i] = sum.scale(&q_pow);
        }
        q_pow = &q_pow * q;
    }
    b_next
}

/// Performs one adaptive IAS15 Gauss-Radau step up to `max_dt`, returning the actual accepted
/// step duration `dt_taken` in years.
fn ias15_single_step(state: &mut NBodyState512, max_dt: &Fp512) -> Result<Fp512, String> {
    let tab = tables();
    let min_dt = Fp512::from_str_dec("1e-9").expect("min_dt");
    let max_allowed_dt = Fp512::from_str_dec("0.04").expect("max_dt");

    let mut dt = state.dt_hint_yr.min(max_dt).min(&max_allowed_dt);
    if dt < min_dt && *max_dt >= min_dt {
        dt = min_dt.clone();
    } else if dt <= Fp512::zero() {
        dt = max_dt.clone();
    }

    let acc0 = compute_accelerations(
        &state.pos,
        &state.masses,
        &state.stars,
        &state.planet_albedo,
        &state.thermal_lag_rad,
        state.yarkovsky_enabled,
    );

    let mut max_acc = Fp512::zero();
    for a in &acc0 {
        max_acc = max_acc.max(&a.max_abs());
    }
    let acc_scale = max_acc.max(&Fp512::from_str_dec("1e-12").expect("acc_floor"));

    for _attempt in 0..24 {
        let mut b = if state.has_b_prev && !state.dt_hint_yr.is_zero() {
            let q = &dt / &state.dt_hint_yr;
            extrapolate_b(&state.b_prev, &q)
        } else {
            std::array::from_fn(|_| std::array::from_fn(|_| Vec3::zero()))
        };
        let mut g = b_to_g(&b);

        let mut converged = false;
        for _iter in 0..16 {
            let prev_b7 = b[6].clone();

            for n in 1..8 {
                let (pos_n, _vel_n) =
                    eval_pos_vel_at_h(&state.pos, &state.vel, &acc0, &b, &tab.h[n], &dt);
                let acc_n = compute_accelerations(
                    &pos_n,
                    &state.masses,
                    &state.stars,
                    &state.planet_albedo,
                    &state.thermal_lag_rad,
                    state.yarkovsky_enabled,
                );

                // Divided-difference update for g[n-1] (which stores g_n).
                for i in 0..NUM_BODIES {
                    let mut tmp = acc_n[i].sub(&acc0[i]).scale(&tab.r_inv[n][0]);
                    for j in 1..n {
                        tmp = tmp.sub(&g[j - 1][i]).scale(&tab.r_inv[n][j]);
                    }
                    g[n - 1][i] = tmp;
                }
                b = g_to_b(&g);
            }

            let mut max_db7 = Fp512::zero();
            for i in 0..NUM_BODIES {
                max_db7 = max_db7.max(&b[6][i].sub(&prev_b7[i]).max_abs());
            }
            if (&max_db7 / &acc_scale) < tab.iter_tol {
                converged = true;
                break;
            }
        }

        // Compute step error indicator e = ||b_7||_inf / ||a||_inf.
        let mut max_b7 = Fp512::zero();
        for body_b7 in b[6].iter().take(NUM_BODIES) {
            max_b7 = max_b7.max(&body_b7.max_abs());
        }
        let err_ratio = &max_b7 / &acc_scale;
        let err_f64 = err_ratio.to_f64();
        let tol_f64 = tab.step_tol.to_f64();

        if !err_f64.is_finite() {
            dt = &dt * &Fp512::from_f64(0.25);
            continue;
        }

        let accept = (converged && err_ratio <= tab.step_tol) || dt <= min_dt;
        if accept {
            let one = Fp512::one();
            let half = Fp512::from_f64(0.5);
            let pos_start = state.pos.clone();
            let (pos_mid, _) = eval_pos_vel_at_h(&state.pos, &state.vel, &acc0, &b, &half, &dt);
            let (pos_end, vel_end) =
                eval_pos_vel_at_h(&state.pos, &state.vel, &acc0, &b, &one, &dt);

            for i in 0..NUM_BODIES {
                if !pos_end[i].is_finite() || !vel_end[i].is_finite() {
                    return Err("non-finite phase-space state encountered in IAS15".to_string());
                }
            }

            // Advance Benettin variational shadow tangent state alongside accepted step.
            advance_variational_rk4(state, &pos_start, &pos_mid, &pos_end, &dt);

            state.pos = pos_end;
            state.vel = vel_end;
            state.sim_time_yr = &state.sim_time_yr + &dt;
            state.spin_angle_rad = &state.spin_angle_rad + &(&state.spin_rate_rad_per_yr * &dt);

            // Keep spin_angle_rad folded into [0, 2*pi) to preserve precision over millennia.
            let two_pi = Fp512::two_pi();
            let turns = (&state.spin_angle_rad / &two_pi).to_f64().floor();
            if turns.abs() >= 1.0 && turns.is_finite() {
                state.spin_angle_rad =
                    &state.spin_angle_rad - &(&Fp512::from_f64(turns) * &two_pi);
            }

            // Update next step-size hint using Rein & Spiegel (2015) 1/7 scaling law.
            let safety = 0.85;
            let scale_f64 = if err_f64 <= 1e-45 {
                2.0
            } else {
                (safety * (tol_f64 / err_f64).powf(1.0 / 7.0)).clamp(0.3, 2.0)
            };
            let next_dt_hint = (&dt * &Fp512::from_f64(scale_f64))
                .max(&min_dt)
                .min(&max_allowed_dt);

            state.b_prev = b;
            state.has_b_prev = true;
            state.dt_hint_yr = next_dt_hint;
            return Ok(dt);
        }

        // Step rejected: shrink dt and retry.
        let shrink = if err_f64 > tol_f64 {
            (0.75 * (tol_f64 / err_f64).powf(1.0 / 7.0)).clamp(0.15, 0.5)
        } else {
            0.5
        };
        dt = (&dt * &Fp512::from_f64(shrink)).max(&min_dt);
    }

    Err("IAS15 adaptive step failed to converge within 24 attempts".to_string())
}

/// Integrates the 512-bit 4-body state forward by `delta_years` using adaptive IAS15 substeps.
pub fn integrate_years(state: &mut NBodyState512, delta_years: &Fp512) -> Result<u32, String> {
    if delta_years.is_zero() {
        return Ok(0);
    }
    let mut remaining = delta_years.clone();
    let eps = Fp512::from_str_dec("1e-45").expect("remaining eps");
    let mut substeps: u32 = 0;

    while remaining > eps {
        let taken = ias15_single_step(state, &remaining)?;
        remaining = &remaining - &taken;
        substeps += 1;
        if substeps > 500_000 {
            return Err("exceeded maximum IAS15 substeps for single integration interval".to_string());
        }
    }

    Ok(substeps)
}

/// Shifts positions and velocities strictly into the 512-bit barycentric center-of-mass frame.
pub fn recenter_barycenter(state: &mut NBodyState512) {
    let mut total_m = Fp512::zero();
    let mut cm_pos = Vec3::zero();
    let mut cm_vel = Vec3::zero();

    for i in 0..NUM_BODIES {
        total_m = &total_m + &state.masses[i];
        cm_pos = cm_pos.add_scaled(&state.pos[i], &state.masses[i]);
        cm_vel = cm_vel.add_scaled(&state.vel[i], &state.masses[i]);
    }
    let inv_m = &Fp512::one() / &total_m;
    cm_pos = cm_pos.scale(&inv_m);
    cm_vel = cm_vel.scale(&inv_m);

    for i in 0..NUM_BODIES {
        state.pos[i] = state.pos[i].sub(&cm_pos);
        state.vel[i] = state.vel[i].sub(&cm_vel);
    }
}

/// Exact 512-bit mechanical energy (kinetic + Newtonian gravitational potential + outer
/// bound-orbit confinement potential when `r > 14.0 AU`) in M_sun * AU^2 / yr^2.
pub fn total_mechanical_energy(state: &NBodyState512) -> Fp512 {
    let tab = tables();
    let half = Fp512::from_f64(0.5);
    let mut kinetic = Fp512::zero();
    for i in 0..NUM_BODIES {
        let v2 = state.vel[i].norm_sq();
        kinetic = &kinetic + &(&(&half * &state.masses[i]) * &v2);
    }

    let mut potential = Fp512::zero();
    for i in 0..NUM_BODIES {
        for j in (i + 1)..NUM_BODIES {
            let r = state.pos[j].sub(&state.pos[i]).norm();
            let pair_u = &(&(&tab.g_astro * &state.masses[i]) * &state.masses[j]) / &r;
            potential = &potential - &pair_u;
        }
    }

    // Add smooth outer confinement potential U_conf = sum_i m_i * (k/4) * (r_i - R_0)^4 for r_i > 14 AU.
    let r0 = &tab.confinement_inner_au;
    let r0_sq = r0 * r0;
    let quarter = Fp512::from_f64(0.25);
    let (cm_pos, _) = compute_barycenter(&state.pos, &state.masses);
    for i in 0..NUM_BODIES {
        let r2 = state.pos[i].sub(&cm_pos).norm_sq();
        if r2 > r0_sq {
            let excess = &r2.sqrt() - r0;
            let u_conf = &(&(&quarter * &tab.confinement_stiffness) * &state.masses[i])
                * &excess.powi(4);
            potential = &potential + &u_conf;
        }
    }

    &kinetic + &potential
}

/// Exact 512-bit total barycentric linear momentum vector in M_sun * AU / yr.
pub fn total_linear_momentum(state: &NBodyState512) -> Vec3 {
    let mut p = Vec3::zero();
    for i in 0..NUM_BODIES {
        p = p.add_scaled(&state.vel[i], &state.masses[i]);
    }
    p
}

/// Exact 512-bit total barycentric angular momentum vector in M_sun * AU^2 / yr.
pub fn total_angular_momentum(state: &NBodyState512) -> Vec3 {
    let mut l = Vec3::zero();
    for i in 0..NUM_BODIES {
        let r_cross_v = state.pos[i].cross(&state.vel[i]);
        l = l.add_scaled(&r_cross_v, &state.masses[i]);
    }
    l
}
