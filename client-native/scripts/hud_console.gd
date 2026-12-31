extends CanvasLayer
class_name HudConsole

## Hard-sci-fi editorial HUD, LAN/remote connection console, civilizational decree bar,
## Mozi telescope optical star inspector, and SHA-256 verified auto-updater UI for civ-192.
## Strictly enforces 0-Emoji editorial typography and Book-1 Three-Body Game canon.

const COL_OBSIDIAN_BG := Color(0.043, 0.055, 0.078, 0.90)
const COL_CARD_BG := Color(0.067, 0.086, 0.122, 0.94)
const COL_BORDER := Color(0.145, 0.180, 0.247, 1.0)
const COL_BRASS := Color(0.769, 0.604, 0.357, 1.0)
const COL_TEXT := Color(0.847, 0.878, 0.925, 1.0)
const COL_MUTED := Color(0.560, 0.620, 0.710, 1.0)
const COL_ALERT_RED := Color(0.722, 0.290, 0.224, 1.0)
const COL_SIGNAL_OK := Color(0.360, 0.690, 0.560, 1.0)

const SETTLEMENT_PRESETS := [
	{"id": "east-basin", "label": "east-basin | 东大陆 · 朝歌盆地"},
	{"id": "west-rift", "label": "west-rift | 西大陆 · 深渊裂谷"},
	{"id": "polar-abyss", "label": "polar-abyss | 北境 · 极地深井"},
]

const CANONICAL_STELES := [
	{
		"tier": 3,
		"title": "飞星偏振与三体宇宙橄榄球定律",
		"payload": "Three suns execute chaotic three-body orbits; beyond critical distance solar corona turns transparent into a flying star.",
	},
	{
		"tier": 5,
		"title": "微积分与秦一号轨道差分方程",
		"payload": "Differential motion equations computed by thirty million Qin-1 human-column logic gates across CPU, memory, and cavalry bus.",
	},
	{
		"tier": 7,
		"title": "正李雅普诺夫指数混沌不可解证明 (#192)",
		"payload": "Civ #192 Giant Pendulum theorem: positive Lyapunov exponent proves the three-body calendar unsolvable; eleven of twelve planets lost.",
	},
	{
		"tier": 9,
		"title": "同步轨道 30x30 千舰星阵远征蓝图",
		"payload": "Final objective changed: assemble 1000 starships in a 30x30 synchronous-orbit square star array and ignite toward a single-star system.",
	},
]

@export_node_path("Node3D") var sky_rig_path: NodePath
@export_node_path("Node") var client_updater_path: NodePath
@export_node_path("CharacterBody3D") var walker_path: NodePath
@export_node_path("Node3D") var pyramid_path: NodePath
@export_node_path("Node3D") var monuments_path: NodePath

var _sky_rig: Node = null
var _client_updater: Node = null
var _walker: Node = null
var _pyramid_node: Node = null
var _monuments_node: Node = null

var _drawer_open: bool = true
var _stele_cycle_index: int = 0
var _toast_timer: float = 0.0
var _poll_accum: float = 0.0
var _last_logged_error: String = ""
var _log_lines: Array[String] = []

var _pending_update_url: String = ""
var _pending_update_sha256: String = ""
var _pending_update_filename: String = ""
var _verified_update_path: String = ""

# Core HUD widgets
var _root_control: Control = null
var _top_line_primary: Label = null
var _top_line_secondary: Label = null
var _omen_banner: Label = null
var _crosshair_root: Control = null
var _telescope_frame: Control = null
var _prompt_panel: PanelContainer = null
var _prompt_label: Label = null
var _inspector_panel: PanelContainer = null
var _inspector_label: Label = null
var _toast_panel: PanelContainer = null
var _toast_label: Label = null

# Modal drawer widgets
var _drawer_backdrop: ColorRect = null
var _drawer_panel: PanelContainer = null
var _server_input: LineEdit = null
var _handle_input: LineEdit = null
var _settlement_option: OptionButton = null
var _stele_option: OptionButton = null
var _net_status_label: Label = null
var _updater_status_label: Label = null
var _updater_progress: ProgressBar = null
var _updater_check_btn: Button = null
var _updater_action_btn: Button = null
var _settlements_label: Label = null
var _chronicle_log: RichTextLabel = null


func _ready() -> void:
	layer = 10
	_resolve_refs()
	_build_ui()
	_bind_signals()
	_append_log("[BOOT] 第 192 号文明 (civ-192) 具身星象终端已就绪。")
	_append_log("[HINT] 默认局域网服: 172.16.0.128:9192 — 点击连接化身降临，或进入离线天象沙盒。")
	set_drawer_open(true)


func _resolve_refs() -> void:
	if not sky_rig_path.is_empty():
		_sky_rig = get_node_or_null(sky_rig_path)
	if not client_updater_path.is_empty():
		_client_updater = get_node_or_null(client_updater_path)
	if not walker_path.is_empty():
		_walker = get_node_or_null(walker_path)
	if not pyramid_path.is_empty():
		_pyramid_node = get_node_or_null(pyramid_path)
	if not monuments_path.is_empty():
		_monuments_node = get_node_or_null(monuments_path)


func _bind_signals() -> void:
	if _walker != null:
		if _walker.has_signal("interaction_feedback"):
			_walker.connect("interaction_feedback", Callable(self, "_on_walker_feedback"))
		if _walker.has_signal("exit_settlement_requested"):
			_walker.connect("exit_settlement_requested", Callable(self, "_on_exit_settlement_requested"))

	if _sky_rig != null:
		if _sky_rig.has_signal("epoch_transitioned"):
			_sky_rig.connect("epoch_transitioned", Callable(self, "_on_epoch_transitioned"))
		if _sky_rig.has_signal("exit_portal_changed"):
			_sky_rig.connect("exit_portal_changed", Callable(self, "_on_exit_portal_changed"))

	if _client_updater != null:
		if _client_updater.has_signal("update_check_completed"):
			_client_updater.connect("update_check_completed", Callable(self, "_on_update_check_completed"))
		if _client_updater.has_signal("update_available"):
			_client_updater.connect("update_available", Callable(self, "_on_update_available"))
		if _client_updater.has_signal("update_download_progress"):
			_client_updater.connect("update_download_progress", Callable(self, "_on_update_download_progress"))
		if _client_updater.has_signal("update_verified_ready"):
			_client_updater.connect("update_verified_ready", Callable(self, "_on_update_verified_ready"))
		if _client_updater.has_signal("update_failed"):
			_client_updater.connect("update_failed", Callable(self, "_on_update_failed"))


func _build_ui() -> void:
	_root_control = Control.new()
	_root_control.name = "HudRoot"
	_root_control.set_anchors_preset(Control.PRESET_FULL_RECT)
	_root_control.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_root_control)

	_build_top_telemetry_bar()
	_build_center_reticle_and_inspector()
	_build_bottom_decree_bar()
	_build_modal_drawer()


func _build_top_telemetry_bar() -> void:
	var top_panel := PanelContainer.new()
	top_panel.name = "TopTelemetryBar"
	top_panel.anchor_left = 0.0
	top_panel.anchor_top = 0.0
	top_panel.anchor_right = 1.0
	top_panel.anchor_bottom = 0.0
	top_panel.offset_left = 12.0
	top_panel.offset_top = 10.0
	top_panel.offset_right = -12.0
	top_panel.offset_bottom = 78.0
	top_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top_panel.add_theme_stylebox_override("panel", _make_panel_style(COL_OBSIDIAN_BG, COL_BORDER, 14, 8))
	_root_control.add_child(top_panel)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 4)
	vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	top_panel.add_child(vbox)

	var row1 := HBoxContainer.new()
	row1.add_theme_constant_override("separation", 12)
	row1.mouse_filter = Control.MOUSE_FILTER_IGNORE
	vbox.add_child(row1)

	_top_line_primary = Label.new()
	_top_line_primary.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_top_line_primary.add_theme_color_override("font_color", COL_TEXT)
	_top_line_primary.add_theme_font_size_override("font_size", 15)
	_top_line_primary.text = "Civ #192  |  恒纪元 STABLE  |  晴朗  |  近阳 1 + 飞星 2 = 3  |  OFFLINE_SANDBOX"
	row1.add_child(_top_line_primary)

	_omen_banner = Label.new()
	_omen_banner.visible = false
	_omen_banner.add_theme_color_override("font_color", COL_ALERT_RED)
	_omen_banner.add_theme_font_size_override("font_size", 15)
	_omen_banner.text = "[飞星不动!]"
	row1.add_child(_omen_banner)

	var hint_lbl := Label.new()
	hint_lbl.add_theme_color_override("font_color", COL_BRASS)
	hint_lbl.add_theme_font_size_override("font_size", 13)
	hint_lbl.text = "[Tab] 控制台 / 鼠标解锁"
	row1.add_child(hint_lbl)

	_top_line_secondary = Label.new()
	_top_line_secondary.add_theme_color_override("font_color", COL_MUTED)
	_top_line_secondary.add_theme_font_size_override("font_size", 13)
	_top_line_secondary.text = "地表温度 274.0 K (+0.9 deg C)  |  辐射通量 1361 W/m^2  |  有效重力 9.80 m/s^2  |  沙漏 1.0x"
	vbox.add_child(_top_line_secondary)


func _build_center_reticle_and_inspector() -> void:
	_crosshair_root = Control.new()
	_crosshair_root.name = "Crosshair"
	_crosshair_root.anchor_left = 0.5
	_crosshair_root.anchor_top = 0.5
	_crosshair_root.anchor_right = 0.5
	_crosshair_root.anchor_bottom = 0.5
	_crosshair_root.offset_left = -24.0
	_crosshair_root.offset_top = -24.0
	_crosshair_root.offset_right = 24.0
	_crosshair_root.offset_bottom = 24.0
	_crosshair_root.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_crosshair_root)

	var h_bar := ColorRect.new()
	h_bar.color = Color(0.847, 0.878, 0.925, 0.72)
	h_bar.position = Vector2(16.0, 23.0)
	h_bar.size = Vector2(16.0, 2.0)
	h_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_crosshair_root.add_child(h_bar)

	var v_bar := ColorRect.new()
	v_bar.color = Color(0.847, 0.878, 0.925, 0.72)
	v_bar.position = Vector2(23.0, 16.0)
	v_bar.size = Vector2(2.0, 16.0)
	v_bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_crosshair_root.add_child(v_bar)

	# Mozi copper telescope aperture bracket visible while zoomed [Z] / RMB.
	_telescope_frame = PanelContainer.new()
	_telescope_frame.name = "TelescopeFrame"
	_telescope_frame.visible = false
	_telescope_frame.anchor_left = 0.5
	_telescope_frame.anchor_top = 0.5
	_telescope_frame.anchor_right = 0.5
	_telescope_frame.anchor_bottom = 0.5
	_telescope_frame.offset_left = -160.0
	_telescope_frame.offset_top = -160.0
	_telescope_frame.offset_right = 160.0
	_telescope_frame.offset_bottom = 160.0
	_telescope_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var scope_style := StyleBoxFlat.new()
	scope_style.bg_color = Color(0.0, 0.0, 0.0, 0.0)
	scope_style.border_color = COL_BRASS
	scope_style.set_border_width_all(2)
	scope_style.set_corner_radius_all(160)
	_telescope_frame.add_theme_stylebox_override("panel", scope_style)
	_root_control.add_child(_telescope_frame)

	# Contextual [E] interaction prompt below center.
	_prompt_panel = PanelContainer.new()
	_prompt_panel.name = "InteractionPrompt"
	_prompt_panel.visible = false
	_prompt_panel.anchor_left = 0.5
	_prompt_panel.anchor_top = 0.5
	_prompt_panel.anchor_right = 0.5
	_prompt_panel.anchor_bottom = 0.5
	_prompt_panel.offset_left = -260.0
	_prompt_panel.offset_top = 56.0
	_prompt_panel.offset_right = 260.0
	_prompt_panel.offset_bottom = 96.0
	_prompt_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_prompt_panel.add_theme_stylebox_override("panel", _make_panel_style(COL_OBSIDIAN_BG, COL_BRASS, 12, 6))
	_root_control.add_child(_prompt_panel)

	_prompt_label = Label.new()
	_prompt_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_prompt_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_prompt_label.add_theme_color_override("font_color", COL_TEXT)
	_prompt_label.add_theme_font_size_override("font_size", 14)
	_prompt_panel.add_child(_prompt_label)

	# Telescope Star Telemetry Inspector to the right of the reticle.
	_inspector_panel = PanelContainer.new()
	_inspector_panel.name = "StarInspectorPanel"
	_inspector_panel.visible = false
	_inspector_panel.anchor_left = 0.5
	_inspector_panel.anchor_top = 0.5
	_inspector_panel.anchor_right = 0.5
	_inspector_panel.anchor_bottom = 0.5
	_inspector_panel.offset_left = 180.0
	_inspector_panel.offset_top = -95.0
	_inspector_panel.offset_right = 470.0
	_inspector_panel.offset_bottom = 95.0
	_inspector_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_inspector_panel.add_theme_stylebox_override("panel", _make_panel_style(COL_OBSIDIAN_BG, COL_BRASS, 12, 10))
	_root_control.add_child(_inspector_panel)

	_inspector_label = Label.new()
	_inspector_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_inspector_label.add_theme_color_override("font_color", COL_TEXT)
	_inspector_label.add_theme_font_size_override("font_size", 13)
	_inspector_panel.add_child(_inspector_label)


func _build_bottom_decree_bar() -> void:
	_toast_panel = PanelContainer.new()
	_toast_panel.name = "ToastPanel"
	_toast_panel.visible = false
	_toast_panel.anchor_left = 0.5
	_toast_panel.anchor_top = 1.0
	_toast_panel.anchor_right = 0.5
	_toast_panel.anchor_bottom = 1.0
	_toast_panel.offset_left = -380.0
	_toast_panel.offset_top = -114.0
	_toast_panel.offset_right = 380.0
	_toast_panel.offset_bottom = -76.0
	_toast_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toast_panel.add_theme_stylebox_override("panel", _make_panel_style(COL_OBSIDIAN_BG, COL_BRASS, 12, 6))
	_root_control.add_child(_toast_panel)

	_toast_label = Label.new()
	_toast_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_toast_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_toast_label.add_theme_color_override("font_color", COL_TEXT)
	_toast_label.add_theme_font_size_override("font_size", 13)
	_toast_panel.add_child(_toast_label)

	var bar_panel := PanelContainer.new()
	bar_panel.name = "BottomDecreeBar"
	bar_panel.anchor_left = 0.5
	bar_panel.anchor_top = 1.0
	bar_panel.anchor_right = 0.5
	bar_panel.anchor_bottom = 1.0
	bar_panel.offset_left = -560.0
	bar_panel.offset_top = -66.0
	bar_panel.offset_right = 560.0
	bar_panel.offset_bottom = -12.0
	bar_panel.add_theme_stylebox_override("panel", _make_panel_style(COL_OBSIDIAN_BG, COL_BORDER, 10, 8))
	_root_control.add_child(bar_panel)

	var hbox := HBoxContainer.new()
	hbox.alignment = BoxContainer.ALIGNMENT_CENTER
	hbox.add_theme_constant_override("separation", 8)
	bar_panel.add_child(hbox)

	var decrees := [
		{"text": "[1] 全城脱水 85%", "idx": 1},
		{"text": "[2] 春水开仓浸泡", "idx": 2},
		{"text": "[3] 抢刻深层石碑", "idx": 3},
		{"text": "[4] 秦一号全加器军阵", "idx": 4},
		{"text": "[5] 反照率蝴蝶微扰", "idx": 5},
		{"text": "[6] 金字塔观星天窗", "idx": 6},
	]
	for item in decrees:
		var btn := _make_styled_button(str(item["text"]), false)
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var decree_idx := int(item["idx"])
		btn.pressed.connect(_execute_decree.bind(decree_idx))
		hbox.add_child(btn)


func _build_modal_drawer() -> void:
	_drawer_backdrop = ColorRect.new()
	_drawer_backdrop.name = "ModalBackdrop"
	_drawer_backdrop.set_anchors_preset(Control.PRESET_FULL_RECT)
	_drawer_backdrop.color = Color(0.02, 0.03, 0.05, 0.62)
	_root_control.add_child(_drawer_backdrop)

	_drawer_panel = PanelContainer.new()
	_drawer_panel.name = "ConsoleDrawer"
	_drawer_panel.anchor_left = 0.5
	_drawer_panel.anchor_top = 0.5
	_drawer_panel.anchor_right = 0.5
	_drawer_panel.anchor_bottom = 0.5
	_drawer_panel.offset_left = -560.0
	_drawer_panel.offset_top = -340.0
	_drawer_panel.offset_right = 560.0
	_drawer_panel.offset_bottom = 330.0
	_drawer_panel.add_theme_stylebox_override("panel", _make_panel_style(COL_OBSIDIAN_BG, COL_BORDER, 18, 16))
	_drawer_backdrop.add_child(_drawer_panel)

	var main_vbox := VBoxContainer.new()
	main_vbox.add_theme_constant_override("separation", 12)
	_drawer_panel.add_child(main_vbox)

	# Drawer header bar
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 12)
	main_vbox.add_child(header)

	var title_box := VBoxContainer.new()
	title_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(title_box)

	var title_lbl := Label.new()
	title_lbl.add_theme_color_override("font_color", COL_BRASS)
	title_lbl.add_theme_font_size_override("font_size", 20)
	title_lbl.text = "CIVILIZATION NO. 192  //  三体星象接入与文明控制台"
	title_box.add_child(title_lbl)

	var sub_lbl := Label.new()
	sub_lbl.add_theme_color_override("font_color", COL_MUTED)
	sub_lbl.add_theme_font_size_override("font_size", 12)
	sub_lbl.text = "512-bit 服务端黑盒天体力学  |  原著第一部三体游戏零偏离具身终端"
	title_box.add_child(sub_lbl)

	var enter_btn := _make_styled_button("[ 进入三体世界 (锁定视角) ]", true)
	enter_btn.custom_minimum_size = Vector2(230.0, 38.0)
	enter_btn.pressed.connect(set_drawer_open.bind(false))
	header.add_child(enter_btn)

	# Two-column body
	var columns := HBoxContainer.new()
	columns.size_flags_vertical = Control.SIZE_EXPAND_FILL
	columns.add_theme_constant_override("separation", 14)
	main_vbox.add_child(columns)

	var left_col := VBoxContainer.new()
	left_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	left_col.size_flags_stretch_ratio = 1.05
	left_col.add_theme_constant_override("separation", 12)
	columns.add_child(left_col)

	var right_col := VBoxContainer.new()
	right_col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	right_col.size_flags_stretch_ratio = 1.15
	right_col.add_theme_constant_override("separation", 12)
	columns.add_child(right_col)

	# Left Card 1: LAN / Remote Universe Connection Box
	var conn_card := _make_section_card("01 // 宇宙服务器接入与化身注册", left_col)

	var saved_url := ClientUpdater.load_last_server_url()
	var initial_addr := saved_url if not saved_url.is_empty() else "172.16.0.128:9192"

	_add_field_label("服务器地址 (支持裸 IP:端口 或 ws:// / wss://)", conn_card)
	_server_input = LineEdit.new()
	_server_input.text = initial_addr
	_server_input.placeholder_text = "172.16.0.128:9192"
	_style_line_edit(_server_input)
	conn_card.add_child(_server_input)

	var id_row := HBoxContainer.new()
	id_row.add_theme_constant_override("separation", 10)
	conn_card.add_child(id_row)

	var handle_box := VBoxContainer.new()
	handle_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	id_row.add_child(handle_box)
	_add_field_label("具身行者名号", handle_box)
	_handle_input = LineEdit.new()
	_handle_input.text = "Hairen"
	_handle_input.placeholder_text = "Hairen / Copernicus"
	_style_line_edit(_handle_input)
	handle_box.add_child(_handle_input)

	var settle_box := VBoxContainer.new()
	settle_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	id_row.add_child(settle_box)
	_add_field_label("降临大陆聚落", settle_box)
	_settlement_option = OptionButton.new()
	for preset in SETTLEMENT_PRESETS:
		_settlement_option.add_item(str(preset["label"]))
	_settlement_option.select(0)
	_style_button_like(_settlement_option, false)
	settle_box.add_child(_settlement_option)

	var conn_btns := HBoxContainer.new()
	conn_btns.add_theme_constant_override("separation", 8)
	conn_card.add_child(conn_btns)

	var connect_btn := _make_styled_button("[ 连接服务器并化身降临 ]", true)
	connect_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	connect_btn.pressed.connect(_on_connect_pressed)
	conn_btns.add_child(connect_btn)

	var sandbox_btn := _make_styled_button("[ 离线天象沙盒漫游 ]", false)
	sandbox_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sandbox_btn.pressed.connect(_on_sandbox_pressed)
	conn_btns.add_child(sandbox_btn)

	_net_status_label = Label.new()
	_net_status_label.add_theme_color_override("font_color", COL_MUTED)
	_net_status_label.add_theme_font_size_override("font_size", 12)
	_net_status_label.text = "链路状态: OFFLINE_SANDBOX"
	conn_card.add_child(_net_status_label)

	# Stele selector for [3] Engrave Monolith
	_add_field_label("深层石碑镌刻预设 ([3] 快捷键将按序推进)", conn_card)
	_stele_option = OptionButton.new()
	for st in CANONICAL_STELES:
		_stele_option.add_item("Tier %d: %s" % [int(st["tier"]), str(st["title"])])
	_stele_option.select(0)
	_stele_option.item_selected.connect(_on_stele_selected)
	_style_button_like(_stele_option, false)
	conn_card.add_child(_stele_option)

	# Left Card 2: Online Client Auto-Updater Box
	var upd_card := _make_section_card("02 // 客户端在线更新与 SHA-256 校验", left_col)

	_updater_check_btn = _make_styled_button("[ 检查客户端更新 (游戏服直下优先 / GitHub 兜底) ]", false)
	_updater_check_btn.pressed.connect(_on_check_updates_pressed)
	upd_card.add_child(_updater_check_btn)

	_updater_status_label = Label.new()
	_updater_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_updater_status_label.add_theme_color_override("font_color", COL_MUTED)
	_updater_status_label.add_theme_font_size_override("font_size", 12)
	_updater_status_label.text = "当前客户端版本: v%s (Protocol v%d) — 尚未检查更新" % [
		ClientUpdater.CURRENT_CLIENT_VERSION,
		ClientUpdater.CURRENT_PROTOCOL_VERSION,
	]
	upd_card.add_child(_updater_status_label)

	_updater_progress = ProgressBar.new()
	_updater_progress.min_value = 0.0
	_updater_progress.max_value = 100.0
	_updater_progress.value = 0.0
	_updater_progress.custom_minimum_size = Vector2(0.0, 18.0)
	_updater_progress.visible = false
	upd_card.add_child(_updater_progress)

	_updater_action_btn = _make_styled_button("[ 下载并 SHA-256 校验更新 ]", true)
	_updater_action_btn.disabled = true
	_updater_action_btn.pressed.connect(_on_updater_action_pressed)
	upd_card.add_child(_updater_action_btn)

	# Right Card 1: Multi-Continent Populations
	var pop_card := _make_section_card("03 // 三大陆聚落人口与干仓火险", right_col)
	_settlements_label = Label.new()
	_settlements_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_settlements_label.add_theme_color_override("font_color", COL_TEXT)
	_settlements_label.add_theme_font_size_override("font_size", 12)
	_settlements_label.text = "等待连接宇宙服务器同步东大陆、西大陆与北境深井聚落状态..."
	pop_card.add_child(_settlements_label)

	# Right Card 2: Live Chronicle & Server Verdict Log
	var log_card := _make_section_card("04 // 唤醒编年史与服务端裁决日志", right_col)
	var log_parent := log_card.get_parent() as Control
	if log_parent != null:
		log_parent.size_flags_vertical = Control.SIZE_EXPAND_FILL

	_chronicle_log = RichTextLabel.new()
	_chronicle_log.bbcode_enabled = false
	_chronicle_log.scroll_following = true
	_chronicle_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_chronicle_log.custom_minimum_size = Vector2(0.0, 240.0)
	_chronicle_log.add_theme_color_override("default_color", COL_TEXT)
	_chronicle_log.add_theme_font_size_override("normal_font_size", 12)
	log_card.add_child(_chronicle_log)

	# Footer legend
	var legend := Label.new()
	legend.add_theme_color_override("font_color", COL_MUTED)
	legend.add_theme_font_size_override("font_size", 12)
	legend.text = "操作指南: W/A/S/D 移动 | Shift 疾行 | Space 跳跃 | V 切换第一/第三人称 | Z/右键 墨子望远镜 | E 场景交互 | 1-6 快捷政令 | Tab/Esc 开关面板"
	main_vbox.add_child(legend)


func _make_section_card(heading: String, parent: Control) -> VBoxContainer:
	var panel := PanelContainer.new()
	panel.add_theme_stylebox_override("panel", _make_panel_style(COL_CARD_BG, COL_BORDER, 12, 10))
	parent.add_child(panel)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 6)
	panel.add_child(vbox)

	var title := Label.new()
	title.add_theme_color_override("font_color", COL_BRASS)
	title.add_theme_font_size_override("font_size", 13)
	title.text = heading
	vbox.add_child(title)
	return vbox


func _add_field_label(text: String, parent: Control) -> void:
	var lbl := Label.new()
	lbl.add_theme_color_override("font_color", COL_MUTED)
	lbl.add_theme_font_size_override("font_size", 11)
	lbl.text = text
	parent.add_child(lbl)


func _make_panel_style(bg: Color, border: Color, pad_x: int, pad_y: int) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	sb.border_color = border
	sb.set_border_width_all(1)
	sb.set_corner_radius_all(2)
	sb.content_margin_left = float(pad_x)
	sb.content_margin_right = float(pad_x)
	sb.content_margin_top = float(pad_y)
	sb.content_margin_bottom = float(pad_y)
	return sb


func _make_styled_button(label_text: String, accent: bool) -> Button:
	var btn := Button.new()
	btn.text = label_text
	_style_button_like(btn, accent)
	return btn


func _style_button_like(btn: Button, accent: bool) -> void:
	var border := COL_BRASS if accent else COL_BORDER
	var normal_bg := Color(0.11, 0.095, 0.075, 0.96) if accent else Color(0.08, 0.10, 0.14, 0.95)
	var hover_bg := Color(0.16, 0.135, 0.095, 0.98) if accent else Color(0.12, 0.15, 0.21, 0.98)
	var pressed_bg := Color(0.20, 0.165, 0.110, 1.0) if accent else Color(0.15, 0.19, 0.26, 1.0)

	btn.add_theme_stylebox_override("normal", _make_panel_style(normal_bg, border, 10, 6))
	btn.add_theme_stylebox_override("hover", _make_panel_style(hover_bg, COL_BRASS, 10, 6))
	btn.add_theme_stylebox_override("pressed", _make_panel_style(pressed_bg, COL_BRASS, 10, 6))
	btn.add_theme_stylebox_override("disabled", _make_panel_style(Color(0.05, 0.06, 0.08, 0.65), COL_BORDER, 10, 6))
	btn.add_theme_color_override("font_color", COL_BRASS if accent else COL_TEXT)
	btn.add_theme_color_override("font_hover_color", COL_TEXT)
	btn.add_theme_color_override("font_disabled_color", COL_MUTED)
	btn.add_theme_font_size_override("font_size", 13)


func _style_line_edit(le: LineEdit) -> void:
	le.add_theme_stylebox_override("normal", _make_panel_style(Color(0.035, 0.045, 0.065, 0.98), COL_BORDER, 8, 6))
	le.add_theme_stylebox_override("focus", _make_panel_style(Color(0.045, 0.060, 0.085, 1.0), COL_BRASS, 8, 6))
	le.add_theme_color_override("font_color", COL_TEXT)
	le.add_theme_color_override("font_placeholder_color", COL_MUTED)
	le.add_theme_font_size_override("font_size", 13)


func set_drawer_open(open: bool) -> void:
	_drawer_open = open
	if _drawer_backdrop != null:
		_drawer_backdrop.visible = open
	if _crosshair_root != null:
		_crosshair_root.visible = not open
	if open:
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	else:
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
	if _walker != null and _walker.has_method("set_controls_locked"):
		_walker.call("set_controls_locked", open)


func _input(event: InputEvent) -> void:
	if event is InputEventKey:
		var ke := event as InputEventKey
		if ke.pressed and not ke.echo:
			if ke.physical_keycode == KEY_TAB or ke.physical_keycode == KEY_ESCAPE:
				set_drawer_open(not _drawer_open)
				get_viewport().set_input_as_handled()
				return

			var focus_owner := get_viewport().gui_get_focus_owner()
			if focus_owner is LineEdit:
				return

			match ke.physical_keycode:
				KEY_1:
					_execute_decree(1)
				KEY_2:
					_execute_decree(2)
				KEY_3:
					_execute_decree(3)
				KEY_4:
					_execute_decree(4)
				KEY_5:
					_execute_decree(5)
				KEY_6:
					_execute_decree(6)


func _process(delta: float) -> void:
	if _toast_timer > 0.0:
		_toast_timer -= delta
		if _toast_timer <= 0.0 and _toast_panel != null:
			_toast_panel.visible = false

	_refresh_top_telemetry()
	_refresh_walker_overlays()

	_poll_accum += delta
	if _poll_accum >= 0.15:
		_poll_accum = 0.0
		_poll_bridge_updates()


func _refresh_top_telemetry() -> void:
	if _sky_rig == null:
		return

	var snap: Dictionary = {}
	if _sky_rig.has_method("get_current_snapshot"):
		var raw_snap: Variant = _sky_rig.call("get_current_snapshot")
		if raw_snap is Dictionary:
			snap = raw_snap as Dictionary

	var civ_label := "Civ #000"
	if _sky_rig.has_method("get_civ_label"):
		civ_label = str(_sky_rig.call("get_civ_label"))

	var conn_state := "OFFLINE_SANDBOX"
	if _sky_rig.has_method("get_connection_state"):
		conn_state = str(_sky_rig.call("get_connection_state"))

	var rtt_ms := -1.0
	if _sky_rig.has_method("get_rtt_ms"):
		rtt_ms = float(_sky_rig.call("get_rtt_ms"))

	var era_text := _format_era(snap.get("era", "STABLE_ERA"))
	var cat_text := _format_catastrophe(snap.get("active_catastrophe", "NONE"))
	var snow_text := _format_snow_phase(snap.get("snow_phase", 0))
	var weather_text := snow_text if cat_text.is_empty() else ("%s / %s" % [cat_text, snow_text])

	var near_suns := 0
	var flying_stars := 0
	var any_omen := false
	var stars_var: Variant = snap.get("stars", [])
	if stars_var is Array:
		for item in (stars_var as Array):
			if not (item is Dictionary):
				continue
			var s := item as Dictionary
			if bool(s.get("stationary_omen", false)):
				any_omen = true
			var pol_raw: Variant = s.get("polarization_state", "FLYING_STAR")
			var is_corona := false
			if pol_raw is int or pol_raw is float:
				is_corona = int(pol_raw) == 0
			elif pol_raw is String:
				is_corona = (pol_raw as String).strip_edges().to_upper() == "SOLAR_CORONA"
			if is_corona:
				near_suns += 1
			else:
				flying_stars += 1
	var total_stars := near_suns + flying_stars
	if total_stars == 0:
		total_stars = 3
		flying_stars = 3

	var net_tag := conn_state
	if rtt_ms >= 0.0:
		net_tag = "%s %.1f ms" % [conn_state, rtt_ms]

	if _top_line_primary != null:
		_top_line_primary.text = "%s  |  %s  |  %s  |  近阳 %d + 飞星 %d = %d  |  %s" % [
			civ_label,
			era_text,
			weather_text,
			near_suns,
			flying_stars,
			total_stars,
			net_tag,
		]

	if _omen_banner != null:
		_omen_banner.visible = any_omen

	var temp_k := float(snap.get("surface_temp_kelvin", 274.0))
	var temp_c := temp_k - 273.15
	var flux := float(snap.get("surface_radiative_flux_wm2", 1361.0))
	var grav_vec := _extract_gravity(snap)
	var grav_mag := grav_vec.length()
	var time_factor := maxf(float(snap.get("time_compression_factor", 1.0)), 1.0)
	var sim_years := float(snap.get("sim_time_years", 0.0))
	var active_settle := str(snap.get("settlement_id", _sky_rig.get("settlement_id")))

	var grav_tag := "|g| %.2f m/s^2" % grav_mag
	if grav_vec.y > 0.05:
		grav_tag = "|g| %.2f m/s^2 [三日连珠反重力牵引!]" % grav_mag
	elif grav_mag < 3.5:
		grav_tag = "|g| %.2f m/s^2 [低重力失重]" % grav_mag

	var hourglass_tag := "沙漏 %.1fx" % time_factor
	if time_factor > 1.5:
		hourglass_tag = "沙漏 %.1fx [游戏的时间加快了]" % time_factor

	if _top_line_secondary != null:
		_top_line_secondary.text = "地表温度 %.1f K (%+.1f deg C)  |  辐射 %.0f W/m^2  |  %s  |  %s  |  纪元年 %.1f  |  聚落 %s" % [
			temp_k,
			temp_c,
			flux,
			grav_tag,
			hourglass_tag,
			sim_years,
			active_settle,
		]
		var danger := any_omen or grav_vec.y > 0.05 or temp_k >= 380.0 or temp_k <= 180.0
		_top_line_secondary.add_theme_color_override("font_color", COL_ALERT_RED if danger else COL_MUTED)

	if _net_status_label != null:
		var live_url := str(_sky_rig.get("server_ws_url"))
		_net_status_label.text = "链路状态: %s  |  目标: %s" % [net_tag, live_url]
		var is_ok := conn_state == "CONNECTED"
		_net_status_label.add_theme_color_override("font_color", COL_SIGNAL_OK if is_ok else COL_MUTED)


func _refresh_walker_overlays() -> void:
	if _walker == null:
		return

	var is_zoomed := false
	if _walker.has_method("is_telescope_zoomed"):
		is_zoomed = bool(_walker.call("is_telescope_zoomed"))
	if _telescope_frame != null:
		_telescope_frame.visible = (not _drawer_open) and is_zoomed

	var prompt := ""
	if not _drawer_open and _walker.has_method("get_interaction_prompt"):
		prompt = str(_walker.call("get_interaction_prompt"))
	if _prompt_panel != null and _prompt_label != null:
		_prompt_panel.visible = not prompt.is_empty()
		if not prompt.is_empty():
			_prompt_label.text = prompt

	if _inspector_panel != null and _inspector_label != null:
		var star_info: Dictionary = {}
		if not _drawer_open and _walker.has_method("get_inspected_star_telemetry"):
			var raw_star: Variant = _walker.call("get_inspected_star_telemetry")
			if raw_star is Dictionary:
				star_info = raw_star as Dictionary

		var show_inspector := (not _drawer_open) and bool(star_info.get("valid", false)) and (is_zoomed or bool(star_info.get("locked", false)))
		_inspector_panel.visible = show_inspector
		if show_inspector:
			var pol := str(star_info.get("polarization_state", "FLYING_STAR"))
			var pol_cn := "SOLAR_CORONA (近阳日冕)" if pol == "SOLAR_CORONA" else "FLYING_STAR (远日飞星)"
			var flags := "正常"
			if bool(star_info.get("stationary_omen", false)):
				flags = "警告: 飞星不动 (径向直扑行星!)"
			elif bool(star_info.get("eclipsed", false)):
				flags = "日食遮挡 (ECLIPSED)"

			var header_str := "墨子铜管望远镜 · 锁定观星" if is_zoomed else "目视天体光学读数 (按 Z/右键 放大)"
			_inspector_label.text = "%s\n天体编号: STAR #%d\n光学态: %s\n方位 / 仰角: %.1f deg / %+.1f deg\n视直径: %.3f deg  |  视星等: %.2f\n状态判定: %s" % [
				header_str,
				int(star_info.get("star_index", 0)),
				pol_cn,
				float(star_info.get("azimuth_deg", 0.0)),
				float(star_info.get("elevation_deg", 0.0)),
				float(star_info.get("angular_diameter_deg", 0.0)),
				float(star_info.get("apparent_magnitude", 0.0)),
				flags,
			]
			var alert := bool(star_info.get("stationary_omen", false))
			_inspector_label.add_theme_color_override("font_color", COL_ALERT_RED if alert else COL_TEXT)


func _poll_bridge_updates() -> void:
	if _sky_rig == null or not _sky_rig.has_method("poll_bridge_notifications"):
		return

	var raw: Variant = _sky_rig.call("poll_bridge_notifications")
	if not (raw is Dictionary):
		return
	var notes := raw as Dictionary

	var wakeup := str(notes.get("wakeup_chronicle", "")).strip_edges()
	if not wakeup.is_empty():
		_append_log("[WAKEUP] %s" % wakeup)
		_show_toast("收到跨纪元唤醒编年史，按 [Tab] 查看详情。")

	var acks_var: Variant = notes.get("command_acks", [])
	if acks_var is Array:
		for item in (acks_var as Array):
			if not (item is Dictionary):
				continue
			var ack := item as Dictionary
			var seq := int(ack.get("client_seq", -1))
			var accepted := bool(ack.get("accepted", false))
			var code := str(ack.get("code", ""))
			var msg := str(ack.get("message", ""))
			var status := "ACK" if accepted else "REJECTED"
			var line := "[%s #%d] %s — %s" % [status, seq, code, msg]
			if ack.has("circuit_eval") and ack["circuit_eval"] is Dictionary:
				var ce := ack["circuit_eval"] as Dictionary
				line += " | 秦一号输出=%d, 门部件=%d, 士兵=%d, 纠错=%d" % [
					int(ce.get("output_unsigned_value", 0)),
					int(ce.get("gate_count", 0)),
					int(ce.get("total_soldiers", 0)),
					int(ce.get("soldier_faults_corrected", 0)),
				]
			_append_log(line)
			_show_toast(line)

	var events_var: Variant = notes.get("epoch_events", [])
	if events_var is Array:
		for ev_item in (events_var as Array):
			if not (ev_item is Dictionary):
				continue
			var ev := ev_item as Dictionary
			var line := "[EPOCH %s | %s] %s — %s" % [
				str(ev.get("civ_label", "Civ #000")),
				str(ev.get("event_code", "EVENT")),
				str(ev.get("headline", "")),
				str(ev.get("detail", "")),
			]
			_append_log(line)
			_show_toast(str(ev.get("headline", line)))

	var settlements_var: Variant = notes.get("settlements", [])
	if settlements_var is Array and not (settlements_var as Array).is_empty():
		var lines := PackedStringArray()
		for s_item in (settlements_var as Array):
			if not (s_item is Dictionary):
				continue
			var s := s_item as Dictionary
			var alive_tag := "存续" if bool(s.get("alive", true)) else "覆灭"
			lines.append("%s (%s) [%s] | 苏醒 %d | 干仓皮卷 %d/%d | %.1f K | 火险 %.0f%%" % [
				str(s.get("continent_name", s.get("settlement_id", ""))),
				str(s.get("settlement_id", "")),
				alive_tag,
				int(s.get("awake_population", 0)),
				int(s.get("dehydrated_rolls", 0)),
				int(s.get("vault_capacity", 0)),
				float(s.get("surface_temp_kelvin", 288.0)),
				float(s.get("vault_fire_risk", 0.0)) * 100.0,
			])
		if _settlements_label != null and not lines.is_empty():
			_settlements_label.text = "\n".join(lines)

	var err_text := str(notes.get("last_error", "")).strip_edges()
	if not err_text.is_empty() and err_text != _last_logged_error:
		_last_logged_error = err_text
		_append_log("[NET_ERR] %s" % err_text)


func _unhandled_input(event: InputEvent) -> void:
	if not _drawer_open and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED and event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _on_stele_selected(idx: int) -> void:
	_stele_cycle_index = idx


func _execute_decree(idx: int) -> void:
	if _sky_rig == null:
		return

	match idx:
		1:
			var seq := int(_sky_rig.call("send_dehydrate", 0.85))
			var msg := ("[SEQ #%d] 已下达全城 85%% 生理脱水折叠干仓政令。" % seq) if seq >= 0 else "[离线沙盒] 已演练本地干仓 85% 生理脱水折叠。"
			_append_log(msg)
			_show_toast(msg)
		2:
			var seq := int(_sky_rig.call("send_rehydrate"))
			var msg := ("[SEQ #%d] 已下达春水开仓浸泡复生政令。" % seq) if seq >= 0 else "[离线沙盒] 已演练春水湖开仓浸泡复生。"
			_append_log(msg)
			_show_toast(msg)
		3:
			var stele_idx := _stele_cycle_index % CANONICAL_STELES.size()
			var st: Dictionary = CANONICAL_STELES[stele_idx]
			var tier := int(st["tier"])
			var title := str(st["title"])
			var payload := str(st["payload"])
			var seq := int(_sky_rig.call("send_engrave_monolith", tier, title, payload, 34.2, 108.9))
			_stele_cycle_index = (stele_idx + 1) % CANONICAL_STELES.size()
			if _stele_option != null:
				_stele_option.select(_stele_cycle_index)
			var msg := ("[SEQ #%d] 已抢刻 Tier %d 深层抗毁石碑: %s" % [seq, tier, title]) if seq >= 0 else ("[离线沙盒] 已预演 Tier %d 石碑镌刻: %s" % [tier, title])
			_append_log(msg)
			_show_toast(msg)
		4:
			var seq := int(_sky_rig.call("send_qin1_adder_test", 1, 1))
			var msg := ("[SEQ #%d] 已调度秦一号 1-bit 全加器人列军阵 (a=1, b=1)。" % seq) if seq >= 0 else "[离线沙盒] 秦一号人列计算机军阵已进入全加器演练态。"
			_append_log(msg)
			_show_toast(msg)
		5:
			var seq := int(_sky_rig.call("send_micro_perturbation", "IRRIGATION_ALBEDO_SHIFT", 2))
			var msg := ("[SEQ #%d] 已注入地表反照率蝴蝶效应微扰 (Tier 2) 至 512-bit 积分器。" % seq) if seq >= 0 else "[离线沙盒] 反照率微扰仅在联机 512-bit 服务端黑盒生效。"
			_append_log(msg)
			_show_toast(msg)
		6:
			if _pyramid_node != null and _pyramid_node.has_method("toggle_skylight"):
				_pyramid_node.call("toggle_skylight")
				var now_open := bool(_pyramid_node.get("skylight_open"))
				var msg := "朝歌金字塔顶盖正方形观星天窗已%s。" % ("滑开" if now_open else "闭合")
				_append_log("[PYRAMID] %s" % msg)
				_show_toast(msg)


func _on_connect_pressed() -> void:
	if _sky_rig == null:
		return
	var raw_url := _server_input.text.strip_edges() if _server_input != null else "172.16.0.128:9192"
	var handle := _handle_input.text.strip_edges() if _handle_input != null else "Hairen"
	var settle_idx := _settlement_option.selected if _settlement_option != null else 0
	var settle_id := "east-basin"
	if settle_idx >= 0 and settle_idx < SETTLEMENT_PRESETS.size():
		settle_id = str(SETTLEMENT_PRESETS[settle_idx]["id"])

	var normalized := SkyRigController.normalize_ws_url(raw_url)
	var ok := bool(_sky_rig.call("connect_with_identity", normalized, handle, settle_id))
	if ok:
		_append_log("[CONNECT] 正在以「%s」降临 %s -> %s" % [handle, settle_id, normalized])
		_show_toast("正在连接 %s ..." % normalized)
		set_drawer_open(false)
	else:
		var err := str(_sky_rig.call("get_last_error")) if _sky_rig.has_method("get_last_error") else "connect failed"
		_append_log("[CONNECT_ERR] 无法连接 %s: %s" % [normalized, err])
		_show_toast("连接失败: %s" % err)


func _on_sandbox_pressed() -> void:
	if _sky_rig != null and _sky_rig.has_method("enter_offline_sandbox"):
		_sky_rig.call("enter_offline_sandbox")
	_append_log("[SANDBOX] 已切换至离线天象沙盒漫游模式 (Civ #192 预演)。")
	_show_toast("已进入离线天象沙盒模式，按 [Tab] 随时重新连接服务器。")
	set_drawer_open(false)


func _on_check_updates_pressed() -> void:
	if _client_updater == null or not _client_updater.has_method("check_for_updates"):
		_append_log("[UPDATER] ClientUpdater 节点不可用。")
		return
	var raw_url := _server_input.text.strip_edges() if _server_input != null else ""
	var normalized := SkyRigController.normalize_ws_url(raw_url) if not raw_url.is_empty() else ""
	_pending_update_url = ""
	_pending_update_sha256 = ""
	_pending_update_filename = ""
	_verified_update_path = ""
	if _updater_action_btn != null:
		_updater_action_btn.disabled = true
		_updater_action_btn.text = "[ 下载并 SHA-256 校验更新 ]"
	if _updater_progress != null:
		_updater_progress.visible = false
		_updater_progress.value = 0.0
	if _updater_status_label != null:
		_updater_status_label.text = "正在优先查询游戏服 /api/version 与 /updates/，若不可用将自动回退 GitHub Releases..."
		_updater_status_label.add_theme_color_override("font_color", COL_BRASS)
	_client_updater.call("check_for_updates", normalized)


func _on_updater_action_pressed() -> void:
	if _client_updater == null:
		return
	if not _verified_update_path.is_empty():
		_client_updater.call("apply_or_reveal_verified_update", _verified_update_path)
		_append_log("[UPDATER] 已打开 SHA-256 校验通过的更新包目录: %s" % _verified_update_path)
		return
	if not _pending_update_url.is_empty():
		if _updater_progress != null:
			_updater_progress.visible = true
			_updater_progress.value = 0.0
		if _updater_action_btn != null:
			_updater_action_btn.disabled = true
		if _updater_status_label != null:
			_updater_status_label.text = "正在下载更新包并进行流式 SHA-256 校验..."
		_client_updater.call("download_and_verify_update", _pending_update_url, _pending_update_sha256, _pending_update_filename)


func _on_update_check_completed(result: Dictionary) -> void:
	var ok := bool(result.get("ok", false))
	var has_upd := bool(result.get("update_available", false))
	var latest := str(result.get("latest_version", ""))
	var source := str(result.get("source", "unknown"))
	_pending_update_filename = str(result.get("asset_filename", ""))

	if not ok:
		var err := str(result.get("error", "unknown error"))
		if _updater_status_label != null:
			_updater_status_label.text = "更新检查失败 (%s): %s" % [source, err]
			_updater_status_label.add_theme_color_override("font_color", COL_ALERT_RED)
		_append_log("[UPDATER] 检查失败 (%s): %s" % [source, err])
		return

	if not has_upd:
		if _updater_status_label != null:
			_updater_status_label.text = "已是最新版本 v%s (来源: %s)" % [ClientUpdater.CURRENT_CLIENT_VERSION, source]
			_updater_status_label.add_theme_color_override("font_color", COL_SIGNAL_OK)
		_append_log("[UPDATER] 已是最新版本 v%s (来源: %s)。" % [ClientUpdater.CURRENT_CLIENT_VERSION, source])
	else:
		_append_log("[UPDATER] 发现可用新版本 %s (来源: %s)。" % [latest, source])


func _on_update_available(
	latest_version: String,
	mandatory_protocol_upgrade: bool,
	download_url: String,
	expected_sha256: String,
	_release_notes: String
) -> void:
	_pending_update_url = download_url
	_pending_update_sha256 = expected_sha256
	_verified_update_path = ""
	var req_tag := " [强制协议升级]" if mandatory_protocol_upgrade else ""
	if _updater_status_label != null:
		_updater_status_label.text = "发现新版本 %s%s — 点击下方按钮下载并校验 SHA-256" % [latest_version, req_tag]
		_updater_status_label.add_theme_color_override("font_color", COL_BRASS)
	if _updater_action_btn != null:
		_updater_action_btn.disabled = download_url.is_empty()
		_updater_action_btn.text = "[ 下载并 SHA-256 校验更新 ]"


func _on_update_download_progress(bytes_downloaded: int, total_bytes: int) -> void:
	if _updater_progress == null:
		return
	_updater_progress.visible = true
	if total_bytes > 0:
		_updater_progress.value = clampf(float(bytes_downloaded) * 100.0 / float(total_bytes), 0.0, 100.0)
	if _updater_status_label != null:
		var dl_mb := float(bytes_downloaded) / 1048576.0
		if total_bytes > 0:
			var tot_mb := float(total_bytes) / 1048576.0
			_updater_status_label.text = "正在下载更新包: %.2f MB / %.2f MB" % [dl_mb, tot_mb]
		else:
			_updater_status_label.text = "正在下载更新包: %.2f MB" % dl_mb


func _on_update_verified_ready(local_archive_path: String, sha256_hex: String) -> void:
	_verified_update_path = local_archive_path
	if _updater_progress != null:
		_updater_progress.value = 100.0
	if _updater_status_label != null:
		_updater_status_label.text = "SHA-256 校验通过 (%s...)，可立即打开更新包。" % sha256_hex.substr(0, 12)
		_updater_status_label.add_theme_color_override("font_color", COL_SIGNAL_OK)
	if _updater_action_btn != null:
		_updater_action_btn.disabled = false
		_updater_action_btn.text = "[ 打开已校验更新包 ]"
	_append_log("[UPDATER] 下载并校验通过: %s (sha256=%s)" % [local_archive_path, sha256_hex.substr(0, 16)])


func _on_update_failed(reason: String) -> void:
	if _updater_status_label != null:
		_updater_status_label.text = "更新异常: %s" % reason
		_updater_status_label.add_theme_color_override("font_color", COL_ALERT_RED)
	if _updater_action_btn != null:
		_updater_action_btn.disabled = _pending_update_url.is_empty()
	_append_log("[UPDATER_ERR] %s" % reason)


func _on_walker_feedback(message: String) -> void:
	_append_log("[WORLD] %s" % message)
	_show_toast(message)


func _on_exit_settlement_requested() -> void:
	_append_log("[EXIT] 本轮文明已亮起红光 EXIT 洞门：在银色火焰般的夜空下，静候下一轮文明的火种从深层石碑中苏醒。")
	set_drawer_open(true)


func _on_epoch_transitioned(old_epoch: int, new_epoch: int) -> void:
	var line := "[EPOCH_SHIFT] 纪元更迭: Epoch #%d -> Epoch #%d" % [old_epoch, new_epoch]
	_append_log(line)
	_show_toast(line)


func _on_exit_portal_changed(active: bool) -> void:
	if active:
		var msg := "[EXIT] 巨石大殿洞门上方已亮起红光 EXIT 标志：该 EXIT 的就 EXIT 吧。"
		_append_log(msg)
		_show_toast(msg)


func _show_toast(message: String) -> void:
	if _toast_panel == null or _toast_label == null:
		return
	_toast_label.text = message
	_toast_panel.visible = true
	_toast_timer = 5.5


func _append_log(line: String) -> void:
	_log_lines.append(line)
	if _log_lines.size() > 80:
		_log_lines.pop_front()
	if _chronicle_log != null:
		_chronicle_log.text = "\n".join(PackedStringArray(_log_lines))


static func _format_era(raw: Variant) -> String:
	if raw is int or raw is float:
		return "恒纪元 STABLE" if int(raw) == 0 else "乱纪元 CHAOTIC"
	var s := str(raw).strip_edges().to_upper()
	if s.contains("CHAOTIC"):
		return "乱纪元 CHAOTIC"
	return "恒纪元 STABLE"


static func _format_catastrophe(raw: Variant) -> String:
	if raw is int or raw is float:
		match int(raw):
			1: return "永冻长夜"
			2: return "巨日烈焰"
			3: return "双日凌空"
			4: return "三日凌空"
			5: return "三日连珠"
			6: return "大撕裂"
			_: return ""
	match str(raw).strip_edges().to_upper():
		"ETERNAL_NIGHT": return "永冻长夜"
		"GIANT_SUN_INFERNO": return "巨日烈焰"
		"DUAL_SUN_ZENITH": return "双日凌空"
		"TRI_SOLAR_ZENITH": return "三日凌空"
		"TRI_SOLAR_SYZYGY": return "三日连珠"
		"GREAT_RIP": return "大撕裂"
		_: return ""


static func _format_snow_phase(raw: Variant) -> String:
	var phase := SkyRigController._parse_snow_phase(raw)
	match phase:
		1: return "初夜鹅毛水雪"
		2: return "十日干冰黑雪"
		3: return "二十日淡蓝固态氧氮云母雪"
		_: return "晴朗"


static func _extract_gravity(snap: Dictionary) -> Vector3:
	if snap.has("effective_gravity"):
		var gv: Variant = snap["effective_gravity"]
		if gv is Vector3:
			return gv as Vector3
		if gv is Array and (gv as Array).size() >= 3:
			var arr := gv as Array
			return Vector3(float(arr[0]), float(arr[1]), float(arr[2]))
	if snap.has("effective_gravity_vec"):
		var gva: Variant = snap["effective_gravity_vec"]
		if gva is Vector3:
			return gva as Vector3
		if gva is Array and (gva as Array).size() >= 3:
			var arr2 := gva as Array
			return Vector3(float(arr2[0]), float(arr2[1]), float(arr2[2]))
	return Vector3(0.0, -9.8, 0.0)
