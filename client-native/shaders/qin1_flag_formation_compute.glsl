#[compute]
#version 450

// Parallel GPU Compute Shader for the Qin-1 (30-million-soldier) Human-Column Computer.
// Drives massive MultiMesh soldier formation buffers:
//   - Flag state: 0 = white flag (logic 0), 1 = black flag (logic 1)
//   - Canonical gate taxonomy matching Book 1 Chapter 18 (von Neumann & Qin Shi Huang):
//       0: NOT   (2 soldiers: 1 input, 1 output)
//       1: AND   (3 soldiers: 2 inputs, 1 output)
//       2: OR    (3 soldiers: 2 inputs, 1 output)
//       3: NAND  (3 soldiers: 2 inputs, 1 output)
//       4: NOR   (3 soldiers: 2 inputs, 1 output)
//       5: XOR   (3 soldiers: 2 inputs, 1 output)
//       6: XNOR  (3 soldiers: 2 inputs, 1 output)
//       7: TRI_STATE (3 soldiers: input, enable, output)
//   - Light cavalry system bus pulse propagation across bus lanes
//   - Hardware fault highlight ("raised wrong flag -> execute & reserve replacement")

layout(local_size_x = 256, local_size_y = 1, local_size_z = 1) in;

struct SoldierInstance {
	vec4 pos_and_scale;   // xyz = world position, w = uniform scale
	vec4 rot_and_flag;    // xy = yaw sin/cos, z = interpolated flag (0=white, 1=black), w = raise_phase
	uvec4 meta;           // x = gate_type (0..7), y = role (0=inA,1=inB,2=out,3=bus,4=reserve), z = input_mask, w = fault_flag
	vec4 visual;          // x = pulse_intensity, y = fault_intensity, z = sector_id (0=CPU,1=MEM,2=BUS), w = reserved
};

layout(set = 0, binding = 0, std430) buffer SoldierBuffer {
	SoldierInstance instances[];
} soldier_buf;

layout(push_constant, std430) uniform PushParams {
	uint instance_count;
	uint tick_index;
	float sim_time;
	float wave_speed;
	float bus_phase;
	uint fault_index;
	uint grid_cols;
	float fault_severity;
} params;

uint evaluate_gate(uint gate_type, uint in_a, uint in_b) {
	if (gate_type == 0u) {
		return 1u - (in_a & 1u);
	} else if (gate_type == 1u) {
		return (in_a & in_b) & 1u;
	} else if (gate_type == 2u) {
		return (in_a | in_b) & 1u;
	} else if (gate_type == 3u) {
		return 1u - ((in_a & in_b) & 1u);
	} else if (gate_type == 4u) {
		return 1u - ((in_a | in_b) & 1u);
	} else if (gate_type == 5u) {
		return (in_a ^ in_b) & 1u;
	} else if (gate_type == 6u) {
		return 1u - ((in_a ^ in_b) & 1u);
	} else if (gate_type == 7u) {
		// Tri-state gate: in_b acts as enable line; when disabled holds previous bit.
		return (in_b != 0u) ? (in_a & 1u) : 0u;
	}
	return 0u;
}

void main() {
	uint idx = gl_GlobalInvocationID.x;
	if (idx >= params.instance_count) {
		return;
	}

	SoldierInstance s = soldier_buf.instances[idx];
	uint gate_type = s.meta.x;
	uint role = s.meta.y;
	uint input_mask = s.meta.z;
	uint fault_flag = s.meta.w;
	float sector = s.visual.z;

	uint cols = max(params.grid_cols, 1u);
	uint row = idx / cols;
	uint col = idx % cols;

	// Propagate gate state wave left-to-right across CPU/Memory sectors.
	float wave_coord = float(col) * 0.08 + float(row) * 0.025;
	float wave = sin(params.sim_time * params.wave_speed - wave_coord);
	float pulse = smoothstep(0.55, 0.98, wave);

	// Derive clock-shifted dynamic input bits so the formation visibly computes.
	uint clock_bit = (params.tick_index + (row >> 2u) + (col >> 3u)) & 1u;
	uint in_a = (input_mask & 1u) ^ clock_bit;
	uint in_b = ((input_mask >> 1u) & 1u) ^ ((params.tick_index >> 1u) & 1u);

	uint target_flag = 0u;
	float raise_phase = 0.25;
	float bus_glow = 0.0;

	if (role == 0u) {
		target_flag = in_a;
		raise_phase = 0.65 + 0.35 * pulse;
	} else if (role == 1u) {
		target_flag = in_b;
		raise_phase = 0.65 + 0.35 * pulse;
	} else if (role == 2u) {
		target_flag = evaluate_gate(gate_type, in_a, in_b);
		raise_phase = 0.8 + 0.2 * pulse;
	} else if (role == 3u) {
		// Light cavalry system bus lane sweeping across the formation.
		float bus_pos = fract(params.bus_phase + float(row) * 0.0025);
		float lane_pos = float(col) / float(cols);
		float dist = abs(lane_pos - bus_pos);
		bus_glow = exp(-dist * dist * 160.0);
		target_flag = (bus_glow > 0.35) ? 1u : 0u;
		raise_phase = 0.35 + 0.65 * bus_glow;
	} else {
		// Reserve replacement squad standing ready on sector perimeter.
		target_flag = 0u;
		raise_phase = 0.15;
	}

	// Fault detection and reserve swap highlight ("wrong flag raised -> lock & replace").
	bool is_fault = (fault_flag != 0u) || (idx == params.fault_index && params.fault_severity > 0.01);
	float fault_out = s.visual.y;
	if (is_fault) {
		// Invert flag erratically during fault lockout before recovery.
		target_flag = 1u - target_flag;
		fault_out = clamp(params.fault_severity * (0.65 + 0.35 * sin(params.sim_time * 18.0)), 0.0, 1.0);
		raise_phase = 1.0;
	} else {
		fault_out = max(fault_out - 0.04, 0.0);
	}

	// Smoothly interpolate visual flag flip between white (0.0) and black (1.0).
	float lerp_rate = clamp(0.18 + 0.12 * params.wave_speed, 0.05, 0.65);
	s.rot_and_flag.z = mix(s.rot_and_flag.z, float(target_flag), lerp_rate);
	s.rot_and_flag.w = raise_phase;
	s.visual.x = max(pulse * (sector > 1.5 ? 0.2 : 0.65), bus_glow * 1.4);
	s.visual.y = fault_out;

	soldier_buf.instances[idx] = s;
}
