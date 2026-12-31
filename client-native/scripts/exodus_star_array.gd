extends Node3D
class_name ExodusStarArray

## Civ #192 Giant Metal Pendulum Monument & Finale Exodus Star Array:
##   - High-gantry winch-released giant metallic pendulum swinging silently until
##     the deep low-frequency wind swoosh at nadir
##   - Giant Moon foreground alignment after Civ #191 Great Rip
##   - Synchronous-orbit 30 x 30 square star array (900 inner lattice ships +
##     100 symmetrical perimeter escort ships = 1,000 total ships) simultaneously
##     igniting into 1,000 miniature suns at dawn

signal pendulum_nadir_swoosh
signal exodus_ignition_started
signal exodus_ignition_complete

const CORE_GRID_DIM: int = 30 # 30 x 30 = 900 canonical square core
const PERIMETER_ESCORT_COUNT: int = 100 # 25 per edge = 100 flanking ships -> 1,000 total
const TOTAL_SHIP_COUNT: int = CORE_GRID_DIM * CORE_GRID_DIM + PERIMETER_ESCORT_COUNT

@export var pendulum_enabled: bool = true
@export var pendulum_max_angle_rad: float = 0.78
@export var pendulum_period_sec: float = 11.4
@export var exodus_ignited: bool = false
@export var array_altitude_m: float = 280.0
@export var array_spacing_m: float = 7.5
@export var ignition_ramp_sec: float = 4.2

@onready var _pendulum_pivot: Node3D = get_node_or_null("PendulumMonument/PendulumPivot")
@onready var _giant_moon_prop: Node3D = get_node_or_null("GiantMoonMarker")
@onready var _fleet_multimesh_node: MultiMeshInstance3D = get_node_or_null("ExodusStarArray/FleetMultiMesh")
@onready var _fleet_flash_light: DirectionalLight3D = get_node_or_null("ExodusStarArray/DawnIgnitionLight")

var _pendulum_time: float = 0.0
var _prev_angle: float = 0.0
var _ignition_progress: float = 0.0
var _ignition_complete_emitted: bool = false
var _ships_completed: int = 0
var _server_sync_active: bool = false
var _fleet_mat: StandardMaterial3D


func _ready() -> void:
	_build_exodus_fleet_multimesh()
	_apply_ignition_state(0.0)


func set_giant_moon_present(present: bool) -> void:
	if _giant_moon_prop != null:
		_giant_moon_prop.visible = present


func set_fleet_progress(ships_completed: int, fleet_ignited: bool) -> void:
	_server_sync_active = true
	var clamped_ships := clampi(ships_completed, 0, TOTAL_SHIP_COUNT)
	if clamped_ships != _ships_completed:
		_ships_completed = clamped_ships
		if _fleet_multimesh_node != null and _fleet_multimesh_node.multimesh != null:
			_fleet_multimesh_node.multimesh.visible_instance_count = _ships_completed
		_apply_ignition_state(_ignition_progress)

	if fleet_ignited and not exodus_ignited:
		ignite_exodus_array()
	elif not fleet_ignited and exodus_ignited:
		exodus_ignited = false
		_ignition_progress = 0.0
		_ignition_complete_emitted = false
		_apply_ignition_state(0.0)


func get_ships_completed() -> int:
	return _ships_completed


func ignite_exodus_array() -> void:
	if exodus_ignited:
		return
	exodus_ignited = true
	_ignition_progress = 0.0
	_ignition_complete_emitted = false
	if _ships_completed <= 0 and not _server_sync_active:
		_ships_completed = TOTAL_SHIP_COUNT
	if _fleet_multimesh_node != null and _fleet_multimesh_node.multimesh != null:
		_fleet_multimesh_node.multimesh.visible_instance_count = TOTAL_SHIP_COUNT if _ships_completed == 0 else _ships_completed
	exodus_ignition_started.emit()


func reset_exodus_array() -> void:
	exodus_ignited = false
	_ignition_progress = 0.0
	_ignition_complete_emitted = false
	_apply_ignition_state(0.0)


func _build_exodus_fleet_multimesh() -> void:
	if _fleet_multimesh_node == null:
		return

	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_3D
	mm.use_colors = true
	mm.instance_count = TOTAL_SHIP_COUNT
	mm.visible_instance_count = _ships_completed

	var ship_mesh := SphereMesh.new()
	ship_mesh.radius = 1.15
	ship_mesh.height = 2.3
	ship_mesh.radial_segments = 10
	ship_mesh.rings = 6

	_fleet_mat = StandardMaterial3D.new()
	_fleet_mat.vertex_color_use_as_albedo = true
	_fleet_mat.emission_enabled = true
	_fleet_mat.emission = Color(1.0, 0.92, 0.78)
	_fleet_mat.emission_energy_multiplier = 0.0
	_fleet_mat.roughness = 0.2
	ship_mesh.material = _fleet_mat
	mm.mesh = ship_mesh

	var half_span := (CORE_GRID_DIM - 1) * array_spacing_m * 0.5
	var idx := 0

	# Canonical 30 x 30 strict square lattice (900 starships).
	for row in range(CORE_GRID_DIM):
		for col in range(CORE_GRID_DIM):
			var lx := col * array_spacing_m - half_span
			var ly := row * array_spacing_m - half_span
			var xform := Transform3D(Basis.IDENTITY, Vector3(lx, array_altitude_m + ly * 0.25, -420.0 + ly * 0.12))
			mm.set_instance_transform(idx, xform)
			mm.set_instance_color(idx, Color(0.86, 0.90, 0.98))
			idx += 1

	# 100 symmetrical perimeter escort ships (25 per side) completing the 1,000-ship fleet.
	var outer_offset := half_span + array_spacing_m * 2.1
	var per_side := 25
	var step := (outer_offset * 2.0) / float(per_side)
	for i in range(per_side):
		var along := -outer_offset + i * step
		var positions: Array[Vector3] = [
			Vector3(along, array_altitude_m + outer_offset * 0.25, -420.0 + outer_offset * 0.12),
			Vector3(along, array_altitude_m - outer_offset * 0.25, -420.0 - outer_offset * 0.12),
			Vector3(-outer_offset, array_altitude_m + along * 0.25, -420.0 + along * 0.12),
			Vector3(outer_offset, array_altitude_m + along * 0.25, -420.0 + along * 0.12),
		]
		for p in positions:
			if idx >= TOTAL_SHIP_COUNT:
				break
			mm.set_instance_transform(idx, Transform3D(Basis.IDENTITY, p))
			mm.set_instance_color(idx, Color(0.95, 0.88, 0.72))
			idx += 1

	_fleet_multimesh_node.multimesh = mm


func _process(delta: float) -> void:
	if pendulum_enabled and _pendulum_pivot != null:
		_pendulum_time += delta
		var omega := TAU / maxf(pendulum_period_sec, 1.0)
		var angle := pendulum_max_angle_rad * sin(_pendulum_time * omega)
		# Detect nadir crossing (zero crossing from either side).
		if (_prev_angle < 0.0 and angle >= 0.0) or (_prev_angle > 0.0 and angle <= 0.0):
			pendulum_nadir_swoosh.emit()
		_prev_angle = angle
		_pendulum_pivot.rotation.z = angle

	if exodus_ignited and _ignition_progress < 1.0:
		_ignition_progress = minf(_ignition_progress + delta / maxf(ignition_ramp_sec, 0.2), 1.0)
		_apply_ignition_state(_ignition_progress)
		if _ignition_progress >= 1.0 and not _ignition_complete_emitted:
			_ignition_complete_emitted = true
			exodus_ignition_complete.emit()


func _apply_ignition_state(t: float) -> void:
	if _fleet_multimesh_node != null:
		_fleet_multimesh_node.visible = (_ships_completed > 0) or (t > 0.001) or exodus_ignited
		if _fleet_multimesh_node.multimesh != null:
			var target_vis := TOTAL_SHIP_COUNT if (exodus_ignited and _ships_completed == 0) else _ships_completed
			_fleet_multimesh_node.multimesh.visible_instance_count = clampi(target_vis, 0, TOTAL_SHIP_COUNT)
	if _fleet_mat != null:
		# Simultaneous ignition into 1,000 miniature suns overwhelming dawn.
		var eased := t * t * (3.0 - 2.0 * t)
		var base_glint := 0.35 if _ships_completed > 0 else 0.0
		_fleet_mat.emission_energy_multiplier = maxf(eased * 18.0, base_glint)
	if _fleet_flash_light != null:
		_fleet_flash_light.visible = t > 0.02
		_fleet_flash_light.light_energy = t * 4.5
