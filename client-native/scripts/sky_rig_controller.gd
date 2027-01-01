extends Node3D
class_name SkyRigController

## Bridges the Rust Civ192NetBridge GDExtension node (with graceful pure-GDScript
## WebSocketPeer binary protobuf fallback and full offline playable sandbox) to drive:
##   - WorldEnvironment sky shader uniforms (trisolaran_sky_polarization.gdshader)
##   - Three anti-flicker damped DirectionalLight3D casters (single dominant shadow caster)
##   - Local effective tidal gravity via PhysicsServer3D.area_set_param
##     (exact ENU [east, north, up] -> Godot Y-up Vector3(east, up, -north))
##   - Three-layer atmospheric freeze snow shader uniforms
##   - Interactive 3D Qin-1 Human-Column Computer formation
##   - Downstream scene hooks (Zhaoge pyramid EXIT portal, Giant Moon, Exodus)

signal snapshot_applied(snapshot: Dictionary)
signal epoch_transitioned(old_epoch: int, new_epoch: int)
signal time_accel_changed(factor: float, active: bool)
signal exit_portal_changed(active: bool)

enum PolarizationState {
	SOLAR_CORONA = 0,
	FLYING_STAR = 1,
}

enum SnowPhase {
	NONE = 0,
	WATER_CRYSTAL = 1,
	CO2_DRY_ICE = 2,
	SOLID_OXYGEN_NITROGEN = 3,
}

const HEARTBEAT_INTERVAL_SEC: float = 15.0
const DEFAULT_GRAVITY_MS2: float = 9.8
const DEFAULT_LAN_WS_URL: String = "ws://172.16.0.128:9192/ws"

const SANDBOX_TECH_ERAS := [
	{"code": "BONFIRE_GNOMON", "sage": "伏羲氏 · 圭表观影"},
	{"code": "WARRING_STATES_BRONZE", "sage": "周文王 · 乾坤八卦"},
	{"code": "EASTERN_HAN_CELESTIAL_SPHERE", "sage": "墨子 · 铜球浑天"},
	{"code": "STEAM_RAIL_PARALLAX", "sage": "哥白尼 · 铁轨视差"},
	{"code": "RENAISSANCE_GOTHIC_SPIRE", "sage": "伽利略 · 尖塔干仓"},
	{"code": "QIN_EMPIRE_HUMAN_COMPUTER", "sage": "秦始皇 · 冯诺伊曼"},
	{"code": "MODERN_GLOBAL_NETWORK", "sage": "爱因斯坦 · 全球电波"},
	{"code": "ATOMIC_INFORMATION_PENDULUM", "sage": "第192号 · 巨摆先贤"},
	{"code": "INTERSTELLAR_EXODUS_SHIPYARD", "sage": "远征执政官 · 千舰星阵"},
]

@export var server_ws_url: String = "ws://172.16.0.128:9192/ws"
@export var player_handle: String = "Hairen"
@export var settlement_id: String = "east-basin"
@export var auto_connect: bool = false
@export var offline_preview_mode: bool = true
@export var gravity_remap_z_up: bool = false

@export_node_path("WorldEnvironment") var world_environment_path: NodePath
@export_node_path("DirectionalLight3D") var sun_light_0_path: NodePath
@export_node_path("DirectionalLight3D") var sun_light_1_path: NodePath
@export_node_path("DirectionalLight3D") var sun_light_2_path: NodePath
@export_node_path("MeshInstance3D") var terrain_mesh_path: NodePath
@export_node_path("GPUParticles3D") var snow_particles_path: NodePath
@export_node_path("Node3D") var pyramid_path: NodePath
@export_node_path("Node3D") var monuments_path: NodePath
@export_node_path("Node3D") var dry_vault_path: NodePath
@export_node_path("Node3D") var monolith_field_path: NodePath
@export_node_path("Node3D") var qin1_field_path: NodePath
@export_node_path("Node") var soundscape_path: NodePath

var _world_env: WorldEnvironment
var _sky_mat: ShaderMaterial
var _sun_lights: Array[DirectionalLight3D] = []
var _terrain_mat: ShaderMaterial
var _snow_particles: GPUParticles3D
var _snow_mat: ShaderMaterial
var _pyramid_node: Node
var _monuments_node: Node
var _dry_vault_node: Node
var _monolith_field_node: Node
var _qin1_field_node: Node
var _soundscape_node: Node

var _native_bridge: Object = null
var _ws_fallback: WebSocketPeer = null
var _ws_active_url: String = ""
var _ws_connected: bool = false
var _heartbeat_timer: float = 0.0
var _heartbeat_nonce: int = 1
var _last_epoch_id: int = 0
var _last_exit_active: bool = false
var _preview_time: float = 0.0
var _last_frame_dt: float = 0.016
var _current_time_compression: float = 1.0
var _current_snapshot: Dictionary = {}
var _last_connection_state: String = "OFFLINE_SANDBOX"
var _last_rtt_ms: float = -1.0
var _last_civ_label: String = "Civ #192"
var _last_error_text: String = ""

# Anti-flicker smoothed directional light state (3 projected suns).
var _smoothed_light_dirs: Array[Vector3] = [
	Vector3(0.0, 1.0, 0.0),
	Vector3(0.0, -1.0, 0.0),
	Vector3(0.0, -1.0, 0.0),
]
var _smoothed_light_energies: Array[float] = [0.0, 0.0, 0.0]
var _smoothed_light_colors: Array[Color] = [
	Color(1.0, 0.96, 0.90),
	Color(0.76, 0.86, 1.0),
	Color(0.76, 0.86, 1.0),
]
var _light_initialized: Array[bool] = [false, false, false]

# Pre-allocated uniform arrays to avoid per-frame allocations.
var _u_star_dirs: PackedVector3Array = PackedVector3Array([Vector3.UP, Vector3.UP, Vector3.UP])
var _u_star_diam: PackedFloat32Array = PackedFloat32Array([0.009, 0.009, 0.009])
var _u_star_mag: PackedFloat32Array = PackedFloat32Array([-26.7, 2.5, 3.1])
var _u_star_pol: PackedFloat32Array = PackedFloat32Array([0.0, 1.0, 1.0])
var _u_star_omen: PackedFloat32Array = PackedFloat32Array([0.0, 0.0, 0.0])
var _u_star_ecl: PackedInt32Array = PackedInt32Array([0, 0, 0])

# Playable Offline Sandbox civilization state ("独步演武").
var _sandbox_time_scale: float = 1.0
var _sandbox_scenario: String = "STABLE_DAWN"
var _sandbox_seq: int = 0
var _sandbox_orbital_perturbation: float = 0.0
var _sandbox_awake_population: int = 120000
var _sandbox_dehydrated_rolls: int = 30000
var _sandbox_vault_tier: int = 3
var _sandbox_tech_era_idx: int = 1
var _sandbox_discovered_monoliths: int = 2
var _sandbox_unexcavated_monoliths: int = 5
var _sandbox_exodus_ships: int = 300
var _sandbox_exodus_ignited: bool = false
var _sandbox_last_forecast: Dictionary = {}
var _sandbox_pending_acks: Array = []
var _sandbox_pending_events: Array = []


func _ready() -> void:
	_resolve_scene_refs()
	_init_network_backend()
	if offline_preview_mode and not auto_connect:
		_last_connection_state = "OFFLINE_SANDBOX"
		_apply_snapshot(_build_preview_snapshot(0.0))


func _resolve_scene_refs() -> void:
	if not world_environment_path.is_empty():
		_world_env = get_node_or_null(world_environment_path) as WorldEnvironment
		if _world_env and _world_env.environment:
			# Guard against SDFGI cascade flicker when DirectionalLights track moving suns.
			_world_env.environment.sdfgi_enabled = false
			if _world_env.environment.sky:
				_sky_mat = _world_env.environment.sky.sky_material as ShaderMaterial

	_sun_lights.clear()
	for p in [sun_light_0_path, sun_light_1_path, sun_light_2_path]:
		if not p.is_empty():
			var light := get_node_or_null(p) as DirectionalLight3D
			if light != null:
				_sun_lights.append(light)

	if not terrain_mesh_path.is_empty():
		var terrain := get_node_or_null(terrain_mesh_path) as MeshInstance3D
		if terrain != null:
			_terrain_mat = terrain.material_override as ShaderMaterial
			if _terrain_mat == null and terrain.mesh != null and terrain.mesh.get_surface_count() > 0:
				_terrain_mat = terrain.get_active_material(0) as ShaderMaterial

	if not snow_particles_path.is_empty():
		_snow_particles = get_node_or_null(snow_particles_path) as GPUParticles3D
		if _snow_particles != null:
			_snow_mat = _snow_particles.material_override as ShaderMaterial

	if not pyramid_path.is_empty():
		_pyramid_node = get_node_or_null(pyramid_path)
	if not monuments_path.is_empty():
		_monuments_node = get_node_or_null(monuments_path)
	if not dry_vault_path.is_empty():
		_dry_vault_node = get_node_or_null(dry_vault_path)
	if not monolith_field_path.is_empty():
		_monolith_field_node = get_node_or_null(monolith_field_path)
	if not qin1_field_path.is_empty():
		_qin1_field_node = get_node_or_null(qin1_field_path)
	if _qin1_field_node == null:
		_qin1_field_node = get_node_or_null("Qin1FormationField")
	if not soundscape_path.is_empty():
		_soundscape_node = get_node_or_null(soundscape_path)


func _init_network_backend() -> void:
	if ClassDB.class_exists("Civ192NetBridge"):
		_native_bridge = ClassDB.instantiate("Civ192NetBridge")
		if _native_bridge is Node:
			add_child(_native_bridge as Node)
		if auto_connect:
			connect_to_universe(server_ws_url)
		return

	if auto_connect:
		connect_websocket_fallback(server_ws_url)


## Normalizes raw user server input (bare IP/host, http(s)://, or ws(s)://) into a valid /ws URL.
static func normalize_ws_url(raw_input: String) -> String:
	var s := raw_input.strip_edges()
	if s.is_empty():
		return DEFAULT_LAN_WS_URL

	var lower := s.to_lower()
	var scheme := "ws"
	var rest := s
	var had_scheme := false
	var was_http := false

	if lower.begins_with("http://"):
		scheme = "ws"
		rest = s.substr(7)
		had_scheme = true
		was_http = true
	elif lower.begins_with("https://"):
		scheme = "wss"
		rest = s.substr(8)
		had_scheme = true
		was_http = true
	elif lower.begins_with("ws://"):
		scheme = "ws"
		rest = s.substr(5)
		had_scheme = true
	elif lower.begins_with("wss://"):
		scheme = "wss"
		rest = s.substr(6)
		had_scheme = true

	var cut := rest.length()
	for sep in ["/", "?", "#"]:
		var idx := rest.find(sep)
		if idx != -1 and idx < cut:
			cut = idx

	var authority := rest.substr(0, cut).strip_edges()
	var suffix := rest.substr(cut)
	if authority.is_empty():
		return DEFAULT_LAN_WS_URL

	if not had_scheme:
		var has_port := false
		if authority.begins_with("["):
			var close_bracket := authority.find("]")
			has_port = close_bracket != -1 and authority.find(":", close_bracket + 1) != -1
		else:
			has_port = authority.find(":") != -1
		if not has_port:
			authority += ":9192"

	var query_part := ""
	var path_part := suffix
	var q_idx := suffix.find("?")
	if q_idx != -1:
		path_part = suffix.substr(0, q_idx)
		query_part = suffix.substr(q_idx)
	else:
		var h_idx := suffix.find("#")
		if h_idx != -1:
			path_part = suffix.substr(0, h_idx)

	if was_http or path_part.is_empty() or path_part == "/":
		path_part = "/ws"

	return "%s://%s%s%s" % [scheme, authority, path_part, query_part]


## Connects (or reconnects) with explicit server URL, player handle, and continental settlement.
func connect_with_identity(raw_url: String, handle: String, target_settlement: String) -> bool:
	server_ws_url = normalize_ws_url(raw_url)
	var clean_handle := handle.strip_edges()
	if not clean_handle.is_empty():
		player_handle = clean_handle
	var clean_settlement := target_settlement.strip_edges()
	if not clean_settlement.is_empty():
		settlement_id = clean_settlement
	offline_preview_mode = false
	_last_connection_state = "CONNECTING"
	_last_error_text = ""
	return connect_to_universe(server_ws_url)


## Disconnects live transport and enters local offline sky/physics sandbox mode.
func enter_offline_sandbox() -> void:
	if _native_bridge != null and _native_bridge.has_method("disconnect_universe"):
		_native_bridge.call("disconnect_universe")
	if _ws_fallback != null:
		_ws_fallback.close()
		_ws_fallback = null
	_ws_connected = false
	_ws_active_url = ""
	offline_preview_mode = true
	_last_connection_state = "OFFLINE_SANDBOX"
	_last_rtt_ms = -1.0
	_last_error_text = ""
	_apply_snapshot(_build_preview_snapshot(_preview_time))


func is_live_connected() -> bool:
	if offline_preview_mode:
		return false
	if _native_bridge != null and _native_bridge.has_method("is_connected_to_universe"):
		return bool(_native_bridge.call("is_connected_to_universe"))
	return _ws_connected


func get_connection_state() -> String:
	if offline_preview_mode:
		return "OFFLINE_SANDBOX"
	if _native_bridge != null:
		return _last_connection_state
	if _ws_fallback != null:
		match _ws_fallback.get_ready_state():
			WebSocketPeer.STATE_CONNECTING:
				return "CONNECTING"
			WebSocketPeer.STATE_OPEN:
				return "CONNECTED"
			WebSocketPeer.STATE_CLOSING:
				return "CLOSING"
			_:
				return "DISCONNECTED"
	return _last_connection_state


func get_rtt_ms() -> float:
	if offline_preview_mode:
		return -1.0
	if _native_bridge != null and _native_bridge.has_method("latest_rtt_ms"):
		_last_rtt_ms = float(_native_bridge.call("latest_rtt_ms"))
		return _last_rtt_ms
	return _last_rtt_ms


func get_civ_label() -> String:
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("current_civ_label"):
		var raw_label := str(_native_bridge.call("current_civ_label")).strip_edges()
		if not raw_label.is_empty():
			_last_civ_label = raw_label
			return _last_civ_label
	if _current_snapshot.has("civ_label"):
		var snap_label := str(_current_snapshot["civ_label"]).strip_edges()
		if not snap_label.is_empty():
			return snap_label
	if _current_snapshot.has("civ_number"):
		return "Civ #%03d" % int(_current_snapshot["civ_number"])
	return _last_civ_label


func get_current_snapshot() -> Dictionary:
	return _current_snapshot


func get_last_error() -> String:
	if _native_bridge != null and _native_bridge.has_method("last_error"):
		return str(_native_bridge.call("last_error"))
	return _last_error_text


# ---------------------------------------------------------------------------
# Interactive Qin-1 Human-Column Computer Controls
# ---------------------------------------------------------------------------
func send_qin1_circuit(gate_mode: String, a: int, b: int, cin: int = 0) -> int:
	var norm_mode := _normalize_qin1_mode(gate_mode)
	var bit_a := a & 1
	var bit_b := b & 1
	var bit_cin := cin & 1

	var form_state: Dictionary = {}
	if _qin1_field_node != null and _qin1_field_node.has_method("set_formation_circuit"):
		var raw_state: Variant = _qin1_field_node.call("set_formation_circuit", norm_mode, bit_a, bit_b, bit_cin)
		if raw_state is Dictionary:
			form_state = raw_state as Dictionary

	if not offline_preview_mode and _native_bridge != null:
		if _native_bridge.has_method("cmd_commit_qin1_circuit"):
			return int(_native_bridge.call("cmd_commit_qin1_circuit", settlement_id, norm_mode, bit_a, bit_b, bit_cin))
		if _native_bridge.has_method("cmd_commit_qin1_adder_test"):
			return int(_native_bridge.call("cmd_commit_qin1_adder_test", settlement_id, bit_a, bit_b))
		return -1

	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		_advance_sandbox_era(5) # QIN_EMPIRE_HUMAN_COMPUTER
		var out_sum := int(form_state.get("out_sum", (bit_a + bit_b + bit_cin) & 1))
		var out_carry := int(form_state.get("out_carry", ((bit_a + bit_b + bit_cin) >> 1) & 1))
		var has_fault := bool(form_state.get("has_fault", false))
		var gate_count := int(form_state.get("gate_count", _canonical_gate_count(norm_mode)))
		var soldiers := _canonical_gate_soldiers(norm_mode)
		var out_bits := PackedByteArray([out_sum, out_carry]) if (norm_mode == "HALF_ADDER" or norm_mode == "FULL_ADDER") else PackedByteArray([out_sum])
		var out_val := ((out_carry << 1) | out_sum) if out_bits.size() > 1 else out_sum
		var msg := "秦一号 %s 门阵推演完毕（A=%d, B=%d, Cin=%d -> 输出=%d）" % [norm_mode, bit_a, bit_b, bit_cin, out_val]
		if has_fault:
			msg += "，警告：检测到执旗兵误报偏差，请遣轻骑纠谬"
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": true,
			"code": "CIRCUIT_EVALUATED",
			"message": msg,
			"circuit_eval": {
				"formation_id": "sandbox-qin1-%s-%d" % [norm_mode.to_lower(), seq],
				"gate_count": gate_count,
				"total_soldiers": soldiers,
				"output_unsigned_value": out_val,
				"soldier_faults_corrected": int(form_state.get("faults_corrected", 0)),
				"output_bits": out_bits,
			},
		})
		return seq

	return -1


func inject_qin1_soldier_fault() -> int:
	if _qin1_field_node != null and _qin1_field_node.has_method("inject_random_fault"):
		var idx := int(_qin1_field_node.call("inject_random_fault"))
		if offline_preview_mode:
			_sandbox_pending_events.append({
				"epoch_id": 192,
				"civ_number": 192,
				"civ_label": "Civ #192",
				"event_code": "QIN1_SOLDIER_FAULT",
				"headline": "秦一号军阵执旗兵误报",
				"detail": "第 %d 号甲士黑白旗信号错乱，总输出已受污染，请即刻遣轻骑纠谬。" % idx,
				"sim_time_years": float(_current_snapshot.get("sim_time_years", 2048.0)),
			})
		return idx
	return -1


func correct_qin1_soldier_fault() -> bool:
	if _qin1_field_node != null and _qin1_field_node.has_method("correct_active_fault"):
		var ok := bool(_qin1_field_node.call("correct_active_fault"))
		if ok and offline_preview_mode:
			var seq := _next_sandbox_seq()
			var st := get_qin1_state()
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": true,
				"code": "QIN1_FAULT_CORRECTED",
				"message": "预备队轻骑已替换错旗甲士，阵势真值复归（累计纠谬 %d 次）。" % int(st.get("faults_corrected", 0)),
			})
		return ok
	return false


func get_qin1_state() -> Dictionary:
	if _qin1_field_node != null and _qin1_field_node.has_method("get_formation_state"):
		var raw: Variant = _qin1_field_node.call("get_formation_state")
		if raw is Dictionary:
			return raw as Dictionary
	return {
		"gate_mode": "FULL_ADDER",
		"a": 1,
		"b": 1,
		"cin": 0,
		"out_sum": 0,
		"out_carry": 1,
		"gate_count": 5,
		"total_soldiers": 3072,
		"has_fault": false,
		"fault_index": 412,
		"faults_corrected": 0,
	}


# ---------------------------------------------------------------------------
# Offline Sandbox Time Scale & Canonical Catastrophe Scenarios
# ---------------------------------------------------------------------------
func set_sandbox_time_scale(scale: float) -> void:
	_sandbox_time_scale = clampf(scale, 0.0, 120.0)
	if offline_preview_mode:
		_apply_snapshot(_build_preview_snapshot(_preview_time))


func get_sandbox_time_scale() -> float:
	return _sandbox_time_scale


func trigger_sandbox_scenario(scenario_id: String) -> String:
	var norm := scenario_id.strip_edges().to_upper()
	var title := ""
	var detail := ""

	match norm:
		"STABLE_DAWN":
			_sandbox_scenario = "STABLE_DAWN"
			title = "恒纪元·朝歌朗日"
			detail = "一轮真阳高悬朝歌上空，两颗远遁飞星缀于天际，坤舆重力稳固。"
		"FLYING_STAR_OMEN":
			_sandbox_scenario = "FLYING_STAR_OMEN"
			title = "飞星不动·大凶前兆"
			detail = "一颗飞星横移归零且直逼本星，地表急剧升温，须即刻筹备脱水。"
		"GIANT_SUN_INFERNO":
			_sandbox_scenario = "GIANT_SUN_INFERNO"
			title = "巨日凌空·烈焰乱纪"
			detail = "巨日迫近占据苍穹，地表飙升至 640 K，唯有深筑干仓可存续火种。"
		"ETERNAL_NIGHT_SNOW":
			_sandbox_scenario = "ETERNAL_NIGHT_SNOW"
			title = "四十八年长夜·三层氧氮雪"
			detail = "三星尽化飞星远遁，大气析出氧氮云母雪，寒极 62 K 真空星海如银焰。"
		"TRI_SOLAR_SYZYGY":
			_sandbox_scenario = "TRI_SOLAR_SYZYGY"
			title = "三日连珠·天潮失重"
			detail = "三星与行星共线拉起巨潮，局部重力倒悬向上（+1.35 m/s²），万物轻举浮空。"
		"GREAT_RIP_MOON":
			_sandbox_scenario = "GREAT_RIP_MOON"
			title = "大撕裂·残月占天"
			detail = "洛希极限撕裂地表岩壳，残裂巨月高悬苍穹四分之一天幕。"
		"EXODUS_FINALE":
			_sandbox_scenario = "EXODUS_FINALE"
			_sandbox_exodus_ships = 1000
			_sandbox_exodus_ignited = true
			_advance_sandbox_era(8)
			title = "第192号拐点·千舰破晓"
			detail = "同步轨道三十乘三十正方形千舰星阵轰然点火，一千颗小太阳淹没晨曦。"
			if _monuments_node != null and _monuments_node.has_method("ignite_exodus_array"):
				_monuments_node.call("ignite_exodus_array")
			if _soundscape_node != null and _soundscape_node.has_method("trigger_exodus_ignition_chord"):
				_soundscape_node.call("trigger_exodus_ignition_chord")
		_:
			_sandbox_scenario = "STABLE_DAWN"
			title = "恒纪元·朝歌朗日"
			detail = "已复归恒纪元朝歌朗日基准天象。"

	if offline_preview_mode:
		_sandbox_pending_events.append({
			"epoch_id": 192,
			"civ_number": 192,
			"civ_label": "Civ #192",
			"event_code": "SANDBOX_SCENARIO_%s" % _sandbox_scenario,
			"headline": "演武天象切换：%s" % title,
			"detail": detail,
			"sim_time_years": 2048.0 + _preview_time * 0.01,
		})
		_apply_snapshot(_build_preview_snapshot(_preview_time))

	return title


# ---------------------------------------------------------------------------
# Sovereign Governance Decrees (Online Bridge + Full Offline Sandbox)
# ---------------------------------------------------------------------------
func send_dehydrate(ratio: float = 0.85) -> int:
	var clamped_ratio := clampf(ratio, 0.0, 1.0)
	if _dry_vault_node != null and _dry_vault_node.has_method("trigger_dehydrate"):
		_dry_vault_node.call("trigger_dehydrate", clamped_ratio)
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_dehydrate"):
		return int(_native_bridge.call("cmd_dehydrate", settlement_id, clamped_ratio))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		var vault_cap := _sandbox_vault_capacity()
		var available_space := maxi(vault_cap - _sandbox_dehydrated_rolls, 0)
		var desired := int(round(float(_sandbox_awake_population) * clamped_ratio))
		var moved := mini(desired, available_space)
		_sandbox_awake_population = maxi(_sandbox_awake_population - moved, 0)
		_sandbox_dehydrated_rolls += moved
		var accepted := moved > 0
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": accepted,
			"code": "DEHYDRATE_OK" if accepted else "VAULT_FULL",
			"message": ("已卷折入仓 %d 具脱水皮卷（苏醒余 %d，干仓 %d/%d）。" % [moved, _sandbox_awake_population, _sandbox_dehydrated_rolls, vault_cap]) if accepted else "地下干仓已满或无苏醒人口可脱水，请先深筑干仓。",
		})
		return seq
	return -1


func send_rehydrate() -> int:
	if _dry_vault_node != null and _dry_vault_node.has_method("trigger_rehydrate"):
		_dry_vault_node.call("trigger_rehydrate")
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_rehydrate"):
		return int(_native_bridge.call("cmd_rehydrate", settlement_id))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		var cur_temp := float(_current_snapshot.get("surface_temp_kelvin", 289.0))
		if cur_temp <= 273.15:
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": false,
				"code": "LAKE_FROZEN",
				"message": "春水湖冰封（%.1f K <= 273.15 K），皮卷无法舒展复生。" % cur_temp,
			})
			return seq
		var revived := _sandbox_dehydrated_rolls
		_sandbox_awake_population += revived
		_sandbox_dehydrated_rolls = 0
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": revived > 0,
			"code": "REHYDRATE_OK" if revived > 0 else "NO_ROLLS",
			"message": ("已自干仓浸泡复生 %d 人（当前苏醒人口 %d）。" % [revived, _sandbox_awake_population]) if revived > 0 else "干仓内已无待复生脱水皮卷。",
		})
		return seq
	return -1


func send_engrave_monolith(
	stratum_tier: int,
	title: String,
	payload: String,
	lat: float = 34.2,
	lon: float = 108.9
) -> int:
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_engrave_monolith"):
		return int(_native_bridge.call("cmd_engrave_monolith", settlement_id, stratum_tier, title, payload, lat, lon))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		_sandbox_discovered_monoliths += 1
		if stratum_tier >= 3:
			_advance_sandbox_era(mini(stratum_tier, SANDBOX_TECH_ERAS.size() - 1))
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": true,
			"code": "MONOLITH_ENGRAVED",
			"message": "已将 %d 阶抗毁石碑「%s」深埋地壳（累计在册 %d 通）。" % [stratum_tier, title, _sandbox_discovered_monoliths],
		})
		return seq
	return -1


func send_qin1_adder_test(a: int = 1, b: int = 1) -> int:
	if _qin1_field_node != null and _qin1_field_node.has_method("set_formation_circuit"):
		_qin1_field_node.call("set_formation_circuit", "FULL_ADDER", a & 1, b & 1, 0)
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_commit_qin1_adder_test"):
		return int(_native_bridge.call("cmd_commit_qin1_adder_test", settlement_id, a, b))
	if offline_preview_mode:
		return send_qin1_circuit("FULL_ADDER", a, b, 0)
	return -1


func send_micro_perturbation(kind_code: String = "IRRIGATION_ALBEDO_SHIFT", tier: int = 2) -> int:
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_micro_perturbation"):
		return int(_native_bridge.call("cmd_micro_perturbation", settlement_id, kind_code, tier))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		_sandbox_orbital_perturbation += 0.08 * float(maxi(tier, 1))
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": true,
			"code": "PERTURBATION_APPLIED",
			"message": "已向离线演武轨道注入 %s（强度 %d 阶）蝴蝶微扰。" % [kind_code, tier],
		})
		return seq
	return -1


func send_excavate_monolith(monolith_id: int = 0) -> int:
	var target_id := monolith_id
	if target_id <= 0 and _monolith_field_node != null and _monolith_field_node.has_method("get_next_monolith_id"):
		target_id = int(_monolith_field_node.call("get_next_monolith_id"))
	if target_id <= 0:
		target_id = int(_current_snapshot.get("discovered_monolith_count", 0)) + 1
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_excavate_monolith"):
		return int(_native_bridge.call("cmd_excavate_monolith", settlement_id, target_id))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		if _sandbox_unexcavated_monoliths > 0:
			_sandbox_unexcavated_monoliths -= 1
			_sandbox_discovered_monoliths += 1
			_advance_sandbox_era(_sandbox_tech_era_idx + 1)
			var era_info: Dictionary = SANDBOX_TECH_ERAS[_sandbox_tech_era_idx]
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": true,
				"code": "MONOLITH_EXCAVATED",
				"message": "破译深层残碑 #%d，文明跃迁至「%s」（尚余 %d 通待掘）。" % [target_id, str(era_info["sage"]), _sandbox_unexcavated_monoliths],
			})
		else:
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": false,
				"code": "NO_UNEXCAVATED_MONOLITH",
				"message": "当前地层所有先贤残碑均已出土破译。",
			})
		return seq
	return -1


func send_upgrade_vault() -> int:
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_upgrade_vault"):
		return int(_native_bridge.call("cmd_upgrade_vault", settlement_id))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		if _sandbox_vault_tier < 9:
			_sandbox_vault_tier += 1
			if _sandbox_vault_tier >= 4:
				_advance_sandbox_era(mini(_sandbox_vault_tier - 1, SANDBOX_TECH_ERAS.size() - 1))
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": true,
				"code": "VAULT_UPGRADED",
				"message": "地下干仓深筑至 %d 阶，容积扩展至 %d 具皮卷。" % [_sandbox_vault_tier, _sandbox_vault_capacity()],
			})
		else:
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": false,
				"code": "VAULT_MAX_TIER",
				"message": "地下深岩干仓已达玖阶极深极限。",
			})
		return seq
	return -1


func send_ephemeris_forecast(precision_bits: int = 16) -> int:
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_run_ephemeris_forecast"):
		return int(_native_bridge.call("cmd_run_ephemeris_forecast", settlement_id, precision_bits))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		var bits := clampi(precision_bits, 8, 64)
		var base_temp := float(_current_snapshot.get("surface_temp_kelvin", 289.0))
		var cur_era := str(_current_snapshot.get("era", "STABLE_ERA"))
		var curve := PackedFloat32Array()
		var drift_scale := 26.0 if bits <= 8 else (16.0 if bits <= 16 else (9.0 if bits <= 32 else 4.5))
		var chaotic_bias := 1.8 if cur_era == "CHAOTIC_ERA" else 0.65
		for k in range(24):
			var frac := float(k) / 23.0
			var lyapunov := exp(frac * 1.45) - 1.0
			var osc := sin(frac * TAU * 1.5 + _preview_time * 0.25 + float(bits) * 0.1)
			var sample_k := clampf(base_temp + osc * drift_scale * (0.4 + lyapunov * chaotic_bias), 45.0, 980.0)
			curve.append(sample_k)

		var blind_spot := (_sandbox_scenario == "FLYING_STAR_OMEN") or (_sandbox_scenario == "TRI_SOLAR_SYZYGY") or (bits <= 16)
		var divergence := clampf((0.42 if bits >= 64 else (0.76 if bits >= 32 else 1.18)) * chaotic_bias, 0.15, 2.4)
		var predicted_era := "CHAOTIC_ERA" if (cur_era == "CHAOTIC_ERA" or divergence >= 1.0) else "STABLE_ERA"
		_sandbox_last_forecast = {
			"precision_bits": bits,
			"horizon_days": 30.0,
			"predicted_era": predicted_era,
			"predicted_temp_kelvin_curve": curve,
			"eclipse_blind_spot_risk": blind_spot,
			"chaos_divergence_index": divergence,
			"generated_sim_time_years": float(_current_snapshot.get("sim_time_years", 2048.0)),
		}
		if bits >= 32:
			_advance_sandbox_era(7) # ATOMIC_INFORMATION_PENDULUM
		else:
			_advance_sandbox_era(3) # STEAM_RAIL_PARALLAX
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": true,
			"code": "EPHEMERIS_COMPILED",
			"message": "已完成 %d 位精度 24 点三体万年历推演。" % bits,
			"calendar_forecast": _sandbox_last_forecast,
		})
		return seq
	return -1


func send_build_exodus_ships(ship_batch: int = 100) -> int:
	if not offline_preview_mode and _native_bridge != null and _native_bridge.has_method("cmd_build_exodus_ships"):
		return int(_native_bridge.call("cmd_build_exodus_ships", settlement_id, ship_batch))
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		var batch := maxi(ship_batch, 1)
		_sandbox_exodus_ships = mini(_sandbox_exodus_ships + batch, 1000)
		if _sandbox_exodus_ships >= 500:
			_advance_sandbox_era(8) # INTERSTELLAR_EXODUS_SHIPYARD
		if _monuments_node != null and _monuments_node.has_method("set_fleet_progress"):
			_monuments_node.call("set_fleet_progress", _sandbox_exodus_ships, _sandbox_exodus_ignited)
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": true,
			"code": "EXODUS_SHIPS_BUILT",
			"message": "同步轨道船坞增造 %d 艘星舰，当前列阵 %d / 1000 舰。" % [batch, _sandbox_exodus_ships],
		})
		return seq
	return -1


func send_ignite_exodus_fleet() -> int:
	if offline_preview_mode:
		var seq := _next_sandbox_seq()
		if _sandbox_exodus_ships < 1000:
			_sandbox_pending_acks.append({
				"client_seq": seq,
				"accepted": false,
				"code": "EXODUS_FLEET_INCOMPLETE",
				"message": "星阵尚余 %d 艘星舰未合拢，须满 1000 舰方可点火远征。" % (1000 - _sandbox_exodus_ships),
			})
			return seq
		_sandbox_exodus_ignited = true
		_advance_sandbox_era(8)
		if _monuments_node != null and _monuments_node.has_method("ignite_exodus_array"):
			_monuments_node.call("ignite_exodus_array")
		if _soundscape_node != null and _soundscape_node.has_method("trigger_exodus_ignition_chord"):
			_soundscape_node.call("trigger_exodus_ignition_chord")
		_sandbox_pending_acks.append({
			"client_seq": seq,
			"accepted": true,
			"code": "EXODUS_FLEET_IGNITED",
			"message": "同步轨道 30x30 千舰星阵全数点火，三体远征启航。",
		})
		_sandbox_pending_events.append({
			"epoch_id": 192,
			"civ_number": 192,
			"civ_label": "Civ #192",
			"event_code": "EXODUS_IGNITION",
			"headline": "三体、远征：千舰星阵破晓点火",
			"detail": "一千艘星舰在同步轨道组成正方形星阵，千日既燃，直指单星新家园。",
			"sim_time_years": float(_current_snapshot.get("sim_time_years", 2048.0)),
		})
		return seq

	if _monuments_node != null and _monuments_node.has_method("ignite_exodus_array"):
		_monuments_node.call("ignite_exodus_array")
	if _soundscape_node != null and _soundscape_node.has_method("trigger_exodus_ignition_chord"):
		_soundscape_node.call("trigger_exodus_ignition_chord")
	if _native_bridge != null and _native_bridge.has_method("cmd_ignite_exodus_fleet"):
		return int(_native_bridge.call("cmd_ignite_exodus_fleet", settlement_id))
	return -1


func toggle_sound_muted() -> bool:
	if _soundscape_node != null and _soundscape_node.has_method("toggle_muted"):
		return bool(_soundscape_node.call("toggle_muted"))
	return false


func is_sound_muted() -> bool:
	if _soundscape_node != null and _soundscape_node.has_method("is_muted"):
		return bool(_soundscape_node.call("is_muted"))
	return false


func poll_bridge_notifications() -> Dictionary:
	var command_acks: Array = []
	var epoch_events: Array = []
	var wakeup_chronicle: String = ""
	var pioneer_greeting: String = ""
	var settlements: Array = []
	var err_text: String = _last_error_text

	if offline_preview_mode:
		if not _sandbox_pending_acks.is_empty():
			command_acks = _sandbox_pending_acks.duplicate()
			_sandbox_pending_acks.clear()
		if not _sandbox_pending_events.is_empty():
			epoch_events = _sandbox_pending_events.duplicate()
			_sandbox_pending_events.clear()
		settlements = _build_sandbox_settlements()
	elif _native_bridge != null:
		if _native_bridge.has_method("drain_command_acks"):
			var raw_acks: Variant = _native_bridge.call("drain_command_acks")
			if raw_acks is Array:
				command_acks = raw_acks as Array
		if _native_bridge.has_method("drain_epoch_events"):
			var raw_events: Variant = _native_bridge.call("drain_epoch_events")
			if raw_events is Array:
				epoch_events = raw_events as Array
		if _native_bridge.has_method("take_wakeup_chronicle"):
			wakeup_chronicle = str(_native_bridge.call("take_wakeup_chronicle"))
		if _native_bridge.has_method("take_pioneer_greeting"):
			pioneer_greeting = str(_native_bridge.call("take_pioneer_greeting"))
		if _native_bridge.has_method("get_settlements"):
			var raw_settlements: Variant = _native_bridge.call("get_settlements")
			if raw_settlements is Array:
				settlements = raw_settlements as Array
		if _native_bridge.has_method("last_error"):
			err_text = str(_native_bridge.call("last_error"))

	return {
		"command_acks": command_acks,
		"epoch_events": epoch_events,
		"wakeup_chronicle": wakeup_chronicle,
		"pioneer_greeting": pioneer_greeting,
		"settlements": settlements,
		"last_error": err_text,
	}


## Public helper to connect (or reconnect) using Civ192NetBridge or pure-GDScript WebSocketPeer fallback.
func connect_to_universe(ws_url: String = "") -> bool:
	if not ws_url.is_empty():
		server_ws_url = normalize_ws_url(ws_url)
	else:
		server_ws_url = normalize_ws_url(server_ws_url)
	offline_preview_mode = false

	if _native_bridge != null:
		if _ws_fallback != null:
			_ws_fallback.close()
			_ws_fallback = null
			_ws_connected = false
		var connected := false
		if _native_bridge.has_method("connect_universe"):
			connected = bool(_native_bridge.call("connect_universe", server_ws_url, player_handle, settlement_id))
		elif _native_bridge.has_method("connect_to_server"):
			_native_bridge.call("connect_to_server", server_ws_url)
			connected = true
		_last_connection_state = "CONNECTING" if connected else "ERROR"
		if connected:
			ClientUpdater.remember_server_url(server_ws_url)
		return connected

	if _ws_fallback != null:
		_ws_fallback.close()
		_ws_connected = false
	var err := connect_websocket_fallback(server_ws_url)
	if err == OK:
		_last_connection_state = "CONNECTING"
		ClientUpdater.remember_server_url(server_ws_url)
		return true
	_last_connection_state = "ERROR"
	return false


func connect_websocket_fallback(url: String) -> Error:
	_ws_active_url = url.strip_edges()
	_ws_fallback = WebSocketPeer.new()
	var err := _ws_fallback.connect_to_url(_ws_active_url)
	if err != OK:
		push_warning("Civ192 SkyRigController: WebSocket fallback connect failed (%d)" % err)
		_ws_fallback = null
		_ws_active_url = ""
	return err


func _process(delta: float) -> void:
	_last_frame_dt = clampf(delta, 0.001, 0.1)

	if offline_preview_mode:
		_preview_time += delta * maxf(_sandbox_time_scale, 0.0)
		_apply_snapshot(_build_preview_snapshot(_preview_time))
	elif _native_bridge != null:
		_poll_native_bridge(delta)
	elif _ws_fallback != null:
		_poll_websocket_fallback(delta)

	# Drive steady non-flickering warm horizon sheen when hourglass time acceleration engages.
	if _sky_mat != null:
		var accel_active := _current_time_compression > 1.5
		var sheen_weight := 1.0 if accel_active else 0.0
		_sky_mat.set_shader_parameter("time_accel_strobe", sheen_weight)


func _poll_native_bridge(delta: float) -> void:
	if _native_bridge.has_method("poll_interpolated_sky"):
		var raw_interp: Variant = _native_bridge.call("poll_interpolated_sky", delta)
		if raw_interp is Dictionary:
			var dict := raw_interp as Dictionary
			if dict.has("connection_state"):
				_last_connection_state = str(dict["connection_state"])
			if dict.has("rtt_ms"):
				_last_rtt_ms = float(dict["rtt_ms"])
			if dict.has("civ_label"):
				var cl := str(dict["civ_label"]).strip_edges()
				if not cl.is_empty():
					_last_civ_label = cl
			if not dict.is_empty() and bool(dict.get("has_data", true)):
				_apply_snapshot(dict)
		return

	if _native_bridge.has_method("poll"):
		_native_bridge.call("poll")
	if _native_bridge.has_method("poll_snapshot"):
		var raw: Variant = _native_bridge.call("poll_snapshot")
		if raw is Dictionary:
			var raw_dict := raw as Dictionary
			if not raw_dict.is_empty() and bool(raw_dict.get("has_data", true)):
				_apply_snapshot(raw_dict)
	elif _native_bridge.has_method("get_latest_snapshot"):
		var latest: Variant = _native_bridge.call("get_latest_snapshot")
		if latest is Dictionary:
			var latest_dict := latest as Dictionary
			if not latest_dict.is_empty() and bool(latest_dict.get("has_data", true)):
				_apply_snapshot(latest_dict)


func _poll_websocket_fallback(delta: float) -> void:
	_ws_fallback.poll()
	var state := _ws_fallback.get_ready_state()

	if state == WebSocketPeer.STATE_OPEN:
		if not _ws_connected:
			_ws_connected = true
			_heartbeat_timer = 0.0
			if not _ws_active_url.is_empty():
				ClientUpdater.remember_server_url(_ws_active_url)
			_send_client_hello_fallback()

		_heartbeat_timer += delta
		if _heartbeat_timer >= HEARTBEAT_INTERVAL_SEC:
			_heartbeat_timer = 0.0
			_send_heartbeat_fallback()

		while _ws_fallback.get_available_packet_count() > 0:
			var pkt := _ws_fallback.get_packet()
			if pkt.is_empty():
				continue
			if _ws_fallback.was_string_packet():
				var parsed: Variant = JSON.parse_string(pkt.get_string_from_utf8())
				if parsed is Dictionary:
					_apply_snapshot(parsed as Dictionary)
			else:
				var decoded := decode_sky_snapshot_proto(pkt)
				if not decoded.is_empty():
					_apply_snapshot(decoded)
	elif state == WebSocketPeer.STATE_CLOSED:
		if _ws_connected:
			_ws_connected = false
			push_warning("Civ192 SkyRigController: WebSocket closed (%d)" % _ws_fallback.get_close_code())


func _send_client_hello_fallback() -> void:
	var buf := PackedByteArray()
	_pb_write_varint_field(buf, 1, 1) # protocol_version = 1
	_pb_write_varint_field(buf, 2, 0) # CLIENT_ROLE_SETTLEMENT_OPERATOR
	_pb_write_string_field(buf, 3, player_handle)
	_pb_write_string_field(buf, 4, settlement_id)
	_pb_write_varint_field(buf, 5, _last_epoch_id)
	_ws_fallback.put_packet(buf)


func _send_heartbeat_fallback() -> void:
	var buf := PackedByteArray()
	var now_ms := Time.get_ticks_msec()
	_pb_write_varint_field(buf, 1, now_ms)
	_pb_write_varint_field(buf, 2, _heartbeat_nonce)
	_heartbeat_nonce += 1
	_ws_fallback.put_packet(buf)


## Public entry point for applying a SkyObservationSnapshot dictionary.
func apply_observation_snapshot(snapshot: Dictionary) -> void:
	_apply_snapshot(snapshot)


func _apply_snapshot(snapshot: Dictionary) -> void:
	_current_snapshot = snapshot

	var epoch_id: int = int(snapshot.get("epoch_id", _last_epoch_id))
	if epoch_id != _last_epoch_id:
		var old_epoch := _last_epoch_id
		_last_epoch_id = epoch_id
		epoch_transitioned.emit(old_epoch, epoch_id)

	var surface_temp_k: float = float(snapshot.get("surface_temp_kelvin", 288.0))
	var flux_wm2: float = float(snapshot.get("surface_radiative_flux_wm2", 1361.0))
	var snow_phase: int = _parse_snow_phase(snapshot.get("snow_phase", SnowPhase.NONE))
	var giant_moon_present: bool = bool(snapshot.get("giant_moon_present", false))
	var giant_moon_az: float = float(snapshot.get("giant_moon_azimuth_rad", 0.0))
	var giant_moon_el: float = float(snapshot.get("giant_moon_elevation_rad", 0.25))
	var time_factor: float = maxf(float(snapshot.get("time_compression_factor", 1.0)), 1.0)
	var exit_active: bool = bool(snapshot.get("exit_portal_active", false))
	var exodus_ships: int = int(snapshot.get("exodus_ships_completed", 0))
	var exodus_ignited: bool = bool(snapshot.get("exodus_fleet_ignited", false))
	var discovered_monoliths: int = int(snapshot.get("discovered_monolith_count", 0))
	var unexcavated_monoliths: int = int(snapshot.get("unexcavated_monolith_count", 0))

	if absf(time_factor - _current_time_compression) > 0.01:
		_current_time_compression = time_factor
		time_accel_changed.emit(time_factor, time_factor > 1.5)

	if exit_active != _last_exit_active:
		_last_exit_active = exit_active
		exit_portal_changed.emit(exit_active)

	var stars: Array = snapshot.get("stars", [])
	var star_pols: Array[int] = [PolarizationState.FLYING_STAR, PolarizationState.FLYING_STAR, PolarizationState.FLYING_STAR]
	var star_mags: Array[float] = [4.0, 4.0, 4.0]
	var star_ecls: Array[bool] = [true, true, true]

	for i in range(3):
		if i < stars.size() and stars[i] is Dictionary:
			var s: Dictionary = stars[i]
			var az: float = float(s.get("azimuth_rad", 0.0))
			var el: float = float(s.get("elevation_rad", -0.5))
			var s_dir := _az_el_to_dir(az, el)
			var ang_diam: float = float(s.get("angular_diameter_rad", 0.009))
			var app_mag: float = float(s.get("apparent_magnitude", 4.0))
			var pol: int = _parse_polarization_state(s.get("polarization_state", PolarizationState.FLYING_STAR))
			var eclipsed: bool = bool(s.get("eclipsed", false))
			var omen: bool = bool(s.get("stationary_omen", false))

			_u_star_dirs[i] = s_dir
			_u_star_diam[i] = maxf(ang_diam, 0.0005)
			_u_star_mag[i] = app_mag
			_u_star_pol[i] = 1.0 if pol == PolarizationState.FLYING_STAR else 0.0
			_u_star_omen[i] = 1.0 if omen else 0.0
			_u_star_ecl[i] = 1 if eclipsed else 0

			star_pols[i] = pol
			star_mags[i] = app_mag
			star_ecls[i] = eclipsed
		else:
			_u_star_ecl[i] = 1
			star_ecls[i] = true

	_update_all_directional_lights(_last_frame_dt, star_mags, star_pols, star_ecls, surface_temp_k)

	var moon_dir := _az_el_to_dir(giant_moon_az, giant_moon_el)
	if _sky_mat != null:
		_sky_mat.set_shader_parameter("star_dirs", _u_star_dirs)
		_sky_mat.set_shader_parameter("star_angular_diameters", _u_star_diam)
		_sky_mat.set_shader_parameter("star_magnitudes", _u_star_mag)
		_sky_mat.set_shader_parameter("star_polarization_states", _u_star_pol)
		_sky_mat.set_shader_parameter("star_stationary_omens", _u_star_omen)
		_sky_mat.set_shader_parameter("star_eclipsed", _u_star_ecl)
		_sky_mat.set_shader_parameter("surface_temp_kelvin", surface_temp_k)
		_sky_mat.set_shader_parameter("radiative_flux_wm2", flux_wm2)
		_sky_mat.set_shader_parameter("snow_phase", snow_phase)
		_sky_mat.set_shader_parameter("giant_moon_present", giant_moon_present)
		_sky_mat.set_shader_parameter("giant_moon_dir", moon_dir)

	# Update VolumetricFog density smoothly for freeze-out vs. dusty scorching air.
	if _world_env != null and _world_env.environment != null:
		var env := _world_env.environment
		if env.volumetric_fog_enabled:
			var fog_target := 0.004 if snow_phase == SnowPhase.NONE else (0.014 if snow_phase == SnowPhase.CO2_DRY_ICE else 0.001)
			env.volumetric_fog_density = fog_target

	# Update terrain & falling snow shader uniforms.
	var snow_accum := clampf(float(snow_phase) / 3.0, 0.0, 1.0)
	if _terrain_mat != null:
		_terrain_mat.set_shader_parameter("snow_phase", snow_phase)
		_terrain_mat.set_shader_parameter("snow_accumulation", snow_accum)
		_terrain_mat.set_shader_parameter("surface_temp_kelvin", surface_temp_k)
	if _snow_mat != null:
		_snow_mat.set_shader_parameter("snow_phase", snow_phase)
		_snow_mat.set_shader_parameter("surface_temp_kelvin", surface_temp_k)
	if _snow_particles != null:
		_snow_particles.emitting = snow_phase > SnowPhase.NONE

	# Apply effective tidal gravity vector directly in Godot Y-up space.
	var godot_grav: Vector3 = _extract_gravity_vector(snapshot)
	_apply_effective_gravity(godot_grav)

	# Propagate environmental state to canonical scenes.
	if _pyramid_node != null:
		if _pyramid_node.has_method("set_exit_portal_active"):
			_pyramid_node.call("set_exit_portal_active", exit_active)
		if _pyramid_node.has_method("set_time_compression"):
			_pyramid_node.call("set_time_compression", time_factor)

	if _monuments_node != null:
		if _monuments_node.has_method("set_giant_moon_present"):
			_monuments_node.call("set_giant_moon_present", giant_moon_present)
		if _monuments_node.has_method("set_fleet_progress"):
			_monuments_node.call("set_fleet_progress", exodus_ships, exodus_ignited)

	if _monolith_field_node != null and _monolith_field_node.has_method("set_monolith_counts"):
		_monolith_field_node.call("set_monolith_counts", discovered_monoliths, unexcavated_monoliths)

	if _soundscape_node != null and _soundscape_node.has_method("update_environment"):
		_soundscape_node.call("update_environment", surface_temp_k, snow_phase, exit_active, exodus_ignited, exodus_ships)

	if _dry_vault_node != null and _dry_vault_node.has_method("set_surface_temperature"):
		_dry_vault_node.call("set_surface_temperature", surface_temp_k)

	snapshot_applied.emit(snapshot)


## Anti-flicker directional lighting controller:
## - Damps direction (1.6 Hz) and energy/color (1.8 Hz) under fast time compression (> 3.5x),
##   and smoothly at 10.0 Hz at normal speed.
## - Smoothly fades energy to 0.0 across [-0.14, +0.16] horizon elevation before hiding.
## - Keeps shadows active exclusively on the single highest-energy visible SOLAR_CORONA light.
func _update_all_directional_lights(
	dt: float,
	star_mags: Array[float],
	star_pols: Array[int],
	star_ecls: Array[bool],
	surface_temp_k: float
) -> void:
	var fast_spin := _current_time_compression > 3.5
	var dir_hz := 1.6 if fast_spin else 10.0
	var energy_hz := 1.8 if fast_spin else 10.0
	var dir_alpha := clampf(1.0 - exp(-dir_hz * dt), 0.0, 1.0)
	var energy_alpha := clampf(1.0 - exp(-energy_hz * dt), 0.0, 1.0)

	var best_shadow_idx := -1
	var best_shadow_energy := 0.004

	for i in range(mini(3, _sun_lights.size())):
		var light := _sun_lights[i]
		var target_dir := _u_star_dirs[i]
		if target_dir.length_squared() < 1e-6:
			target_dir = Vector3(0.0, -1.0, 0.0)
		else:
			target_dir = target_dir.normalized()

		var is_corona := star_pols[i] == PolarizationState.SOLAR_CORONA
		var eclipsed := star_ecls[i]
		var apparent_mag := star_mags[i]

		var target_energy := 0.0
		if (not eclipsed) and (is_corona or apparent_mag < -1.0):
			var elevation_fade := smoothstep(-0.14, 0.16, target_dir.y)
			var base_energy := clampf(pow(2.512, clampf(-apparent_mag - 20.0, -8.0, 10.0)) * 0.22, 0.04, 6.5)
			if not is_corona:
				base_energy *= 0.14
			target_energy = base_energy * elevation_fade

		var airmass := 1.0 - clampf(target_dir.y, 0.0, 1.0)
		var inferno := clampf((surface_temp_k - 500.0) / 800.0, 0.0, 1.0)
		var white_sun := Color(1.0, 0.96, 0.90)
		var red_giant := Color(1.0, 0.42, 0.18)
		var flying_star_col := Color(0.76, 0.86, 1.0)
		var target_color := white_sun.lerp(red_giant, clampf(airmass * 0.65 + inferno * 0.55, 0.0, 1.0)) if is_corona else flying_star_col

		if not _light_initialized[i]:
			_smoothed_light_dirs[i] = target_dir
			_smoothed_light_energies[i] = target_energy
			_smoothed_light_colors[i] = target_color
			_light_initialized[i] = true
		else:
			var blended_dir := _smoothed_light_dirs[i].lerp(target_dir, dir_alpha)
			_smoothed_light_dirs[i] = blended_dir.normalized() if blended_dir.length_squared() > 1e-6 else target_dir
			_smoothed_light_energies[i] = lerpf(_smoothed_light_energies[i], target_energy, energy_alpha)
			_smoothed_light_colors[i] = _smoothed_light_colors[i].lerp(target_color, energy_alpha)

		var smoothed_energy := _smoothed_light_energies[i]
		light.light_energy = smoothed_energy
		light.light_color = _smoothed_light_colors[i]
		light.visible = smoothed_energy > 0.004

		if light.visible:
			var s_dir := _smoothed_light_dirs[i]
			var up_ref := Vector3.UP if absf(s_dir.y) < 0.985 else Vector3.RIGHT
			light.look_at_from_position(s_dir * 120.0, Vector3.ZERO, up_ref)
			if is_corona and smoothed_energy > best_shadow_energy:
				best_shadow_energy = smoothed_energy
				best_shadow_idx = i

	for i in range(_sun_lights.size()):
		_sun_lights[i].shadow_enabled = (i == best_shadow_idx)


func _apply_effective_gravity(godot_gravity: Vector3) -> void:
	var world_3d := get_viewport().world_3d if get_viewport() != null else null
	if world_3d == null:
		return
	var space := world_3d.space
	var mag := godot_gravity.length()
	if mag < 0.01:
		PhysicsServer3D.area_set_param(space, PhysicsServer3D.AREA_PARAM_GRAVITY, 0.0)
		PhysicsServer3D.area_set_param(space, PhysicsServer3D.AREA_PARAM_GRAVITY_VECTOR, Vector3(0.0, -1.0, 0.0))
	else:
		# Note: During Tri-Solar Syzygy, godot_gravity.y > 0 genuinely pulls bodies skyward.
		PhysicsServer3D.area_set_param(space, PhysicsServer3D.AREA_PARAM_GRAVITY, mag)
		PhysicsServer3D.area_set_param(space, PhysicsServer3D.AREA_PARAM_GRAVITY_VECTOR, godot_gravity / mag)


static func _parse_snow_phase(raw: Variant) -> int:
	if raw is int or raw is float:
		return clampi(int(raw), 0, 3)
	if raw is String:
		match (raw as String).strip_edges().to_upper():
			"NONE":
				return SnowPhase.NONE
			"WATER_SNOW", "WATER_CRYSTAL":
				return SnowPhase.WATER_CRYSTAL
			"DRY_ICE_SNOW", "CO2_DRY_ICE":
				return SnowPhase.CO2_DRY_ICE
			"SOLID_OXYGEN_NITROGEN_SNOW", "SOLID_OXYGEN_NITROGEN":
				return SnowPhase.SOLID_OXYGEN_NITROGEN
	return SnowPhase.NONE


static func _parse_polarization_state(raw: Variant) -> int:
	if raw is int or raw is float:
		return clampi(int(raw), 0, 1)
	if raw is String:
		match (raw as String).strip_edges().to_upper():
			"SOLAR_CORONA":
				return PolarizationState.SOLAR_CORONA
			"FLYING_STAR":
				return PolarizationState.FLYING_STAR
	return PolarizationState.FLYING_STAR


static func _extract_gravity_vector(snapshot: Dictionary) -> Vector3:
	# Already-mapped Godot Y-up Vector3 from Rust Civ192NetBridge or sandbox snapshot.
	if snapshot.has("effective_gravity"):
		var gv: Variant = snapshot["effective_gravity"]
		if gv is Vector3:
			return gv as Vector3
		if gv is Array and (gv as Array).size() >= 3:
			var arr := gv as Array
			return Vector3(float(arr[0]), float(arr[1]), float(arr[2]))

	# Raw server topocentric ENU [east, north, up] -> Godot Y-up Vector3(east, up, -north).
	if snapshot.has("effective_gravity_vec"):
		var gva: Variant = snapshot["effective_gravity_vec"]
		if gva is Array and (gva as Array).size() >= 3:
			var arr2 := gva as Array
			return Vector3(float(arr2[0]), float(arr2[2]), -float(arr2[1]))
		if gva is Vector3:
			var v := gva as Vector3
			return Vector3(v.x, v.z, -v.y)

	return Vector3(0.0, -DEFAULT_GRAVITY_MS2, 0.0)


static func _az_el_to_dir(azimuth_rad: float, elevation_rad: float) -> Vector3:
	var cos_el := cos(elevation_rad)
	return Vector3(
		cos_el * sin(azimuth_rad),
		sin(elevation_rad),
		-cos_el * cos(azimuth_rad)
	).normalized()


func _next_sandbox_seq() -> int:
	_sandbox_seq += 1
	return _sandbox_seq


func _sandbox_vault_capacity() -> int:
	return _sandbox_vault_tier * 50000


func _advance_sandbox_era(target_idx: int) -> void:
	_sandbox_tech_era_idx = clampi(maxi(_sandbox_tech_era_idx, target_idx), 0, SANDBOX_TECH_ERAS.size() - 1)


static func _normalize_qin1_mode(raw: String) -> String:
	var u := raw.strip_edges().to_upper()
	match u:
		"AND", "OR", "XOR", "XNOR", "NOT", "HALF_ADDER", "FULL_ADDER":
			return u
		_:
			return "FULL_ADDER"


static func _canonical_gate_count(mode: String) -> int:
	match mode:
		"FULL_ADDER":
			return 5
		"HALF_ADDER":
			return 2
		_:
			return 1


static func _canonical_gate_soldiers(mode: String) -> int:
	match mode:
		"FULL_ADDER":
			return 15
		"HALF_ADDER":
			return 6
		"NOT":
			return 2
		_:
			return 3


func _build_sandbox_settlements() -> Array:
	var era_info: Dictionary = SANDBOX_TECH_ERAS[_sandbox_tech_era_idx]
	var era_code := str(era_info["code"])
	var sage_name := str(era_info["sage"])
	var cur_temp := float(_current_snapshot.get("surface_temp_kelvin", 289.0))
	var fire_risk := clampf((cur_temp - 340.0) / 360.0, 0.0, 1.0)
	var radio_on := _sandbox_tech_era_idx >= 6

	var presets := [
		{"id": "east-basin", "name": "East Basin", "lat": 34.2, "lon": 108.9, "offset_k": 0.0},
		{"id": "west-rift", "name": "West Rift", "lat": 28.5, "lon": 76.4, "offset_k": 6.5},
		{"id": "polar-abyss", "name": "Polar Abyss", "lat": 71.0, "lon": 18.2, "offset_k": -18.0},
	]
	var out: Array = []
	for p in presets:
		var sid := str(p["id"])
		var is_active := (sid == settlement_id)
		var awake := _sandbox_awake_population if is_active else 84000
		var rolls := _sandbox_dehydrated_rolls if is_active else 42000
		var vtier := _sandbox_vault_tier if is_active else maxi(_sandbox_vault_tier - 1, 2)
		var vcap := _sandbox_vault_capacity() if is_active else vtier * 45000
		out.append({
			"settlement_id": sid,
			"continent_name": str(p["name"]),
			"civ_number": 192,
			"civ_label": "Civ #192",
			"latitude_deg": float(p["lat"]),
			"longitude_deg": float(p["lon"]),
			"awake_population": awake,
			"dehydrated_rolls": rolls,
			"vault_capacity": vcap,
			"water_reserves": 0.86,
			"food_reserves": 0.82,
			"vault_fire_risk": fire_risk,
			"surface_temp_kelvin": maxf(cur_temp + float(p["offset_k"]), 42.0),
			"alive": true,
			"tech_era": era_code,
			"active_sage_persona": sage_name,
			"vault_depth_tier": vtier,
			"radio_unlocked": radio_on,
		})
	return out


func _build_preview_snapshot(t: float) -> Dictionary:
	var p := _sandbox_orbital_perturbation
	var era := "STABLE_ERA"
	var catastrophe := "NONE"
	var snow_phase := SnowPhase.NONE
	var temp_k := 289.0
	var flux_wm2 := 1361.0
	var gravity_godot := Vector3(0.0, -DEFAULT_GRAVITY_MS2, 0.0)
	var giant_moon := false
	var moon_az := -0.52
	var moon_el := 0.28
	var exit_portal := false

	var stars: Array = []

	match _sandbox_scenario:
		"FLYING_STAR_OMEN":
			era = "CHAOTIC_ERA"
			catastrophe = "NONE"
			temp_k = 328.0 + sin(t * 0.25) * 4.5
			flux_wm2 = 2180.0
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": 0.65 + sin(t * 0.05 + p) * 0.25,
					"elevation_rad": 0.42 + sin(t * 0.07) * 0.08,
					"angular_diameter_rad": 0.036,
					"apparent_magnitude": -27.1,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": 0.12,
					"elevation_rad": 0.62,
					"angular_diameter_rad": 0.0024,
					"apparent_magnitude": -2.4,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": true,
				},
				{
					"star_index": 2,
					"azimuth_rad": 3.85 - t * 0.06,
					"elevation_rad": 0.36 + cos(t * 0.09) * 0.12,
					"angular_diameter_rad": 0.0018,
					"apparent_magnitude": -1.3,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]
		"GIANT_SUN_INFERNO":
			era = "CHAOTIC_ERA"
			catastrophe = "GIANT_SUN_INFERNO"
			temp_k = 640.0 + sin(t * 0.2) * 14.0
			flux_wm2 = 18600.0
			gravity_godot = Vector3(0.0, -9.65, 0.0)
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": 0.32 + sin(t * 0.04 + p) * 0.18,
					"elevation_rad": 0.48 + sin(t * 0.05) * 0.06,
					"angular_diameter_rad": 0.24,
					"apparent_magnitude": -29.2,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": 2.6 + t * 0.05,
					"elevation_rad": 0.28,
					"angular_diameter_rad": 0.002,
					"apparent_magnitude": -1.4,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 2,
					"azimuth_rad": 4.9 - t * 0.04,
					"elevation_rad": -0.25,
					"angular_diameter_rad": 0.0016,
					"apparent_magnitude": 1.2,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]
		"ETERNAL_NIGHT_SNOW":
			era = "CHAOTIC_ERA"
			catastrophe = "ETERNAL_NIGHT"
			snow_phase = SnowPhase.SOLID_OXYGEN_NITROGEN
			temp_k = 62.0
			flux_wm2 = 4.2
			gravity_godot = Vector3(0.0, -9.81, 0.0)
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": 0.95 + t * 0.04 + p,
					"elevation_rad": 0.52 + sin(t * 0.06) * 0.08,
					"angular_diameter_rad": 0.0016,
					"apparent_magnitude": -1.6,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": 2.85 - t * 0.05,
					"elevation_rad": 0.34 + cos(t * 0.07) * 0.10,
					"angular_diameter_rad": 0.0014,
					"apparent_magnitude": -1.1,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 2,
					"azimuth_rad": 4.70 + t * 0.03,
					"elevation_rad": -0.32,
					"angular_diameter_rad": 0.0012,
					"apparent_magnitude": 0.8,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]
		"TRI_SOLAR_SYZYGY":
			era = "CHAOTIC_ERA"
			catastrophe = "TRI_SOLAR_SYZYGY"
			temp_k = 368.0 + sin(t * 0.3) * 8.0
			flux_wm2 = 4420.0
			gravity_godot = Vector3(0.0, 1.35, 0.0)
			var syz_az := 0.22 + sin(t * 0.03 + p) * 0.08
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": syz_az,
					"elevation_rad": 1.18,
					"angular_diameter_rad": 0.062,
					"apparent_magnitude": -27.5,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": syz_az + 0.06,
					"elevation_rad": 1.04,
					"angular_diameter_rad": 0.044,
					"apparent_magnitude": -26.8,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 2,
					"azimuth_rad": syz_az - 0.05,
					"elevation_rad": 0.90,
					"angular_diameter_rad": 0.028,
					"apparent_magnitude": -25.9,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]
		"GREAT_RIP_MOON":
			era = "CHAOTIC_ERA"
			catastrophe = "GREAT_RIP"
			temp_k = 318.0
			flux_wm2 = 1690.0
			gravity_godot = Vector3(0.0, -8.4, 0.0)
			giant_moon = true
			moon_az = -0.42 + sin(t * 0.02) * 0.06
			moon_el = 0.30
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": 0.88 + sin(t * 0.05 + p) * 0.22,
					"elevation_rad": 0.34,
					"angular_diameter_rad": 0.048,
					"apparent_magnitude": -26.9,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": 2.35 + t * 0.06,
					"elevation_rad": 0.54,
					"angular_diameter_rad": 0.002,
					"apparent_magnitude": -1.9,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 2,
					"azimuth_rad": 4.45 - t * 0.05,
					"elevation_rad": 0.42,
					"angular_diameter_rad": 0.0018,
					"apparent_magnitude": -1.3,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]
		"EXODUS_FINALE":
			era = "STABLE_ERA"
			catastrophe = "NONE"
			temp_k = 284.0
			flux_wm2 = 1280.0
			gravity_godot = Vector3(0.0, -DEFAULT_GRAVITY_MS2, 0.0)
			giant_moon = true
			moon_az = -0.58
			moon_el = 0.26
			exit_portal = false
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": 0.62 + sin(t * 0.04 + p) * 0.20,
					"elevation_rad": 0.28 + sin(t * 0.05) * 0.06,
					"angular_diameter_rad": 0.032,
					"apparent_magnitude": -26.5,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": 2.50 + t * 0.05,
					"elevation_rad": 0.58,
					"angular_diameter_rad": 0.002,
					"apparent_magnitude": -1.8,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 2,
					"azimuth_rad": 4.25 - t * 0.04,
					"elevation_rad": 0.46,
					"angular_diameter_rad": 0.0018,
					"apparent_magnitude": -1.2,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]
		_:
			# STABLE_DAWN (恒纪元·朝歌朗日)
			era = "STABLE_ERA"
			catastrophe = "NONE"
			temp_k = 289.0
			flux_wm2 = 1361.0
			gravity_godot = Vector3(0.0, -DEFAULT_GRAVITY_MS2, 0.0)
			giant_moon = false
			var az0 := 0.75 + sin(t * 0.06 + p) * 0.35
			var el0 := 0.38 + sin(t * 0.08) * 0.14
			var az1 := 2.4 + t * 0.09
			var el1 := 0.56 + cos(t * 0.11) * 0.18
			var az2 := 4.1 - t * 0.07
			var el2 := 0.44 + sin(t * 0.13) * 0.20
			stars = [
				{
					"star_index": 0,
					"azimuth_rad": az0,
					"elevation_rad": el0,
					"angular_diameter_rad": 0.032,
					"apparent_magnitude": -26.7,
					"polarization_state": PolarizationState.SOLAR_CORONA,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 1,
					"azimuth_rad": az1,
					"elevation_rad": el1,
					"angular_diameter_rad": 0.002,
					"apparent_magnitude": -1.8,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
				{
					"star_index": 2,
					"azimuth_rad": az2,
					"elevation_rad": el2,
					"angular_diameter_rad": 0.0018,
					"apparent_magnitude": -1.2,
					"polarization_state": PolarizationState.FLYING_STAR,
					"eclipsed": false,
					"stationary_omen": false,
				},
			]

	# Also provide matching canonical ENU array [east, north, up] alongside Godot Y-up Vector3.
	var enu_grav := [gravity_godot.x, -gravity_godot.z, gravity_godot.y]

	var snap := {
		"epoch_id": 192,
		"civ_number": 192,
		"civ_label": "Civ #192",
		"era": era,
		"active_catastrophe": catastrophe,
		"server_tick": int(t * 10.0),
		"sim_time_years": 2048.0 + t * 0.01,
		"settlement_id": settlement_id,
		"surface_radiative_flux_wm2": flux_wm2,
		"surface_temp_kelvin": temp_k,
		"effective_gravity": gravity_godot,
		"effective_gravity_vec": enu_grav,
		"stars": stars,
		"snow_phase": snow_phase,
		"giant_moon_present": giant_moon,
		"giant_moon_azimuth_rad": moon_az,
		"giant_moon_elevation_rad": moon_el,
		"time_compression_factor": maxf(_sandbox_time_scale, 1.0),
		"exit_portal_active": exit_portal,
		"exodus_ships_completed": _sandbox_exodus_ships,
		"exodus_fleet_ignited": _sandbox_exodus_ignited,
		"discovered_monolith_count": _sandbox_discovered_monoliths,
		"unexcavated_monolith_count": _sandbox_unexcavated_monoliths,
	}
	if not _sandbox_last_forecast.is_empty():
		snap["calendar_forecast"] = _sandbox_last_forecast
	return snap


# ---------------------------------------------------------------------------
# Compact Protobuf v3 wire helpers matching protocol/civ192.proto
# ---------------------------------------------------------------------------

static func _pb_write_varint(buf: PackedByteArray, value: int) -> void:
	var v: int = value
	while v < 0 or v > 0x7F:
		buf.append((v & 0x7F) | 0x80)
		v = (v >> 7) & 0x01FFFFFFFFFFFFFF
	buf.append(v & 0x7F)


static func _pb_write_varint_field(buf: PackedByteArray, field_num: int, value: int) -> void:
	_pb_write_varint(buf, (field_num << 3) | 0)
	_pb_write_varint(buf, value)


static func _pb_write_string_field(buf: PackedByteArray, field_num: int, text: String) -> void:
	var raw := text.to_utf8_buffer()
	_pb_write_varint(buf, (field_num << 3) | 2)
	_pb_write_varint(buf, raw.size())
	buf.append_array(raw)


static func _pb_read_varint(buf: PackedByteArray, pos_ref: Array) -> int:
	var result: int = 0
	var shift: int = 0
	var pos: int = pos_ref[0]
	while pos < buf.size() and shift < 64:
		var b: int = buf[pos]
		pos += 1
		result |= (b & 0x7F) << shift
		if (b & 0x80) == 0:
			break
		shift += 7
	pos_ref[0] = pos
	return result


static func _pb_read_f32(buf: PackedByteArray, pos_ref: Array) -> float:
	var pos: int = pos_ref[0]
	if pos + 4 > buf.size():
		pos_ref[0] = buf.size()
		return 0.0
	pos_ref[0] = pos + 4
	return buf.decode_float(pos)


static func _pb_read_f64(buf: PackedByteArray, pos_ref: Array) -> float:
	var pos: int = pos_ref[0]
	if pos + 8 > buf.size():
		pos_ref[0] = buf.size()
		return 0.0
	pos_ref[0] = pos + 8
	return buf.decode_double(pos)


static func decode_stellar_body_proto(buf: PackedByteArray) -> Dictionary:
	var star := {
		"star_index": 0,
		"azimuth_rad": 0.0,
		"elevation_rad": -0.5,
		"angular_diameter_rad": 0.009,
		"apparent_magnitude": 2.0,
		"polarization_state": 1,
		"transverse_angular_vel": 0.0,
		"eclipsed": false,
		"stationary_omen": false,
	}
	var pos_ref := [0]
	while pos_ref[0] < buf.size():
		var tag := _pb_read_varint(buf, pos_ref)
		var field_num := tag >> 3
		var wire := tag & 0x07
		match field_num:
			1: star["star_index"] = _pb_read_varint(buf, pos_ref)
			2: star["azimuth_rad"] = _pb_read_f32(buf, pos_ref)
			3: star["elevation_rad"] = _pb_read_f32(buf, pos_ref)
			4: star["angular_diameter_rad"] = _pb_read_f32(buf, pos_ref)
			5: star["apparent_magnitude"] = _pb_read_f32(buf, pos_ref)
			6: star["polarization_state"] = _pb_read_varint(buf, pos_ref)
			7: star["transverse_angular_vel"] = _pb_read_f32(buf, pos_ref)
			8: star["eclipsed"] = _pb_read_varint(buf, pos_ref) != 0
			9: star["stationary_omen"] = _pb_read_varint(buf, pos_ref) != 0
			_:
				_pb_skip_field(buf, pos_ref, wire)
	return star


static func decode_sky_snapshot_proto(buf: PackedByteArray) -> Dictionary:
	var snap := {
		"effective_gravity_vec": [],
		"stars": [],
	}
	var pos_ref := [0]
	while pos_ref[0] < buf.size():
		var tag := _pb_read_varint(buf, pos_ref)
		var field_num := tag >> 3
		var wire := tag & 0x07
		match field_num:
			1: snap["epoch_id"] = _pb_read_varint(buf, pos_ref)
			2: snap["civ_number"] = _pb_read_varint(buf, pos_ref)
			3: snap["server_tick"] = _pb_read_varint(buf, pos_ref)
			4: snap["sim_time_years"] = _pb_read_f64(buf, pos_ref)
			5:
				var slen := _pb_read_varint(buf, pos_ref)
				snap["settlement_id"] = buf.slice(pos_ref[0], pos_ref[0] + slen).get_string_from_utf8()
				pos_ref[0] += slen
			6: snap["observer_lat_deg"] = _pb_read_f32(buf, pos_ref)
			7: snap["observer_lon_deg"] = _pb_read_f32(buf, pos_ref)
			8: snap["surface_radiative_flux_wm2"] = _pb_read_f32(buf, pos_ref)
			9: snap["surface_temp_kelvin"] = _pb_read_f32(buf, pos_ref)
			10:
				if wire == 5:
					snap["effective_gravity_vec"].append(_pb_read_f32(buf, pos_ref))
				elif wire == 2:
					var plen := _pb_read_varint(buf, pos_ref)
					var pend: int = pos_ref[0] + plen
					while pos_ref[0] < pend:
						snap["effective_gravity_vec"].append(_pb_read_f32(buf, pos_ref))
				else:
					_pb_skip_field(buf, pos_ref, wire)
			11:
				var blen := _pb_read_varint(buf, pos_ref)
				var sub := buf.slice(pos_ref[0], pos_ref[0] + blen)
				pos_ref[0] += blen
				snap["stars"].append(decode_stellar_body_proto(sub))
			12: snap["era"] = _pb_read_varint(buf, pos_ref)
			13: snap["active_catastrophe"] = _pb_read_varint(buf, pos_ref)
			14: snap["snow_phase"] = _pb_read_varint(buf, pos_ref)
			15: snap["giant_moon_present"] = _pb_read_varint(buf, pos_ref) != 0
			16: snap["giant_moon_azimuth_rad"] = _pb_read_f32(buf, pos_ref)
			17: snap["giant_moon_elevation_rad"] = _pb_read_f32(buf, pos_ref)
			18: snap["time_compression_factor"] = _pb_read_f64(buf, pos_ref)
			19: snap["exit_portal_active"] = _pb_read_varint(buf, pos_ref) != 0
			_:
				_pb_skip_field(buf, pos_ref, wire)
	return snap


static func _pb_skip_field(buf: PackedByteArray, pos_ref: Array, wire: int) -> void:
	match wire:
		0: _pb_read_varint(buf, pos_ref)
		1: pos_ref[0] += 8
		2:
			var l := _pb_read_varint(buf, pos_ref)
			pos_ref[0] += l
		5: pos_ref[0] += 4
		_:
			pos_ref[0] = buf.size()
