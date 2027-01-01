extends Node3D
class_name Qin1ComputeDriver

## Interactive 3D Logic-Gate Formation Engine for the Qin-1 Human-Column Computer
## (3,072 flag-bearing soldiers arranged in a 64 x 48 MultiMesh formation).
##
## Runs strictly on a lightweight 20 Hz CPU update loop with zero secondary
## Vulkan RenderingDevice sync stalls, dividing the formation into recognizable
## functional zones:
##   - West Flank: Input A battalion
##   - East Flank: Input B battalion
##   - South Vanguard: Carry-In battalion
##   - Center Core: Logic-gate propagation wave
##   - North Rank: Output Sum (west) & Output Carry (east) banners
##   - Cross-Aisles: Golden Light Cavalry signal bus
##   - Crimson 2-cell halo: Faulty soldier highlight awaiting cavalry correction

const UPDATE_INTERVAL_SEC: float = 0.05 # 20 Hz zero-stall refresh

@export var grid_cols: int = 64
@export var grid_rows: int = 48
@export var spacing_m: float = 1.65
@export var wave_speed: float = 2.4
@export var fault_severity: float = 0.0
@export var fault_index: int = 412
@export_node_path("MultiMeshInstance3D") var multimesh_path: NodePath

var gate_mode: String = "FULL_ADDER"
var input_a: int = 1
var input_b: int = 1
var input_cin: int = 0
var out_sum: int = 0
var out_carry: int = 0
var has_active_fault: bool = false
var faults_corrected_total: int = 0

var _mm_node: MultiMeshInstance3D
var _instance_count: int = 0
var _sim_time: float = 0.0
var _update_accum: float = 0.0
var _cavalry_wave_active: bool = false
var _cavalry_wave_progress: float = 0.0


func _ready() -> void:
	_instance_count = maxi(grid_cols * grid_rows, 1)
	if not multimesh_path.is_empty():
		_mm_node = get_node_or_null(multimesh_path) as MultiMeshInstance3D
	if _mm_node == null:
		_mm_node = get_node_or_null("SoldiersMultiMesh") as MultiMeshInstance3D
	_init_multimesh()
	_evaluate_circuit()
	_trigger_cavalry_wave()
	_update_formation_visuals()


func _init_multimesh() -> void:
	if _mm_node == null:
		return

	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.use_custom_data = true
	mm.instance_count = _instance_count

	var banner := BoxMesh.new()
	banner.size = Vector3(0.55, 1.35, 0.14)
	mm.mesh = banner

	var half_x := (grid_cols - 1) * spacing_m * 0.5
	var half_z := (grid_rows - 1) * spacing_m * 0.5
	for i in range(_instance_count):
		var row := i / grid_cols
		var col := i % grid_cols
		var pos := Vector3(col * spacing_m - half_x, 0.675, row * spacing_m - half_z)
		mm.set_instance_transform(i, Transform3D(Basis.IDENTITY, pos))
		mm.set_instance_custom_data(i, Color(0.0, 0.0, 0.0, 0.5))

	_mm_node.multimesh = mm


func _process(delta: float) -> void:
	_sim_time += delta
	if _cavalry_wave_active:
		_cavalry_wave_progress += delta * 1.45
		if _cavalry_wave_progress >= 1.65:
			_cavalry_wave_active = false
			_cavalry_wave_progress = 0.0

	_update_accum += delta
	if _update_accum >= UPDATE_INTERVAL_SEC:
		_update_accum = 0.0
		_update_formation_visuals()


## Configures the 3D human-column formation circuit and triggers a golden cavalry signal sweep.
func set_formation_circuit(mode: String, a: int, b: int, cin: int = 0) -> Dictionary:
	gate_mode = _normalize_gate_mode(mode)
	input_a = a & 1
	input_b = b & 1
	input_cin = cin & 1
	_evaluate_circuit()
	_trigger_cavalry_wave()
	_update_formation_visuals()
	return get_formation_state()


## Returns the authoritative formation telemetry for HUD / bridge synchronization.
func get_formation_state() -> Dictionary:
	return {
		"gate_mode": gate_mode,
		"a": input_a,
		"b": input_b,
		"cin": input_cin,
		"out_sum": out_sum,
		"out_carry": out_carry,
		"gate_count": _gate_count_for_mode(),
		"total_soldiers": _instance_count,
		"has_fault": has_active_fault,
		"fault_index": fault_index,
		"faults_corrected": faults_corrected_total,
	}


## Injects a visible wrong-flag soldier fault in the front/central ranks, corrupting out_sum.
func inject_random_fault() -> int:
	var min_col := maxi(grid_cols / 4, 2)
	var max_col := mini((grid_cols * 3) / 4, grid_cols - 3)
	var min_row := maxi(grid_rows / 3, 2)
	var max_row := mini((grid_rows * 3) / 4, grid_rows - 3)
	var col := randi_range(min_col, max_col)
	var row := randi_range(min_row, max_row)
	# Avoid hiding the fault right on the central cross-aisle bus line.
	if absi(col - (grid_cols / 2)) <= 1:
		col = clampi(col + 4, min_col, max_col)
	if absi(row - (grid_rows / 2)) <= 1:
		row = clampi(row + 4, min_row, max_row)

	fault_index = clampi(row * grid_cols + col, 0, _instance_count - 1)
	has_active_fault = true
	fault_severity = 1.0
	_evaluate_circuit()
	_update_formation_visuals()
	return fault_index


## Dispatches reserve light cavalry to replace the faulty flag-bearer and restore true output.
func correct_active_fault() -> bool:
	if not has_active_fault:
		return false
	has_active_fault = false
	fault_severity = 0.0
	faults_corrected_total += 1
	_evaluate_circuit()
	_trigger_cavalry_wave()
	_update_formation_visuals()
	return true


## Backward-compatible explicit fault injector.
func trigger_fault(idx: int, severity: float = 1.0) -> void:
	fault_index = clampi(idx, 0, _instance_count - 1)
	fault_severity = clampf(severity, 0.0, 1.0)
	has_active_fault = fault_severity > 0.01
	_evaluate_circuit()
	_update_formation_visuals()


## Backward-compatible fault clear helper.
func clear_fault() -> void:
	if has_active_fault:
		correct_active_fault()
	else:
		fault_severity = 0.0
		_update_formation_visuals()


func _trigger_cavalry_wave() -> void:
	_cavalry_wave_active = true
	_cavalry_wave_progress = 0.0


static func _normalize_gate_mode(raw_mode: String) -> String:
	var upper := raw_mode.strip_edges().to_upper()
	match upper:
		"AND", "OR", "XOR", "XNOR", "NOT", "HALF_ADDER", "FULL_ADDER":
			return upper
		_:
			return "FULL_ADDER"


func _gate_count_for_mode() -> int:
	match gate_mode:
		"FULL_ADDER":
			return 5
		"HALF_ADDER":
			return 2
		_:
			return 1


func _evaluate_circuit() -> void:
	var true_sum: int = 0
	var true_carry: int = 0
	match gate_mode:
		"AND":
			true_sum = input_a & input_b
			true_carry = 0
		"OR":
			true_sum = input_a | input_b
			true_carry = 0
		"XOR":
			true_sum = input_a ^ input_b
			true_carry = 0
		"XNOR":
			true_sum = 1 - (input_a ^ input_b)
			true_carry = 0
		"NOT":
			true_sum = 1 - input_a
			true_carry = 0
		"HALF_ADDER":
			true_sum = input_a ^ input_b
			true_carry = input_a & input_b
		_:
			var total := input_a + input_b + input_cin
			true_sum = total & 1
			true_carry = (total >> 1) & 1

	out_sum = (1 - true_sum) if has_active_fault else true_sum
	out_carry = true_carry


func _update_formation_visuals() -> void:
	if _mm_node == null or _mm_node.multimesh == null:
		return

	var mm := _mm_node.multimesh
	var cols := maxi(grid_cols, 1)
	var rows := maxi(grid_rows, 1)
	var mid_col := cols / 2
	var mid_row := rows / 2
	var west_edge := int(float(cols) * 0.28)
	var east_edge := int(float(cols) * 0.72)
	var north_edge := int(float(rows) * 0.22)
	var south_edge := int(float(rows) * 0.78)

	var f_row := fault_index / cols
	var f_col := fault_index % cols
	var fault_active := has_active_fault or fault_severity > 0.01
	var eff_fault_sev := 1.0 if has_active_fault else fault_severity

	var inv_cols := 1.0 / float(maxi(cols - 1, 1))
	var inv_rows := 1.0 / float(maxi(rows - 1, 1))

	for i in range(_instance_count):
		var row := i / cols
		var col := i % cols
		var nx := float(col) * inv_cols # 0 = West, 1 = East
		var nz := float(row) * inv_rows # 0 = North (outputs), 1 = South (carry-in)

		var is_v_bus := absi(col - mid_col) <= 1
		var is_h_bus := absi(row - mid_row) <= 1
		var is_bus := is_v_bus or is_h_bus

		var flag_bit: float = 0.0
		var pulse: float = 0.0
		var raise_val: float = 0.45

		if is_bus:
			# Cross-aisles: Golden Light Cavalry signal bus pulsing from inputs to north outputs.
			var bus_phase := sin(_sim_time * (wave_speed * 2.1) - (1.0 - nz) * 9.0 - absf(nx - 0.5) * 8.0)
			flag_bit = 1.0 if bus_phase > 0.0 else 0.0
			pulse = 0.65 + 0.45 * maxf(bus_phase, 0.0)
			raise_val = 0.78 + 0.18 * bus_phase
		elif row < north_edge:
			# North rank: Output Sum (west half) & Output Carry (east half).
			var is_carry_wing := col >= mid_col
			var out_bit := out_carry if is_carry_wing else out_sum
			var wave_n := 0.5 + 0.5 * sin(_sim_time * wave_speed - float(col) * 0.16)
			flag_bit = float(out_bit)
			pulse = (0.36 + 0.24 * wave_n) if out_bit == 1 else 0.08
			raise_val = 0.88 if out_bit == 1 else 0.28
		elif row >= south_edge:
			# South vanguard: Carry-In battalion (front ranks facing Zhaoge pyramid).
			var wave_s := 0.5 + 0.5 * sin(_sim_time * wave_speed + float(col) * 0.14)
			flag_bit = float(input_cin)
			pulse = (0.28 + 0.18 * wave_s) if (input_cin == 1 and gate_mode == "FULL_ADDER") else 0.04
			raise_val = 0.84 if input_cin == 1 else 0.26
		elif col < west_edge:
			# West flank: Input A battalion.
			var wave_w := 0.5 + 0.5 * sin(_sim_time * wave_speed - float(row) * 0.15)
			flag_bit = float(input_a)
			pulse = (0.22 + 0.16 * wave_w) if input_a == 1 else 0.03
			raise_val = 0.82 if input_a == 1 else 0.25
		elif col >= east_edge:
			# East flank: Input B battalion (muted for unary NOT gate).
			var active_b := input_b if gate_mode != "NOT" else 0
			var wave_e := 0.5 + 0.5 * sin(_sim_time * wave_speed - float(row) * 0.15)
			flag_bit = float(active_b)
			pulse = (0.22 + 0.16 * wave_e) if active_b == 1 else 0.03
			raise_val = 0.82 if active_b == 1 else 0.25
		else:
			# Center core: Logic gate processing wave propagating South -> North.
			var gate_wave := sin(_sim_time * wave_speed * 1.35 + nz * 7.5 - absf(nx - 0.5) * 5.0)
			var active_signal := (out_sum == 1) or (out_carry == 1)
			if nz > 0.5:
				var side_bit := input_a if col < mid_col else input_b
				flag_bit = float(side_bit) if gate_wave > -0.35 else float(out_sum)
			else:
				flag_bit = float(out_sum) if (col < mid_col or out_carry == 0) else float(out_carry)
			pulse = maxf(gate_wave, 0.0) * (0.48 if active_signal else 0.18)
			raise_val = 0.52 + 0.34 * gate_wave

		# Golden cavalry sweep radiating from South/Flanks toward North Output ranks.
		if _cavalry_wave_active:
			var radial_pos := (1.0 - nz) * 0.72 + absf(nx - 0.5) * 0.56
			var band := exp(-pow((radial_pos - _cavalry_wave_progress) / 0.11, 2.0))
			pulse = maxf(pulse, band * 1.45)
			raise_val = clampf(raise_val + band * 0.35, 0.0, 1.0)

		# Crimson 2-cell radius fault highlight around faulty soldier.
		var fault_out: float = 0.0
		if fault_active:
			var dc := col - f_col
			var dr := row - f_row
			var dist_sq := dc * dc + dr * dr
			if dist_sq <= 4:
				var falloff := 1.0 if dist_sq == 0 else (0.82 if dist_sq <= 1 else 0.52)
				var alert_pulse := 0.75 + 0.25 * sin(_sim_time * 9.0)
				fault_out = clampf(eff_fault_sev * falloff * alert_pulse, 0.0, 1.0)
				if dist_sq == 0:
					flag_bit = 1.0 if sin(_sim_time * 12.0) > 0.0 else 0.0
					raise_val = 1.0

		mm.set_instance_custom_data(i, Color(flag_bit, pulse, fault_out, clampf(raise_val, 0.0, 1.0)))
