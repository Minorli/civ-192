extends Node3D
class_name Qin1ComputeDriver

## Compiles and dispatches shaders/qin1_flag_formation_compute.comp.txt via Godot 4
## RenderingDevice / RDShaderSource at runtime (avoiding Godot headless .glsl importer
## errors while preserving full Vulkan SPIR-V GPU compute execution).
## Automatically degrades gracefully to lightweight CPU flag-wave updates when
## running under headless/dummy rendering backends without Vulkan compute queues.

const COMPUTE_SHADER_PATH: String = "res://shaders/qin1_flag_formation_compute.comp.txt"
const SOLDIER_STRIDE_BYTES: int = 64 # 4 x 16-byte vectors matching GLSL std430 struct

@export var grid_cols: int = 64
@export var grid_rows: int = 48
@export var spacing_m: float = 1.65
@export var wave_speed: float = 2.4
@export var fault_severity: float = 0.0
@export var fault_index: int = 412
@export_node_path("MultiMeshInstance3D") var multimesh_path: NodePath

var _mm_node: MultiMeshInstance3D
var _instance_count: int = 0
var _sim_time: float = 0.0
var _tick_index: int = 0
var _rd: RenderingDevice = null
var _shader_rid: RID
var _pipeline_rid: RID
var _buffer_rid: RID
var _uniform_set_rid: RID
var _use_gpu_compute: bool = false


func _ready() -> void:
	_instance_count = maxi(grid_cols * grid_rows, 1)
	if not multimesh_path.is_empty():
		_mm_node = get_node_or_null(multimesh_path) as MultiMeshInstance3D
	_init_multimesh()
	_init_compute_pipeline()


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
		mm.set_instance_custom_data(i, Color(float(i % 2), 0.0, 0.0, 0.5))

	_mm_node.multimesh = mm


func _init_compute_pipeline() -> void:
	if not FileAccess.file_exists(COMPUTE_SHADER_PATH):
		return

	var glsl_source: String = FileAccess.get_file_as_string(COMPUTE_SHADER_PATH)
	if glsl_source.is_empty():
		return

	# Strip Godot's optional #[compute] importer header when feeding raw GLSL to RDShaderSource.
	var stripped := glsl_source.lstrip(" \t\r\n")
	if stripped.begins_with("#[compute]"):
		var nl := stripped.find("\n")
		glsl_source = stripped.substr(nl + 1) if nl != -1 else ""
	if glsl_source.strip_edges().is_empty():
		return

	_rd = RenderingServer.create_local_rendering_device()
	if _rd == null:
		return

	var shader_source := RDShaderSource.new()
	shader_source.language = RenderingDevice.SHADER_LANGUAGE_GLSL
	shader_source.source_compute = glsl_source

	var spirv: RDShaderSPIRV = _rd.shader_compile_spirv_from_source(shader_source)
	if spirv == null or not spirv.compile_error_compute.is_empty():
		if spirv != null and not spirv.compile_error_compute.is_empty():
			push_warning("Qin1ComputeDriver compute compile error: %s" % spirv.compile_error_compute)
		_rd.free()
		_rd = null
		return

	_shader_rid = _rd.shader_create_from_spirv(spirv)
	_pipeline_rid = _rd.compute_pipeline_create(_shader_rid)

	var init_bytes := PackedByteArray()
	init_bytes.resize(_instance_count * SOLDIER_STRIDE_BYTES)
	for i in range(_instance_count):
		var base := i * SOLDIER_STRIDE_BYTES
		var row := i / grid_cols
		var col := i % grid_cols
		var is_bus := (col == grid_cols / 2) or (row == grid_rows / 2)
		var gate_type := i % 8
		var role := 3 if is_bus else (i % 3)
		var sector := 2.0 if is_bus else (0.0 if col < grid_cols / 2 else 1.0)
		init_bytes.encode_float(base + 0, float(col) * spacing_m)
		init_bytes.encode_float(base + 4, 0.0)
		init_bytes.encode_float(base + 8, float(row) * spacing_m)
		init_bytes.encode_float(base + 12, 1.0)
		init_bytes.encode_u32(base + 32, gate_type)
		init_bytes.encode_u32(base + 36, role)
		init_bytes.encode_u32(base + 40, (i * 3 + row) & 3)
		init_bytes.encode_u32(base + 44, 0)
		init_bytes.encode_float(base + 56, sector)

	_buffer_rid = _rd.storage_buffer_create(init_bytes.size(), init_bytes)
	var uniform := RDUniform.new()
	uniform.uniform_type = RenderingDevice.UNIFORM_TYPE_STORAGE_BUFFER
	uniform.binding = 0
	uniform.add_id(_buffer_rid)
	_uniform_set_rid = _rd.uniform_set_create([uniform], _shader_rid, 0)
	_use_gpu_compute = true


func _process(delta: float) -> void:
	_sim_time += delta
	_tick_index = int(_sim_time * 3.0)
	if _use_gpu_compute:
		_dispatch_gpu_step()
	else:
		_update_cpu_fallback()


func _dispatch_gpu_step() -> void:
	var push := PackedByteArray()
	push.resize(32)
	push.encode_u32(0, _instance_count)
	push.encode_u32(4, _tick_index)
	push.encode_float(8, _sim_time)
	push.encode_float(12, wave_speed)
	push.encode_float(16, fmod(_sim_time * 0.25, 1.0))
	push.encode_u32(20, fault_index)
	push.encode_u32(24, grid_cols)
	push.encode_float(28, fault_severity)

	var compute_list := _rd.compute_list_begin()
	_rd.compute_list_bind_compute_pipeline(compute_list, _pipeline_rid)
	_rd.compute_list_bind_uniform_set(compute_list, _uniform_set_rid, 0)
	_rd.compute_list_set_push_constant(compute_list, push, push.size())
	var groups_x := int(ceil(float(_instance_count) / 256.0))
	_rd.compute_list_dispatch(compute_list, groups_x, 1, 1)
	_rd.compute_list_end()
	_rd.submit()
	_rd.sync()

	if _mm_node == null or _mm_node.multimesh == null:
		return
	var out_bytes := _rd.buffer_get_data(_buffer_rid)
	var mm := _mm_node.multimesh
	for i in range(_instance_count):
		var base := i * SOLDIER_STRIDE_BYTES
		var flag_val := out_bytes.decode_float(base + 24)
		var raise_val := out_bytes.decode_float(base + 28)
		var pulse_val := out_bytes.decode_float(base + 48)
		var fault_val := out_bytes.decode_float(base + 52)
		mm.set_instance_custom_data(i, Color(flag_val, pulse_val, fault_val, raise_val))


func _update_cpu_fallback() -> void:
	if _mm_node == null or _mm_node.multimesh == null:
		return
	var mm := _mm_node.multimesh
	for i in range(_instance_count):
		var row := i / grid_cols
		var col := i % grid_cols
		var wave := sin(_sim_time * wave_speed - float(col) * 0.11 - float(row) * 0.04)
		var flag_bit := 1.0 if wave > 0.0 else 0.0
		var pulse := maxf(wave, 0.0) * 0.85
		var is_fault := (i == fault_index) and fault_severity > 0.01
		var fault_out := fault_severity if is_fault else 0.0
		mm.set_instance_custom_data(i, Color(flag_bit, pulse, fault_out, 0.5 + 0.4 * wave))


func trigger_fault(idx: int, severity: float = 1.0) -> void:
	fault_index = clampi(idx, 0, _instance_count - 1)
	fault_severity = clampf(severity, 0.0, 1.0)


func clear_fault() -> void:
	fault_severity = 0.0


func _exit_tree() -> void:
	if _rd != null:
		if _uniform_set_rid.is_valid():
			_rd.free_rid(_uniform_set_rid)
		if _buffer_rid.is_valid():
			_rd.free_rid(_buffer_rid)
		if _pipeline_rid.is_valid():
			_rd.free_rid(_pipeline_rid)
		if _shader_rid.is_valid():
			_rd.free_rid(_shader_rid)
		_rd.free()
		_rd = null
