shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

// Procedural Yin-Shang Rammed Earth, Vermilion Palace Lacquer & Taiji-Bagua Altar Shader
// (殷商夯土巨石、朱漆金箍与朝歌太极八卦二十八宿祭坛石刻 Shader)
//
// surface_variant:
//   0 = Layered Yin-Shang rammed-earth strata & monumental ashlar stone blocks
//   1 = Vermilion lacquer (朱漆) palace pillars & eave beams with gold/bronze collar bands
//   2 = Carved stone Taiji-Bagua & 28-Lunar-Mansion altar floor tiles with bronze inlay

uniform int surface_variant : hint_range(0, 2) = 0;
uniform float block_scale : hint_range(0.1, 4.0) = 0.55;
uniform float strata_intensity : hint_range(0.0, 1.0) = 0.65;
uniform float altar_radius : hint_range(2.0, 30.0) = 12.0;
uniform float relief_strength : hint_range(0.0, 4.0) = 1.2;
uniform bool use_object_space = false;

uniform vec3 earth_ochre : source_color = vec3(0.42, 0.31, 0.20);
uniform vec3 earth_slate : source_color = vec3(0.21, 0.19, 0.17);
uniform vec3 mortar_color : source_color = vec3(0.12, 0.10, 0.085);

uniform vec3 lacquer_red : source_color = vec3(0.46, 0.085, 0.062);
uniform vec3 lacquer_dark : source_color = vec3(0.24, 0.042, 0.032);
uniform vec3 gold_trim : source_color = vec3(0.82, 0.63, 0.30);

uniform vec3 altar_yin : source_color = vec3(0.09, 0.095, 0.105);
uniform vec3 altar_yang : source_color = vec3(0.68, 0.64, 0.55);
uniform vec3 altar_outer_stone : source_color = vec3(0.27, 0.25, 0.22);

uniform vec3 emission_color : source_color = vec3(0.88, 0.58, 0.24);
uniform float emission_strength : hint_range(0.0, 3.0) = 0.0;

varying vec3 v_sample_pos;
varying vec3 v_sample_normal;
varying vec3 v_local_pos;

float hash21(vec2 p) {
	p = fract(p * vec2(234.34, 435.345));
	p += dot(p, p + 34.23);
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
	float a = 0.5;
	for (int i = 0; i < 4; i++) {
		v += a * value_noise(p);
		p = p * 2.07 + vec2(13.7, 5.1);
		a *= 0.5;
	}
	return v;
}

// Bagua trigram solid/broken bar lookup (outermost line = 2, middle = 1, inner = 0).
// Authentic Xiantian Bagua order clockwise from South/North axes.
float trigram_bit(int idx, int line) {
	int code = 0;
	if (idx == 0) { code = 7; }      // Qian  (111)
	else if (idx == 1) { code = 3; } // Xun   (011)
	else if (idx == 2) { code = 2; } // Kan   (010)
	else if (idx == 3) { code = 1; } // Gen   (001)
	else if (idx == 4) { code = 0; } // Kun   (000)
	else if (idx == 5) { code = 4; } // Zhen  (100)
	else if (idx == 6) { code = 5; } // Li    (101)
	else if (idx == 7) { code = 6; } // Dui   (110)

	if (line == 0) {
		return float(code & 1);
	} else if (line == 1) {
		return float((code >> 1) & 1);
	}
	return float((code >> 2) & 1);
}

void vertex() {
	v_local_pos = VERTEX;
	if (use_object_space) {
		v_sample_pos = VERTEX;
		v_sample_normal = normalize(NORMAL);
	} else {
		v_sample_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
		v_sample_normal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	}
}

void fragment() {
	vec3 n_abs = abs(normalize(v_sample_normal));
	vec3 tri_w = pow(max(n_abs, vec3(1e-4)), vec3(4.0));
	tri_w /= max(tri_w.x + tri_w.y + tri_w.z, 1e-4);

	vec3 col = earth_ochre;
	float rough = 0.90;
	float metal = 0.02;
	float clearcoat = 0.0;
	float clearcoat_rough = 0.25;
	float h_val = 0.5;
	float inlay_mask = 0.0;

	if (surface_variant == 0) {
		// Variant 0: Yin-Shang rammed-earth strata & monumental ashlar stone blocks.
		vec2 uv_xz = v_sample_pos.xz * block_scale;
		vec2 uv_xy = v_sample_pos.xy * block_scale;
		vec2 uv_zy = v_sample_pos.zy * block_scale;

		// Running-bond ashlar grid along vertical walls & top slabs.
		float row_xy = floor(uv_xy.y * 2.0);
		vec2 st_xy = vec2(uv_xy.x + mod(row_xy, 2.0) * 0.5, uv_xy.y * 2.0);
		float row_zy = floor(uv_zy.y * 2.0);
		vec2 st_zy = vec2(uv_zy.x + mod(row_zy, 2.0) * 0.5, uv_zy.y * 2.0);
		float row_xz = floor(uv_xz.y * 1.4);
		vec2 st_xz = vec2(uv_xz.x * 0.7 + mod(row_xz, 2.0) * 0.5, uv_xz.y * 1.4);

		vec2 f_xy = fract(st_xy);
		vec2 f_zy = fract(st_zy);
		vec2 f_xz = fract(st_xz);

		float edge_xy = min(min(f_xy.x, 1.0 - f_xy.x), min(f_xy.y, 1.0 - f_xy.y) * 0.85);
		float edge_zy = min(min(f_zy.x, 1.0 - f_zy.x), min(f_zy.y, 1.0 - f_zy.y) * 0.85);
		float edge_xz = min(min(f_xz.x, 1.0 - f_xz.x), min(f_xz.y, 1.0 - f_xz.y));

		float mortar_xy = 1.0 - smoothstep(0.018, 0.052, edge_xy);
		float mortar_zy = 1.0 - smoothstep(0.018, 0.052, edge_zy);
		float mortar_xz = 1.0 - smoothstep(0.018, 0.048, edge_xz);
		float mortar = mortar_xy * tri_w.z + mortar_zy * tri_w.x + mortar_xz * tri_w.y;

		float block_id_xy = hash21(floor(st_xy));
		float block_id_zy = hash21(floor(st_zy));
		float block_id_xz = hash21(floor(st_xz));
		float block_id = block_id_xy * tri_w.z + block_id_zy * tri_w.x + block_id_xz * tri_w.y;

		float noise_macro = fbm(v_sample_pos.xz * 0.65 + v_sample_pos.xy * 0.45);
		float grit = value_noise(v_sample_pos.xy * 9.5 + v_sample_pos.zy * 8.3 + v_sample_pos.xz * 10.2);

		// Compacted rammed-earth horizontal strata (夯层).
		float strata_warp = fbm(vec2(v_sample_pos.x * 0.32 + v_sample_pos.z * 0.32, v_sample_pos.y * 0.25)) * 0.55;
		float strata = sin((v_sample_pos.y * 4.8 + strata_warp * 3.1) * 3.14159265) * 0.5 + 0.5;
		strata = mix(strata, value_noise(vec2(v_sample_pos.y * 12.0, strata_warp * 4.0)), 0.42);
		float wall_mask = clamp(tri_w.x + tri_w.z, 0.0, 1.0);

		vec3 stone_col = mix(earth_slate, earth_ochre, clamp(0.32 + block_id * 0.44 + (noise_macro - 0.5) * 0.25, 0.0, 1.0));
		stone_col = mix(stone_col, earth_ochre * 1.12, strata * strata_intensity * wall_mask * 0.48);
		stone_col *= mix(0.84, 1.12, grit);

		// Subtle base plinth damp/soot darkening.
		float damp = smoothstep(2.2, 0.0, v_sample_pos.y) * 0.22;
		stone_col *= (1.0 - damp);

		col = mix(stone_col, mortar_color, mortar * 0.88);
		rough = mix(0.88 + (grit - 0.5) * 0.12, 0.97, mortar);
		metal = 0.02;
		h_val = (1.0 - mortar) * 0.72 + strata * 0.16 * wall_mask + grit * 0.12;

	} else if (surface_variant == 1) {
		// Variant 1: Vermilion palace lacquer (朱漆) with bronze/gold collar bands.
		float grain_ang = v_sample_pos.x * 6.0 + v_sample_pos.z * 6.0;
		float woodgrain = fbm(vec2(grain_ang * 2.8, v_sample_pos.y * 1.6));
		float lacquer_wear = fbm(vec2(v_sample_pos.x * 1.8 + v_sample_pos.z * 1.8, v_sample_pos.y * 2.4));

		// Horizontal gold/bronze collar bands spaced along height.
		float band_coord = fract(v_local_pos.y * 0.52 + 0.5);
		float band_dist = abs(band_coord - 0.5);
		float collar_band = 1.0 - smoothstep(0.032, 0.044, band_dist);
		float collar_edge = (1.0 - smoothstep(0.004, 0.012, abs(band_dist - 0.036)));
		// Subtle geometric fret ticks inside each collar band.
		float circ_ang = atan(v_local_pos.z, v_local_pos.x);
		float fret_tick = step(0.45, fract((circ_ang / 6.2831853 + 0.5) * 18.0 + v_local_pos.x * 2.5));
		float collar_gold = collar_band * mix(0.75, 1.0, fret_tick) + collar_edge;
		collar_gold = clamp(collar_gold, 0.0, 1.0);

		vec3 red_col = mix(lacquer_dark, lacquer_red, clamp(0.62 + woodgrain * 0.32 - lacquer_wear * 0.18, 0.0, 1.0));
		col = mix(red_col, gold_trim, collar_gold);

		rough = mix(0.32 + lacquer_wear * 0.10, 0.24, collar_gold);
		metal = mix(0.06, 0.90, collar_gold);
		clearcoat = mix(0.68, 0.20, collar_gold);
		clearcoat_rough = 0.18;
		inlay_mask = collar_gold;
		h_val = 0.45 + collar_gold * 0.38 + woodgrain * 0.08;

	} else {
		// Variant 2: Carved stone Taiji-Bagua & 28-Lunar-Mansion altar floor (太极八卦祭坛).
		vec2 p = v_local_pos.xz / max(altar_radius, 0.1);
		float r = length(p);
		float ang = atan(p.y, p.x); // [-PI, PI]
		float ang01 = fract((ang + 3.14159265) / 6.2831853);

		float stone_noise = fbm(v_local_pos.xz * 0.85);
		float stone_grit = value_noise(v_local_pos.xz * 6.5);

		// Radial & concentric stone slab joints.
		float radial_ring = abs(fract(r * 5.0) - 0.5);
		float ring_joint = 1.0 - smoothstep(0.008, 0.022, radial_ring);
		float spoke_freq = r > 0.68 ? 28.0 : 8.0;
		float spoke_joint = 1.0 - smoothstep(0.006, 0.018, abs(fract(ang01 * spoke_freq) - 0.5) * r * 1.4);
		float joint = clamp(max(ring_joint, spoke_joint * step(0.34, r)), 0.0, 1.0);

		vec3 base_stone = mix(altar_outer_stone * 0.88, altar_outer_stone * 1.12, stone_noise);
		float is_taiji_zone = 1.0 - smoothstep(0.31, 0.325, r);
		float is_bagua_zone = smoothstep(0.38, 0.395, r) * (1.0 - smoothstep(0.65, 0.665, r));

		// Inner Taiji Yin-Yang disc (r < 0.32).
		float half_r = 0.16;
		float top_eye_d = length(p - vec2(0.0, half_r));
		float bot_eye_d = length(p - vec2(0.0, -half_r));
		float side = smoothstep(-0.006, 0.006, p.x);
		if (top_eye_d < half_r) {
			side = 1.0;
		} else if (bot_eye_d < half_r) {
			side = 0.0;
		}
		float dot_top = 1.0 - smoothstep(0.036, 0.044, top_eye_d);
		float dot_bot = 1.0 - smoothstep(0.036, 0.044, bot_eye_d);
		float taiji_val = mix(side, 1.0 - side, clamp(dot_top + dot_bot, 0.0, 1.0));
		float eye_rim = max(
			1.0 - smoothstep(0.004, 0.011, abs(top_eye_d - 0.042)),
			1.0 - smoothstep(0.004, 0.011, abs(bot_eye_d - 0.042))
		);

		vec3 taiji_col = mix(altar_yin, altar_yang, taiji_val) * mix(0.88, 1.10, stone_noise);
		base_stone = mix(base_stone, taiji_col, is_taiji_zone);

		// Concentric bronze divider rings.
		float bronze_ring = 0.0;
		bronze_ring = max(bronze_ring, 1.0 - smoothstep(0.005, 0.014, abs(r - 0.32)));
		bronze_ring = max(bronze_ring, 1.0 - smoothstep(0.004, 0.011, abs(r - 0.375)));
		bronze_ring = max(bronze_ring, 1.0 - smoothstep(0.005, 0.014, abs(r - 0.665)));
		bronze_ring = max(bronze_ring, 1.0 - smoothstep(0.005, 0.013, abs(r - 0.90)));
		bronze_ring = max(bronze_ring, eye_rim * is_taiji_zone);

		// Eight Bagua Trigrams arranged radially (r in [0.40, 0.63]).
		float sector_f = ang01 * 8.0;
		int sector_idx = int(mod(floor(sector_f), 8.0));
		float sector_u = fract(sector_f) - 0.5;
		float bar_mask = 0.0;
		if (is_bagua_zone > 0.01 && abs(sector_u) < 0.30) {
			float r_norm = (r - 0.42) / 0.19;
			for (int line = 0; line < 3; line++) {
				float line_center = (float(line) + 0.5) / 3.0;
				float in_band = 1.0 - smoothstep(0.095, 0.125, abs(r_norm - line_center));
				float solid = trigram_bit(sector_idx, line);
				float gap = smoothstep(0.045, 0.075, abs(sector_u));
				float drawn = mix(gap, 1.0, solid);
				bar_mask = max(bar_mask, in_band * drawn);
			}
		}

		// Outer 28 Lunar Mansion radial azimuth ticks (r in [0.71, 0.87]).
		float mansion_zone = smoothstep(0.70, 0.72, r) * (1.0 - smoothstep(0.86, 0.88, r));
		float tick_line = (1.0 - smoothstep(0.02, 0.06, abs(fract(ang01 * 28.0) - 0.5))) * mansion_zone;
		float cardinal_tick = (1.0 - smoothstep(0.008, 0.025, abs(fract(ang01 * 4.0) - 0.5)))
			* smoothstep(0.67, 0.69, r) * (1.0 - smoothstep(0.92, 0.94, r));

		float bronze_inlay = clamp(max(max(bronze_ring, bar_mask * 0.95), max(tick_line * 0.75, cardinal_tick)), 0.0, 1.0);

		col = mix(base_stone, mortar_color, joint * 0.55 * (1.0 - is_taiji_zone));
		col = mix(col, gold_trim, bronze_inlay);

		rough = mix(0.68 + (stone_grit - 0.5) * 0.12, 0.25, bronze_inlay);
		rough = mix(rough, 0.42, is_taiji_zone * (1.0 - bronze_inlay));
		metal = mix(0.04, 0.90, bronze_inlay);
		inlay_mask = bronze_inlay;
		h_val = 0.55 - joint * 0.22 + bronze_inlay * 0.20 + stone_noise * 0.08;
	}

	// Screen-space bump mapping works reliably across every architectural primitive.
	vec3 v_dx = dFdx(VERTEX);
	vec3 v_dy = dFdy(VERTEX);
	vec3 r1 = cross(v_dy, NORMAL);
	vec3 r2 = cross(NORMAL, v_dx);
	float det = dot(v_dx, r1);
	if (abs(det) > 1e-6) {
		float h_scaled = h_val * 0.028;
		vec3 surf_grad = sign(det) * (dFdx(h_scaled) * r1 + dFdy(h_scaled) * r2);
		NORMAL = normalize(abs(det) * NORMAL - surf_grad * relief_strength);
	}

	ALBEDO = col;
	METALLIC = clamp(metal, 0.0, 1.0);
	ROUGHNESS = clamp(rough, 0.06, 0.98);
	if (clearcoat > 0.001) {
		CLEARCOAT = clearcoat;
		CLEARCOAT_ROUGHNESS = clearcoat_rough;
	}
	if (emission_strength > 0.001) {
		EMISSION = emission_color * emission_strength * inlay_mask;
	}
}
