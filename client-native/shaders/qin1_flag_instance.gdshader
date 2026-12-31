shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_disabled, diffuse_burley, specular_schlick_ggx;

// MultiMesh instance shader for the Qin-1 Human-Column Computer formation.
// Reads INSTANCE_CUSTOM:
//   x = flag bit (0.0 = white flag, 1.0 = black flag)
//   y = sector / bus pulse intensity
//   z = fault highlight intensity (0.0 = nominal, 1.0 = wrong-flag fault)
//   w = flag raise phase (0.0 lowered, 1.0 high)

uniform vec3 white_flag_color : source_color = vec3(0.92, 0.90, 0.85);
uniform vec3 black_flag_color : source_color = vec3(0.06, 0.065, 0.075);
uniform vec3 bus_pulse_color : source_color = vec3(0.88, 0.68, 0.28);
uniform vec3 fault_color : source_color = vec3(0.92, 0.14, 0.10);

varying vec4 v_instance_custom;

void vertex() {
	v_instance_custom = INSTANCE_CUSTOM;
	float raise = clamp(INSTANCE_CUSTOM.w, 0.0, 1.0);
	// Modulate flag height cleanly without reallocating geometry.
	if (VERTEX.y > 0.35) {
		VERTEX.y += (raise - 0.5) * 0.48;
	}
}

void fragment() {
	float flag_state = clamp(v_instance_custom.x, 0.0, 1.0);
	float pulse = clamp(v_instance_custom.y, 0.0, 1.5);
	float fault = clamp(v_instance_custom.z, 0.0, 1.0);

	vec3 base_col = mix(white_flag_color, black_flag_color, smoothstep(0.35, 0.65, flag_state));
	base_col = mix(base_col, bus_pulse_color, clamp(pulse * 0.45, 0.0, 0.65));
	base_col = mix(base_col, fault_color, fault);

	ALBEDO = base_col;
	ROUGHNESS = mix(0.68, 0.42, clamp(pulse, 0.0, 1.0));
	EMISSION = bus_pulse_color * max(pulse - 0.35, 0.0) * 0.65 + fault_color * fault * 2.4;
}
