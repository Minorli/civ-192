shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

// Canonical 48-Year Eternal Night "Three-Layer Frozen Atmosphere Snow Profile"
// + Gobi Desert rock / scorched char transition driven by surface_temp_kelvin.
//   Phase 0: Bare Gobi bedrock / dust / thermal ember scorch
//   Phase 1: Ordinary white water-crystal snow (early Eternal Night)
//   Phase 2: Heavy dark CO2 dry-ice snow ("like congealed darkness")
//   Phase 3: Translucent pale-blue mica flakes of solidified O2 and N2 under torchlight

uniform int snow_phase : hint_range(0, 3) = 0;
uniform float snow_accumulation : hint_range(0.0, 1.0) = 0.0;
uniform float surface_temp_kelvin : hint_range(2.0, 2500.0) = 288.0;
uniform bool is_falling_flake = false;

// Torchlight position for O2/N2 crystalline pale-blue specular glint.
uniform vec3 torch_world_pos = vec3(0.0, 4.0, 0.0);
uniform vec3 torch_color : source_color = vec3(1.0, 0.56, 0.22);
uniform float torch_intensity : hint_range(0.0, 8.0) = 2.4;

// Base desert albedo controls.
uniform vec3 gobi_albedo : source_color = vec3(0.27, 0.22, 0.17);
uniform vec3 scorch_albedo : source_color = vec3(0.11, 0.04, 0.025);
uniform vec3 water_snow_albedo : source_color = vec3(0.84, 0.88, 0.93);
uniform vec3 co2_snow_albedo : source_color = vec3(0.09, 0.095, 0.115);
uniform vec3 oxynit_mica_albedo : source_color = vec3(0.52, 0.78, 0.96);

varying vec3 v_world_pos;
varying vec3 v_world_normal;

float hash21(vec2 p) {
	p = fract(p * vec2(123.34, 456.21));
	p += dot(p, p + 45.32);
	return fract(p.x * p.y);
}

float value_noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	float a = hash21(i);
	float b = hash21(i + vec2(1.0, 0.0));
	float c = hash21(i + vec2(0.0, 1.0));
	float d = hash21(i + vec2(1.0, 1.0));
	return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

float fbm(vec2 p) {
	float v = 0.0;
	float amp = 0.5;
	for (int i = 0; i < 4; i++) {
		v += amp * value_noise(p);
		p = p * 2.07 + vec2(11.3, 7.1);
		amp *= 0.5;
	}
	return v;
}

void vertex() {
	vec3 world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	if (is_falling_flake) {
		// Subtle flutter for flat mica-like O2/N2 plates vs. heavy straight CO2 drop.
		float flutter = (snow_phase == 3) ? 0.18 : ((snow_phase == 2) ? 0.02 : 0.08);
		VERTEX.x += sin(TIME * 2.8 + world_pos.y * 0.9 + world_pos.z * 0.3) * flutter;
		VERTEX.z += cos(TIME * 2.3 + world_pos.y * 0.7 + world_pos.x * 0.3) * flutter;
	}
	v_world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	v_world_normal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

void fragment() {
	vec2 uv_world = v_world_pos.xz;
	float detail = fbm(uv_world * 0.18);
	float fine = value_noise(uv_world * 2.6);
	float micro_sparkle = hash21(floor(uv_world * 42.0) + floor(vec2(TIME * 0.35)));

	vec3 base_col = gobi_albedo * (0.78 + 0.38 * detail);
	float base_rough = 0.94;
	float base_spec = 0.25;
	float base_metal = 0.0;
	vec3 base_emit = vec3(0.0);

	// Giant Sun / dual-sun scorching heat cracks.
	float heat_scorch = smoothstep(380.0, 720.0, surface_temp_kelvin);
	float ember_heat = smoothstep(620.0, 1250.0, surface_temp_kelvin);
	if (heat_scorch > 0.001 && !is_falling_flake) {
		float crack = smoothstep(0.68, 0.79, abs(value_noise(uv_world * 0.45) - 0.5) * 2.0);
		base_col = mix(base_col, scorch_albedo, heat_scorch * 0.85);
		base_emit += vec3(1.0, 0.28, 0.05) * crack * ember_heat * 2.2;
		base_rough = mix(base_rough, 0.98, heat_scorch);
	}

	if (is_falling_flake) {
		// Falling precipitation flake appearance keyed to snow_phase.
		vec3 to_torch = torch_world_pos - v_world_pos;
		float torch_dist = max(length(to_torch), 0.5);
		float torch_atten = torch_intensity / (1.0 + 0.045 * torch_dist * torch_dist);
		float glint = smoothstep(0.65, 0.99, abs(sin(TIME * 6.5 + v_world_pos.x * 3.1 + v_world_pos.y * 2.2)));

		if (snow_phase <= 1) {
			ALBEDO = water_snow_albedo;
			ROUGHNESS = 0.78;
			SPECULAR = 0.35;
			EMISSION = torch_color * torch_atten * 0.12;
		} else if (snow_phase == 2) {
			// Heavy, dark CO2 dry-ice flakes ("congealed darkness").
			ALBEDO = co2_snow_albedo * (0.75 + 0.25 * fine);
			ROUGHNESS = 0.62;
			SPECULAR = 0.55;
			METALLIC = 0.15;
			EMISSION = vec3(0.01, 0.014, 0.022) + torch_color * torch_atten * 0.04;
		} else {
			// Translucent pale-blue O2/N2 mica flakes catching torchlight.
			ALBEDO = oxynit_mica_albedo;
			ROUGHNESS = 0.14;
			SPECULAR = 0.95;
			METALLIC = 0.35;
			RIM = 0.75;
			RIM_TINT = 0.4;
			vec3 blue_mica = mix(vec3(0.28, 0.58, 0.95), vec3(0.75, 0.92, 1.0), glint);
			EMISSION = blue_mica * (0.35 + glint * 0.95) * (0.45 + torch_atten * 1.15);
		}
	} else {
		// Terrain stratigraphy: accumulate upward-facing slopes only.
		float slope_mask = smoothstep(0.32, 0.78, v_world_normal.y);
		float phase_amount = clamp(snow_accumulation, 0.0, 1.0) * slope_mask;

		// Layer 1: white H2O snow.
		float h2o_cov = (snow_phase >= 1) ? clamp(phase_amount * (0.75 + 0.5 * detail), 0.0, 1.0) : 0.0;
		if (snow_phase >= 2) {
			h2o_cov = clamp(slope_mask * (0.85 + 0.15 * detail), 0.0, 1.0);
		}
		vec3 h2o_col = water_snow_albedo * (0.88 + 0.12 * fine);
		base_col = mix(base_col, h2o_col, h2o_cov);
		base_rough = mix(base_rough, 0.74, h2o_cov);

		// Layer 2: dark, dense CO2 dry-ice stratum ("congealed darkness").
		if (snow_phase >= 2) {
			float co2_cov = clamp(phase_amount * smoothstep(0.18, 0.85, detail + 0.25), 0.0, 1.0);
			if (snow_phase >= 3) {
				co2_cov = clamp(slope_mask * smoothstep(0.1, 0.75, detail + 0.35), 0.0, 1.0);
			}
			vec3 co2_col = co2_snow_albedo * (0.72 + 0.48 * fine);
			base_col = mix(base_col, co2_col, co2_cov);
			base_rough = mix(base_rough, 0.54, co2_cov);
			base_spec = mix(base_spec, 0.62, co2_cov);
			base_metal = mix(base_metal, 0.18, co2_cov);
		}

		// Layer 3: translucent pale-blue O2/N2 crystalline mica crust under torchlight.
		if (snow_phase >= 3) {
			float mica_cov = clamp(phase_amount * smoothstep(0.12, 0.88, fbm(uv_world * 0.42 + vec2(3.7, -2.1)) + 0.22), 0.0, 1.0);
			float sparkle = smoothstep(0.92, 0.995, micro_sparkle);
			vec3 to_torch = torch_world_pos - v_world_pos;
			float torch_dist = max(length(to_torch), 0.5);
			float torch_atten = torch_intensity / (1.0 + 0.025 * torch_dist * torch_dist);
			vec3 view_dir = normalize(CAMERA_POSITION_WORLD - v_world_pos);
			float fresnel = pow(1.0 - clamp(dot(normalize(v_world_normal), view_dir), 0.0, 1.0), 3.0);

			vec3 mica_col = mix(oxynit_mica_albedo * 0.72, vec3(0.76, 0.92, 1.0), fresnel * 0.7 + sparkle * 0.3);
			base_col = mix(base_col, mica_col, mica_cov);
			base_rough = mix(base_rough, 0.16, mica_cov);
			base_spec = mix(base_spec, 0.92, mica_cov);
			base_metal = mix(base_metal, 0.28, mica_cov);
			base_emit += mix(vec3(0.12, 0.34, 0.62), vec3(0.55, 0.85, 1.0), sparkle) * mica_cov * (0.08 + fresnel * 0.28 + torch_atten * 0.42 + sparkle * 0.65);
		}

		ALBEDO = base_col;
		ROUGHNESS = base_rough;
		SPECULAR = base_spec;
		METALLIC = base_metal;
		EMISSION = base_emit;
	}
}
