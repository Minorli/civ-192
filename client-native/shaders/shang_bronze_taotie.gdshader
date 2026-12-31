shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back, diffuse_burley, specular_schlick_ggx;

// Procedural Shang-Zhou Inlaid Bronze with Verdigris Patina, Taotie Relief & Yunlei Fretwork
// (商周错金青铜与绿锈饕餮云雷纹 PBR Shader)
//
// Designed for ritual cauldrons (Ding), Mozi armillary sphere shells & gears,
// bronze finials, Que tower caps, braziers, and stele metalwork.

uniform float pattern_scale : hint_range(0.25, 10.0) = 1.65;
uniform float taotie_band_freq : hint_range(0.2, 4.0) = 0.9;
uniform float patina_amount : hint_range(0.0, 1.0) = 0.42;
uniform float gold_inlay_amount : hint_range(0.0, 1.0) = 0.58;
uniform float relief_strength : hint_range(0.0, 4.0) = 1.45;
uniform bool use_object_space = true;

uniform vec3 bronze_albedo : source_color = vec3(0.18, 0.14, 0.09);
uniform vec3 patina_albedo : source_color = vec3(0.20, 0.42, 0.36);
uniform vec3 gold_albedo : source_color = vec3(0.84, 0.65, 0.32);

uniform vec3 emission_color : source_color = vec3(0.92, 0.56, 0.18);
uniform float emission_strength : hint_range(0.0, 4.0) = 0.0;

varying vec3 v_sample_pos;
varying vec3 v_sample_normal;

float hash21(vec2 p) {
	p = fract(p * vec2(127.1, 311.7));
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

float fbm2(vec2 p) {
	float v = 0.0;
	float a = 0.5;
	for (int i = 0; i < 4; i++) {
		v += a * value_noise(p);
		p = p * 2.03 + vec2(17.1, 9.2);
		a *= 0.5;
	}
	return v;
}

float sd_box(vec2 p, vec2 b) {
	vec2 d = abs(p) - b;
	return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}

// Authentic squared spiral meander fretwork (云雷纹).
float yunlei_meander(vec2 uv) {
	vec2 cell = fract(uv) - 0.5;
	float checker = mod(floor(uv.x) + floor(uv.y), 2.0);
	if (checker > 0.5) {
		cell.x = -cell.x;
	}
	// Concentric rectangular spiral strokes carved into crisp relief.
	float d_outer = abs(max(abs(cell.x), abs(cell.y)) - 0.42);
	float d_mid = abs(max(abs(cell.x), abs(cell.y)) - 0.25);
	float d_core = max(abs(cell.x), abs(cell.y));

	// Open alternating spiral gates so rings interlock into continuous key-fret.
	float gate_outer = step(0.0, cell.x + cell.y - 0.34) * step(-0.12, cell.y);
	float gate_mid = step(0.0, -cell.x - cell.y - 0.16) * step(cell.y, 0.12);

	float line_outer = (1.0 - smoothstep(0.032, 0.068, d_outer)) * (1.0 - gate_outer);
	float line_mid = (1.0 - smoothstep(0.030, 0.065, d_mid)) * (1.0 - gate_mid);
	float core_boss = 1.0 - smoothstep(0.06, 0.11, d_core);

	return clamp(max(max(line_outer, line_mid), core_boss * 0.92), 0.0, 1.0);
}

// Symmetric Taotie beast-mask relief (饕餮兽面纹) with central flange, brow ridges & eyes.
vec2 taotie_mask(vec2 uv) {
	// Tile horizontally and center each mask cleanly inside [-0.5, 0.5] x [0, 1].
	vec2 p = vec2(abs(fract(uv.x) - 0.5), fract(uv.y) - 0.5);

	// Central notched flange ridge (扉棱).
	float flange = 1.0 - smoothstep(0.018, 0.042, abs(p.x));
	flange *= 1.0 - smoothstep(0.30, 0.38, abs(p.y));

	// Almond boss eye (臣字目) and gold pupil ring.
	vec2 eye_c = p - vec2(0.16, 0.03);
	float eye_outer = length(eye_c * vec2(1.0, 1.55));
	float eye_ridge = 1.0 - smoothstep(0.055, 0.095, eye_outer);
	float eye_ring = (1.0 - smoothstep(0.014, 0.032, abs(eye_outer - 0.062)));
	float pupil = 1.0 - smoothstep(0.018, 0.034, length(eye_c * vec2(1.2, 1.2)));

	// Sweeping coiled C-horns arching outward above the eyes.
	vec2 horn_p = p - vec2(0.24, 0.21);
	float horn_arc = abs(length(horn_p * vec2(0.85, 1.35)) - 0.11);
	float horn_cut = smoothstep(-0.08, 0.02, p.y - 0.16);
	float horn = (1.0 - smoothstep(0.022, 0.052, horn_arc)) * horn_cut;

	// Heavy brow ridge connecting central flange to cheek curl.
	float brow_d = sd_box(p - vec2(0.17, 0.125), vec2(0.14, 0.018));
	float brow = 1.0 - smoothstep(0.008, 0.028, brow_d);

	// Lower cheek fang scroll & jaw frame.
	vec2 jaw_p = p - vec2(0.22, -0.14);
	float jaw_arc = abs(length(jaw_p * vec2(0.95, 1.25)) - 0.105);
	float jaw = (1.0 - smoothstep(0.020, 0.048, jaw_arc)) * smoothstep(0.0, -0.08, p.y);

	// Raised horizontal band borders framing the Taotie frieze.
	float border = 1.0 - smoothstep(0.018, 0.040, abs(abs(p.y) - 0.42));
	float border_gold = 1.0 - smoothstep(0.012, 0.026, abs(abs(p.y) - 0.42));

	float relief = clamp(max(max(max(flange, eye_ridge * 0.95), max(horn, brow)), max(jaw, border)), 0.0, 1.0);
	float gold = clamp(max(max(eye_ring, pupil * 0.9), max(brow * 0.78, max(flange * 0.65, border_gold))), 0.0, 1.0);
	return vec2(relief, gold);
}

// Combined bronze ornamental relief: returns (height, gold_mask).
vec2 evaluate_ornament(vec2 uv) {
	vec2 scaled = uv * pattern_scale;
	float band_v = fract(scaled.y * taotie_band_freq);

	// Wide central frieze carries Taotie masks over fine Yunlei ground; edges carry bold Yunlei borders.
	float in_taotie = smoothstep(0.16, 0.22, band_v) * (1.0 - smoothstep(0.78, 0.84, band_v));

	float bg_yunlei = yunlei_meander(scaled * 3.2);
	float border_yunlei = yunlei_meander(scaled * 2.2);
	vec2 taotie = taotie_mask(vec2(scaled.x * 0.85, (band_v - 0.16) / 0.68));

	float height_taotie = mix(bg_yunlei * 0.34, 1.0, taotie.x);
	float height = mix(border_yunlei * 0.72, height_taotie, in_taotie);

	float border_gold = step(0.62, border_yunlei) * (1.0 - in_taotie) * 0.42;
	float gold = mix(border_gold, taotie.y, in_taotie);

	// Subtle cast-bronze beading seam lines separating registers.
	float seam = 1.0 - smoothstep(0.015, 0.038, min(abs(band_v - 0.18), abs(band_v - 0.82)));
	height = max(height, seam * 0.92);
	gold = max(gold, seam * 0.85);

	return vec2(clamp(height, 0.0, 1.0), clamp(gold, 0.0, 1.0));
}

void vertex() {
	if (use_object_space) {
		v_sample_pos = VERTEX;
		v_sample_normal = normalize(NORMAL);
	} else {
		v_sample_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
		v_sample_normal = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
	}
}

void fragment() {
	// Triplanar projection eliminates stretching across cylinders, boxes, and tori.
	vec3 n_abs = abs(normalize(v_sample_normal));
	vec3 tri_w = pow(max(n_abs, vec3(1e-4)), vec3(4.0));
	tri_w /= max(tri_w.x + tri_w.y + tri_w.z, 1e-4);

	vec2 orn_x = evaluate_ornament(v_sample_pos.zy);
	vec2 orn_y = evaluate_ornament(v_sample_pos.xz);
	vec2 orn_z = evaluate_ornament(v_sample_pos.xy);
	vec2 orn = orn_x * tri_w.x + orn_y * tri_w.y + orn_z * tri_w.z;

	float noise_x = fbm2(v_sample_pos.zy * 2.7 + vec2(3.1, 7.4));
	float noise_y = fbm2(v_sample_pos.xz * 2.7 + vec2(8.3, 1.9));
	float noise_z = fbm2(v_sample_pos.xy * 2.7 + vec2(5.2, 4.7));
	float macro_noise = noise_x * tri_w.x + noise_y * tri_w.y + noise_z * tri_w.z;

	float micro_grain = value_noise(v_sample_pos.xy * 26.0 + v_sample_pos.zy * 19.0 + v_sample_pos.xz * 23.0);

	float relief = clamp(orn.x + (micro_grain - 0.5) * 0.14, 0.0, 1.0);
	float crevice = 1.0 - smoothstep(0.12, 0.62, orn.x);

	// Verdigris patina settles in recessed carvings and mottled weathered pockets.
	float patina_mask = clamp((crevice * 0.78 + macro_noise * 0.52 - 0.18) * patina_amount * 1.45, 0.0, 1.0);
	// Slight underside weathering bias keeps upward rims more burnished.
	float up_wear = clamp(normalize(v_sample_normal).y * 0.5 + 0.5, 0.0, 1.0);
	patina_mask *= mix(1.08, 0.78, up_wear);
	patina_mask = clamp(patina_mask, 0.0, 1.0);

	// Gold inlay clings to raised crests and resists verdigris corrosion.
	float gold_mask = clamp(smoothstep(0.32, 0.72, orn.y) * gold_inlay_amount * (1.0 - patina_mask * 0.35), 0.0, 1.0);

	vec3 aged_base = bronze_albedo * mix(0.86, 1.18, macro_noise);
	vec3 col = mix(aged_base, patina_albedo, patina_mask);
	col = mix(col, gold_albedo, gold_mask);

	float metal = mix(0.86, 0.18, patina_mask);
	metal = mix(metal, 0.95, gold_mask);

	float rough = mix(0.34, 0.78, patina_mask) + (micro_grain - 0.5) * 0.08;
	rough = mix(rough, 0.20, gold_mask);

	// Unparametrized screen-space bump perturbation from relief heightfield.
	vec3 v_dx = dFdx(VERTEX);
	vec3 v_dy = dFdy(VERTEX);
	vec3 r1 = cross(v_dy, NORMAL);
	vec3 r2 = cross(NORMAL, v_dx);
	float det = dot(v_dx, r1);
	if (abs(det) > 1e-6) {
		float h_val = relief * 0.032 + macro_noise * 0.008;
		vec3 surf_grad = sign(det) * (dFdx(h_val) * r1 + dFdy(h_val) * r2);
		NORMAL = normalize(abs(det) * NORMAL - surf_grad * relief_strength);
	}

	ALBEDO = col;
	METALLIC = clamp(metal, 0.0, 1.0);
	ROUGHNESS = clamp(rough, 0.06, 0.96);

	if (emission_strength > 0.001) {
		EMISSION = emission_color * emission_strength * (0.25 + gold_mask * 1.15);
	}
}
