extends CharacterBody3D
class_name EmbodiedWalker

## First/third-person embodied walker & Tactical Citadel Overview camera controller
## for Civilization No. 192.
## Strictly uses physical key polling (no brittle InputMap requirements):
##   - W/A/S/D planar locomotion, Shift sprint, Space jump
##   - Mouse look (yaw & clamped pitch [-82 deg, +86 deg]) with capture-grace anti-snap
##   - Hold [Alt]: temporarily release mouse cursor to click HUD controls without pausing
##   - [V]: toggle First-Person (with held Bronze Astrolabe & Sighting Tube) / Third-Person
##   - [Z] or Right Mouse Button: Mozi Copper Telescope zoom + star telemetry
##   - Left-Click: survey aimed star (0..3 stars) or interact with nearest wonder
##   - [C]: toggle Dual-Camera Tactical Citadel Overview (free cursor, WASD pan, RMB orbit,
##          wheel zoom, ray-hover & click 6 Major Landmarks, double-click / [E] teleport)
##   - [F1]-[F6]: instant fast-travel to the 6 canonical citadel waypoints
##   - Real 3D tidal gravity from PhysicsServer3D + levitating TidalFloatMotes pebbles
##   - [E]: proximity interactions with ZhaogePyramid, MoziUniverseMachine, DryVault,
##          MonolithSteleField, Qin1FormationField, and MonumentsAndExodus

signal interaction_feedback(message: String)
signal exit_settlement_requested
signal view_mode_changed(is_third_person: bool)
signal telescope_zoom_changed(is_zoomed: bool)
signal tactical_mode_changed(is_tactical: bool)
signal star_surveyed(star_info: Dictionary, surveyed_count: int)
signal workstation_requested(station_id: String)

const FP_RIG_REST_POS := Vector3(0.27, -0.21, -0.44)
const FP_RIG_ZOOM_POS := Vector3(0.0, -0.045, -0.30)
const TACTICAL_MIN_PITCH_RAD: float = -1.308997 # -75 deg
const TACTICAL_MAX_PITCH_RAD: float = -0.383972 # -22 deg
const TACTICAL_MIN_DIST: float = 22.0
const TACTICAL_MAX_DIST: float = 155.0

const WAYPOINTS := {
	"zhaoge_hall": {
		"pos": Vector3(0.0, 5.05, 8.5),
		"yaw_deg": 0.0,
		"pitch_deg": 10.0,
		"label": "朝歌大石屋圣殿（青铜大鼎与顶盖观星天窗）",
	},
	"mozi_roof": {
		"pos": Vector3(0.0, 18.55, -10.5),
		"yaw_deg": 0.0,
		"pitch_deg": 6.0,
		"label": "朝歌屋顶观星台（墨子双层铜球宇宙机器）",
	},
	"dry_vault": {
		"pos": Vector3(46.0, 0.35, 2.5),
		"yaw_deg": -16.0,
		"pitch_deg": 0.0,
		"label": "干仓尖塔与春水复生湖",
	},
	"stele_court": {
		"pos": Vector3(-28.0, 0.45, 21.5),
		"yaw_deg": 0.0,
		"pitch_deg": 0.0,
		"label": "远古龟趺金石碑院探槽",
	},
	"qin1_rostrum": {
		"pos": Vector3(0.0, 0.35, -48.0),
		"yaw_deg": 0.0,
		"pitch_deg": -4.0,
		"label": "秦一号人列计算机点将台（三千零七十二甲士方阵）",
	},
	"pendulum_plaza": {
		"pos": Vector3(-56.0, 0.95, -6.0),
		"yaw_deg": 0.0,
		"pitch_deg": 10.0,
		"label": "第 192 号巨型金属单摆纪念碑与同步轨道千舰星阵",
	},
}

const WAYPOINT_ALIASES := {
	"zhaoge": "zhaoge_hall",
	"mozi": "mozi_roof",
	"stele": "stele_court",
	"monolith": "stele_court",
	"monolith_field": "stele_court",
	"qin1": "qin1_rostrum",
	"exodus": "pendulum_plaza",
	"monuments": "pendulum_plaza",
}

@export var walk_speed: float = 6.2
@export var sprint_speed: float = 11.5
@export var jump_velocity: float = 5.4
@export var mouse_sensitivity: float = 0.0024
@export var default_fov: float = 72.0
@export var telescope_fov: float = 16.0
@export var tactical_fov: float = 56.0
@export var third_person_offset: Vector3 = Vector3(0.55, 0.45, 3.8)
@export var max_arena_radius: float = 232.0

@export_node_path("Node3D") var sky_rig_path: NodePath
@export_node_path("Node3D") var pyramid_path: NodePath
@export_node_path("Node3D") var mozi_path: NodePath
@export_node_path("Node3D") var dry_vault_path: NodePath
@export_node_path("Node3D") var monuments_path: NodePath
@export_node_path("Node3D") var monolith_field_path: NodePath
@export_node_path("Node3D") var qin1_field_path: NodePath

@onready var _avatar_visual: Node3D = get_node_or_null("AvatarVisual")
@onready var _carried_scroll_mesh: MeshInstance3D = get_node_or_null("AvatarVisual/CarriedScrollMesh")
@onready var _head_pivot: Node3D = get_node_or_null("HeadPivot")
@onready var _camera: Camera3D = get_node_or_null("HeadPivot/Camera3D")
@onready var _first_person_rig: Node3D = get_node_or_null("HeadPivot/Camera3D/FirstPersonRig")
@onready var _compass_needle: Node3D = get_node_or_null("HeadPivot/Camera3D/FirstPersonRig/AstrolabeCompass/CompassNeedle")
@onready var _thermal_jade_bead: MeshInstance3D = get_node_or_null("HeadPivot/Camera3D/FirstPersonRig/AstrolabeCompass/ThermalJadeBead")
@onready var _tidal_motes: Node3D = get_node_or_null("TidalFloatMotes")

var third_person: bool = false
var telescope_zoomed: bool = false
var carrying_roll: bool = false
var controls_locked: bool = true
var tactical_mode: bool = false

var _sky_rig: Node = null
var _pyramid_node: Node3D = null
var _mozi_node: Node3D = null
var _dry_vault_node: Node3D = null
var _monuments_node: Node3D = null
var _monolith_field_node: Node3D = null
var _qin1_node: Node3D = null

var _yaw: float = 0.0
var _pitch: float = 0.0
var _z_zoom_toggle: bool = false
var _rmb_zoom_held: bool = false
var _alt_cursor_held: bool = false
var _capture_grace_frames: int = 0
var _last_mouse_mode: Input.MouseMode = Input.MOUSE_MODE_VISIBLE

var _mozi_high_speed: bool = false
var _nearest_prompt: String = ""
var _nearest_target: String = ""
var _inspected_star: Dictionary = {}
var _surveyed_stars_mask: int = 0

var _walk_bob_phase: float = 0.0
var _walk_bob_amp: float = 0.0
var _thermal_bead_mat: StandardMaterial3D = null

var _current_gravity_mag: float = 9.8
var _current_gravity_vec: Vector3 = Vector3.DOWN
var _tidal_lift: float = 0.0
var _mote_time: float = 0.0
var _mote_nodes: Array[Node3D] = []
var _mote_base_xz: Array[Vector2] = []

var _tactical_focus: Vector3 = Vector3(0.0, 4.0, 10.0)
var _tactical_focus_target: Vector3 = Vector3(0.0, 4.0, 10.0)
var _tactical_yaw: float = 0.34
var _tactical_pitch: float = deg_to_rad(-42.0)
var _tactical_distance: float = 68.0
var _tactical_orbit_held: bool = false
var _hovered_landmark_id: String = ""
var _hovered_landmark_prompt: String = ""


func _ready() -> void:
	_yaw = rotation.y
	if _head_pivot != null:
		_pitch = _head_pivot.rotation.x
	if _camera != null:
		_camera.fov = default_fov
		_camera.current = true
	if _avatar_visual != null:
		_avatar_visual.visible = third_person or tactical_mode
	if _first_person_rig != null:
		_first_person_rig.visible = (not third_person) and (not tactical_mode)
		_first_person_rig.position = FP_RIG_REST_POS
	if _carried_scroll_mesh != null:
		_carried_scroll_mesh.visible = carrying_roll

	_init_thermal_bead_material()
	_init_tidal_motes()
	_resolve_world_refs()
	_last_mouse_mode = Input.mouse_mode


func _init_thermal_bead_material() -> void:
	if _thermal_jade_bead == null:
		return
	var base_mat: Material = _thermal_jade_bead.get_active_material(0)
	if base_mat is StandardMaterial3D:
		_thermal_bead_mat = (base_mat as StandardMaterial3D).duplicate() as StandardMaterial3D
		_thermal_jade_bead.material_override = _thermal_bead_mat


func _init_tidal_motes() -> void:
	_mote_nodes.clear()
	_mote_base_xz.clear()
	if _tidal_motes == null:
		return
	_tidal_motes.visible = false
	for child in _tidal_motes.get_children():
		if child is Node3D:
			var n := child as Node3D
			_mote_nodes.append(n)
			_mote_base_xz.append(Vector2(n.position.x, n.position.z))


func _resolve_world_refs() -> void:
	if not sky_rig_path.is_empty():
		_sky_rig = get_node_or_null(sky_rig_path)
	if not pyramid_path.is_empty():
		_pyramid_node = get_node_or_null(pyramid_path) as Node3D
	if not mozi_path.is_empty():
		_mozi_node = get_node_or_null(mozi_path) as Node3D
	if not dry_vault_path.is_empty():
		_dry_vault_node = get_node_or_null(dry_vault_path) as Node3D
	if not monuments_path.is_empty():
		_monuments_node = get_node_or_null(monuments_path) as Node3D
	if not monolith_field_path.is_empty():
		_monolith_field_node = get_node_or_null(monolith_field_path) as Node3D
	if not qin1_field_path.is_empty():
		_qin1_node = get_node_or_null(qin1_field_path) as Node3D


func _enter_captured_mouse() -> void:
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
	_last_mouse_mode = Input.MOUSE_MODE_CAPTURED
	_capture_grace_frames = 2


func set_controls_locked(locked: bool) -> void:
	controls_locked = locked
	if locked:
		_rmb_zoom_held = false
		_tactical_orbit_held = false
		_alt_cursor_held = false
		_sync_telescope_zoom()
	else:
		if tactical_mode:
			Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
			_last_mouse_mode = Input.MOUSE_MODE_VISIBLE
		else:
			_enter_captured_mouse()


func get_interaction_prompt() -> String:
	if tactical_mode:
		return _hovered_landmark_prompt
	return _nearest_prompt


func get_hovered_landmark_id() -> String:
	return _hovered_landmark_id


func get_hovered_landmark_prompt() -> String:
	return _hovered_landmark_prompt


func get_inspected_star_telemetry() -> Dictionary:
	return _inspected_star


func get_surveyed_star_count() -> int:
	var c := 0
	for bit in range(3):
		if (_surveyed_stars_mask & (1 << bit)) != 0:
			c += 1
	return c


func get_surveyed_stars_mask() -> int:
	return _surveyed_stars_mask


func is_carrying_roll() -> bool:
	return carrying_roll


func is_telescope_zoomed() -> bool:
	return telescope_zoomed


func is_third_person() -> bool:
	return third_person


func is_tactical_mode() -> bool:
	return tactical_mode


func is_alt_cursor_active() -> bool:
	return _alt_cursor_held


func toggle_view_mode() -> void:
	third_person = not third_person
	if _avatar_visual != null:
		_avatar_visual.visible = third_person or tactical_mode
	if _first_person_rig != null:
		_first_person_rig.visible = (not third_person) and (not tactical_mode)
	view_mode_changed.emit(third_person)


func toggle_tactical_mode() -> void:
	set_tactical_mode(not tactical_mode)


func set_tactical_mode(active: bool) -> void:
	if tactical_mode == active:
		return
	tactical_mode = active
	_tactical_orbit_held = false
	_alt_cursor_held = false

	if tactical_mode:
		_rmb_zoom_held = false
		_z_zoom_toggle = false
		_sync_telescope_zoom()
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
		_last_mouse_mode = Input.MOUSE_MODE_VISIBLE

		_tactical_focus = Vector3(global_position.x, 4.0, global_position.z)
		_tactical_focus_target = _tactical_focus
		if _avatar_visual != null:
			_avatar_visual.visible = true
		if _first_person_rig != null:
			_first_person_rig.visible = false
		if _camera != null:
			var cur_xform := _camera.global_transform
			_camera.top_level = true
			_camera.global_transform = cur_xform
		interaction_feedback.emit("已切换至【司天堪舆俯瞰】：WASD 移镜、右键环视、滚轮缩放，左键点击奇观开案，双击或按 [E] 传移。")
	else:
		_hovered_landmark_id = ""
		_hovered_landmark_prompt = ""
		if _camera != null:
			_camera.top_level = false
			_camera.rotation = Vector3.ZERO
			_camera.position = third_person_offset if third_person else Vector3.ZERO
		if _avatar_visual != null:
			_avatar_visual.visible = third_person
		if _first_person_rig != null:
			_first_person_rig.visible = not third_person
		if not controls_locked:
			_enter_captured_mouse()
		interaction_feedback.emit("已切回【具身行者视角】：左键测星或格物，按住 [Alt] 释放游标，按 [F1]-[F6] 瞬移诸奇观。")

	tactical_mode_changed.emit(tactical_mode)


func teleport_to_landmark(landmark_id: String) -> bool:
	var key := landmark_id.strip_edges().to_lower()
	if WAYPOINT_ALIASES.has(key):
		key = str(WAYPOINT_ALIASES[key])
	if not WAYPOINTS.has(key):
		return false

	var wp: Dictionary = WAYPOINTS[key]
	var target_pos: Vector3 = wp["pos"]
	var target_yaw: float = deg_to_rad(float(wp["yaw_deg"]))
	var target_pitch: float = deg_to_rad(float(wp["pitch_deg"]))
	var label: String = str(wp["label"])

	global_position = target_pos
	velocity = Vector3.ZERO
	_yaw = target_yaw
	_pitch = target_pitch
	rotation.y = _yaw
	if _head_pivot != null:
		_head_pivot.rotation.x = _pitch

	if tactical_mode:
		_tactical_focus_target = Vector3(target_pos.x, maxf(target_pos.y, 4.0), target_pos.z)

	interaction_feedback.emit("已传移至：%s。" % label)
	return true


func _sync_telescope_zoom() -> void:
	var active := (_z_zoom_toggle or _rmb_zoom_held) and (not tactical_mode) and (not controls_locked)
	if active != telescope_zoomed:
		telescope_zoomed = active
		telescope_zoom_changed.emit(telescope_zoomed)


func _unhandled_input(event: InputEvent) -> void:
	if Input.mouse_mode == Input.MOUSE_MODE_CAPTURED and _last_mouse_mode != Input.MOUSE_MODE_CAPTURED:
		_capture_grace_frames = 2
	_last_mouse_mode = Input.mouse_mode

	if controls_locked:
		return

	# Hotkeys that work in both Embodied and Tactical modes (when not typing in a LineEdit).
	if event is InputEventKey:
		var ke := event as InputEventKey
		if ke.pressed and not ke.echo:
			var focus_owner := get_viewport().gui_get_focus_owner()
			if focus_owner is LineEdit:
				return
			match ke.physical_keycode:
				KEY_C:
					toggle_tactical_mode()
					get_viewport().set_input_as_handled()
					return
				KEY_F1:
					teleport_to_landmark("zhaoge_hall")
					get_viewport().set_input_as_handled()
					return
				KEY_F2:
					teleport_to_landmark("mozi_roof")
					get_viewport().set_input_as_handled()
					return
				KEY_F3:
					teleport_to_landmark("dry_vault")
					get_viewport().set_input_as_handled()
					return
				KEY_F4:
					teleport_to_landmark("stele_court")
					get_viewport().set_input_as_handled()
					return
				KEY_F5:
					teleport_to_landmark("qin1_rostrum")
					get_viewport().set_input_as_handled()
					return
				KEY_F6:
					teleport_to_landmark("pendulum_plaza")
					get_viewport().set_input_as_handled()
					return

	if tactical_mode:
		_handle_tactical_input(event)
		return

	if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
		return

	if event is InputEventMouseMotion:
		if _capture_grace_frames > 0:
			return
		var mm := event as InputEventMouseMotion
		var rel := mm.relative
		if rel.length() > 80.0:
			rel = rel.normalized() * 80.0
		var sens := mouse_sensitivity * (0.28 if telescope_zoomed else 1.0)
		_yaw -= rel.x * sens
		_pitch = clampf(_pitch - rel.y * sens, deg_to_rad(-82.0), deg_to_rad(86.0))
		rotation.y = _yaw
		if _head_pivot != null:
			_head_pivot.rotation.x = _pitch
		return

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_rmb_zoom_held = mb.pressed
			_sync_telescope_zoom()
		elif mb.button_index == MOUSE_BUTTON_LEFT and mb.pressed:
			_perform_left_click_embodied()
		return

	if event is InputEventKey:
		var ke2 := event as InputEventKey
		if ke2.pressed and not ke2.echo:
			if ke2.physical_keycode == KEY_V:
				toggle_view_mode()
			elif ke2.physical_keycode == KEY_Z:
				_z_zoom_toggle = not _z_zoom_toggle
				_sync_telescope_zoom()
			elif ke2.physical_keycode == KEY_E:
				_perform_proximity_interaction()


func _handle_tactical_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		var gui_hovered := get_viewport().gui_get_hovered_control() != null
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_tactical_orbit_held = mb.pressed and (not gui_hovered or _tactical_orbit_held)
			return
		if gui_hovered:
			return
		if mb.button_index == MOUSE_BUTTON_WHEEL_UP and mb.pressed:
			_tactical_distance = clampf(_tactical_distance * 0.90, TACTICAL_MIN_DIST, TACTICAL_MAX_DIST)
			get_viewport().set_input_as_handled()
			return
		if mb.button_index == MOUSE_BUTTON_WHEEL_DOWN and mb.pressed:
			_tactical_distance = clampf(_tactical_distance * 1.11, TACTICAL_MIN_DIST, TACTICAL_MAX_DIST)
			get_viewport().set_input_as_handled()
			return
		if mb.button_index == MOUSE_BUTTON_LEFT and mb.pressed:
			_update_tactical_landmark_hover()
			if not _hovered_landmark_id.is_empty():
				var lm_info := _get_landmark_info(_hovered_landmark_id)
				if mb.double_click:
					var wp_id := str(lm_info.get("waypoint", _hovered_landmark_id))
					teleport_to_landmark(wp_id)
					set_tactical_mode(false)
				else:
					var center: Vector3 = lm_info.get("center", _tactical_focus_target)
					_tactical_focus_target = Vector3(center.x, maxf(center.y * 0.45, 4.0), center.z)
					workstation_requested.emit(_hovered_landmark_id)
					interaction_feedback.emit("已聚焦并开启【%s】案几。" % str(lm_info.get("name", _hovered_landmark_id)))
				get_viewport().set_input_as_handled()
			return

	if event is InputEventMouseMotion and _tactical_orbit_held:
		var mm := event as InputEventMouseMotion
		var rel := mm.relative
		if rel.length() > 80.0:
			rel = rel.normalized() * 80.0
		_tactical_yaw -= rel.x * 0.0055
		_tactical_pitch = clampf(_tactical_pitch - rel.y * 0.0045, TACTICAL_MIN_PITCH_RAD, TACTICAL_MAX_PITCH_RAD)
		return

	if event is InputEventKey:
		var ke := event as InputEventKey
		if ke.pressed and not ke.echo and ke.physical_keycode == KEY_E:
			if not _hovered_landmark_id.is_empty():
				var lm := _get_landmark_info(_hovered_landmark_id)
				var wp := str(lm.get("waypoint", _hovered_landmark_id))
				teleport_to_landmark(wp)
				set_tactical_mode(false)
				get_viewport().set_input_as_handled()


func _perform_left_click_embodied() -> void:
	if bool(_inspected_star.get("valid", false)):
		var s_idx := clampi(int(_inspected_star.get("star_index", 0)), 0, 2)
		_surveyed_stars_mask |= (1 << s_idx)
		var count := get_surveyed_star_count()
		star_surveyed.emit(_inspected_star.duplicate(), count)

		var pol := str(_inspected_star.get("polarization_state", "FLYING_STAR"))
		var mag := float(_inspected_star.get("apparent_magnitude", 4.0))
		var ang_deg := float(_inspected_star.get("angular_diameter_deg", 0.5))
		var omen := bool(_inspected_star.get("stationary_omen", false))
		var eclipsed := bool(_inspected_star.get("eclipsed", false))
		var pol_cn := "真阳日冕态" if pol == "SOLAR_CORONA" else "偏振飞星态"

		var analysis := ""
		if omen:
			analysis = "飞星凝滞不动，乃径向直扑之大凶兆，亟须入仓脱水。"
		elif eclipsed:
			analysis = "正逢掩星日食盲区，星历外推存在发散险情。"
		elif pol == "SOLAR_CORONA":
			analysis = "近阳耀芒炽盛（视径 %.2f°），须防双日凌空或炽热乱纪。" % ang_deg
		else:
			analysis = "远遁星芒清冷（%.2f 等），偏振态暂显恒纪安稳之象。" % mag

		interaction_feedback.emit("【星官测角 %d/3】太微第 %d 星（%s）已入司天簿：%s" % [count, s_idx + 1, pol_cn, analysis])
		return

	if not _nearest_target.is_empty():
		_perform_proximity_interaction()


func _physics_process(delta: float) -> void:
	var gravity_mag: float = 9.8
	var gravity_vec: Vector3 = Vector3.DOWN

	var world_3d := get_world_3d()
	if world_3d != null:
		var space := world_3d.space
		var raw_mag: Variant = PhysicsServer3D.area_get_param(space, PhysicsServer3D.AREA_PARAM_GRAVITY)
		var raw_vec: Variant = PhysicsServer3D.area_get_param(space, PhysicsServer3D.AREA_PARAM_GRAVITY_VECTOR)
		if raw_mag is float or raw_mag is int:
			gravity_mag = float(raw_mag)
		if raw_vec is Vector3:
			var gv := raw_vec as Vector3
			if gv.length_squared() > 0.0001:
				gravity_vec = gv.normalized()

	_current_gravity_mag = gravity_mag
	_current_gravity_vec = gravity_vec

	# Real 3D tidal gravity: during Tri-Solar Syzygy (gravity_vec.y > 0), walker floats skyward.
	velocity += gravity_vec * gravity_mag * delta

	var typing_in_input := get_viewport() != null and (get_viewport().gui_get_focus_owner() is LineEdit)
	var can_move := (not controls_locked) and (not tactical_mode) and (not typing_in_input)
	if can_move:
		var move_x := 0.0
		var move_z := 0.0
		if Input.is_physical_key_pressed(KEY_A):
			move_x -= 1.0
		if Input.is_physical_key_pressed(KEY_D):
			move_x += 1.0
		if Input.is_physical_key_pressed(KEY_W):
			move_z -= 1.0
		if Input.is_physical_key_pressed(KEY_S):
			move_z += 1.0

		var move_local := Vector3(move_x, 0.0, move_z)
		if move_local.length_squared() > 0.0001:
			move_local = move_local.normalized()

		var move_world := transform.basis * move_local
		move_world.y = 0.0
		if move_world.length_squared() > 0.0001:
			move_world = move_world.normalized()

		var speed := sprint_speed if Input.is_physical_key_pressed(KEY_SHIFT) else walk_speed
		var accel := 12.0 if is_on_floor() else 3.2
		var blend := clampf(accel * delta, 0.0, 1.0)
		velocity.x = lerpf(velocity.x, move_world.x * speed, blend)
		velocity.z = lerpf(velocity.z, move_world.z * speed, blend)

		if Input.is_physical_key_pressed(KEY_SPACE) and is_on_floor() and gravity_vec.y < 0.0:
			velocity.y = jump_velocity
	else:
		var damp := clampf(10.0 * delta, 0.0, 1.0)
		velocity.x = lerpf(velocity.x, 0.0, damp)
		velocity.z = lerpf(velocity.z, 0.0, damp)

	move_and_slide()

	# Safety floor, ceiling, and Gobi plain perimeter clamps (zeroing outward velocity).
	if global_position.y < -2.0:
		global_position.y = 0.25
		if velocity.y < 0.0:
			velocity.y = 0.0
	elif global_position.y > 180.0:
		global_position.y = 180.0
		if velocity.y > 0.0:
			velocity.y = 0.0

	if global_position.x > max_arena_radius:
		global_position.x = max_arena_radius
		if velocity.x > 0.0:
			velocity.x = 0.0
	elif global_position.x < -max_arena_radius:
		global_position.x = -max_arena_radius
		if velocity.x < 0.0:
			velocity.x = 0.0

	if global_position.z > max_arena_radius:
		global_position.z = max_arena_radius
		if velocity.z > 0.0:
			velocity.z = 0.0
	elif global_position.z < -max_arena_radius:
		global_position.z = -max_arena_radius
		if velocity.z < 0.0:
			velocity.z = 0.0


func _process(delta: float) -> void:
	# Track capture transitions from external callers (e.g. HudConsole) to prevent OS cursor-warp snaps.
	if Input.mouse_mode == Input.MOUSE_MODE_CAPTURED and _last_mouse_mode != Input.MOUSE_MODE_CAPTURED:
		_capture_grace_frames = 2
	_last_mouse_mode = Input.mouse_mode
	if _capture_grace_frames > 0:
		_capture_grace_frames -= 1

	# Hold [Alt] temporary free-cursor release in Embodied mode.
	if not controls_locked and not tactical_mode:
		var alt_now := Input.is_physical_key_pressed(KEY_ALT)
		if alt_now and not _alt_cursor_held:
			_alt_cursor_held = true
			_rmb_zoom_held = false
			_sync_telescope_zoom()
			Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
			_last_mouse_mode = Input.MOUSE_MODE_VISIBLE
		elif not alt_now and _alt_cursor_held:
			_alt_cursor_held = false
			_enter_captured_mouse()
	else:
		_alt_cursor_held = false

	if tactical_mode and not controls_locked and Input.mouse_mode != Input.MOUSE_MODE_VISIBLE:
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
		_last_mouse_mode = Input.MOUSE_MODE_VISIBLE

	if _camera != null:
		if tactical_mode:
			_update_tactical_camera(delta)
		else:
			var target_fov := telescope_fov if telescope_zoomed else default_fov
			_camera.fov = lerpf(_camera.fov, target_fov, clampf(delta * 10.0, 0.0, 1.0))
			var target_cam_pos := third_person_offset if third_person else Vector3.ZERO
			_camera.position = _camera.position.lerp(target_cam_pos, clampf(delta * 12.0, 0.0, 1.0))

	if _avatar_visual != null:
		_avatar_visual.visible = third_person or tactical_mode
	if _carried_scroll_mesh != null:
		_carried_scroll_mesh.visible = carrying_roll

	_update_first_person_rig(delta)
	_update_tidal_motes(delta)

	if tactical_mode:
		_update_tactical_landmark_hover()
		_inspected_star = {"valid": false}
	else:
		_update_proximity_prompt()
		_update_inspected_star()


func _update_tactical_camera(delta: float) -> void:
	if not controls_locked:
		var focus_owner := get_viewport().gui_get_focus_owner()
		if not (focus_owner is LineEdit):
			var pan_x := 0.0
			var pan_z := 0.0
			if Input.is_physical_key_pressed(KEY_A):
				pan_x -= 1.0
			if Input.is_physical_key_pressed(KEY_D):
				pan_x += 1.0
			if Input.is_physical_key_pressed(KEY_W):
				pan_z += 1.0
			if Input.is_physical_key_pressed(KEY_S):
				pan_z -= 1.0

			if absf(pan_x) > 0.01 or absf(pan_z) > 0.01:
				var forward := Vector3(-sin(_tactical_yaw), 0.0, -cos(_tactical_yaw)).normalized()
				var right := Vector3(cos(_tactical_yaw), 0.0, -sin(_tactical_yaw)).normalized()
				var dir := (right * pan_x + forward * pan_z).normalized()
				var pan_speed := _tactical_distance * (1.15 if Input.is_physical_key_pressed(KEY_SHIFT) else 0.65)
				_tactical_focus_target += dir * pan_speed * delta
				_tactical_focus_target.x = clampf(_tactical_focus_target.x, -180.0, 180.0)
				_tactical_focus_target.z = clampf(_tactical_focus_target.z, -180.0, 180.0)

	_tactical_focus = _tactical_focus.lerp(_tactical_focus_target, clampf(delta * 8.0, 0.0, 1.0))
	var cos_p := cos(_tactical_pitch)
	var offset := Vector3(
		sin(_tactical_yaw) * cos_p,
		-sin(_tactical_pitch),
		cos(_tactical_yaw) * cos_p
	) * _tactical_distance
	var desired_pos := _tactical_focus + offset
	_camera.global_position = _camera.global_position.lerp(desired_pos, clampf(delta * 10.0, 0.0, 1.0))
	_camera.look_at(_tactical_focus, Vector3.UP)
	_camera.fov = lerpf(_camera.fov, tactical_fov, clampf(delta * 8.0, 0.0, 1.0))


func _update_first_person_rig(delta: float) -> void:
	if _first_person_rig == null:
		return
	var show_rig := (not third_person) and (not tactical_mode)
	_first_person_rig.visible = show_rig
	if not show_rig:
		return

	var horiz_speed := Vector2(velocity.x, velocity.z).length()
	var moving := is_on_floor() and horiz_speed > 0.35 and (not telescope_zoomed)
	var target_amp := clampf(horiz_speed / sprint_speed, 0.0, 1.0) if moving else 0.0
	_walk_bob_amp = lerpf(_walk_bob_amp, target_amp, clampf(delta * 9.0, 0.0, 1.0))
	if moving:
		_walk_bob_phase += delta * (6.2 + horiz_speed * 0.45)

	var bob_offset := Vector3(
		cos(_walk_bob_phase * 0.5) * 0.0085,
		absf(sin(_walk_bob_phase)) * 0.011,
		0.0
	) * _walk_bob_amp
	var target_pos := FP_RIG_ZOOM_POS if telescope_zoomed else (FP_RIG_REST_POS + bob_offset)
	_first_person_rig.position = _first_person_rig.position.lerp(target_pos, clampf(delta * 12.0, 0.0, 1.0))

	# Rotate compass needle toward the brightest active star's azimuth (or inspected star).
	var snap: Dictionary = {}
	if _sky_rig != null and _sky_rig.has_method("get_current_snapshot"):
		var raw_snap: Variant = _sky_rig.call("get_current_snapshot")
		if raw_snap is Dictionary:
			snap = raw_snap as Dictionary

	if _compass_needle != null:
		var target_az := 0.0
		if bool(_inspected_star.get("valid", false)):
			target_az = deg_to_rad(float(_inspected_star.get("azimuth_deg", 0.0)))
		else:
			var stars_var: Variant = snap.get("stars", [])
			if stars_var is Array:
				var best_mag := 999.0
				for item in (stars_var as Array):
					if item is Dictionary:
						var s := item as Dictionary
						var mag := float(s.get("apparent_magnitude", 10.0))
						if mag < best_mag:
							best_mag = mag
							target_az = float(s.get("azimuth_rad", 0.0))
		var desired_needle_yaw := -(target_az + _yaw)
		_compass_needle.rotation.y = lerp_angle(_compass_needle.rotation.y, desired_needle_yaw, clampf(delta * 8.0, 0.0, 1.0))

	# Tint ThermalJadeBead from ice-cyan (<=220K) -> jade-green (274..315K) -> glowing cinnabar (>=360K).
	if _thermal_bead_mat != null:
		var temp_k := float(snap.get("surface_temp_kelvin", 288.0))
		var col_ice := Color(0.30, 0.86, 0.98)
		var col_jade := Color(0.28, 0.82, 0.56)
		var col_cinnabar := Color(0.98, 0.24, 0.14)
		var bead_col := col_jade
		if temp_k < 274.0:
			var t_cold := clampf((274.0 - temp_k) / 54.0, 0.0, 1.0)
			bead_col = col_jade.lerp(col_ice, t_cold)
		elif temp_k > 315.0:
			var t_hot := clampf((temp_k - 315.0) / 45.0, 0.0, 1.0)
			bead_col = col_jade.lerp(col_cinnabar, t_hot)
		_thermal_bead_mat.albedo_color = bead_col
		_thermal_bead_mat.emission = bead_col
		_thermal_bead_mat.emission_energy_multiplier = 1.35 + (1.4 if (temp_k <= 220.0 or temp_k >= 360.0) else 0.0)


func _update_tidal_motes(delta: float) -> void:
	if _tidal_motes == null or _mote_nodes.is_empty():
		return
	var target_lift := 0.0
	if _current_gravity_vec.y > 0.01:
		target_lift = 1.0
	elif _current_gravity_mag < 6.5:
		target_lift = clampf((6.5 - _current_gravity_mag) / 4.5, 0.18, 1.0)

	_tidal_lift = lerpf(_tidal_lift, target_lift, clampf(delta * 3.5, 0.0, 1.0))
	if _tidal_lift <= 0.01:
		_tidal_motes.visible = false
		return

	_tidal_motes.visible = true
	_mote_time += delta
	for i in range(_mote_nodes.size()):
		var mote := _mote_nodes[i]
		var base_xz := _mote_base_xz[i]
		var phase := _mote_time * (1.1 + float(i) * 0.16) + float(i) * 1.37
		var lift_h := 0.55 + float(i % 4) * 0.48 + sin(phase) * 0.24
		var y_pos := lerpf(-0.22, lift_h, _tidal_lift)
		var drift_x := base_xz.x + cos(phase * 0.7) * 0.14 * _tidal_lift
		var drift_z := base_xz.y + sin(phase * 0.65) * 0.14 * _tidal_lift
		mote.position = Vector3(drift_x, y_pos, drift_z)
		mote.rotation.x += delta * (0.45 + float(i % 3) * 0.22) * _tidal_lift
		mote.rotation.y += delta * (0.62 + float(i % 2) * 0.28) * _tidal_lift


func _get_all_landmarks() -> Array[Dictionary]:
	var pyr_pos := _pyramid_node.global_position if _pyramid_node != null else Vector3.ZERO
	var mozi_pos := _mozi_node.global_position if _mozi_node != null else Vector3(0.0, 18.2, -16.4)
	var vault_pos := _dry_vault_node.global_position if _dry_vault_node != null else Vector3(46.0, 0.0, -14.0)
	var stele_pos := _monolith_field_node.global_position if _monolith_field_node != null else Vector3(-28.0, 0.0, 14.0)
	var qin1_pos := _qin1_node.global_position if _qin1_node != null else Vector3(0.0, 0.0, -88.0)
	var exodus_pos := _monuments_node.global_position if _monuments_node != null else Vector3(-56.0, 0.0, -28.0)

	return [
		{
			"id": "mozi",
			"name": "墨子双层铜球宇宙机器",
			"waypoint": "mozi_roof",
			"center": mozi_pos + Vector3(0.0, 2.2, 0.0),
			"radius": 7.5,
			"prompt": "【堪舆选中】墨子双层铜球宇宙机器 — 左键开推演案 / 双击或按 [E] 登顶观星",
		},
		{
			"id": "zhaoge",
			"name": "朝歌大石屋",
			"waypoint": "zhaoge_hall",
			"center": pyr_pos + Vector3(0.0, 9.0, 0.0),
			"radius": 22.0,
			"prompt": "【堪舆选中】朝歌大石屋 — 左键开圣殿案 / 双击或按 [E] 步入大殿",
		},
		{
			"id": "dry_vault",
			"name": "干仓尖塔与春水湖",
			"waypoint": "dry_vault",
			"center": vault_pos + Vector3(2.0, 7.0, 2.0),
			"radius": 18.0,
			"prompt": "【堪舆选中】干仓尖塔与春水湖 — 左键开脱水复生案 / 双击或按 [E] 传移",
		},
		{
			"id": "stele",
			"name": "远古龟趺金石碑院",
			"waypoint": "stele_court",
			"center": stele_pos + Vector3(0.0, 3.0, 0.0),
			"radius": 12.0,
			"prompt": "【堪舆选中】远古龟趺金石碑院 — 左键开考古拓碑案 / 双击或按 [E] 传移",
		},
		{
			"id": "qin1",
			"name": "秦一号人列计算机方阵",
			"waypoint": "qin1_rostrum",
			"center": qin1_pos + Vector3(0.0, 3.0, 0.0),
			"radius": 44.0,
			"prompt": "【堪舆选中】秦一号三千甲士人列阵 — 左键开演算军阵案 / 双击或按 [E] 传移",
		},
		{
			"id": "exodus",
			"name": "第 192 号巨摆与千舰星阵",
			"waypoint": "pendulum_plaza",
			"center": exodus_pos + Vector3(0.0, 12.0, 0.0),
			"radius": 22.0,
			"prompt": "【堪舆选中】第 192 号巨摆与千舰星阵 — 左键开远征船坞案 / 双击或按 [E] 传移",
		},
	]


func _get_landmark_info(landmark_id: String) -> Dictionary:
	for lm in _get_all_landmarks():
		if str(lm["id"]) == landmark_id:
			return lm
	return {}


func _update_tactical_landmark_hover() -> void:
	_hovered_landmark_id = ""
	_hovered_landmark_prompt = ""
	if _camera == null:
		return
	var viewport := get_viewport()
	if viewport == null or viewport.gui_get_hovered_control() != null:
		return

	var mouse_pos := viewport.get_mouse_position()
	var ray_origin := _camera.project_ray_origin(mouse_pos)
	var ray_dir := _camera.project_ray_normal(mouse_pos).normalized()

	var best_score := 1e12
	var best_lm: Dictionary = {}
	for lm in _get_all_landmarks():
		var center: Vector3 = lm["center"]
		var radius: float = float(lm["radius"])
		var oc := center - ray_origin
		var proj := oc.dot(ray_dir)
		if proj < 0.0:
			continue
		var perp_sq := oc.length_squared() - proj * proj
		var r2 := radius * radius
		if perp_sq <= r2:
			var hit_t := maxf(proj - sqrt(r2 - perp_sq), 0.0)
			# Give small precise landmarks (like Mozi on top of Zhaoge roof) a slight priority bias.
			var score := hit_t + radius * 0.35
			if score < best_score:
				best_score = score
				best_lm = lm

	if not best_lm.is_empty():
		_hovered_landmark_id = str(best_lm["id"])
		_hovered_landmark_prompt = str(best_lm["prompt"])


func _update_proximity_prompt() -> void:
	_nearest_prompt = ""
	_nearest_target = ""

	if _mozi_node != null:
		var dist_mozi := global_position.distance_to(_mozi_node.global_position)
		if dist_mozi < 14.0:
			_nearest_target = "mozi"
			if _mozi_high_speed:
				_nearest_prompt = "[E / 左键] 墨子双层铜球宇宙机器 — 切回常规齿轮进动并启案"
			else:
				_nearest_prompt = "[E / 左键] 墨子双层铜球宇宙机器 — 启动高速进动、校准星体并启案"
			return

	if _pyramid_node != null:
		var dist_pyr := global_position.distance_to(_pyramid_node.global_position)
		if dist_pyr < 28.0:
			var exit_active := bool(_pyramid_node.get("exit_portal_active"))
			var portal_node := _pyramid_node.get_node_or_null("ExitTunnel/ExitPortal") as Node3D
			var near_tunnel := false
			if portal_node != null:
				near_tunnel = global_position.distance_to(portal_node.global_position) < 9.5
			else:
				near_tunnel = global_position.z > 18.0

			if exit_active and near_tunnel:
				_nearest_target = "pyramid_exit"
				_nearest_prompt = "[E / 左键] 穿过红光 EXIT 洞门 — 查看本轮文明覆灭结算"
				return

			_nearest_target = "pyramid_skylight"
			var is_open := bool(_pyramid_node.get("skylight_open"))
			if is_open:
				_nearest_prompt = "[E / 左键] 朝歌大石屋 — 闭合顶盖正方形观星天窗"
			else:
				_nearest_prompt = "[E / 左键] 朝歌大石屋 — 滑开顶盖正方形观星天窗"
			return

	if _dry_vault_node != null:
		var dist_vault := global_position.distance_to(_dry_vault_node.global_position)
		if dist_vault < 24.0:
			_nearest_target = "dry_vault"
			if carrying_roll:
				_nearest_prompt = "[E / 左键] 干仓春水湖 — 投入脱水皮卷浸泡复生并启干仓案"
			else:
				_nearest_prompt = "[E / 左键] 干仓与路边皮卷 — 卷起脱水同伴皮卷并启干仓案"
			return

	if _monolith_field_node != null:
		var dist_stele := global_position.distance_to(_monolith_field_node.global_position)
		if dist_stele < 18.0:
			_nearest_target = "monolith_field"
			var unexc := 0
			if _monolith_field_node.has_method("get_unexcavated_count"):
				unexc = int(_monolith_field_node.call("get_unexcavated_count"))
			if unexc > 0:
				_nearest_prompt = "[E / 左键] 远古深层碑林探槽 — 发掘失落石碑并启金石案 (待掘 %d 座)" % unexc
			else:
				_nearest_prompt = "[E / 左键] 远古深层碑林探槽 — 检视已发掘铭文并启金石案"
			return

	if _qin1_node != null:
		var dist_qin1 := global_position.distance_to(_qin1_node.global_position)
		if dist_qin1 < 44.0:
			_nearest_target = "qin1"
			_nearest_prompt = "[E / 左键] 秦一号三千甲士人列阵 — 开启门电路与全加器演算案"
			return

	if _monuments_node != null:
		var dist_mon := global_position.distance_to(_monuments_node.global_position)
		if dist_mon < 28.0:
			_nearest_target = "monuments"
			_nearest_prompt = "[E / 左键] 第 192 号巨型金属单摆纪念碑 — 检视同步轨道 30x30 千舰星阵并启远征案"


func _perform_proximity_interaction() -> void:
	match _nearest_target:
		"mozi":
			if _mozi_node != null:
				_mozi_high_speed = not _mozi_high_speed
				if _mozi_high_speed:
					_mozi_node.set("outer_shell_speed_rad", 1.35)
					_mozi_node.set("inner_shell_speed_rad", -2.15)
				else:
					_mozi_node.set("outer_shell_speed_rad", 0.24)
					_mozi_node.set("inner_shell_speed_rad", -0.41)
				if _mozi_node.has_method("set_telescope_aim") and bool(_inspected_star.get("valid", false)):
					var az_rad := deg_to_rad(float(_inspected_star.get("azimuth_deg", 25.0)))
					var el_rad := deg_to_rad(float(_inspected_star.get("elevation_deg", 35.0)))
					_mozi_node.call("set_telescope_aim", az_rad, el_rad)
				var mode_str := "高速混沌齿轮进动" if _mozi_high_speed else "常规天文进动"
				interaction_feedback.emit("墨子双层铜球已切换至%s，铜管水晶望远镜已校准。" % mode_str)
			workstation_requested.emit("mozi")

		"pyramid_exit":
			exit_settlement_requested.emit()
			interaction_feedback.emit("已步入红光 EXIT 洞门：正在调阅本轮文明星空墓志铭与覆灭编年。")

		"pyramid_skylight":
			if _pyramid_node != null and _pyramid_node.has_method("toggle_skylight"):
				_pyramid_node.call("toggle_skylight")
				var now_open := bool(_pyramid_node.get("skylight_open"))
				var state_str := "滑开" if now_open else "闭合"
				interaction_feedback.emit("朝歌大石屋顶盖沉重石板轰隆%s，正方形观星天窗状态已更新。" % state_str)

		"dry_vault":
			if not carrying_roll:
				carrying_roll = true
				if _carried_scroll_mesh != null:
					_carried_scroll_mesh.visible = true
				if not third_person:
					interaction_feedback.emit("已拍去泥土并将路边脱水人形软皮卷折背负于背（按 [V] 可切第三人称查看）。")
				else:
					interaction_feedback.emit("已将路边脱水人形软皮卷折背负于背，请移步春水湖边按 [E] 浸泡复生。")
			else:
				carrying_roll = false
				if _carried_scroll_mesh != null:
					_carried_scroll_mesh.visible = false
				var seq := -1
				if _sky_rig != null and _sky_rig.has_method("send_rehydrate"):
					seq = int(_sky_rig.call("send_rehydrate"))
				elif _dry_vault_node != null and _dry_vault_node.has_method("trigger_rehydrate"):
					_dry_vault_node.call("trigger_rehydrate")
				if seq >= 0:
					interaction_feedback.emit("[SEQ #%d] 已将背负皮卷投入春水湖并上报全城浸泡复生政令。" % seq)
				else:
					var temp_k := 288.0
					if _dry_vault_node != null:
						var raw_temp: Variant = _dry_vault_node.get("surface_temp_kelvin")
						if raw_temp is float or raw_temp is int:
							temp_k = float(raw_temp)
					if temp_k <= 273.15:
						interaction_feedback.emit("湖面处于冰封状态 (%.1f K <= 273.15 K)，皮卷无法舒展复生。" % temp_k)
					else:
						interaction_feedback.emit("皮卷已在春水湖面舒展吸满水分，脱水同伴正在复生。")
			workstation_requested.emit("dry_vault")

		"monolith_field":
			var unexc_cnt := 0
			if _monolith_field_node != null and _monolith_field_node.has_method("get_unexcavated_count"):
				unexc_cnt = int(_monolith_field_node.call("get_unexcavated_count"))
			var seq_exc := -1
			if _sky_rig != null and _sky_rig.has_method("send_excavate_monolith"):
				seq_exc = int(_sky_rig.call("send_excavate_monolith", 0))
			if seq_exc >= 0:
				interaction_feedback.emit("已遣司天考古队下探龟趺碑院，破译深层花岗岩先贤碑拓。")
			elif unexc_cnt > 0:
				interaction_feedback.emit("已勘测龟趺金石碑院（深埋待掘 %d 通残碑），执圭联机后可破译全服传承。" % unexc_cnt)
			else:
				interaction_feedback.emit("龟趺碑院现存历代石碑均已出土破译，金石铭文昭示前人求索之路。")
			workstation_requested.emit("stele")

		"qin1":
			var seq_q := -1
			if _sky_rig != null and _sky_rig.has_method("send_qin1_adder_test"):
				seq_q = int(_sky_rig.call("send_qin1_adder_test", 1, 1))
			if seq_q >= 0:
				interaction_feedback.emit("[SEQ #%d] 已检阅秦一号三千甲士人列阵并上报全加器门电路演算。" % seq_q)
			else:
				interaction_feedback.emit("已登临秦一号点将台：三千零七十二名甲士持黑白令旗列阵待命。")
			workstation_requested.emit("qin1")

		"monuments":
			if _monuments_node != null:
				var ignited := bool(_monuments_node.get("exodus_ignited"))
				if not ignited and _monuments_node.has_method("ignite_exodus_array"):
					_monuments_node.call("ignite_exodus_array")
					interaction_feedback.emit("同步轨道三十乘三十正方形千舰星阵演练点火：一千颗小太阳淹没晨曦。")
				elif ignited and _monuments_node.has_method("reset_exodus_array"):
					_monuments_node.call("reset_exodus_array")
					interaction_feedback.emit("已收敛千舰星阵演练光辉，巨型青铜单摆仍在残月晨光下破空摆动。")
			workstation_requested.emit("exodus")


func _update_inspected_star() -> void:
	if _camera == null or _sky_rig == null or not _sky_rig.has_method("get_current_snapshot"):
		_inspected_star = {"valid": false}
		return

	var snap_var: Variant = _sky_rig.call("get_current_snapshot")
	if not (snap_var is Dictionary):
		_inspected_star = {"valid": false}
		return

	var snap := snap_var as Dictionary
	var stars_var: Variant = snap.get("stars", [])
	if not (stars_var is Array):
		_inspected_star = {"valid": false}
		return

	var stars := stars_var as Array
	if stars.is_empty():
		_inspected_star = {"valid": false}
		return

	var look_dir := -_camera.global_transform.basis.z
	if look_dir.length_squared() < 0.0001:
		_inspected_star = {"valid": false}
		return
	look_dir = look_dir.normalized()

	var best_dot := -2.0
	var best_star: Dictionary = {}
	for item in stars:
		if not (item is Dictionary):
			continue
		var s := item as Dictionary
		var az := float(s.get("azimuth_rad", 0.0))
		var el := float(s.get("elevation_rad", -0.5))
		var cos_el := cos(el)
		var s_dir := Vector3(cos_el * sin(az), sin(el), -cos_el * cos(az)).normalized()
		var d := look_dir.dot(s_dir)
		if d > best_dot:
			best_dot = d
			best_star = s

	if best_star.is_empty():
		_inspected_star = {"valid": false}
		return

	var sep_deg := rad_to_deg(acos(clampf(best_dot, -1.0, 1.0)))
	var max_angle := 32.0 if telescope_zoomed else 12.0
	var pol_raw: Variant = best_star.get("polarization_state", "FLYING_STAR")
	var pol_str := "FLYING_STAR"
	if pol_raw is int or pol_raw is float:
		pol_str = "SOLAR_CORONA" if int(pol_raw) == 0 else "FLYING_STAR"
	elif pol_raw is String:
		pol_str = (pol_raw as String).strip_edges().to_upper()

	_inspected_star = {
		"valid": telescope_zoomed or sep_deg <= max_angle,
		"locked": sep_deg <= (8.5 if telescope_zoomed else 12.0),
		"zoomed": telescope_zoomed,
		"star_index": int(best_star.get("star_index", 0)),
		"azimuth_deg": rad_to_deg(float(best_star.get("azimuth_rad", 0.0))),
		"elevation_deg": rad_to_deg(float(best_star.get("elevation_rad", 0.0))),
		"angular_diameter_deg": rad_to_deg(float(best_star.get("angular_diameter_rad", 0.009))),
		"apparent_magnitude": float(best_star.get("apparent_magnitude", 4.0)),
		"polarization_state": pol_str,
		"eclipsed": bool(best_star.get("eclipsed", false)),
		"stationary_omen": bool(best_star.get("stationary_omen", false)),
		"separation_deg": sep_deg,
	}
