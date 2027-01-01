//! Pure-Rust 60-144 FPS spherical angular and thermodynamic interpolator
//! for `SkyObservationSnapshot` frames delivered at 5-10 Hz.
//!
//! Responsibilities:
//! - Shortest-path azimuth interpolation across the `[0, 2*pi)` seam.
//! - Exponentially damped radiative flux, temperature, angular diameter,
//!   apparent magnitude, and local effective gravity interpolation.
//! - `PolarizationState` hysteresis suppressing single-frame chatter near the
//!   solar-corona to flying-star transition boundary.
//! - Epoch discontinuity detection (`epoch_id` jump or `settlement_id` switch)
//!   that immediately snaps state, clears stale history, and flags the reset
//!   to Godot so volatile settlement caches can be flushed cleanly.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use protocol_wire::{
    AtmosphericSnowPhase, CalendarForecastSnapshot, CatastropheKind, EraClassification,
    PolarizationState, SkyObservationSnapshot, StellarOpticalBody, format_civ_label,
};

/// Normalizes an azimuth angle in radians into the half-open interval `[0, 2*pi)`.
#[inline]
pub fn normalize_azimuth_rad(angle: f32) -> f32 {
    if !angle.is_finite() {
        return 0.0;
    }
    let wrapped = angle.rem_euclid(TAU);
    if wrapped >= TAU || wrapped == -0.0 {
        0.0
    } else {
        wrapped
    }
}

/// Computes the signed shortest angular delta from `from` to `to` in `[-pi, pi]`.
#[inline]
pub fn shortest_angular_delta_rad(from: f32, to: f32) -> f32 {
    let diff = normalize_azimuth_rad(to) - normalize_azimuth_rad(from);
    if diff > PI {
        diff - TAU
    } else if diff < -PI {
        diff + TAU
    } else {
        diff
    }
}

/// Interpolates azimuth angles along the shortest arc across the `0 / 2*pi` seam.
/// Returns a normalized angle in `[0, 2*pi)`.
#[inline]
pub fn lerp_angle_rad(from: f32, to: f32, t: f32) -> f32 {
    let alpha = t.clamp(0.0, 1.0);
    let delta = shortest_angular_delta_rad(from, to);
    normalize_azimuth_rad(normalize_azimuth_rad(from) + delta * alpha)
}

/// Clamps topocentric elevation into `[-pi/2, pi/2]`.
#[inline]
pub fn clamp_elevation_rad(angle: f32) -> f32 {
    if !angle.is_finite() {
        return 0.0;
    }
    angle.clamp(-FRAC_PI_2, FRAC_PI_2)
}

/// Linear interpolation for `f32` with `t` clamped to `[0, 1]`.
#[inline]
pub fn lerp_f32(from: f32, to: f32, t: f32) -> f32 {
    let alpha = t.clamp(0.0, 1.0);
    from + (to - from) * alpha
}

/// Linear interpolation for `f64` with `t` clamped to `[0, 1]`.
#[inline]
pub fn lerp_f64(from: f64, to: f64, t: f64) -> f64 {
    let alpha = t.clamp(0.0, 1.0);
    from + (to - from) * alpha
}

/// Component-wise linear interpolation for 3D vectors.
#[inline]
pub fn lerp_vec3(from: [f32; 3], to: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp_f32(from[0], to[0], t),
        lerp_f32(from[1], to[1], t),
        lerp_f32(from[2], to[2], t),
    ]
}

/// Frame-rate-independent exponential smoothing factor for step `dt_secs`.
#[inline]
pub fn smooth_alpha(dt_secs: f32, response_hz: f32) -> f32 {
    if dt_secs <= 0.0 || response_hz <= 0.0 || !dt_secs.is_finite() || !response_hz.is_finite() {
        return 0.0;
    }
    (1.0 - (-response_hz * dt_secs).exp()).clamp(0.0, 1.0)
}

/// Hysteresis tracker for a single star's `PolarizationState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolarizationHysteresis {
    stable_state: PolarizationState,
    pending_state: Option<PolarizationState>,
    confirm_count: u8,
    confirm_threshold: u8,
}

impl PolarizationHysteresis {
    pub fn new(initial: PolarizationState, confirm_threshold: u8) -> Self {
        Self {
            stable_state: initial,
            pending_state: None,
            confirm_count: 0,
            confirm_threshold: confirm_threshold.max(1),
        }
    }

    /// Resets immediately to the supplied state without hysteresis lag.
    pub fn snap(&mut self, state: PolarizationState) {
        self.stable_state = state;
        self.pending_state = None;
        self.confirm_count = 0;
    }

    /// Advances the hysteresis filter with a new observed polarization state.
    pub fn update(&mut self, observed: PolarizationState) -> PolarizationState {
        if observed == self.stable_state {
            self.pending_state = None;
            self.confirm_count = 0;
            return self.stable_state;
        }

        if self.pending_state == Some(observed) {
            self.confirm_count = self.confirm_count.saturating_add(1);
        } else {
            self.pending_state = Some(observed);
            self.confirm_count = 1;
        }

        if self.confirm_count >= self.confirm_threshold {
            self.stable_state = observed;
            self.pending_state = None;
            self.confirm_count = 0;
        }

        self.stable_state
    }

    pub fn current(&self) -> PolarizationState {
        self.stable_state
    }
}

/// Interpolated optical state of a single solar body.
#[derive(Debug, Clone, PartialEq)]
pub struct InterpolatedStar {
    pub star_index: u8,
    pub azimuth_rad: f32,
    pub elevation_rad: f32,
    pub angular_diameter_rad: f32,
    pub apparent_magnitude: f32,
    pub polarization_state: PolarizationState,
    pub transverse_angular_vel: f32,
    pub eclipsed: bool,
    pub stationary_omen: bool,
}

impl From<&StellarOpticalBody> for InterpolatedStar {
    fn from(s: &StellarOpticalBody) -> Self {
        Self {
            star_index: s.star_index,
            azimuth_rad: normalize_azimuth_rad(s.azimuth_rad),
            elevation_rad: clamp_elevation_rad(s.elevation_rad),
            angular_diameter_rad: s.angular_diameter_rad.max(0.0),
            apparent_magnitude: s.apparent_magnitude,
            polarization_state: s.polarization_state,
            transverse_angular_vel: s.transverse_angular_vel,
            eclipsed: s.eclipsed,
            stationary_omen: s.stationary_omen,
        }
    }
}

/// Interpolated sky and thermodynamic frame delivered to Godot on every render tick.
#[derive(Debug, Clone, PartialEq)]
pub struct InterpolatedSkyFrame {
    pub epoch_id: u64,
    pub civ_number: u64,
    pub civ_label: String,
    pub server_tick: u64,
    pub sim_time_years: f64,
    pub settlement_id: String,
    pub observer_lat_deg: f32,
    pub observer_lon_deg: f32,
    pub surface_radiative_flux_wm2: f32,
    pub surface_temp_kelvin: f32,
    pub effective_gravity_vec: [f32; 3],
    pub stars: [InterpolatedStar; 3],
    pub era: EraClassification,
    pub active_catastrophe: CatastropheKind,
    pub snow_phase: AtmosphericSnowPhase,
    pub giant_moon_present: bool,
    pub giant_moon_azimuth_rad: f32,
    pub giant_moon_elevation_rad: f32,
    pub time_compression_factor: f64,
    pub exit_portal_active: bool,
    pub exodus_ships_completed: u16,
    pub exodus_fleet_ignited: bool,
    pub calendar_forecast: Option<CalendarForecastSnapshot>,
    pub discovered_monolith_count: u32,
    pub unexcavated_monolith_count: u32,
    pub epoch_reset_detected: bool,
    pub snapshot_count: u64,
    pub extrapolation_age_secs: f32,
}

impl InterpolatedSkyFrame {
    fn from_snapshot(
        snap: &SkyObservationSnapshot,
        epoch_reset_detected: bool,
        snapshot_count: u64,
    ) -> Self {
        Self {
            epoch_id: snap.epoch_id,
            civ_number: snap.civ_number,
            civ_label: format_civ_label(snap.civ_number),
            server_tick: snap.server_tick,
            sim_time_years: snap.sim_time_years,
            settlement_id: snap.settlement_id.clone(),
            observer_lat_deg: snap.observer_lat_deg,
            observer_lon_deg: snap.observer_lon_deg,
            surface_radiative_flux_wm2: snap.surface_radiative_flux_wm2.max(0.0),
            surface_temp_kelvin: snap.surface_temp_kelvin.max(0.0),
            effective_gravity_vec: snap.effective_gravity_vec,
            stars: [
                InterpolatedStar::from(&snap.stars[0]),
                InterpolatedStar::from(&snap.stars[1]),
                InterpolatedStar::from(&snap.stars[2]),
            ],
            era: snap.era,
            active_catastrophe: snap.active_catastrophe,
            snow_phase: snap.snow_phase,
            giant_moon_present: snap.giant_moon_present,
            giant_moon_azimuth_rad: normalize_azimuth_rad(snap.giant_moon_azimuth_rad),
            giant_moon_elevation_rad: clamp_elevation_rad(snap.giant_moon_elevation_rad),
            time_compression_factor: snap.time_compression_factor,
            exit_portal_active: snap.exit_portal_active,
            exodus_ships_completed: snap.exodus_ships_completed,
            exodus_fleet_ignited: snap.exodus_fleet_ignited,
            calendar_forecast: snap.calendar_forecast.clone(),
            discovered_monolith_count: snap.discovered_monolith_count,
            unexcavated_monolith_count: snap.unexcavated_monolith_count,
            epoch_reset_detected,
            snapshot_count,
            extrapolation_age_secs: 0.0,
        }
    }
}

fn find_matching_star(
    stars: &[StellarOpticalBody; 3],
    star_index: u8,
    fallback_slot: usize,
) -> &StellarOpticalBody {
    stars
        .iter()
        .find(|s| s.star_index == star_index)
        .unwrap_or(&stars[fallback_slot])
}

/// Smoothly bridges 5-10 Hz server optical snapshots to 60-144 FPS rendering.
#[derive(Debug, Clone)]
pub struct SkyInterpolator {
    prev_snapshot: Option<SkyObservationSnapshot>,
    target_snapshot: Option<SkyObservationSnapshot>,
    smoothed: Option<InterpolatedSkyFrame>,
    hysteresis: [PolarizationHysteresis; 3],
    angle_response_hz: f32,
    thermal_response_hz: f32,
    hysteresis_confirmations: u8,
    pending_epoch_reset: bool,
    snapshot_count: u64,
    extrapolation_age_secs: f32,
}

impl Default for SkyInterpolator {
    fn default() -> Self {
        Self::new()
    }
}

impl SkyInterpolator {
    /// Creates an interpolator tuned for 5-10 Hz sky telemetry rendered at 60-144 FPS.
    pub fn new() -> Self {
        Self::with_response_rates(10.0, 6.0, 2)
    }

    /// Creates an interpolator with explicit damping frequencies (Hz) and polarization
    /// hysteresis confirmation count.
    pub fn with_response_rates(
        angle_response_hz: f32,
        thermal_response_hz: f32,
        hysteresis_confirmations: u8,
    ) -> Self {
        let confirmations = hysteresis_confirmations.max(1);
        Self {
            prev_snapshot: None,
            target_snapshot: None,
            smoothed: None,
            hysteresis: [
                PolarizationHysteresis::new(PolarizationState::FlyingStar, confirmations),
                PolarizationHysteresis::new(PolarizationState::FlyingStar, confirmations),
                PolarizationHysteresis::new(PolarizationState::FlyingStar, confirmations),
            ],
            angle_response_hz: angle_response_hz.max(0.1),
            thermal_response_hz: thermal_response_hz.max(0.1),
            hysteresis_confirmations: confirmations,
            pending_epoch_reset: false,
            snapshot_count: 0,
            extrapolation_age_secs: 0.0,
        }
    }

    /// Clears all buffered sky telemetry and hysteresis state.
    pub fn reset(&mut self) {
        self.prev_snapshot = None;
        self.target_snapshot = None;
        self.smoothed = None;
        self.hysteresis = [
            PolarizationHysteresis::new(
                PolarizationState::FlyingStar,
                self.hysteresis_confirmations,
            ),
            PolarizationHysteresis::new(
                PolarizationState::FlyingStar,
                self.hysteresis_confirmations,
            ),
            PolarizationHysteresis::new(
                PolarizationState::FlyingStar,
                self.hysteresis_confirmations,
            ),
        ];
        self.pending_epoch_reset = false;
        self.snapshot_count = 0;
        self.extrapolation_age_secs = 0.0;
    }

    /// Ingests an authoritative `SkyObservationSnapshot` from the server.
    ///
    /// Returns `true` if an epoch discontinuity (`Epoch Wipe` or `Universe RESET`)
    /// was detected and interpolation history was flushed.
    pub fn push_snapshot(&mut self, snapshot: SkyObservationSnapshot) -> bool {
        self.snapshot_count = self.snapshot_count.saturating_add(1);
        self.extrapolation_age_secs = 0.0;

        let Some(current_target) = self.target_snapshot.take() else {
            self.snap_to_snapshot(&snapshot, false);
            return false;
        };

        let epoch_discontinuity = snapshot.epoch_id != current_target.epoch_id;
        let settlement_switched = snapshot.settlement_id != current_target.settlement_id;

        if epoch_discontinuity {
            self.pending_epoch_reset = true;
            self.snap_to_snapshot(&snapshot, true);
            return true;
        }

        if settlement_switched {
            self.snap_to_snapshot(&snapshot, false);
            return false;
        }

        // Update polarization hysteresis using target order by star_index.
        for incoming in &snapshot.stars {
            let idx = (incoming.star_index as usize).min(2);
            self.hysteresis[idx].update(incoming.polarization_state);
        }

        self.prev_snapshot = Some(current_target);
        self.target_snapshot = Some(snapshot);

        // Keep discrete fields immediately authoritative while continuous fields damp smoothly.
        if let (Some(smoothed), Some(target)) = (self.smoothed.as_mut(), self.target_snapshot.as_ref())
        {
            smoothed.server_tick = target.server_tick;
            smoothed.civ_number = target.civ_number;
            smoothed.civ_label = format_civ_label(target.civ_number);
            smoothed.era = target.era;
            smoothed.active_catastrophe = target.active_catastrophe;
            smoothed.snow_phase = target.snow_phase;
            smoothed.giant_moon_present = target.giant_moon_present;
            smoothed.time_compression_factor = target.time_compression_factor;
            smoothed.exit_portal_active = target.exit_portal_active;
            smoothed.exodus_ships_completed = target.exodus_ships_completed;
            smoothed.exodus_fleet_ignited = target.exodus_fleet_ignited;
            smoothed.calendar_forecast = target.calendar_forecast.clone();
            smoothed.discovered_monolith_count = target.discovered_monolith_count;
            smoothed.unexcavated_monolith_count = target.unexcavated_monolith_count;
            smoothed.snapshot_count = self.snapshot_count;
            for (slot, smoothed_star) in smoothed.stars.iter_mut().enumerate() {
                let target_star =
                    find_matching_star(&target.stars, smoothed_star.star_index, slot);
                let idx = (target_star.star_index as usize).min(2);
                smoothed_star.polarization_state = self.hysteresis[idx].current();
                smoothed_star.eclipsed = target_star.eclipsed;
                smoothed_star.stationary_omen = target_star.stationary_omen;
            }
        }

        false
    }

    fn snap_to_snapshot(&mut self, snapshot: &SkyObservationSnapshot, epoch_reset_flag: bool) {
        for s in &snapshot.stars {
            let idx = (s.star_index as usize).min(2);
            self.hysteresis[idx].snap(s.polarization_state);
        }
        self.prev_snapshot = None;
        self.target_snapshot = Some(snapshot.clone());
        self.smoothed = Some(InterpolatedSkyFrame::from_snapshot(
            snapshot,
            epoch_reset_flag,
            self.snapshot_count,
        ));
    }

    /// Advances the exponentially damped sky state by `dt_secs` and returns the
    /// render-ready frame. The `epoch_reset_detected` flag is emitted exactly once
    /// per epoch discontinuity and cleared after being returned.
    pub fn sample(&mut self, dt_secs: f32) -> Option<InterpolatedSkyFrame> {
        let target = self.target_snapshot.as_ref()?;
        let smoothed = self.smoothed.as_mut()?;

        let clamped_dt = if dt_secs.is_finite() {
            dt_secs.max(0.0)
        } else {
            0.0
        };
        self.extrapolation_age_secs += clamped_dt;

        let angle_alpha = smooth_alpha(clamped_dt, self.angle_response_hz);
        let thermal_alpha = smooth_alpha(clamped_dt, self.thermal_response_hz);

        smoothed.epoch_id = target.epoch_id;
        smoothed.civ_number = target.civ_number;
        smoothed.civ_label = format_civ_label(target.civ_number);
        smoothed.server_tick = target.server_tick;
        smoothed.sim_time_years = lerp_f64(
            smoothed.sim_time_years,
            target.sim_time_years,
            angle_alpha as f64,
        );
        smoothed.observer_lat_deg = lerp_f32(
            smoothed.observer_lat_deg,
            target.observer_lat_deg,
            angle_alpha,
        );
        smoothed.observer_lon_deg = lerp_f32(
            smoothed.observer_lon_deg,
            target.observer_lon_deg,
            angle_alpha,
        );
        smoothed.surface_radiative_flux_wm2 = lerp_f32(
            smoothed.surface_radiative_flux_wm2,
            target.surface_radiative_flux_wm2.max(0.0),
            thermal_alpha,
        )
        .max(0.0);
        smoothed.surface_temp_kelvin = lerp_f32(
            smoothed.surface_temp_kelvin,
            target.surface_temp_kelvin.max(0.0),
            thermal_alpha,
        )
        .max(0.0);
        smoothed.effective_gravity_vec = lerp_vec3(
            smoothed.effective_gravity_vec,
            target.effective_gravity_vec,
            thermal_alpha,
        );
        smoothed.giant_moon_azimuth_rad = lerp_angle_rad(
            smoothed.giant_moon_azimuth_rad,
            target.giant_moon_azimuth_rad,
            angle_alpha,
        );
        smoothed.giant_moon_elevation_rad = clamp_elevation_rad(lerp_f32(
            smoothed.giant_moon_elevation_rad,
            target.giant_moon_elevation_rad,
            angle_alpha,
        ));
        smoothed.era = target.era;
        smoothed.active_catastrophe = target.active_catastrophe;
        smoothed.snow_phase = target.snow_phase;
        smoothed.giant_moon_present = target.giant_moon_present;
        smoothed.time_compression_factor = target.time_compression_factor;
        smoothed.exit_portal_active = target.exit_portal_active;
        smoothed.exodus_ships_completed = target.exodus_ships_completed;
        smoothed.exodus_fleet_ignited = target.exodus_fleet_ignited;
        smoothed.calendar_forecast = target.calendar_forecast.clone();
        smoothed.discovered_monolith_count = target.discovered_monolith_count;
        smoothed.unexcavated_monolith_count = target.unexcavated_monolith_count;
        smoothed.snapshot_count = self.snapshot_count;
        smoothed.extrapolation_age_secs = self.extrapolation_age_secs;

        for (slot, star) in smoothed.stars.iter_mut().enumerate() {
            let target_star = find_matching_star(&target.stars, star.star_index, slot);
            let idx = (target_star.star_index as usize).min(2);
            star.azimuth_rad = lerp_angle_rad(star.azimuth_rad, target_star.azimuth_rad, angle_alpha);
            star.elevation_rad = clamp_elevation_rad(lerp_f32(
                star.elevation_rad,
                target_star.elevation_rad,
                angle_alpha,
            ));
            star.angular_diameter_rad = lerp_f32(
                star.angular_diameter_rad,
                target_star.angular_diameter_rad.max(0.0),
                thermal_alpha,
            )
            .max(0.0);
            star.apparent_magnitude = lerp_f32(
                star.apparent_magnitude,
                target_star.apparent_magnitude,
                thermal_alpha,
            );
            star.transverse_angular_vel = lerp_f32(
                star.transverse_angular_vel,
                target_star.transverse_angular_vel,
                angle_alpha,
            );
            star.polarization_state = self.hysteresis[idx].current();
            star.eclipsed = target_star.eclipsed;
            star.stationary_omen = target_star.stationary_omen;
        }

        let mut frame = smoothed.clone();
        frame.epoch_reset_detected = self.pending_epoch_reset;
        self.pending_epoch_reset = false;
        smoothed.epoch_reset_detected = false;
        Some(frame)
    }

    /// Deterministic stateless interpolation between the previous and target snapshot
    /// at normalized fraction `t` in `[0.0, 1.0]`.
    pub fn sample_between(&self, t: f32) -> Option<InterpolatedSkyFrame> {
        let target = self.target_snapshot.as_ref()?;
        let Some(prev) = self.prev_snapshot.as_ref() else {
            return Some(InterpolatedSkyFrame::from_snapshot(
                target,
                self.pending_epoch_reset,
                self.snapshot_count,
            ));
        };

        let alpha = t.clamp(0.0, 1.0);
        let mut stars = [
            InterpolatedStar::from(&target.stars[0]),
            InterpolatedStar::from(&target.stars[1]),
            InterpolatedStar::from(&target.stars[2]),
        ];

        for slot in 0..3 {
            let t_star = &target.stars[slot];
            let p_star = find_matching_star(&prev.stars, t_star.star_index, slot);
            let idx = (t_star.star_index as usize).min(2);
            stars[slot] = InterpolatedStar {
                star_index: t_star.star_index,
                azimuth_rad: lerp_angle_rad(p_star.azimuth_rad, t_star.azimuth_rad, alpha),
                elevation_rad: clamp_elevation_rad(lerp_f32(
                    p_star.elevation_rad,
                    t_star.elevation_rad,
                    alpha,
                )),
                angular_diameter_rad: lerp_f32(
                    p_star.angular_diameter_rad.max(0.0),
                    t_star.angular_diameter_rad.max(0.0),
                    alpha,
                )
                .max(0.0),
                apparent_magnitude: lerp_f32(
                    p_star.apparent_magnitude,
                    t_star.apparent_magnitude,
                    alpha,
                ),
                polarization_state: self.hysteresis[idx].current(),
                transverse_angular_vel: lerp_f32(
                    p_star.transverse_angular_vel,
                    t_star.transverse_angular_vel,
                    alpha,
                ),
                eclipsed: t_star.eclipsed,
                stationary_omen: t_star.stationary_omen,
            };
        }

        Some(InterpolatedSkyFrame {
            epoch_id: target.epoch_id,
            civ_number: target.civ_number,
            civ_label: format_civ_label(target.civ_number),
            server_tick: target.server_tick,
            sim_time_years: lerp_f64(prev.sim_time_years, target.sim_time_years, alpha as f64),
            settlement_id: target.settlement_id.clone(),
            observer_lat_deg: lerp_f32(prev.observer_lat_deg, target.observer_lat_deg, alpha),
            observer_lon_deg: lerp_f32(prev.observer_lon_deg, target.observer_lon_deg, alpha),
            surface_radiative_flux_wm2: lerp_f32(
                prev.surface_radiative_flux_wm2.max(0.0),
                target.surface_radiative_flux_wm2.max(0.0),
                alpha,
            )
            .max(0.0),
            surface_temp_kelvin: lerp_f32(
                prev.surface_temp_kelvin.max(0.0),
                target.surface_temp_kelvin.max(0.0),
                alpha,
            )
            .max(0.0),
            effective_gravity_vec: lerp_vec3(
                prev.effective_gravity_vec,
                target.effective_gravity_vec,
                alpha,
            ),
            stars,
            era: target.era,
            active_catastrophe: target.active_catastrophe,
            snow_phase: target.snow_phase,
            giant_moon_present: target.giant_moon_present,
            giant_moon_azimuth_rad: lerp_angle_rad(
                prev.giant_moon_azimuth_rad,
                target.giant_moon_azimuth_rad,
                alpha,
            ),
            giant_moon_elevation_rad: clamp_elevation_rad(lerp_f32(
                prev.giant_moon_elevation_rad,
                target.giant_moon_elevation_rad,
                alpha,
            )),
            time_compression_factor: target.time_compression_factor,
            exit_portal_active: target.exit_portal_active,
            exodus_ships_completed: target.exodus_ships_completed,
            exodus_fleet_ignited: target.exodus_fleet_ignited,
            calendar_forecast: target.calendar_forecast.clone(),
            discovered_monolith_count: target.discovered_monolith_count,
            unexcavated_monolith_count: target.unexcavated_monolith_count,
            epoch_reset_detected: self.pending_epoch_reset,
            snapshot_count: self.snapshot_count,
            extrapolation_age_secs: self.extrapolation_age_secs,
        })
    }

    pub fn current_epoch_id(&self) -> Option<u64> {
        self.target_snapshot.as_ref().map(|s| s.epoch_id)
    }

    pub fn current_civ_number(&self) -> Option<u64> {
        self.target_snapshot.as_ref().map(|s| s.civ_number)
    }

    pub fn current_civ_label(&self) -> String {
        self.current_civ_number()
            .map(format_civ_label)
            .unwrap_or_else(|| format_civ_label(0))
    }

    pub fn has_history(&self) -> bool {
        self.prev_snapshot.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_star(index: u8, az_deg: f32, el_deg: f32, pol: PolarizationState) -> StellarOpticalBody {
        StellarOpticalBody {
            star_index: index,
            azimuth_rad: az_deg.to_radians(),
            elevation_rad: el_deg.to_radians(),
            angular_diameter_rad: if pol == PolarizationState::SolarCorona {
                0.0093
            } else {
                0.0001
            },
            apparent_magnitude: -26.0,
            polarization_state: pol,
            transverse_angular_vel: 0.0001,
            eclipsed: false,
            stationary_omen: false,
        }
    }

    fn make_snapshot(
        epoch_id: u64,
        civ_number: u64,
        tick: u64,
        star0_az_deg: f32,
        temp_k: f32,
        pol0: PolarizationState,
    ) -> SkyObservationSnapshot {
        SkyObservationSnapshot {
            epoch_id,
            civ_number,
            server_tick: tick,
            sim_time_years: tick as f64 * 0.01,
            settlement_id: "east-basin".to_string(),
            observer_lat_deg: 34.2,
            observer_lon_deg: 108.9,
            surface_radiative_flux_wm2: 1361.0,
            surface_temp_kelvin: temp_k,
            effective_gravity_vec: [0.0, 0.0, -9.81],
            stars: [
                make_star(0, star0_az_deg, 30.0, pol0),
                make_star(1, 120.0, 15.0, PolarizationState::FlyingStar),
                make_star(2, 240.0, -10.0, PolarizationState::FlyingStar),
            ],
            era: EraClassification::StableEra,
            active_catastrophe: CatastropheKind::None,
            snow_phase: AtmosphericSnowPhase::None,
            giant_moon_present: false,
            giant_moon_azimuth_rad: 359.0_f32.to_radians(),
            giant_moon_elevation_rad: 20.0_f32.to_radians(),
            time_compression_factor: 1.0,
            exit_portal_active: false,
            exodus_ships_completed: 0,
            exodus_fleet_ignited: false,
            calendar_forecast: None,
            discovered_monolith_count: 0,
            unexcavated_monolith_count: 0,
        }
    }

    #[test]
    fn azimuth_wrap_around_359_to_1_deg_crosses_zero() {
        let from = 359.0_f32.to_radians();
        let to = 1.0_f32.to_radians();

        let mid = lerp_angle_rad(from, to, 0.5);
        assert!(
            mid < 1e-4 || (TAU - mid) < 1e-4,
            "expected midpoint near 0 rad, got {} deg",
            mid.to_degrees()
        );

        let quarter = lerp_angle_rad(from, to, 0.25).to_degrees();
        assert!(
            (quarter - 359.5).abs() < 1e-3,
            "expected 359.5 deg, got {quarter}"
        );

        let three_quarter = lerp_angle_rad(from, to, 0.75).to_degrees();
        assert!(
            (three_quarter - 0.5).abs() < 1e-3,
            "expected 0.5 deg, got {three_quarter}"
        );

        // Reverse direction: 1 deg -> 359 deg should also cross 0 deg.
        let rev_mid = lerp_angle_rad(to, from, 0.5);
        assert!(
            rev_mid < 1e-4 || (TAU - rev_mid) < 1e-4,
            "expected reverse midpoint near 0 rad, got {} deg",
            rev_mid.to_degrees()
        );
    }

    #[test]
    fn interpolator_sample_between_wraps_without_358_deg_spin() {
        let mut interp = SkyInterpolator::new();
        assert!(!interp.push_snapshot(make_snapshot(
            1,
            1,
            10,
            359.0,
            280.0,
            PolarizationState::SolarCorona
        )));
        assert!(!interp.push_snapshot(make_snapshot(
            1,
            1,
            11,
            1.0,
            290.0,
            PolarizationState::SolarCorona
        )));

        let mid = interp.sample_between(0.5).expect("frame present");
        let deg = mid.stars[0].azimuth_rad.to_degrees();
        assert!(
            deg < 0.05 || deg > 359.95,
            "star spun wrong way across seam: {deg} deg"
        );
        assert!((mid.surface_temp_kelvin - 285.0).abs() < 1e-3);
    }

    #[test]
    fn epoch_wipe_flushes_history_snaps_and_flags_reset_once() {
        let mut interp = SkyInterpolator::new();
        interp.push_snapshot(make_snapshot(
            3,
            137,
            100,
            30.0,
            70.0,
            PolarizationState::FlyingStar,
        ));
        interp.push_snapshot(make_snapshot(
            3,
            137,
            101,
            35.0,
            65.0,
            PolarizationState::FlyingStar,
        ));
        assert!(interp.has_history());

        // Epoch Wipe: 3 -> 4 jumps to a completely different sky and temperature.
        let reset = interp.push_snapshot(make_snapshot(
            4,
            138,
            1,
            210.0,
            295.0,
            PolarizationState::SolarCorona,
        ));
        assert!(reset, "expected epoch wipe detection for epoch 3 -> 4");
        assert!(!interp.has_history(), "stale history must be flushed");
        assert_eq!(interp.current_epoch_id(), Some(4));
        assert_eq!(interp.current_civ_label(), "Civ #138");

        let frame1 = interp.sample(1.0 / 60.0).expect("snapped frame");
        assert!(frame1.epoch_reset_detected);
        assert_eq!(frame1.epoch_id, 4);
        assert!((frame1.stars[0].azimuth_rad.to_degrees() - 210.0).abs() < 1e-3);
        assert!((frame1.surface_temp_kelvin - 295.0).abs() < 1e-3);
        assert_eq!(
            frame1.stars[0].polarization_state,
            PolarizationState::SolarCorona
        );

        // Subsequent poll clears the one-shot reset flag.
        let frame2 = interp.sample(1.0 / 60.0).expect("follow-up frame");
        assert!(!frame2.epoch_reset_detected);
    }

    #[test]
    fn universe_reset_back_to_zero_also_flushes_state() {
        let mut interp = SkyInterpolator::new();
        interp.push_snapshot(make_snapshot(
            9,
            192,
            500,
            180.0,
            400.0,
            PolarizationState::SolarCorona,
        ));
        let reset = interp.push_snapshot(make_snapshot(
            0,
            0,
            1,
            10.0,
            288.15,
            PolarizationState::FlyingStar,
        ));
        assert!(reset);
        assert!(!interp.has_history());
        assert_eq!(interp.current_civ_label(), "Civ #000");
    }

    #[test]
    fn polarization_hysteresis_suppresses_single_frame_chatter() {
        let mut interp = SkyInterpolator::with_response_rates(10.0, 6.0, 2);
        interp.push_snapshot(make_snapshot(
            1,
            1,
            1,
            20.0,
            288.0,
            PolarizationState::SolarCorona,
        ));

        // Single flying-star glitch should remain latched to SolarCorona.
        interp.push_snapshot(make_snapshot(
            1,
            1,
            2,
            21.0,
            288.0,
            PolarizationState::FlyingStar,
        ));
        let f1 = interp.sample(0.016).unwrap();
        assert_eq!(
            f1.stars[0].polarization_state,
            PolarizationState::SolarCorona
        );

        // Second consecutive FlyingStar reading commits the transition.
        interp.push_snapshot(make_snapshot(
            1,
            1,
            3,
            22.0,
            288.0,
            PolarizationState::FlyingStar,
        ));
        let f2 = interp.sample(0.016).unwrap();
        assert_eq!(
            f2.stars[0].polarization_state,
            PolarizationState::FlyingStar
        );
    }

    #[test]
    fn v020_phase3_and_phase4_fields_propagate_and_reset() {
        let mut interp = SkyInterpolator::new();
        let mut snap = make_snapshot(2, 192, 50, 45.0, 290.0, PolarizationState::SolarCorona);
        snap.exodus_ships_completed = 640;
        snap.exodus_fleet_ignited = false;
        snap.discovered_monolith_count = 3;
        snap.unexcavated_monolith_count = 2;
        snap.calendar_forecast = Some(CalendarForecastSnapshot {
            precision_bits: 16,
            horizon_days: 30.0,
            predicted_era: EraClassification::StableEra,
            predicted_temp_kelvin_curve: vec![290.0, 292.0, 289.0],
            eclipse_blind_spot_risk: true,
            chaos_divergence_index: 0.78,
            generated_sim_time_years: 12.5,
        });

        interp.push_snapshot(snap);
        let f1 = interp.sample(0.016).expect("sample frame");
        assert_eq!(f1.exodus_ships_completed, 640);
        assert!(!f1.exodus_fleet_ignited);
        assert_eq!(f1.discovered_monolith_count, 3);
        assert_eq!(f1.unexcavated_monolith_count, 2);
        let fc = f1.calendar_forecast.as_ref().expect("forecast present");
        assert_eq!(fc.precision_bits, 16);
        assert!(fc.eclipse_blind_spot_risk);

        // Next snapshot ignites the 1,000-ship fleet.
        let mut snap2 = make_snapshot(2, 192, 51, 46.0, 291.0, PolarizationState::SolarCorona);
        snap2.exodus_ships_completed = 1000;
        snap2.exodus_fleet_ignited = true;
        interp.push_snapshot(snap2);
        let f2 = interp.sample(0.016).expect("sample frame 2");
        assert_eq!(f2.exodus_ships_completed, 1000);
        assert!(f2.exodus_fleet_ignited);
        assert!(f2.calendar_forecast.is_none());
    }

    #[test]
    fn enu_gravity_interpolates_smoothly_toward_syzygy_lift() {
        let mut interp = SkyInterpolator::new();
        let snap1 = make_snapshot(1, 184, 1, 20.0, 290.0, PolarizationState::SolarCorona);
        let mut snap2 = make_snapshot(1, 184, 2, 21.0, 340.0, PolarizationState::SolarCorona);
        snap2.effective_gravity_vec = [0.4, -0.2, 1.8];
        interp.push_snapshot(snap1);
        interp.push_snapshot(snap2);

        let mid = interp.sample_between(0.5).expect("midpoint frame");
        assert!((mid.effective_gravity_vec[0] - 0.2).abs() < 1e-4);
        assert!((mid.effective_gravity_vec[1] + 0.1).abs() < 1e-4);
        assert!((mid.effective_gravity_vec[2] - (-9.81 + 1.8) * 0.5).abs() < 1e-4);
    }
}
