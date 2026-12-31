extends CharacterBody3D
class_name EmbodiedWalker

## First/third-person embodied walker for Civilization No. 192.
## Strictly uses physical key polling (no brittle InputMap requirements):
##   - W/A/S/D planar locomotion, Shift sprint, Space jump
##   - Mouse look (yaw & clamped pitch [-82 deg, +86 deg] to gaze through pyramid zenith skylight)
##   - [V] toggle First-Person / Third-Person view with robed avatar & back-carried leather roll
##   - [Z] or Right Mouse Button: Mozi Copper Telescope zoom + closest projected star telemetry
##   - Real 3D tidal gravity read directly from PhysicsServer3D (lifts upward on Tri-Solar Syzygy)
##   - [E] proximity interactions with ZhaogePyramid, MoziUniverseMachine, DryVault, Monuments

signal interaction_feedback(message: String)
signal exit_settlement_requested
signal view_mode_changed(is_third_person: bool)
signal telescope_zoom_changed(is_zoomed: bool)

@export var walk_speed: float = 6.2
@export var sprint_speed: float = 11.5
@export var jump_velocity: float = 5.4
@export var mouse_sensitivity: float = 0.0024
@export var default_fov: float = 72.0
@export var telescope_fov: float = 16.0
@export var third_person_offset: Vector3 = Vector3(0.55, 0.45, 3.8)
@export var max_arena_radius: float = 232.0

@export_node_path("Node3D") var sky_rig_path: NodePath
@export_node_path("Node3D") var pyramid_path: NodePath
@export_node_path("Node3D") var mozi_path: NodePath
@export_node_path("Node3D") var dry_vault_path: NodePath
@export_node_path("Node3D") var monuments_path: NodePath
@export_node_path("Node3D") var monolith_field_path: NodePath

@onready var _avatar_visual: Node3D = get_node_or_null("AvatarVisual")
@onready var _carried_scroll_mesh: MeshInstance3D = get_node_or_null("AvatarVisual/CarriedScrollMesh")
@onready var _head_pivot: Node3D = get_node_or_null("HeadPivot")
@onready var _camera: Camera3D = get_node_or_null("HeadPivot/Camera3D")

var third_person: bool = false
var telescope_zoomed: bool = false
var carrying_roll: bool = false
var controls_locked: bool = true

var _sky_rig: Node = null
var _pyramid_node: Node3D = null
var _mozi_node: Node3D = null
var _dry_vault_node: Node3D = null
var _monuments_node: Node3D = null
var _monolith_field_node: Node3D = null

var _yaw: float = 0.0
var _pitch: float = 0.0
var _z_zoom_toggle: bool = false
var _rmb_zoom_held: bool = false
var _mozi_high_speed: bool = false
var _nearest_prompt: String = ""
var _nearest_target: String = ""
var _inspected_star: Dictionary = {}


func _ready() -> void:
	_yaw = rotation.y
	if _head_pivot != null:
		_pitch = _head_pivot.rotation.x
	if _camera != null:
		_camera.fov = default_fov
		_camera.current = true
	if _avatar_visual != null:
		_avatar_visual.visible = third_person
	if _carried_scroll_mesh != null:
		_carried_scroll_mesh.visible = carrying_roll

	_resolve_world_refs()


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


func set_controls_locked(locked: bool) -> void:
	controls_locked = locked
	if locked:
		_rmb_zoom_held = false
		_sync_telescope_zoom()


func get_interaction_prompt() -> String:
	return _nearest_prompt


func get_inspected_star_telemetry() -> Dictionary:
	return _inspected_star


func is_carrying_roll() -> bool:
	return carrying_roll


func is_telescope_zoomed() -> bool:
	return telescope_zoomed


func is_third_person() -> bool:
	return third_person


func toggle_view_mode() -> void:
	third_person = not third_person
	if _avatar_visual != null:
		_avatar_visual.visible = third_person
	view_mode_changed.emit(third_person)


func _sync_telescope_zoom() -> void:
	var active := _z_zoom_toggle or _rmb_zoom_held
	if active != telescope_zoomed:
		telescope_zoomed = active
		telescope_zoom_changed.emit(telescope_zoomed)


func _unhandled_input(event: InputEvent) -> void:
	if controls_locked or Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
		return

	if event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		var sens := mouse_sensitivity * (0.28 if telescope_zoomed else 1.0)
		_yaw -= mm.relative.x * sens
		_pitch = clampf(_pitch - mm.relative.y * sens, deg_to_rad(-82.0), deg_to_rad(86.0))
		rotation.y = _yaw
		if _head_pivot != null:
			_head_pivot.rotation.x = _pitch
		return

	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			_rmb_zoom_held = mb.pressed
			_sync_telescope_zoom()
		return

	if event is InputEventKey:
		var ke := event as InputEventKey
		if ke.pressed and not ke.echo:
			if ke.physical_keycode == KEY_V:
				toggle_view_mode()
			elif ke.physical_keycode == KEY_Z:
				_z_zoom_toggle = not _z_zoom_toggle
				_sync_telescope_zoom()
			elif ke.physical_keycode == KEY_E:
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

	# Real 3D tidal gravity: during Tri-Solar Syzygy (gravity_vec.y > 0), walker floats skyward.
	velocity += gravity_vec * gravity_mag * delta

	var can_move := (not controls_locked) and (Input.mouse_mode == Input.MOUSE_MODE_CAPTURED)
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

	# Safety floor, ceiling, and Gobi plain perimeter clamps.
	if global_position.y < -2.0:
		global_position.y = 0.2
		if velocity.y < 0.0:
			velocity.y = 0.0
	elif global_position.y > 180.0:
		global_position.y = 180.0
		if velocity.y > 0.0:
			velocity.y = 0.0

	global_position.x = clampf(global_position.x, -max_arena_radius, max_arena_radius)
	global_position.z = clampf(global_position.z, -max_arena_radius, max_arena_radius)


func _process(delta: float) -> void:
	if _camera != null:
		var target_fov := telescope_fov if telescope_zoomed else default_fov
		_camera.fov = lerpf(_camera.fov, target_fov, clampf(delta * 10.0, 0.0, 1.0))
		var target_cam_pos := third_person_offset if third_person else Vector3.ZERO
		_camera.position = _camera.position.lerp(target_cam_pos, clampf(delta * 12.0, 0.0, 1.0))

	if _avatar_visual != null:
		_avatar_visual.visible = third_person
	if _carried_scroll_mesh != null:
		_carried_scroll_mesh.visible = carrying_roll

	_update_proximity_prompt()
	_update_inspected_star()


func _update_proximity_prompt() -> void:
	_nearest_prompt = ""
	_nearest_target = ""

	if _mozi_node != null:
		var dist_mozi := global_position.distance_to(_mozi_node.global_position)
		if dist_mozi < 14.0:
			_nearest_target = "mozi"
			if _mozi_high_speed:
				_nearest_prompt = "[E] 墨子双层铜球宇宙机器 — 切回常规齿轮进动"
			else:
				_nearest_prompt = "[E] 墨子双层铜球宇宙机器 — 启动高速齿轮进动并瞄准当前星体"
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
				_nearest_prompt = "[E] 穿过红光 EXIT 洞门 — 查看本轮文明覆灭结算"
				return

			_nearest_target = "pyramid_skylight"
			var is_open := bool(_pyramid_node.get("skylight_open"))
			if is_open:
				_nearest_prompt = "[E] 朝歌大石屋 — 闭合顶盖正方形观星天窗"
			else:
				_nearest_prompt = "[E] 朝歌大石屋 — 滑开顶盖正方形观星天窗"
			return

	if _dry_vault_node != null:
		var dist_vault := global_position.distance_to(_dry_vault_node.global_position)
		if dist_vault < 22.0:
			_nearest_target = "dry_vault"
			if carrying_roll:
				_nearest_prompt = "[E] 干仓春水湖 — 将背负脱水皮卷投入湖中浸泡复生"
			else:
				_nearest_prompt = "[E] 干仓与路边皮卷 — 卷起脱水同伴皮卷背负于背"
			return

	if _monolith_field_node != null:
		var dist_stele := global_position.distance_to(_monolith_field_node.global_position)
		if dist_stele < 16.0:
			_nearest_target = "monolith_field"
			var unexc := 0
			if _monolith_field_node.has_method("get_unexcavated_count"):
				unexc = int(_monolith_field_node.call("get_unexcavated_count"))
			if unexc > 0:
				_nearest_prompt = "[E] 远古深层碑林探槽 — 发掘失落石碑 (待掘 %d 座)" % unexc
			else:
				_nearest_prompt = "[E] 远古深层碑林探槽 — 检视已发掘铭文"
			return

	if _monuments_node != null:
		var dist_mon := global_position.distance_to(_monuments_node.global_position)
		if dist_mon < 28.0:
			_nearest_target = "monuments"
			_nearest_prompt = "[E] 第 192 号巨型金属单摆纪念碑 — 检视同步轨道 30x30 千舰星阵"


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

		"monuments":
			if _monuments_node != null:
				var ignited := bool(_monuments_node.get("exodus_ignited"))
				if not ignited and _monuments_node.has_method("ignite_exodus_array"):
					_monuments_node.call("ignite_exodus_array")
					interaction_feedback.emit("同步轨道三十乘三十正方形千舰星阵演练点火：一千颗小太阳淹没晨曦。")
				elif ignited and _monuments_node.has_method("reset_exodus_array"):
					_monuments_node.call("reset_exodus_array")
					interaction_feedback.emit("已收敛千舰星阵演练光辉，巨型青铜单摆仍在残月晨光下破空摆动。")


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
