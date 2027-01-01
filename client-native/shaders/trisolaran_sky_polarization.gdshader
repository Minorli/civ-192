shader_type sky;

// Physical Rayleigh + Mie atmospheric sky shader with polarization state switching
// for all three projected Trisolaran suns (SOLAR_CORONA vs. FLYING_STAR),
// Civ #191 fractured Giant Moon rendering, atmospheric freeze-out silver-flame starfield,
// and stationary-omen radial threat halos.

// Three projected solar bodies (Fog of Astrophysics: sky-sphere optical projections only).
uniform vec3 star_dirs[3];
uniform float star_angular_diameters[3];
uniform float star_magnitudes[3];
// 0.0 = SOLAR_CORONA (continuous photospheric disc + scorching horizon scatter)
// 1.0 = FLYING_STAR (collapsed silver-white point source + polarization cross-glare)
uniform float star_polarization_states[3];
// 1.0 when transverse angular velocity approaches zero (radial dive / Great Rip omen).
uniform float star_stationary_omens[3];
uniform int star_eclipsed[3];

// Thermodynamic & environmental controls.
uniform float surface_temp_kelvin : hint_range(2.0, 2500.0) = 288.0;
// 0 = clear, 1 = water snow, 2 = CO2 dry-ice snow, 3 = solidified O2/N2 (atmosphere gone).
uniform int snow_phase : hint_range(0, 3) = 0;
uniform float radiative_flux_wm2 : hint_range(0.0, 50000.0) = 1361.0;

// Civ #191 Great Rip fractured Giant Moon (occupies ~1/4 of the sky dome).
uniform vec3 giant_moon_dir = vec3(-0.35, 0.22, -0.91);
uniform bool giant_moon_present = false;
uniform float giant_moon_angular_radius : hint_range(0.05, 0.9) = 0.42;

// Atmospheric scattering coefficients (baseline Earth-like nitrogen/oxygen mix).
uniform vec3 rayleigh_coeff = vec3(5.8e-3, 1.35e-2, 3.31e-2);
uniform float mie_coeff : hint_range(0.0, 0.1) = 0.004;
uniform float mie_g : hint_range(0.0, 0.98) = 0.78;
uniform float atmosphere_scale_height : hint_range(0.05, 2.5) = 1.0;
uniform float horizon_haze_intensity : hint_range(0.0, 3.0) = 1.0;
uniform float starfield_intensity : hint_range(0.0, 6.0) = 1.6;
uniform float time_accel_strobe : hint_range(0.0, 1.0) = 0.0;

float hash31(vec3 p) {
	p = fract(p * 0.1031);
	p += dot(p, p.zyx + 31.32);
	return fract((p.x + p.y) * p.z);
}

vec3 hash33(vec3 p) {
	p = fract(p * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yxz + 33.33);
	return fract((p.xxy + p.yxx) * p.zyx);
}

float rayleigh_phase(float cos_theta) {
	return 0.05968310366 * (1.0 + cos_theta * cos_theta);
}

float mie_phase(float cos_theta, float g) {
	float g2 = g * g;
	float denom = pow(max(1.0 + g2 - 2.0 * g * cos_theta, 1e-4), 1.5);
	return 0.07957747154 * ((1.0 - g2) / denom);
}

// Compute orthonormal basis around a direction vector for polarization cross-glare.
void build_basis(vec3 forward, out vec3 right_vec, out vec3 up_vec) {
	vec3 helper = abs(forward.y) > 0.95 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0);
	right_vec = normalize(cross(helper, forward));
	up_vec = normalize(cross(forward, right_vec));
}

// Procedural starfield that sharpens into intense "silver flames" when O2/N2 freezes out.
vec3 sample_silver_flame_stars(vec3 dir, float freeze_out_factor, float atmospheric_clarity) {
	vec3 color = vec3(0.0);
	// Two angular grid densities for rich deep-sky parallax.
	for (int layer = 0; layer < 2; layer++) {
		float scale = (layer == 0) ? 140.0 : 280.0;
		vec3 p = dir * scale;
		vec3 cell = floor(p);
		vec3 f = fract(p) - 0.5;
		vec3 rnd = hash33(cell + float(layer) * 19.73);
		float threshold = (layer == 0) ? 0.985 : 0.991;
		if (rnd.x > threshold) {
			vec3 offset = (rnd - 0.5) * 0.65;
			float dist = length(f - offset);
			float core = exp(-dist * dist * (layer == 0 ? 110.0 : 180.0));
			float halo = exp(-dist * (layer == 0 ? 16.0 : 26.0)) * freeze_out_factor;
			// Gentle scintillation during freeze-out / clear vacuum (half-amplitude anti-flicker).
			float twinkle = 0.86 + 0.14 * sin(TIME * (2.5 + rnd.y * 5.0) + rnd.z * 6.28318);
			float flame_flicker = 1.0 + freeze_out_factor * 0.325 * sin(TIME * (7.0 + rnd.z * 11.0) + rnd.x * 19.0);
			vec3 tint = mix(vec3(0.76, 0.85, 1.0), vec3(0.95, 0.98, 1.0), freeze_out_factor);
			color += tint * (core * twinkle + halo * 0.45 * flame_flicker);
		}
	}
	return color * starfield_intensity * atmospheric_clarity;
}

// Render the fractured quarter-sky Giant Moon left by the Civ #191 Great Rip.
vec3 sample_giant_moon(vec3 dir, vec3 moon_dir_n, vec3 key_light_dir, float key_energy) {
	float cos_a = dot(dir, moon_dir_n);
	float cos_edge = cos(giant_moon_angular_radius);
	if (cos_a < cos_edge * 0.92) {
		return vec3(0.0);
	}
	float angle = acos(clamp(cos_a, -1.0, 1.0));
	float r_norm = angle / max(giant_moon_angular_radius, 1e-4);
	// Soft horizon terminator fade so disk doesn't clip harshly.
	float disc_mask = 1.0 - smoothstep(0.97, 1.005, r_norm);
	if (disc_mask <= 0.001) {
		return vec3(0.0);
	}

	vec3 m_right, m_up;
	build_basis(moon_dir_n, m_right, m_up);
	vec2 uv = vec2(dot(dir, m_right), dot(dir, m_up)) / max(sin(giant_moon_angular_radius), 1e-4);
	float z = sqrt(max(1.0 - dot(uv, uv), 0.0));
	vec3 local_n = normalize(m_right * uv.x + m_up * uv.y - moon_dir_n * z);

	// Procedural mare/regolith ridges + Great Rip fracture fissures.
	float n1 = hash31(floor(local_n * 18.0));
	float n2 = hash31(floor(local_n * 42.0));
	float n3 = sin(local_n.x * 16.0 + n1 * 4.0) * sin(local_n.y * 14.0 - n2 * 3.0);
	float crater_shade = clamp(0.68 + 0.16 * n1 + 0.08 * n2 + 0.08 * n3, 0.35, 1.0);

	// Fractured magma/crust scar across the torn hemisphere.
	float fissure_coord = abs(uv.x * 0.8 + uv.y * 0.55 - 0.12 * sin(uv.y * 9.0));
	float fissure = 1.0 - smoothstep(0.015, 0.055, fissure_coord);
	float rim_chip = smoothstep(0.68, 0.96, uv.x - uv.y * 0.35 + 0.12 * n1);
	disc_mask *= (1.0 - 0.62 * rim_chip);

	// Lambert + dawn rim illumination.
	float ndl = clamp(dot(local_n, key_light_dir), 0.0, 1.0);
	float ambient = 0.09 + 0.06 * clamp(key_energy, 0.0, 1.0);
	vec3 rock_albedo = mix(vec3(0.46, 0.44, 0.41), vec3(0.74, 0.71, 0.66), crater_shade);
	vec3 scar_glow = vec3(0.85, 0.32, 0.12) * fissure * 0.55;
	// Subtle pale crescent morning wash matching the Pendulum monument dawn.
	vec3 moon_col = rock_albedo * (ambient + ndl * (0.95 + 0.45 * clamp(key_energy, 0.0, 1.0))) + scar_glow;
	return moon_col * disc_mask;
}

void sky() {
	vec3 dir = normalize(EYEDIR);
	float up_y = clamp(dir.y, -1.0, 1.0);
	float zenith = max(up_y, 0.0);

	// Atmospheric freeze-out: when temperature drops below ~90 K or snow_phase == 3,
	// oxygen & nitrogen precipitate out of the atmosphere leaving near-vacuum clarity.
	float temp_density = smoothstep(52.0, 120.0, surface_temp_kelvin);
	float phase_density = (snow_phase >= 3) ? 0.04 : ((snow_phase == 2) ? 0.58 : ((snow_phase == 1) ? 0.85 : 1.0));
	float atmo_density = clamp(temp_density * phase_density * atmosphere_scale_height, 0.02, 2.0);
	float freeze_out_factor = clamp(1.0 - smoothstep(55.0, 105.0, surface_temp_kelvin), 0.0, 1.0);
	if (snow_phase >= 3) {
		freeze_out_factor = 1.0;
	}

	// Optical depth approximation toward the horizon.
	float optical_depth = exp(-zenith * 3.8) * atmo_density;
	float heat_factor = smoothstep(320.0, 900.0, surface_temp_kelvin);
	float inferno_factor = smoothstep(550.0, 1400.0, surface_temp_kelvin);

	vec3 total_scatter = vec3(0.0);
	vec3 total_stars = vec3(0.0);
	float total_solar_elev = 0.0;
	float total_corona_energy = 0.0;
	vec3 dominant_dir = vec3(0.0, 0.4, -0.9);
	float dominant_energy = 0.0;

	for (int i = 0; i < 3; i++) {
		if (star_eclipsed[i] != 0) {
			continue;
		}
		vec3 s_dir = normalize(length(star_dirs[i]) > 1e-4 ? star_dirs[i] : vec3(0.0, 0.3, -0.95));
		float ang_diam = max(star_angular_diameters[i], 0.0005);
		float ang_rad = ang_diam * 0.5;
		float mag = star_magnitudes[i];
		float pol_state = clamp(star_polarization_states[i], 0.0, 1.0); // 0 = CORONA, 1 = FLYING_STAR
		float omen = clamp(star_stationary_omens[i], 0.0, 1.0);

		// Convert apparent magnitude to linear radiance weight (clamped for stable ACES HDR).
		float flux_weight = clamp(pow(2.512, clamp(-mag - 12.0, -8.0, 16.0)) * 0.004, 0.015, 24.0);
		float day_factor = smoothstep(-0.18, 0.14, s_dir.y);
		float cos_theta = dot(dir, s_dir);
		float angle = acos(clamp(cos_theta, -1.0, 1.0));

		if (day_factor * flux_weight * (1.0 - pol_state) > dominant_energy) {
			dominant_energy = day_factor * flux_weight * (1.0 - pol_state);
			dominant_dir = s_dir;
		}

		total_solar_elev = max(total_solar_elev, day_factor * (1.0 - pol_state));
		total_corona_energy += flux_weight * day_factor * (1.0 - pol_state);

		// ------------------------------------------------------------------
		// 1. SOLAR_CORONA atmospheric scattering & scorching horizon band.
		// ------------------------------------------------------------------
		float corona_weight = 1.0 - pol_state;
		if (corona_weight > 0.001) {
			float sun_airmass = 1.0 - clamp(s_dir.y, 0.0, 1.0);
			vec3 extinction = exp(-rayleigh_coeff * (22.0 + 95.0 * sun_airmass) * atmo_density);
			vec3 sun_tint = mix(vec3(1.0, 0.94, 0.85), vec3(1.0, 0.42, 0.16), clamp(sun_airmass * 0.85 + heat_factor * 0.5, 0.0, 1.0));
			sun_tint = mix(sun_tint, vec3(1.0, 0.24, 0.08), inferno_factor * 0.55);

			float r_phase = rayleigh_phase(cos_theta);
			float m_phase = mie_phase(cos_theta, mie_g);

			vec3 rayleigh_sky = rayleigh_coeff * 26.0 * r_phase * (0.25 + 1.9 * optical_depth) * atmo_density;
			vec3 mie_sky = vec3(1.0, 0.78, 0.56) * mie_coeff * 42.0 * m_phase * (0.3 + 2.4 * optical_depth) * atmo_density * horizon_haze_intensity;

			float horizon_glow = exp(-abs(up_y) * 7.5) * (0.4 + 1.2 * sun_airmass) * atmo_density;
			vec3 scorch_band = mix(vec3(1.0, 0.58, 0.24), vec3(1.0, 0.18, 0.06), inferno_factor) * horizon_glow * 0.9;

			total_scatter += (rayleigh_sky * extinction + mie_sky * sun_tint + scorch_band) * day_factor * clamp(flux_weight, 0.0, 6.0) * corona_weight;

			// Photospheric disc + chromospheric corona aureole.
			float disc = 1.0 - smoothstep(ang_rad * 0.88, ang_rad * 1.06, angle);
			float limb = smoothstep(ang_rad * 1.02, ang_rad * 0.15, angle);
			float corona_halo = exp(-max(angle - ang_rad, 0.0) / max(ang_rad * 1.4, 0.04)) * 2.2;
			float giant_boost = smoothstep(0.06, 0.5, ang_diam);
			vec3 disc_col = mix(vec3(12.0, 10.2, 8.1), vec3(16.0, 5.2, 1.4), clamp(sun_airmass * 0.65 + giant_boost * 0.55 + inferno_factor * 0.4, 0.0, 1.0));
			disc_col *= mix(0.65, 1.25, limb);
			vec3 corona_col = mix(vec3(3.2, 2.1, 1.1), vec3(4.5, 1.1, 0.25), inferno_factor) * corona_halo;

			float horizon_vis = smoothstep(-0.04, 0.03, up_y);
			total_stars += (disc_col * disc + corona_col * (0.4 + 0.6 * atmo_density)) * horizon_vis * corona_weight * clamp(flux_weight * 0.35 + 0.5, 0.35, 3.0);
		}

		// ------------------------------------------------------------------
		// 2. FLYING_STAR collapsed point source + polarization cross-glare.
		// ------------------------------------------------------------------
		if (pol_state > 0.001) {
			float point_core = exp(-angle * angle / 0.000018);
			float inner_flare = exp(-angle / 0.011);
			// Orthogonal polarization cross-glare spikes from high-altitude atmospheric crystal refraction.
			vec3 s_right, s_up;
			build_basis(s_dir, s_right, s_up);
			float dx = abs(dot(dir, s_right));
			float dy = abs(dot(dir, s_up));
			float cross_spike_h = exp(-dy * 155.0) * exp(-dx * 12.0);
			float cross_spike_v = exp(-dx * 155.0) * exp(-dy * 12.0);
			float cross_glare = (cross_spike_h + cross_spike_v) * smoothstep(-0.1, 0.35, cos_theta);

			float shimmer = 0.95 + 0.05 * sin(TIME * (11.0 + float(i) * 3.7));
			float omen_pulse = 1.0 + omen * (0.65 + 0.55 * sin(TIME * 4.5));
			vec3 fs_col = mix(vec3(0.84, 0.92, 1.0), vec3(0.96, 0.98, 1.0), freeze_out_factor);
			// Stationary Flying Star takes on a stark blood-amber warning ring.
			vec3 omen_ring = vec3(1.0, 0.24, 0.14) * exp(-pow((angle - 0.022) / 0.004, 2.0)) * omen * omen_pulse * 2.2;

			float horizon_vis = smoothstep(-0.02, 0.03, up_y);
			total_stars += (fs_col * (point_core * 18.0 + inner_flare * 2.2 + cross_glare * 1.45) * shimmer + omen_ring) * horizon_vis * pol_state;
		}
	}

	// Night base luminance and deep-space transition during Eternal Night / atmospheric freeze-out.
	float night_mask = clamp(1.0 - smoothstep(0.05, 0.65, total_solar_elev + total_corona_energy * 0.2), 0.0, 1.0);
	float star_vis = clamp(max(night_mask, freeze_out_factor * 0.92), 0.0, 1.0);
	vec3 night_zenith = mix(vec3(0.008, 0.012, 0.024), vec3(0.0015, 0.002, 0.005), freeze_out_factor);
	vec3 night_horizon = mix(vec3(0.018, 0.028, 0.048), vec3(0.004, 0.008, 0.018), freeze_out_factor);
	vec3 base_night = mix(night_horizon, night_zenith, pow(max(zenith, 0.0001), 0.55));

	// Frozen sky starfield ("silver flames") visible above the horizon.
	float sky_mask = smoothstep(-0.04, 0.04, up_y);
	vec3 starfield = sample_silver_flame_stars(dir, freeze_out_factor, star_vis) * sky_mask;

	// Giant Moon (Civ #191 Great Rip).
	vec3 moon_col = vec3(0.0);
	if (giant_moon_present && length(giant_moon_dir) > 1e-4) {
		moon_col = sample_giant_moon(dir, normalize(giant_moon_dir), dominant_dir, dominant_energy) * sky_mask;
	}

	// Ground hemisphere bounce color for coherent SDFGI / reflection probes.
	vec3 ground_cold = mix(vec3(0.025, 0.032, 0.045), vec3(0.045, 0.068, 0.095), freeze_out_factor);
	vec3 ground_warm = mix(vec3(0.18, 0.12, 0.08), vec3(0.45, 0.14, 0.04), inferno_factor);
	vec3 ground_bounce = mix(ground_cold, ground_warm, clamp(total_corona_energy * 0.35 + heat_factor * 0.4, 0.0, 1.0));
	// Below-horizon blend with subtle horizon fog seam.
	float above_horizon = smoothstep(-0.06, 0.02, up_y);

	vec3 upper_sky = base_night + total_scatter + starfield + moon_col + total_stars;
	// Steady non-flickering warm horizon sheen when hourglass time acceleration engages.
	vec3 accel_horizon_sheen = vec3(0.04, 0.028, 0.012) * time_accel_strobe * exp(-abs(up_y) * 6.0);
	vec3 final_col = mix(ground_bounce, upper_sky, above_horizon) + accel_horizon_sheen;

	COLOR = max(final_col, vec3(0.0));
}
