extends CanvasLayer
class_name HudConsole

## Classical Chinese Guofeng HUD, Three-Fold Lacquer Folding Screen Console,
## Mozi Bronze Sighting Tube Reticle, Bamboo-Slip Decree Dock, and SHA-256
## Verified Auto-Updater UI for Civilization No. 192 (civ-192) v0.2.0.
## Inspired by Shang/Zhou gold-inlaid bronzeware, Warring States black-lacquer
## cinnabar screens, and Imperial Astronomical Bureau armillary instruments.
## Strictly enforces the 0-Emoji editorial policy and Book-1 Three-Body Game canon.

# ---------------------------------------------------------------------------
# Color Palette — 玄漆错金 · 殷商青铜朱砂色板
# ---------------------------------------------------------------------------
const COL_LACQUER_BG := Color(0.051, 0.041, 0.036, 0.92)       # 玄黑大漆 #0D0A09
const COL_EBONY_BG := Color(0.106, 0.086, 0.073, 0.94)         # 乌木案几 #1B1613
const COL_SLIP_BG := Color(0.082, 0.067, 0.056, 0.95)          # 深漆木简
const COL_SLIP_HOVER := Color(0.149, 0.118, 0.094, 0.98)       # 鎏金悬停
const COL_SLIP_PRESSED := Color(0.192, 0.145, 0.106, 1.0)      # 印泥按压
const COL_BRONZE_OUTER := Color(0.561, 0.420, 0.224, 1.0)      # 殷商古铜 #8F6B39
const COL_GOLD_INLAY := Color(0.784, 0.608, 0.329, 1.0)        # 错金泥金 #C89B54
const COL_GOLD_BRIGHT := Color(0.898, 0.757, 0.482, 1.0)       # 鎏金高光 #E5C17B
const COL_CINNABAR := Color(0.659, 0.196, 0.149, 1.0)          # 殷商朱砂 #A83226
const COL_CINNABAR_DARK := Color(0.455, 0.133, 0.102, 0.96)    # 沉朱漆底
const COL_CINNABAR_HOVER := Color(0.592, 0.176, 0.133, 0.98)   # 朱砂高亮
const COL_VERMILION := Color(0.820, 0.255, 0.196, 1.0)         # 赤朱大凶
const COL_JADE := Color(0.306, 0.541, 0.482, 1.0)              # 青铜苍玉 #4E8A7B
const COL_JADE_BRIGHT := Color(0.455, 0.725, 0.647, 1.0)       # 碧玉明辉
const COL_WHITE_JADE := Color(0.937, 0.902, 0.835, 1.0)        # 羊脂白玉 #EFE6D5
const COL_BAMBOO_MUTED := Color(0.675, 0.616, 0.537, 1.0)      # 竹简暗金 #AC9D89

const CLASSICAL_DIGITS := ["零", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖", "拾"]

const SETTLEMENT_PRESETS := [
	{"id": "east-basin", "label": "东土 · 朝歌王畿"},
	{"id": "west-rift", "label": "西荒 · 裂谷深渊"},
	{"id": "polar-abyss", "label": "北冥 · 极渊寒井"},
]

const CANONICAL_STELES := [
	{
		"tier": 3,
		"rank_cn": "叁阶",
		"title": "飞星偏振天道碑",
		"payload": "Three suns execute chaotic three-body orbits; beyond critical distance solar corona turns transparent into a flying star.",
	},
	{
		"tier": 5,
		"rank_cn": "伍阶",
		"title": "秦一号微积分碑",
		"payload": "Differential motion equations computed by thirty million Qin-1 human-column logic gates across CPU, memory, and cavalry bus.",
	},
	{
		"tier": 7,
		"rank_cn": "柒阶",
		"title": "一九二号巨摆证伪碑",
		"payload": "Civ #192 Giant Pendulum theorem: positive Lyapunov exponent proves the three-body calendar unsolvable; eleven of twelve planets lost.",
	},
	{
		"tier": 9,
		"rank_cn": "玖阶",
		"title": "三体远征千舰星阵碑",
		"payload": "Final objective changed: assemble 1000 starships in a 30x30 synchronous-orbit square star array and ignite toward a single-star system.",
	},
]

# ---------------------------------------------------------------------------
# Procedural Guofeng Vector Ornament Inner Classes
# ---------------------------------------------------------------------------

class GuofengFrameOverlay extends Control:
	var outer_color: Color = Color(0.561, 0.420, 0.224, 0.96)
	var inlay_color: Color = Color(0.784, 0.608, 0.329, 0.55)
	var rivet_color: Color = Color(0.898, 0.757, 0.482, 0.88)
	var corner_size: float = 18.0
	var draw_inner_hairline: bool = true
	var draw_fretwork: bool = true
	var draw_mid_rivets: bool = true
	var draw_top_glow: bool = false

	func _init() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		set_anchors_preset(Control.PRESET_FULL_RECT)

	func _draw() -> void:
		var w: float = size.x
		var h: float = size.y
		if w < 12.0 or h < 12.0:
			return

		# Subtle warm gold lacquer sheen along the top bevel
		if draw_top_glow:
			draw_line(
				Vector2(10.0, 2.5),
				Vector2(w - 10.0, 2.5),
				Color(rivet_color.r, rivet_color.g, rivet_color.b, 0.22),
				2.0,
				true
			)

		# 1. 玄漆错金双线外框: 1.5px antique bronze outer + 4.5px inset 1.0px gold inlay
		draw_rect(Rect2(0.75, 0.75, w - 1.5, h - 1.5), outer_color, false, 1.5)
		if draw_inner_hairline and w > 24.0 and h > 20.0:
			draw_rect(Rect2(4.5, 4.5, w - 9.0, h - 9.0), inlay_color, false, 1.0)

		# 2. 四角回纹角花 (Classical Chinese Meander / Fretwork Corner Brackets)
		if draw_fretwork:
			var cs: float = minf(corner_size, minf(w * 0.32, h * 0.38))
			if cs >= 6.0:
				_draw_meander_corner(Vector2(2.0, 2.0), 1.0, 1.0, cs)
				_draw_meander_corner(Vector2(w - 2.0, 2.0), -1.0, 1.0, cs)
				_draw_meander_corner(Vector2(2.0, h - 2.0), 1.0, -1.0, cs)
				_draw_meander_corner(Vector2(w - 2.0, h - 2.0), -1.0, -1.0, cs)

		# 3. 菱形错金铜钉 (Diamond bronze rivets at mid-axis)
		if draw_mid_rivets and w >= 120.0 and h >= 36.0:
			var mid_x: float = w * 0.5
			_draw_diamond(Vector2(mid_x, 4.5), 3.4, rivet_color)
			_draw_diamond(Vector2(mid_x, h - 4.5), 3.4, rivet_color)
			if h >= 140.0:
				var mid_y: float = h * 0.5
				_draw_diamond(Vector2(4.5, mid_y), 3.0, inlay_color)
				_draw_diamond(Vector2(w - 4.5, mid_y), 3.0, inlay_color)

	func _draw_meander_corner(origin: Vector2, sx: float, sy: float, cs: float) -> void:
		var gold := Color(rivet_color.r, rivet_color.g, rivet_color.b, 0.92)
		# Outer bold bronze L-bracket
		var outer_pts := PackedVector2Array([
			origin + Vector2(sx * cs, 0.0),
			origin,
			origin + Vector2(0.0, sy * cs),
		])
		draw_polyline(outer_pts, gold, 2.0, true)

		# Inner spiral square fretwork (回纹)
		if cs >= 11.0:
			var s1: float = cs * 0.34
			var s2: float = cs * 0.68
			var s3: float = cs * 0.50
			var spiral_a := PackedVector2Array([
				origin + Vector2(sx * s2, sy * s1),
				origin + Vector2(sx * s1, sy * s1),
				origin + Vector2(sx * s1, sy * s2),
				origin + Vector2(sx * s3, sy * s2),
				origin + Vector2(sx * s3, sy * s3),
			])
			draw_polyline(spiral_a, inlay_color, 1.2, true)
			# Corner accent rivet
			_draw_diamond(origin + Vector2(sx * (s1 * 0.55), sy * (s1 * 0.55)), 1.8, gold)

	func _draw_diamond(center: Vector2, radius: float, col: Color) -> void:
		var pts := PackedVector2Array([
			center + Vector2(0.0, -radius),
			center + Vector2(radius, 0.0),
			center + Vector2(0.0, radius),
			center + Vector2(-radius, 0.0),
		])
		draw_colored_polygon(pts, col)


class GuofengDivider extends Control:
	var line_color: Color = Color(0.561, 0.420, 0.224, 0.78)
	var gold_color: Color = Color(0.898, 0.757, 0.482, 0.92)

	func _init() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		custom_minimum_size = Vector2(0.0, 12.0)
		size_flags_horizontal = Control.SIZE_EXPAND_FILL

	func _draw() -> void:
		var w: float = size.x
		var cy: float = size.y * 0.5
		if w < 30.0:
			return
		var mid: float = w * 0.5
		var span: float = minf(26.0, w * 0.16)

		# Tapered outer bronze rules
		draw_line(Vector2(2.0, cy), Vector2(mid - span, cy), Color(line_color.r, line_color.g, line_color.b, 0.45), 1.0, true)
		draw_line(Vector2(mid + span, cy), Vector2(w - 2.0, cy), Color(line_color.r, line_color.g, line_color.b, 0.45), 1.0, true)

		# Symmetrical cloud-scroll brackets flanking center diamond
		var left_hook := PackedVector2Array([
			Vector2(mid - span, cy),
			Vector2(mid - span * 0.55, cy - 3.0),
			Vector2(mid - 7.5, cy),
			Vector2(mid - span * 0.55, cy + 3.0),
			Vector2(mid - span, cy),
		])
		var right_hook := PackedVector2Array([
			Vector2(mid + span, cy),
			Vector2(mid + span * 0.55, cy - 3.0),
			Vector2(mid + 7.5, cy),
			Vector2(mid + span * 0.55, cy + 3.0),
			Vector2(mid + span, cy),
		])
		draw_polyline(left_hook, line_color, 1.1, true)
		draw_polyline(right_hook, line_color, 1.1, true)

		# Central gold-inlaid bronze rivet
		var pts := PackedVector2Array([
			Vector2(mid, cy - 4.0),
			Vector2(mid + 4.5, cy),
			Vector2(mid, cy + 4.0),
			Vector2(mid - 4.5, cy),
		])
		draw_colored_polygon(pts, gold_color)


class CinnabarSealControl extends Control:
	var seal_text: String = "司天"
	var seal_bg: Color = Color(0.659, 0.196, 0.149, 1.0)
	var ink_color: Color = Color(0.937, 0.902, 0.835, 1.0)
	var seal_font: Font = null

	func _init(
		text: String = "司天",
		stamp_size: float = 34.0,
		bg: Color = Color(0.659, 0.196, 0.149, 1.0),
		font: Font = null
	) -> void:
		seal_text = text
		seal_bg = bg
		seal_font = font
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		custom_minimum_size = Vector2(stamp_size, stamp_size)
		size_flags_horizontal = Control.SIZE_SHRINK_CENTER
		size_flags_vertical = Control.SIZE_SHRINK_CENTER

	func set_seal(text: String, bg: Color) -> void:
		if seal_text == text and seal_bg.is_equal_approx(bg):
			return
		seal_text = text
		seal_bg = bg
		queue_redraw()

	func _draw() -> void:
		var w: float = size.x
		var h: float = size.y
		if w < 14.0 or h < 14.0:
			return

		# Vermilion / Jade stone stamp body
		draw_rect(Rect2(1.0, 1.0, w - 2.0, h - 2.0), seal_bg, true)
		# Subtle dark stone bevel edge
		draw_rect(Rect2(0.5, 0.5, w - 1.0, h - 1.0), Color(0.05, 0.03, 0.02, 0.65), false, 1.0)
		# Double white-jade inner seal frame
		draw_rect(Rect2(3.0, 3.0, w - 6.0, h - 6.0), Color(ink_color.r, ink_color.g, ink_color.b, 0.88), false, 1.2)
		if w >= 32.0:
			draw_rect(Rect2(5.2, 5.2, w - 10.4, h - 10.4), Color(ink_color.r, ink_color.g, ink_color.b, 0.35), false, 0.8)

		var fnt: Font = seal_font if seal_font != null else get_theme_default_font()
		if fnt == null or seal_text.is_empty():
			return

		var n: int = seal_text.length()
		if n == 1:
			var fs1: int = int(clampf(w * 0.52, 11.0, 22.0))
			_draw_centered_char(fnt, seal_text, Vector2(w * 0.5, h * 0.5), fs1)
		elif n == 2:
			# Two-character seal stacked vertically in classical tablet style
			var fs2: int = int(clampf(h * 0.36, 10.0, 17.0))
			_draw_centered_char(fnt, seal_text.substr(0, 1), Vector2(w * 0.5, h * 0.30), fs2)
			_draw_centered_char(fnt, seal_text.substr(1, 1), Vector2(w * 0.5, h * 0.71), fs2)
		else:
			# Classical 4-character 2x2 seal layout (top-right -> bottom-right -> top-left -> bottom-left)
			var fs4: int = int(clampf(w * 0.31, 9.0, 15.0))
			var c0 := seal_text.substr(0, 1)
			var c1 := seal_text.substr(1, 1) if n > 1 else ""
			var c2 := seal_text.substr(2, 1) if n > 2 else ""
			var c3 := seal_text.substr(3, 1) if n > 3 else ""
			_draw_centered_char(fnt, c0, Vector2(w * 0.68, h * 0.32), fs4)
			_draw_centered_char(fnt, c1, Vector2(w * 0.68, h * 0.70), fs4)
			_draw_centered_char(fnt, c2, Vector2(w * 0.32, h * 0.32), fs4)
			_draw_centered_char(fnt, c3, Vector2(w * 0.32, h * 0.70), fs4)

	func _draw_centered_char(fnt: Font, ch: String, center: Vector2, fs: int) -> void:
		if ch.is_empty():
			return
		var sz: Vector2 = fnt.get_string_size(ch, HORIZONTAL_ALIGNMENT_LEFT, -1.0, fs)
		var ascent: float = fnt.get_ascent(fs)
		var descent: float = fnt.get_descent(fs)
		var pos := Vector2(center.x - sz.x * 0.5, center.y + (ascent - descent) * 0.5)
		draw_string(fnt, pos, ch, HORIZONTAL_ALIGNMENT_LEFT, -1.0, fs, ink_color)


class MoziReticleOverlay extends Control:
	const BAGUA_NAMES := ["乾", "兑", "离", "震", "巽", "坎", "艮", "坤"]
	var zoomed: bool = false
	var omen_active: bool = false
	var pulse_phase: float = 0.0
	var dial_font: Font = null

	func _init() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE

	func set_reticle_state(is_zoomed: bool, is_omen: bool, phase: float) -> void:
		var needs_redraw := (zoomed != is_zoomed) or (omen_active != is_omen) or is_zoomed or is_omen
		zoomed = is_zoomed
		omen_active = is_omen
		pulse_phase = phase
		if needs_redraw:
			queue_redraw()

	func _draw() -> void:
		var c: Vector2 = size * 0.5
		var gold := Color(0.898, 0.757, 0.482, 0.85)
		var bronze := Color(0.784, 0.608, 0.329, 0.68)
		var alert := Color(0.820, 0.255, 0.196, 0.72 + 0.24 * sin(pulse_phase * 5.0))
		var primary := alert if omen_active else gold

		# Delicate center bronze aiming crosshair (always shown when screen is closed)
		var gap: float = 7.0
		var arm: float = 16.0 if not zoomed else 46.0
		draw_line(c + Vector2(-arm, 0.0), c + Vector2(-gap, 0.0), primary, 1.4, true)
		draw_line(c + Vector2(gap, 0.0), c + Vector2(arm, 0.0), primary, 1.4, true)
		draw_line(c + Vector2(0.0, -arm), c + Vector2(0.0, -gap), primary, 1.4, true)
		draw_line(c + Vector2(0.0, gap), c + Vector2(0.0, arm), primary, 1.4, true)
		draw_arc(c, 3.2, 0.0, TAU, 16, primary, 1.1, true)

		if not zoomed:
			return

		# Mozi Bronze Sighting Tube: Concentric Armillary Rings + 28-Mansion Graduation + Bagua Octagon
		var r_outer: float = 172.0
		var r_grad: float = 154.0
		var r_inner: float = 122.0
		var ring_col := alert if omen_active else bronze

		draw_arc(c, r_outer, 0.0, TAU, 72, ring_col, 2.0, true)
		draw_arc(c, r_grad, 0.0, TAU, 72, Color(gold.r, gold.g, gold.b, 0.45), 1.0, true)
		draw_arc(c, r_inner, 0.0, TAU, 64, Color(bronze.r, bronze.g, bronze.b, 0.42), 1.2, true)

		# Octagonal classical bronze frame outside the circular aperture
		var oct_pts := PackedVector2Array()
		for k in range(9):
			var ang: float = (float(k) * TAU / 8.0) + (PI / 8.0)
			oct_pts.append(c + Vector2(cos(ang), sin(ang)) * (r_outer + 11.0))
		draw_polyline(oct_pts, Color(bronze.r, bronze.g, bronze.b, 0.55), 1.3, true)

		# 28 Lunar Mansion graduation ticks (二十八宿刻度)
		for m in range(28):
			var ang_m: float = float(m) * TAU / 28.0 - PI * 0.5
			var dir := Vector2(cos(ang_m), sin(ang_m))
			var is_major := (m % 7) == 0
			var r0: float = r_grad - (9.0 if is_major else 4.5)
			var r1: float = r_outer - 2.0
			draw_line(c + dir * r0, c + dir * r1, primary if is_major else Color(gold.r, gold.g, gold.b, 0.52), 1.5 if is_major else 1.0, true)

		# Stadia graduation notches along sighting hairlines
		for step in [24.0, 40.0, 68.0, 96.0]:
			var tick: float = 3.5 if step < 60.0 else 5.0
			draw_line(c + Vector2(step, -tick), c + Vector2(step, tick), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)
			draw_line(c + Vector2(-step, -tick), c + Vector2(-step, tick), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)
			draw_line(c + Vector2(-tick, step), c + Vector2(tick, step), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)
			draw_line(c + Vector2(-tick, -step), c + Vector2(tick, -step), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)

		# Eight Bagua directional glyphs (先天八卦方位)
		var fnt: Font = dial_font if dial_font != null else get_theme_default_font()
		if fnt != null:
			var fs: int = 12
			for b in range(8):
				var ang_b: float = float(b) * TAU / 8.0 - PI * 0.5
				var pos_center := c + Vector2(cos(ang_b), sin(ang_b)) * (r_grad - 18.0)
				var ch: String = BAGUA_NAMES[b]
				var sz: Vector2 = fnt.get_string_size(ch, HORIZONTAL_ALIGNMENT_LEFT, -1.0, fs)
				var asc: float = fnt.get_ascent(fs)
				var desc: float = fnt.get_descent(fs)
				draw_string(
					fnt,
					Vector2(pos_center.x - sz.x * 0.5, pos_center.y + (asc - desc) * 0.5),
					ch,
					HORIZONTAL_ALIGNMENT_LEFT,
					-1.0,
					fs,
					Color(gold.r, gold.g, gold.b, 0.78)
				)


# ---------------------------------------------------------------------------
# Exported Scene NodePaths (100% compatible with main_world.tscn)
# ---------------------------------------------------------------------------
@export_node_path("Node3D") var sky_rig_path: NodePath
@export_node_path("Node") var client_updater_path: NodePath
@export_node_path("CharacterBody3D") var walker_path: NodePath
@export_node_path("Node3D") var pyramid_path: NodePath
@export_node_path("Node3D") var monuments_path: NodePath
@export_node_path("Node") var soundscape_path: NodePath

var _sky_rig: Node = null
var _client_updater: Node = null
var _walker: Node = null
var _pyramid_node: Node = null
var _monuments_node: Node = null
var _soundscape_node: Node = null

# Classical Chinese SystemFonts & Theme
var _serif_title_font: SystemFont = null
var _classic_body_font: SystemFont = null
var _ui_theme: Theme = null

# Runtime HUD state
var _drawer_open: bool = true
var _stele_cycle_index: int = 0
var _forecast_precision_bits: int = 16
var _last_forecast: Dictionary = {}
var _last_pioneer_greeting: String = ""
var _active_tech_era_cn: String = "先秦青铜世"
var _active_sage_cn: String = "周文王执政"
var _toast_timer: float = 0.0
var _poll_accum: float = 0.0
var _pulse_time: float = 0.0
var _last_logged_error: String = ""
var _log_lines: Array[String] = []

var _pending_update_url: String = ""
var _pending_update_sha256: String = ""
var _pending_update_filename: String = ""
var _verified_update_path: String = ""

# Top Celestial Astrolabe Banner widgets
var _root_control: Control = null
var _era_seal: CinnabarSealControl = null
var _civ_title_label: Label = null
var _era_sub_label: Label = null
var _stars_primary_label: Label = null
var _omen_badge_panel: PanelContainer = null
var _omen_badge_label: Label = null
var _sky_phase_label: Label = null
var _thermal_line_label: Label = null
var _gravity_line_label: Label = null
var _exodus_top_label: Label = null
var _net_top_label: Label = null

# Center reticle & inspection widgets
var _reticle_overlay: MoziReticleOverlay = null
var _prompt_panel: PanelContainer = null
var _prompt_label: Label = null
var _inspector_panel: PanelContainer = null
var _inspector_title_label: Label = null
var _inspector_label: Label = null

# Bottom Bamboo-Slip Decree Dock widgets
var _toast_panel: PanelContainer = null
var _toast_label: Label = null
var _forecast_btn: Button = null
var _exodus_btn: Button = null
var _mute_btn: Button = null

# Three-Fold Lacquer Folding Screen widgets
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
var _pioneer_banner_label: Label = null
var _chronicle_log: RichTextLabel = null


func _ready() -> void:
	layer = 10
	_init_guofeng_fonts_and_theme()
	_resolve_refs()
	_build_ui()
	_bind_signals()
	_append_log("【司天启奏】第 192 号文明浑天观星案已备妥，五百一十二位天道黑盒静候钦命。")
	_append_log("【驿路指引】默认司天驿站：172.16.0.128:9192 — 择「执圭入世」降临九州，或择「独步荒原」离线观星。")
	set_drawer_open(true)


func _init_guofeng_fonts_and_theme() -> void:
	_serif_title_font = SystemFont.new()
	_serif_title_font.font_names = PackedStringArray([
		"STZhongsong",
		"Songti SC",
		"Noto Serif CJK SC",
		"Source Han Serif SC",
		"KaiTi",
		"STKaiti",
		"SimSun",
		"Microsoft YaHei",
	])
	_serif_title_font.font_weight = 600
	_serif_title_font.antialiasing = TextServer.FONT_ANTIALIASING_GRAY
	_serif_title_font.subpixel_positioning = TextServer.SUBPIXEL_POSITIONING_AUTO

	_classic_body_font = SystemFont.new()
	_classic_body_font.font_names = PackedStringArray([
		"KaiTi",
		"Kaiti SC",
		"STKaiti",
		"STZhongsong",
		"Songti SC",
		"SimSun",
		"Microsoft YaHei",
	])
	_classic_body_font.font_weight = 400
	_classic_body_font.antialiasing = TextServer.FONT_ANTIALIASING_GRAY
	_classic_body_font.subpixel_positioning = TextServer.SUBPIXEL_POSITIONING_AUTO

	_ui_theme = Theme.new()
	_ui_theme.default_font = _classic_body_font
	_ui_theme.default_font_size = 14

	for ctrl_type in ["Label", "Button", "OptionButton", "LineEdit", "RichTextLabel", "PopupMenu"]:
		_ui_theme.set_font("font", ctrl_type, _classic_body_font)

	_ui_theme.set_font("normal_font", "RichTextLabel", _classic_body_font)
	_ui_theme.set_font("bold_font", "RichTextLabel", _serif_title_font)

	# Style OptionButton dropdown PopupMenu in matching black lacquer & bronze
	var popup_bg := _make_flat_style(COL_EBONY_BG, COL_BRONZE_OUTER, 6, 6, 1)
	var popup_hover := _make_flat_style(COL_SLIP_HOVER, COL_GOLD_INLAY, 6, 4, 1)
	_ui_theme.set_stylebox("panel", "PopupMenu", popup_bg)
	_ui_theme.set_stylebox("hover", "PopupMenu", popup_hover)
	_ui_theme.set_color("font_color", "PopupMenu", COL_WHITE_JADE)
	_ui_theme.set_color("font_hover_color", "PopupMenu", COL_GOLD_BRIGHT)
	_ui_theme.set_color("font_accelerator_color", "PopupMenu", COL_BAMBOO_MUTED)
	_ui_theme.set_font_size("font_size", "PopupMenu", 13)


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
	if not soundscape_path.is_empty():
		_soundscape_node = get_node_or_null(soundscape_path)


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
	_root_control.theme = _ui_theme
	add_child(_root_control)

	_build_top_astrolabe_banner()
	_build_center_mozi_reticle()
	_build_bottom_decree_dock()
	_build_lacquer_folding_screen()


# ---------------------------------------------------------------------------
# Zone 1: Top Celestial Astrolabe Banner (司天监 · 浑天星晷横卷)
# ---------------------------------------------------------------------------
func _build_top_astrolabe_banner() -> void:
	var beam := _create_framed_panel(COL_LACQUER_BG, 16, 10, 14.0, true, true, true)
	beam.name = "TopTelemetryBar"
	beam.anchor_left = 0.0
	beam.anchor_top = 0.0
	beam.anchor_right = 1.0
	beam.anchor_bottom = 0.0
	beam.offset_left = 14.0
	beam.offset_top = 10.0
	beam.offset_right = -14.0
	beam.offset_bottom = 94.0
	beam.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(beam)

	var content_margin := beam.get_node("ContentMargin") as MarginContainer
	content_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE

	var plaques := HBoxContainer.new()
	plaques.add_theme_constant_override("separation", 14)
	plaques.mouse_filter = Control.MOUSE_FILTER_IGNORE
	content_margin.add_child(plaques)

	# Plaque 1: 纪元玉牌 (Era Jade/Cinnabar Seal + Civilization Title & Sage)
	var p1 := HBoxContainer.new()
	p1.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p1.size_flags_stretch_ratio = 1.05
	p1.add_theme_constant_override("separation", 10)
	p1.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p1)

	_era_seal = CinnabarSealControl.new("恒纪", 42.0, COL_JADE, _serif_title_font)
	p1.add_child(_era_seal)

	var p1_text := VBoxContainer.new()
	p1_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p1_text.alignment = BoxContainer.ALIGNMENT_CENTER
	p1_text.add_theme_constant_override("separation", 2)
	p1_text.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p1.add_child(p1_text)

	_civ_title_label = Label.new()
	_civ_title_label.add_theme_font_override("font", _serif_title_font)
	_civ_title_label.add_theme_font_size_override("font_size", 17)
	_civ_title_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	_civ_title_label.text = "第 一九二 号文明"
	p1_text.add_child(_civ_title_label)

	_era_sub_label = Label.new()
	_era_sub_label.add_theme_font_size_override("font_size", 12)
	_era_sub_label.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	_era_sub_label.text = "先秦青铜世 · 周文王执政 · 东土朝歌"
	p1_text.add_child(_era_sub_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Plaque 2: 三体天象仪 (True Suns + Flying Stars + Omen Seal + Sky Phase)
	var p2 := VBoxContainer.new()
	p2.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p2.size_flags_stretch_ratio = 1.05
	p2.alignment = BoxContainer.ALIGNMENT_CENTER
	p2.add_theme_constant_override("separation", 3)
	p2.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p2)

	var p2_top := HBoxContainer.new()
	p2_top.add_theme_constant_override("separation", 8)
	p2_top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p2.add_child(p2_top)

	_stars_primary_label = Label.new()
	_stars_primary_label.add_theme_font_override("font", _serif_title_font)
	_stars_primary_label.add_theme_font_size_override("font_size", 15)
	_stars_primary_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_stars_primary_label.text = "真阳 壹  ·  飞星 贰"
	p2_top.add_child(_stars_primary_label)

	_omen_badge_panel = PanelContainer.new()
	_omen_badge_panel.visible = false
	_omen_badge_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_omen_badge_panel.add_theme_stylebox_override("panel", _make_flat_style(COL_CINNABAR, COL_GOLD_BRIGHT, 6, 1, 1))
	p2_top.add_child(_omen_badge_panel)

	_omen_badge_label = Label.new()
	_omen_badge_label.add_theme_font_override("font", _serif_title_font)
	_omen_badge_label.add_theme_font_size_override("font_size", 12)
	_omen_badge_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_omen_badge_label.text = "「飞星不动 · 灾变大凶」"
	_omen_badge_panel.add_child(_omen_badge_label)

	_sky_phase_label = Label.new()
	_sky_phase_label.add_theme_font_size_override("font_size", 12)
	_sky_phase_label.add_theme_color_override("font_color", COL_GOLD_INLAY)
	_sky_phase_label.text = "天象：晴空朗日  ·  算历：尚未编纂"
	p2.add_child(_sky_phase_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Plaque 3: 寒暑圭表与潮汐 (Thermal Gnomon + Radiative Flux + Gravity + Hourglass)
	var p3 := VBoxContainer.new()
	p3.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p3.size_flags_stretch_ratio = 1.25
	p3.alignment = BoxContainer.ALIGNMENT_CENTER
	p3.add_theme_constant_override("separation", 3)
	p3.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p3)

	_thermal_line_label = Label.new()
	_thermal_line_label.add_theme_font_size_override("font_size", 13)
	_thermal_line_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_thermal_line_label.text = "寒暑：+0.9 °C (274 K)  ·  日晷辐照：1361 W/m²"
	p3.add_child(_thermal_line_label)

	_gravity_line_label = Label.new()
	_gravity_line_label.add_theme_font_size_override("font_size", 12)
	_gravity_line_label.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	_gravity_line_label.text = "坤舆重力：9.80 m/s²  ·  更漏流速：一倍常速"
	p3.add_child(_gravity_line_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Plaque 4: 远征与司天驿站 (Exodus Array + Steles + Network Status + Controls)
	var p4 := VBoxContainer.new()
	p4.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p4.size_flags_stretch_ratio = 1.20
	p4.alignment = BoxContainer.ALIGNMENT_CENTER
	p4.add_theme_constant_override("separation", 3)
	p4.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p4)

	_exodus_top_label = Label.new()
	_exodus_top_label.add_theme_font_size_override("font_size", 13)
	_exodus_top_label.add_theme_color_override("font_color", COL_GOLD_INLAY)
	_exodus_top_label.text = "远征星阵：300 / 1000 舰  ·  残碑：已掘 2 / 待掘 3"
	p4.add_child(_exodus_top_label)

	_net_top_label = Label.new()
	_net_top_label.add_theme_font_size_override("font_size", 12)
	_net_top_label.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	_net_top_label.text = "独步演武  ·  [Tab] 启闭屏风案几  ·  [M] 礼乐"
	p4.add_child(_net_top_label)


# ---------------------------------------------------------------------------
# Zone 2: Center Mozi Sighting Tube Reticle & Celestial Examination Slip
# ---------------------------------------------------------------------------
func _build_center_mozi_reticle() -> void:
	_reticle_overlay = MoziReticleOverlay.new()
	_reticle_overlay.name = "MoziReticleOverlay"
	_reticle_overlay.dial_font = _serif_title_font
	_reticle_overlay.anchor_left = 0.5
	_reticle_overlay.anchor_top = 0.5
	_reticle_overlay.anchor_right = 0.5
	_reticle_overlay.anchor_bottom = 0.5
	_reticle_overlay.offset_left = -200.0
	_reticle_overlay.offset_top = -200.0
	_reticle_overlay.offset_right = 200.0
	_reticle_overlay.offset_bottom = 200.0
	_root_control.add_child(_reticle_overlay)

	# Contextual [E] interaction tablet below center
	_prompt_panel = _create_framed_panel(COL_LACQUER_BG, 14, 7, 10.0, true, false, false)
	_prompt_panel.name = "InteractionPrompt"
	_prompt_panel.visible = false
	_prompt_panel.anchor_left = 0.5
	_prompt_panel.anchor_top = 0.5
	_prompt_panel.anchor_right = 0.5
	_prompt_panel.anchor_bottom = 0.5
	_prompt_panel.offset_left = -290.0
	_prompt_panel.offset_top = 66.0
	_prompt_panel.offset_right = 290.0
	_prompt_panel.offset_bottom = 110.0
	_prompt_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_prompt_panel)

	var prompt_margin := _prompt_panel.get_node("ContentMargin") as MarginContainer
	prompt_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var prompt_row := HBoxContainer.new()
	prompt_row.alignment = BoxContainer.ALIGNMENT_CENTER
	prompt_row.add_theme_constant_override("separation", 10)
	prompt_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	prompt_margin.add_child(prompt_row)

	var e_seal := CinnabarSealControl.new("格物", 30.0, COL_CINNABAR, _serif_title_font)
	prompt_row.add_child(e_seal)

	_prompt_label = Label.new()
	_prompt_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_prompt_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_prompt_label.add_theme_font_size_override("font_size", 14)
	_prompt_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	prompt_row.add_child(_prompt_label)

	# Star Examination Jade Slip (星辰考据玉简) to the right of the reticle
	_inspector_panel = _create_framed_panel(COL_LACQUER_BG, 14, 12, 13.0, true, true, true)
	_inspector_panel.name = "StarInspectorPanel"
	_inspector_panel.visible = false
	_inspector_panel.anchor_left = 0.5
	_inspector_panel.anchor_top = 0.5
	_inspector_panel.anchor_right = 0.5
	_inspector_panel.anchor_bottom = 0.5
	_inspector_panel.offset_left = 200.0
	_inspector_panel.offset_top = -114.0
	_inspector_panel.offset_right = 496.0
	_inspector_panel.offset_bottom = 114.0
	_inspector_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_inspector_panel)

	var insp_margin := _inspector_panel.get_node("ContentMargin") as MarginContainer
	insp_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var insp_vbox := VBoxContainer.new()
	insp_vbox.add_theme_constant_override("separation", 6)
	insp_vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	insp_margin.add_child(insp_vbox)

	var insp_hdr := HBoxContainer.new()
	insp_hdr.add_theme_constant_override("separation", 8)
	insp_hdr.mouse_filter = Control.MOUSE_FILTER_IGNORE
	insp_vbox.add_child(insp_hdr)

	insp_hdr.add_child(CinnabarSealControl.new("观象", 32.0, COL_CINNABAR, _serif_title_font))

	_inspector_title_label = Label.new()
	_inspector_title_label.add_theme_font_override("font", _serif_title_font)
	_inspector_title_label.add_theme_font_size_override("font_size", 15)
	_inspector_title_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	_inspector_title_label.text = "墨子玉衡窥管 · 星辰考据"
	insp_hdr.add_child(_inspector_title_label)

	insp_vbox.add_child(GuofengDivider.new())

	_inspector_label = Label.new()
	_inspector_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_inspector_label.add_theme_font_size_override("font_size", 13)
	_inspector_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	insp_vbox.add_child(_inspector_label)


# ---------------------------------------------------------------------------
# Zone 3: Bottom Tiger-Tally & Bamboo-Slip Decree Dock (大秦虎符 · 司天政令木简)
# ---------------------------------------------------------------------------
func _build_bottom_decree_dock() -> void:
	_toast_panel = _create_framed_panel(COL_EBONY_BG, 16, 7, 9.0, true, false, false)
	_toast_panel.name = "ToastPanel"
	_toast_panel.visible = false
	_toast_panel.anchor_left = 0.5
	_toast_panel.anchor_top = 1.0
	_toast_panel.anchor_right = 0.5
	_toast_panel.anchor_bottom = 1.0
	_toast_panel.offset_left = -460.0
	_toast_panel.offset_top = -156.0
	_toast_panel.offset_right = 460.0
	_toast_panel.offset_bottom = -114.0
	_toast_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_toast_panel)

	var toast_margin := _toast_panel.get_node("ContentMargin") as MarginContainer
	toast_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toast_label = Label.new()
	_toast_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_toast_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	_toast_label.add_theme_font_size_override("font_size", 13)
	_toast_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	toast_margin.add_child(_toast_label)

	var dock := _create_framed_panel(COL_LACQUER_BG, 14, 9, 14.0, true, true, true)
	dock.name = "BottomDecreeBar"
	dock.anchor_left = 0.5
	dock.anchor_top = 1.0
	dock.anchor_right = 0.5
	dock.anchor_bottom = 1.0
	dock.offset_left = -610.0
	dock.offset_top = -106.0
	dock.offset_right = 610.0
	dock.offset_bottom = -10.0
	_root_control.add_child(dock)

	var dock_margin := dock.get_node("ContentMargin") as MarginContainer
	var dock_hbox := HBoxContainer.new()
	dock_hbox.add_theme_constant_override("separation", 10)
	dock_margin.add_child(dock_hbox)

	# Left Imperial Tiger-Tally Seal
	var tally_box := VBoxContainer.new()
	tally_box.alignment = BoxContainer.ALIGNMENT_CENTER
	tally_box.add_theme_constant_override("separation", 4)
	dock_hbox.add_child(tally_box)
	tally_box.add_child(CinnabarSealControl.new("虎符", 36.0, COL_CINNABAR, _serif_title_font))
	var tally_lbl := Label.new()
	tally_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	tally_lbl.add_theme_font_override("font", _serif_title_font)
	tally_lbl.add_theme_font_size_override("font_size", 11)
	tally_lbl.add_theme_color_override("font_color", COL_GOLD_INLAY)
	tally_lbl.text = "司天政令"
	tally_box.add_child(tally_lbl)

	dock_hbox.add_child(_make_vertical_bronze_rule())

	# Center 2x5 Carved Bamboo-Slip Decrees (壹 through 拾)
	var slips_vbox := VBoxContainer.new()
	slips_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slips_vbox.alignment = BoxContainer.ALIGNMENT_CENTER
	slips_vbox.add_theme_constant_override("separation", 7)
	dock_hbox.add_child(slips_vbox)

	var row1 := HBoxContainer.new()
	row1.alignment = BoxContainer.ALIGNMENT_CENTER
	row1.add_theme_constant_override("separation", 7)
	slips_vbox.add_child(row1)

	var decrees_row1 := [
		{"text": "[1] 壹 · 脱水入仓", "idx": 1},
		{"text": "[2] 贰 · 春水浸泡", "idx": 2},
		{"text": "[3] 叁 · 勒石刻碑", "idx": 3},
		{"text": "[4] 肆 · 秦阵算历", "idx": 4},
		{"text": "[5] 伍 · 山河微扰", "idx": 5},
	]
	for item in decrees_row1:
		var btn := _make_slip_button(str(item["text"]), false)
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var d_idx := int(item["idx"])
		btn.pressed.connect(_execute_decree.bind(d_idx))
		row1.add_child(btn)

	var row2 := HBoxContainer.new()
	row2.alignment = BoxContainer.ALIGNMENT_CENTER
	row2.add_theme_constant_override("separation", 7)
	slips_vbox.add_child(row2)

	var btn_sky := _make_slip_button("[6] 陆 · 启闭天窗", false)
	btn_sky.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn_sky.pressed.connect(_execute_decree.bind(6))
	row2.add_child(btn_sky)

	var btn_exc := _make_slip_button("[7] 柒 · 发掘残碑", false)
	btn_exc.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn_exc.pressed.connect(_execute_decree.bind(7))
	row2.add_child(btn_exc)

	var btn_vault := _make_slip_button("[8] 捌 · 深筑地窖", false)
	btn_vault.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn_vault.pressed.connect(_execute_decree.bind(8))
	row2.add_child(btn_vault)

	_forecast_btn = _make_slip_button("[9] 玖 · 演万年历", false)
	_forecast_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_forecast_btn.pressed.connect(_execute_decree.bind(9))
	row2.add_child(_forecast_btn)

	_exodus_btn = _make_slip_button("[0] 拾 · 千舰远征", true)
	_exodus_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_exodus_btn.pressed.connect(_execute_decree.bind(0))
	row2.add_child(_exodus_btn)

	dock_hbox.add_child(_make_vertical_bronze_rule())

	# Right Ritual Music Toggle Slip
	var audio_box := VBoxContainer.new()
	audio_box.alignment = BoxContainer.ALIGNMENT_CENTER
	audio_box.add_theme_constant_override("separation", 4)
	dock_hbox.add_child(audio_box)

	_mute_btn = _make_slip_button("[M] 礼乐：鸣", false)
	_mute_btn.custom_minimum_size = Vector2(114.0, 68.0)
	_mute_btn.pressed.connect(_toggle_soundscape_mute)
	audio_box.add_child(_mute_btn)


# ---------------------------------------------------------------------------
# Zone 4: Three-Panel Classical Lacquer Folding Screen (三折玄漆错金屏风主案)
# ---------------------------------------------------------------------------
func _build_lacquer_folding_screen() -> void:
	_drawer_backdrop = ColorRect.new()
	_drawer_backdrop.name = "ModalBackdrop"
	_drawer_backdrop.set_anchors_preset(Control.PRESET_FULL_RECT)
	_drawer_backdrop.color = Color(0.028, 0.021, 0.017, 0.74)
	_root_control.add_child(_drawer_backdrop)

	_drawer_panel = _create_framed_panel(COL_LACQUER_BG, 22, 18, 22.0, true, true, true)
	_drawer_panel.name = "ConsoleDrawer"
	_drawer_panel.anchor_left = 0.5
	_drawer_panel.anchor_top = 0.5
	_drawer_panel.anchor_right = 0.5
	_drawer_panel.anchor_bottom = 0.5
	_drawer_panel.offset_left = -590.0
	_drawer_panel.offset_top = -330.0
	_drawer_panel.offset_right = 590.0
	_drawer_panel.offset_bottom = 330.0
	_drawer_backdrop.add_child(_drawer_panel)

	var screen_margin := _drawer_panel.get_node("ContentMargin") as MarginContainer
	var main_vbox := VBoxContainer.new()
	main_vbox.add_theme_constant_override("separation", 10)
	screen_margin.add_child(main_vbox)

	# Grand Header Plaque
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 14)
	main_vbox.add_child(header)

	header.add_child(CinnabarSealControl.new("钦天司历", 48.0, COL_CINNABAR, _serif_title_font))

	var title_box := VBoxContainer.new()
	title_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_box.alignment = BoxContainer.ALIGNMENT_CENTER
	title_box.add_theme_constant_override("separation", 2)
	header.add_child(title_box)

	var title_lbl := Label.new()
	title_lbl.add_theme_font_override("font", _serif_title_font)
	title_lbl.add_theme_font_size_override("font_size", 24)
	title_lbl.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	title_lbl.text = "第 一 九 二 号 文 明"
	title_box.add_child(title_lbl)

	var sub_lbl := Label.new()
	sub_lbl.add_theme_font_size_override("font_size", 13)
	sub_lbl.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	sub_lbl.text = "司 天 监 浑 仪 总 枢  ·  三 体 纪 元 演 化 录  ·  五百一十二位天道黑盒"
	title_box.add_child(sub_lbl)

	var enter_btn := _make_slip_button("「 收拢屏风 · 步入荒原 」", false)
	enter_btn.custom_minimum_size = Vector2(228.0, 42.0)
	enter_btn.pressed.connect(set_drawer_open.bind(false))
	header.add_child(enter_btn)

	main_vbox.add_child(GuofengDivider.new())

	# Three-Fold Screen Columns (左屏 · 中屏 · 右屏)
	var folds := HBoxContainer.new()
	folds.size_flags_vertical = Control.SIZE_EXPAND_FILL
	folds.add_theme_constant_override("separation", 14)
	main_vbox.add_child(folds)

	# -----------------------------------------------------------------------
	# 左屏（九州疆域与司天驿路）
	# -----------------------------------------------------------------------
	var left_fold_vbox := _make_screen_fold("疆域", "左屏 · 九州疆域与司天驿路", folds, 1.00)

	var saved_url := ClientUpdater.load_last_server_url()
	var initial_addr := saved_url if not saved_url.is_empty() else "172.16.0.128:9192"

	_add_field_label("司天驿站地址（支持 IP:端口 或 wss://）", left_fold_vbox)
	_server_input = LineEdit.new()
	_server_input.text = initial_addr
	_server_input.placeholder_text = "172.16.0.128:9192"
	_style_line_edit(_server_input)
	left_fold_vbox.add_child(_server_input)

	_add_field_label("具身行者名号（如 海人 / 哥白尼 / 墨子）", left_fold_vbox)
	_handle_input = LineEdit.new()
	_handle_input.text = "海人"
	_handle_input.placeholder_text = "海人 / 哥白尼"
	_style_line_edit(_handle_input)
	left_fold_vbox.add_child(_handle_input)

	_add_field_label("降临九州聚落", left_fold_vbox)
	_settlement_option = OptionButton.new()
	for preset in SETTLEMENT_PRESETS:
		_settlement_option.add_item(str(preset["label"]))
	_settlement_option.select(0)
	_style_slip_control(_settlement_option, false)
	left_fold_vbox.add_child(_settlement_option)

	_net_status_label = Label.new()
	_net_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_net_status_label.add_theme_font_size_override("font_size", 12)
	_net_status_label.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	_net_status_label.text = "驿路契约：独步演武（未接入司天主服）"
	left_fold_vbox.add_child(_net_status_label)

	left_fold_vbox.add_child(GuofengDivider.new())

	var pop_title := Label.new()
	pop_title.add_theme_font_override("font", _serif_title_font)
	pop_title.add_theme_font_size_override("font_size", 13)
	pop_title.add_theme_color_override("font_color", COL_GOLD_INLAY)
	pop_title.text = "九州聚落人口与干仓火险志"
	left_fold_vbox.add_child(pop_title)

	var settle_scroll := ScrollContainer.new()
	settle_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	settle_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	left_fold_vbox.add_child(settle_scroll)

	_settlements_label = Label.new()
	_settlements_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_settlements_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_settlements_label.add_theme_font_size_override("font_size", 12)
	_settlements_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_settlements_label.text = "静候接入司天驿站，同步东土朝歌、西荒裂谷与北冥寒井三洲人口、宗师与干仓火险..."
	settle_scroll.add_child(_settlements_label)

	# -----------------------------------------------------------------------
	# 中屏（执圭入世与政令钦定）
	# -----------------------------------------------------------------------
	var mid_fold_vbox := _make_screen_fold("敕令", "中屏 · 执圭入世与政令钦定", folds, 1.02)

	var connect_btn := _make_decree_primary_button("「 执圭入世 · 联机降临 」")
	connect_btn.custom_minimum_size = Vector2(0.0, 48.0)
	connect_btn.pressed.connect(_on_connect_pressed)
	mid_fold_vbox.add_child(connect_btn)

	var sandbox_btn := _make_slip_button("「 独步荒原 · 离线观星 」", false)
	sandbox_btn.custom_minimum_size = Vector2(0.0, 40.0)
	sandbox_btn.pressed.connect(_on_sandbox_pressed)
	mid_fold_vbox.add_child(sandbox_btn)

	mid_fold_vbox.add_child(GuofengDivider.new())

	_add_field_label("深层石碑钦定铭文（按 [3] 依序勒石存世）", mid_fold_vbox)
	_stele_option = OptionButton.new()
	for st in CANONICAL_STELES:
		_stele_option.add_item("%s · %s" % [str(st["rank_cn"]), str(st["title"])])
	_stele_option.select(0)
	_stele_option.item_selected.connect(_on_stele_selected)
	_style_slip_control(_stele_option, false)
	mid_fold_vbox.add_child(_stele_option)

	mid_fold_vbox.add_child(GuofengDivider.new())

	# 钦天版本核验匣 (SHA-256 Auto-Updater Box)
	var upd_hdr := HBoxContainer.new()
	upd_hdr.add_theme_constant_override("separation", 8)
	mid_fold_vbox.add_child(upd_hdr)
	upd_hdr.add_child(CinnabarSealControl.new("司印", 30.0, COL_JADE, _serif_title_font))

	var upd_title := Label.new()
	upd_title.add_theme_font_override("font", _serif_title_font)
	upd_title.add_theme_font_size_override("font_size", 14)
	upd_title.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	upd_title.text = "钦天版本核验匣"
	upd_hdr.add_child(upd_title)

	_updater_status_label = Label.new()
	_updater_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_updater_status_label.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_updater_status_label.add_theme_font_size_override("font_size", 12)
	_updater_status_label.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	_updater_status_label.text = "当前星仪版本：v%s（天道契约第 %d 版）\n优先向司天主服直取更新匣，若无则回退远阁校验 SHA-256 玉印。" % [
		ClientUpdater.CURRENT_CLIENT_VERSION,
		ClientUpdater.CURRENT_PROTOCOL_VERSION,
	]
	mid_fold_vbox.add_child(_updater_status_label)

	_updater_progress = ProgressBar.new()
	_updater_progress.min_value = 0.0
	_updater_progress.max_value = 100.0
	_updater_progress.value = 0.0
	_updater_progress.custom_minimum_size = Vector2(0.0, 18.0)
	_updater_progress.visible = false
	_updater_progress.add_theme_stylebox_override("background", _make_flat_style(COL_LACQUER_BG, COL_BRONZE_OUTER, 2, 2, 1))
	_updater_progress.add_theme_stylebox_override("fill", _make_flat_style(COL_CINNABAR, COL_GOLD_BRIGHT, 0, 0, 1))
	_updater_progress.add_theme_color_override("font_color", COL_WHITE_JADE)
	mid_fold_vbox.add_child(_updater_progress)

	var upd_btns := HBoxContainer.new()
	upd_btns.add_theme_constant_override("separation", 8)
	mid_fold_vbox.add_child(upd_btns)

	_updater_check_btn = _make_slip_button("「 核验新版本 」", false)
	_updater_check_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_updater_check_btn.pressed.connect(_on_check_updates_pressed)
	upd_btns.add_child(_updater_check_btn)

	_updater_action_btn = _make_slip_button("「 下载验印 」", true)
	_updater_action_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_updater_action_btn.disabled = true
	_updater_action_btn.pressed.connect(_on_updater_action_pressed)
	upd_btns.add_child(_updater_action_btn)

	# -----------------------------------------------------------------------
	# 右屏（史官竹简与先驱列传）
	# -----------------------------------------------------------------------
	var right_fold_vbox := _make_screen_fold("史官", "右屏 · 史官竹简与先驱列传", folds, 1.18)

	var pioneer_box := PanelContainer.new()
	pioneer_box.add_theme_stylebox_override("panel", _make_flat_style(COL_LACQUER_BG, COL_BRONZE_OUTER, 10, 7, 1))
	right_fold_vbox.add_child(pioneer_box)

	_pioneer_banner_label = Label.new()
	_pioneer_banner_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_pioneer_banner_label.add_theme_font_override("font", _serif_title_font)
	_pioneer_banner_label.add_theme_font_size_override("font_size", 13)
	_pioneer_banner_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	_pioneer_banner_label.text = "先驱尊称：尚待执圭降临，留名青史"
	pioneer_box.add_child(_pioneer_banner_label)

	var log_frame := PanelContainer.new()
	log_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	log_frame.add_theme_stylebox_override("panel", _make_flat_style(Color(0.042, 0.034, 0.029, 0.96), COL_BRONZE_OUTER, 10, 8, 1))
	right_fold_vbox.add_child(log_frame)

	_chronicle_log = RichTextLabel.new()
	_chronicle_log.bbcode_enabled = false
	_chronicle_log.scroll_following = true
	_chronicle_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_chronicle_log.add_theme_font_override("normal_font", _classic_body_font)
	_chronicle_log.add_theme_font_size_override("normal_font_size", 13)
	_chronicle_log.add_theme_color_override("default_color", COL_WHITE_JADE)
	log_frame.add_child(_chronicle_log)

	# Bottom classical inscription legend
	var legend := Label.new()
	legend.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	legend.add_theme_font_size_override("font_size", 12)
	legend.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	legend.text = "行止要诀：W/A/S/D 步履 · Shift 疾行 · Space 纵跃 · V 易视 · Z/右键 墨子窥管 · E 俯察格物 · 1-0 司天十令 · M 礼乐 · Tab 启闭屏风"
	main_vbox.add_child(legend)


# ---------------------------------------------------------------------------
# Panel & Button Builders with Procedural Guofeng Fretwork Overlays
# ---------------------------------------------------------------------------
func _create_framed_panel(
	bg: Color,
	pad_x: int,
	pad_y: int,
	corner_size: float,
	fretwork: bool,
	mid_rivets: bool,
	top_glow: bool
) -> PanelContainer:
	var panel := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	sb.set_border_width_all(0)
	sb.set_corner_radius_all(2)
	sb.content_margin_left = 0.0
	sb.content_margin_right = 0.0
	sb.content_margin_top = 0.0
	sb.content_margin_bottom = 0.0
	panel.add_theme_stylebox_override("panel", sb)

	var margin := MarginContainer.new()
	margin.name = "ContentMargin"
	margin.add_theme_constant_override("margin_left", pad_x)
	margin.add_theme_constant_override("margin_right", pad_x)
	margin.add_theme_constant_override("margin_top", pad_y)
	margin.add_theme_constant_override("margin_bottom", pad_y)
	panel.add_child(margin)

	var overlay := GuofengFrameOverlay.new()
	overlay.name = "GuofengFrame"
	overlay.corner_size = corner_size
	overlay.draw_fretwork = fretwork
	overlay.draw_mid_rivets = mid_rivets
	overlay.draw_top_glow = top_glow
	panel.add_child(overlay)

	return panel


func _make_screen_fold(seal_txt: String, heading: String, parent: Control, stretch: float) -> VBoxContainer:
	var fold := _create_framed_panel(COL_EBONY_BG, 14, 12, 14.0, true, true, false)
	fold.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fold.size_flags_vertical = Control.SIZE_EXPAND_FILL
	fold.size_flags_stretch_ratio = stretch
	parent.add_child(fold)

	var margin := fold.get_node("ContentMargin") as MarginContainer
	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 8)
	margin.add_child(vbox)

	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 8)
	vbox.add_child(hdr)

	hdr.add_child(CinnabarSealControl.new(seal_txt, 32.0, COL_CINNABAR, _serif_title_font))

	var title := Label.new()
	title.add_theme_font_override("font", _serif_title_font)
	title.add_theme_font_size_override("font_size", 15)
	title.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	title.text = heading
	hdr.add_child(title)

	vbox.add_child(GuofengDivider.new())
	return vbox


func _make_vertical_bronze_rule() -> Control:
	var holder := Control.new()
	holder.custom_minimum_size = Vector2(2.0, 0.0)
	holder.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var line := ColorRect.new()
	line.color = Color(COL_BRONZE_OUTER.r, COL_BRONZE_OUTER.g, COL_BRONZE_OUTER.b, 0.55)
	line.anchor_left = 0.0
	line.anchor_top = 0.12
	line.anchor_right = 1.0
	line.anchor_bottom = 0.88
	line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	holder.add_child(line)
	return holder


func _add_field_label(text: String, parent: Control) -> void:
	var lbl := Label.new()
	lbl.add_theme_font_size_override("font_size", 12)
	lbl.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	lbl.text = text
	parent.add_child(lbl)


func _make_flat_style(bg: Color, border: Color, pad_x: int, pad_y: int, border_w: int = 1) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	sb.border_color = border
	sb.set_border_width_all(border_w)
	sb.set_corner_radius_all(2)
	sb.content_margin_left = float(pad_x)
	sb.content_margin_right = float(pad_x)
	sb.content_margin_top = float(pad_y)
	sb.content_margin_bottom = float(pad_y)
	return sb


func _make_slip_button(label_text: String, cinnabar_accent: bool) -> Button:
	var btn := Button.new()
	btn.text = label_text
	_style_slip_control(btn, cinnabar_accent)

	var orn := GuofengFrameOverlay.new()
	orn.corner_size = 7.5
	orn.draw_inner_hairline = false
	orn.draw_fretwork = true
	orn.draw_mid_rivets = false
	orn.outer_color = COL_GOLD_INLAY if cinnabar_accent else COL_BRONZE_OUTER
	orn.inlay_color = Color(COL_GOLD_BRIGHT.r, COL_GOLD_BRIGHT.g, COL_GOLD_BRIGHT.b, 0.42)
	btn.add_child(orn)
	return btn


func _make_decree_primary_button(label_text: String) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.add_theme_font_override("font", _serif_title_font)
	btn.add_theme_font_size_override("font_size", 16)
	btn.add_theme_stylebox_override("normal", _make_flat_style(COL_CINNABAR_DARK, COL_GOLD_INLAY, 14, 10, 2))
	btn.add_theme_stylebox_override("hover", _make_flat_style(COL_CINNABAR_HOVER, COL_GOLD_BRIGHT, 14, 10, 2))
	btn.add_theme_stylebox_override("pressed", _make_flat_style(COL_CINNABAR, COL_WHITE_JADE, 14, 10, 2))
	btn.add_theme_stylebox_override("focus", _make_flat_style(COL_CINNABAR_HOVER, COL_GOLD_BRIGHT, 14, 10, 2))
	btn.add_theme_color_override("font_color", COL_WHITE_JADE)
	btn.add_theme_color_override("font_hover_color", COL_GOLD_BRIGHT)
	btn.add_theme_color_override("font_pressed_color", COL_WHITE_JADE)

	var orn := GuofengFrameOverlay.new()
	orn.corner_size = 11.0
	orn.draw_fretwork = true
	orn.draw_mid_rivets = true
	orn.outer_color = COL_GOLD_INLAY
	orn.inlay_color = Color(COL_GOLD_BRIGHT.r, COL_GOLD_BRIGHT.g, COL_GOLD_BRIGHT.b, 0.52)
	btn.add_child(orn)
	return btn


func _style_slip_control(btn: Button, cinnabar_accent: bool) -> void:
	var border := COL_GOLD_INLAY if cinnabar_accent else COL_BRONZE_OUTER
	var normal_bg := COL_CINNABAR_DARK if cinnabar_accent else COL_SLIP_BG
	var hover_bg := COL_CINNABAR_HOVER if cinnabar_accent else COL_SLIP_HOVER
	var pressed_bg := COL_CINNABAR if cinnabar_accent else COL_SLIP_PRESSED

	btn.add_theme_font_override("font", _serif_title_font if cinnabar_accent else _classic_body_font)
	btn.add_theme_font_size_override("font_size", 13)
	btn.add_theme_stylebox_override("normal", _make_flat_style(normal_bg, border, 10, 6, 1))
	btn.add_theme_stylebox_override("hover", _make_flat_style(hover_bg, COL_GOLD_BRIGHT, 10, 6, 1))
	btn.add_theme_stylebox_override("pressed", _make_flat_style(pressed_bg, COL_GOLD_BRIGHT, 10, 6, 1))
	btn.add_theme_stylebox_override("focus", _make_flat_style(hover_bg, COL_GOLD_BRIGHT, 10, 6, 1))
	btn.add_theme_stylebox_override("disabled", _make_flat_style(Color(0.06, 0.05, 0.045, 0.65), Color(0.32, 0.25, 0.16, 0.6), 10, 6, 1))
	btn.add_theme_color_override("font_color", COL_GOLD_BRIGHT if cinnabar_accent else COL_WHITE_JADE)
	btn.add_theme_color_override("font_hover_color", COL_GOLD_BRIGHT)
	btn.add_theme_color_override("font_pressed_color", COL_WHITE_JADE)
	btn.add_theme_color_override("font_disabled_color", Color(0.48, 0.44, 0.38, 0.7))


func _style_line_edit(le: LineEdit) -> void:
	le.add_theme_font_size_override("font_size", 13)
	le.add_theme_stylebox_override("normal", _make_flat_style(Color(0.040, 0.032, 0.028, 0.98), COL_BRONZE_OUTER, 10, 7, 1))
	le.add_theme_stylebox_override("focus", _make_flat_style(Color(0.068, 0.054, 0.044, 1.0), COL_GOLD_BRIGHT, 10, 7, 1))
	le.add_theme_color_override("font_color", COL_WHITE_JADE)
	le.add_theme_color_override("font_placeholder_color", COL_BAMBOO_MUTED)
	le.add_theme_color_override("caret_color", COL_GOLD_BRIGHT)


# ---------------------------------------------------------------------------
# Input & Drawer Lifecycle
# ---------------------------------------------------------------------------
func set_drawer_open(open: bool) -> void:
	_drawer_open = open
	if _drawer_backdrop != null:
		_drawer_backdrop.visible = open
	if _reticle_overlay != null:
		_reticle_overlay.visible = not open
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
				KEY_7:
					_execute_decree(7)
				KEY_8:
					_execute_decree(8)
				KEY_9:
					_execute_decree(9)
				KEY_0:
					_execute_decree(0)
				KEY_M:
					_toggle_soundscape_mute()


func _unhandled_input(event: InputEvent) -> void:
	if not _drawer_open and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED and event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _process(delta: float) -> void:
	_pulse_time += delta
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


# ---------------------------------------------------------------------------
# Live Astrolabe Telemetry & Reticle Refresh
# ---------------------------------------------------------------------------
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

	var is_chaotic := _is_chaotic_era(snap.get("era", "STABLE_ERA"))
	var sim_years := float(snap.get("sim_time_years", 0.0))
	var active_settle := str(snap.get("settlement_id", _sky_rig.get("settlement_id")))
	var settle_cn := _format_settlement_short(active_settle)

	if _era_seal != null:
		if is_chaotic:
			_era_seal.set_seal("乱纪", COL_CINNABAR)
		else:
			_era_seal.set_seal("恒纪", COL_JADE)

	if _civ_title_label != null:
		_civ_title_label.text = _format_civ_title(civ_label)

	if _era_sub_label != null:
		_era_sub_label.text = "%s · %s · 纪元年 %.1f · %s" % [
			_active_tech_era_cn,
			_active_sage_cn,
			sim_years,
			settle_cn,
		]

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
	if near_suns + flying_stars == 0:
		flying_stars = 3

	if _stars_primary_label != null:
		_stars_primary_label.text = "真阳 %s  ·  飞星 %s" % [
			_to_classical_digit(near_suns),
			_to_classical_digit(flying_stars),
		]

	if _omen_badge_panel != null:
		_omen_badge_panel.visible = any_omen
		if any_omen:
			var pulse := 0.72 + 0.28 * sin(_pulse_time * 5.2)
			_omen_badge_panel.modulate = Color(1.0, pulse, pulse, 1.0)

	var cat_text := _format_catastrophe(snap.get("active_catastrophe", "NONE"))
	var snow_text := _format_snow_phase(snap.get("snow_phase", 0))
	var sky_phase := snow_text if cat_text.is_empty() else ("%s · %s" % [cat_text, snow_text])

	if snap.has("calendar_forecast") and snap["calendar_forecast"] is Dictionary:
		_last_forecast = snap["calendar_forecast"] as Dictionary

	var forecast_short := "算历：未编"
	if not _last_forecast.is_empty():
		var f_bits := int(_last_forecast.get("precision_bits", 16))
		var f_era := "乱纪" if _is_chaotic_era(_last_forecast.get("predicted_era", "STABLE_ERA")) else "恒纪"
		var f_ecl := "（日食盲区）" if bool(_last_forecast.get("eclipse_blind_spot_risk", false)) else ""
		forecast_short = "算历：%d位·%s%s" % [f_bits, f_era, f_ecl]

	if _sky_phase_label != null:
		_sky_phase_label.text = "%s  ·  %s" % [sky_phase, forecast_short]
		_sky_phase_label.add_theme_color_override("font_color", COL_VERMILION if (any_omen or not cat_text.is_empty()) else COL_GOLD_INLAY)

	var temp_k := float(snap.get("surface_temp_kelvin", 274.0))
	var temp_c := temp_k - 273.15
	var flux := float(snap.get("surface_radiative_flux_wm2", 1361.0))
	var grav_vec := _extract_gravity(snap)
	var grav_mag := grav_vec.length()
	var time_factor := maxf(float(snap.get("time_compression_factor", 1.0)), 1.0)

	var danger := any_omen or grav_vec.y > 0.05 or temp_k >= 380.0 or temp_k <= 180.0
	if _thermal_line_label != null:
		_thermal_line_label.text = "寒暑：%+.1f °C (%.0f K)  ·  日晷辐照：%.0f W/m²" % [temp_c, temp_k, flux]
		_thermal_line_label.add_theme_color_override("font_color", COL_VERMILION if danger else COL_WHITE_JADE)

	var grav_desc := "坤舆重力：%.2f m/s²" % grav_mag
	if grav_vec.y > 0.05:
		grav_desc = "坤舆重力：%.2f m/s²（天潮倒悬）" % grav_mag
	elif grav_mag < 3.5:
		grav_desc = "坤舆重力：%.2f m/s²（浮空轻举）" % grav_mag

	var hourglass_desc := "更漏流速：一倍常速"
	if time_factor > 1.5:
		hourglass_desc = "更漏疾走：%.1f 倍（时间加速）" % time_factor

	if _gravity_line_label != null:
		_gravity_line_label.text = "%s  ·  %s" % [grav_desc, hourglass_desc]
		_gravity_line_label.add_theme_color_override("font_color", COL_VERMILION if grav_vec.y > 0.05 else COL_BAMBOO_MUTED)

	var exodus_ships := int(snap.get("exodus_ships_completed", 0))
	var exodus_ignited := bool(snap.get("exodus_fleet_ignited", false))
	var disc_monoliths := int(snap.get("discovered_monolith_count", 0))
	var unexc_monoliths := int(snap.get("unexcavated_monolith_count", 0))

	var exodus_desc := "远征星阵：%d / 1000 舰" % exodus_ships
	if exodus_ignited:
		exodus_desc += "（千日既燃）"
	elif exodus_ships >= 1000:
		exodus_desc += "（待命点火）"

	if _exodus_top_label != null:
		_exodus_top_label.text = "%s  ·  残碑：已掘 %d / 待掘 %d" % [exodus_desc, disc_monoliths, unexc_monoliths]
		_exodus_top_label.add_theme_color_override("font_color", COL_JADE_BRIGHT if exodus_ignited else COL_GOLD_INLAY)

	if _exodus_btn != null:
		if exodus_ignited:
			_exodus_btn.text = "[0] 拾 · 星阵已燃"
		elif exodus_ships >= 1000:
			_exodus_btn.text = "[0] 拾 · 千舰点火"
		else:
			_exodus_btn.text = "[0] 拾 · 造舰 (%d/1000)" % exodus_ships

	var net_cn := _format_conn_state(conn_state, rtt_ms)
	if _net_top_label != null:
		_net_top_label.text = "%s  ·  [Tab] 启闭屏风案几  ·  [M] 礼乐" % net_cn
		_net_top_label.add_theme_color_override("font_color", COL_JADE_BRIGHT if conn_state == "CONNECTED" else COL_BAMBOO_MUTED)

	if _net_status_label != null:
		var live_url := str(_sky_rig.get("server_ws_url"))
		_net_status_label.text = "驿路契约：%s\n驿站坐标：%s" % [net_cn, live_url]
		_net_status_label.add_theme_color_override("font_color", COL_JADE_BRIGHT if conn_state == "CONNECTED" else COL_BAMBOO_MUTED)


func _refresh_walker_overlays() -> void:
	if _walker == null:
		return

	var is_zoomed := false
	if _walker.has_method("is_telescope_zoomed"):
		is_zoomed = bool(_walker.call("is_telescope_zoomed"))

	var star_info: Dictionary = {}
	if not _drawer_open and _walker.has_method("get_inspected_star_telemetry"):
		var raw_star: Variant = _walker.call("get_inspected_star_telemetry")
		if raw_star is Dictionary:
			star_info = raw_star as Dictionary

	var is_omen := bool(star_info.get("stationary_omen", false))
	if _reticle_overlay != null:
		_reticle_overlay.visible = not _drawer_open
		if not _drawer_open:
			_reticle_overlay.set_reticle_state(is_zoomed, is_omen, _pulse_time)

	var prompt := ""
	if not _drawer_open and _walker.has_method("get_interaction_prompt"):
		prompt = str(_walker.call("get_interaction_prompt"))
	if _prompt_panel != null and _prompt_label != null:
		_prompt_panel.visible = not prompt.is_empty()
		if not prompt.is_empty():
			_prompt_label.text = prompt

	if _inspector_panel != null and _inspector_label != null:
		var show_inspector := (not _drawer_open) and bool(star_info.get("valid", false)) and (is_zoomed or bool(star_info.get("locked", false)))
		_inspector_panel.visible = show_inspector
		if show_inspector:
			var pol := str(star_info.get("polarization_state", "FLYING_STAR"))
			var star_kind := "太一真阳（近阳日冕态）" if pol == "SOLAR_CORONA" else "远遁飞星（偏振透明态）"
			var verdict := "吉 · 轨道常行"
			if is_omen:
				verdict = "大凶 · 飞星不动，径向直扑本星"
			elif bool(star_info.get("eclipsed", false)):
				verdict = "晦 · 遭逢日食掩星遮挡"

			if _inspector_title_label != null:
				_inspector_title_label.text = "墨子玉衡窥管 · 锁定考据" if is_zoomed else "目视星象玉简 · [Z/右键] 放大"

			var idx_cn := _to_classical_digit(int(star_info.get("star_index", 0)) + 1)
			_inspector_label.text = "星次名号：太微第 %s 星\n光学偏振：%s\n方位 / 仰角：%.1f°  /  %+.1f°\n视径 / 星等：%.3f°  ·  %.2f 等\n司天判词：%s" % [
				idx_cn,
				star_kind,
				float(star_info.get("azimuth_deg", 0.0)),
				float(star_info.get("elevation_deg", 0.0)),
				float(star_info.get("angular_diameter_deg", 0.0)),
				float(star_info.get("apparent_magnitude", 0.0)),
				verdict,
			]
			_inspector_label.add_theme_color_override("font_color", COL_VERMILION if is_omen else COL_WHITE_JADE)


# ---------------------------------------------------------------------------
# Bridge Polling & Sovereign Decrees
# ---------------------------------------------------------------------------
func _poll_bridge_updates() -> void:
	if _sky_rig == null or not _sky_rig.has_method("poll_bridge_notifications"):
		return

	var raw: Variant = _sky_rig.call("poll_bridge_notifications")
	if not (raw is Dictionary):
		return
	var notes := raw as Dictionary

	var wakeup := str(notes.get("wakeup_chronicle", "")).strip_edges()
	if not wakeup.is_empty():
		_append_log("【复生纪年】%s" % wakeup)
		_show_toast("史官已录跨纪元唤醒竹简，按 [Tab] 启屏阅览。")

	var pioneer := str(notes.get("pioneer_greeting", "")).strip_edges()
	if not pioneer.is_empty():
		_last_pioneer_greeting = pioneer
		if _pioneer_banner_label != null:
			_pioneer_banner_label.text = "先驱尊称：%s" % pioneer
		_append_log("【先驱礼赞】%s" % pioneer)
		_show_toast(pioneer)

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
			var status := "钦准" if accepted else "驳回"
			var line := "【政令%s #%d】%s — %s" % [status, seq, code, msg]
			if ack.has("circuit_eval") and ack["circuit_eval"] is Dictionary:
				var ce := ack["circuit_eval"] as Dictionary
				line += " · 秦阵合值=%d，门部=%d，甲士=%d，纠谬=%d" % [
					int(ce.get("output_unsigned_value", 0)),
					int(ce.get("gate_count", 0)),
					int(ce.get("total_soldiers", 0)),
					int(ce.get("soldier_faults_corrected", 0)),
				]
			if ack.has("calendar_forecast") and ack["calendar_forecast"] is Dictionary:
				_last_forecast = ack["calendar_forecast"] as Dictionary
				line += " · 算历 %d位 断=%s 混沌偏离=%.2f 日食盲区=%s" % [
					int(_last_forecast.get("precision_bits", 16)),
					"乱纪元" if _is_chaotic_era(_last_forecast.get("predicted_era", "STABLE_ERA")) else "恒纪元",
					float(_last_forecast.get("chaos_divergence_index", 0.0)),
					"有" if bool(_last_forecast.get("eclipse_blind_spot_risk", false)) else "无",
				]
			_append_log(line)
			_show_toast(line)

	var events_var: Variant = notes.get("epoch_events", [])
	if events_var is Array:
		for ev_item in (events_var as Array):
			if not (ev_item is Dictionary):
				continue
			var ev := ev_item as Dictionary
			var line := "【纪元大事 · %s】%s — %s" % [
				_format_civ_title(str(ev.get("civ_label", "Civ #000"))),
				str(ev.get("headline", "")),
				str(ev.get("detail", "")),
			]
			_append_log(line)
			_show_toast(str(ev.get("headline", line)))

	var settlements_var: Variant = notes.get("settlements", [])
	if settlements_var is Array and not (settlements_var as Array).is_empty():
		var active_id := str(_sky_rig.get("settlement_id"))
		var lines := PackedStringArray()
		for s_item in (settlements_var as Array):
			if not (s_item is Dictionary):
				continue
			var s := s_item as Dictionary
			var sid := str(s.get("settlement_id", ""))
			var alive_tag := "存续" if bool(s.get("alive", true)) else "倾覆"
			var tech_era_cn := _format_tech_era(str(s.get("tech_era", "WARRING_STATES_BRONZE")))
			var sage := str(s.get("active_sage_persona", "")).strip_edges()
			if sage.is_empty():
				sage = "尚未立宗"
			if sid == active_id:
				_active_tech_era_cn = tech_era_cn
				_active_sage_cn = sage
			var vault_tier := int(s.get("vault_depth_tier", 3))
			var radio_tag := "电台已通" if bool(s.get("radio_unlocked", false)) else "未通电台"
			var temp_c := float(s.get("surface_temp_kelvin", 288.0)) - 273.15
			lines.append("「%s」[%s] · %s\n  宗师：%s · 干仓 %s 阶 · %s\n  苏醒 %d · 皮卷 %d/%d · %+.1f °C · 火险 %.0f%%" % [
				_format_settlement_short(sid),
				alive_tag,
				tech_era_cn,
				sage,
				_to_classical_digit(vault_tier),
				radio_tag,
				int(s.get("awake_population", 0)),
				int(s.get("dehydrated_rolls", 0)),
				int(s.get("vault_capacity", 0)),
				temp_c,
				float(s.get("vault_fire_risk", 0.0)) * 100.0,
			])
		if _settlements_label != null and not lines.is_empty():
			_settlements_label.text = "\n\n".join(lines)

	var err_text := str(notes.get("last_error", "")).strip_edges()
	if not err_text.is_empty() and err_text != _last_logged_error:
		_last_logged_error = err_text
		_append_log("【驿路告警】%s" % err_text)


func _on_stele_selected(idx: int) -> void:
	_stele_cycle_index = idx


func _execute_decree(idx: int) -> void:
	if _sky_rig == null:
		return

	match idx:
		1:
			var seq := int(_sky_rig.call("send_dehydrate", 0.85))
			var msg := ("【敕令 #%d】已颁全城八成五生理脱水入仓令。" % seq) if seq >= 0 else "【独步演武】已演练本城干仓八成五生理脱水卷折。"
			_append_log(msg)
			_show_toast(msg)
		2:
			var seq := int(_sky_rig.call("send_rehydrate"))
			var msg := ("【敕令 #%d】已颁春水湖开仓浸泡复生令。" % seq) if seq >= 0 else "【独步演武】已演练春水湖开仓浸泡复生。"
			_append_log(msg)
			_show_toast(msg)
		3:
			var stele_idx := _stele_cycle_index % CANONICAL_STELES.size()
			var st: Dictionary = CANONICAL_STELES[stele_idx]
			var tier := int(st["tier"])
			var rank_cn := str(st["rank_cn"])
			var title := str(st["title"])
			var payload := str(st["payload"])
			var seq := int(_sky_rig.call("send_engrave_monolith", tier, title, payload, 34.2, 108.9))
			_stele_cycle_index = (stele_idx + 1) % CANONICAL_STELES.size()
			if _stele_option != null:
				_stele_option.select(_stele_cycle_index)
			var msg := ("【敕令 #%d】已勒石镌刻 %s 抗毁石碑：%s" % [seq, rank_cn, title]) if seq >= 0 else ("【独步演武】已预演 %s 石碑铭刻：%s" % [rank_cn, title])
			_append_log(msg)
			_show_toast(msg)
		4:
			var seq := int(_sky_rig.call("send_qin1_adder_test", 1, 1))
			var msg := ("【敕令 #%d】已调度秦一号人列全加器军阵演算天历。" % seq) if seq >= 0 else "【独步演武】秦一号人列计算机军阵已列阵演练。"
			_append_log(msg)
			_show_toast(msg)
		5:
			var seq := int(_sky_rig.call("send_micro_perturbation", "IRRIGATION_ALBEDO_SHIFT", 2))
			var msg := ("【敕令 #%d】已施山河反照率蝴蝶微扰，注入五百一十二位天道积分器。" % seq) if seq >= 0 else "【独步演武】山河反照率微扰仅于联机天道黑盒生效。"
			_append_log(msg)
			_show_toast(msg)
		6:
			if _pyramid_node != null and _pyramid_node.has_method("toggle_skylight"):
				_pyramid_node.call("toggle_skylight")
				var now_open := bool(_pyramid_node.get("skylight_open"))
				var msg := "朝歌大石屋顶盖正方形观星天窗已%s。" % ("轰然滑开" if now_open else "沉重闭合")
				_append_log("【朝歌石殿】%s" % msg)
				_show_toast(msg)
		7:
			var seq_exc := int(_sky_rig.call("send_excavate_monolith", 0))
			var msg_exc := ("【敕令 #%d】已遣工匠发掘远古地壳残碑。" % seq_exc) if seq_exc >= 0 else "【独步演武】已演练远古碑林探槽勘探。"
			_append_log(msg_exc)
			_show_toast(msg_exc)
		8:
			var seq_v := int(_sky_rig.call("send_upgrade_vault"))
			var msg_v := ("【敕令 #%d】已颁令深筑加固地下干仓。" % seq_v) if seq_v >= 0 else "【独步演武】已演练地下干仓层级深筑。"
			_append_log(msg_v)
			_show_toast(msg_v)
		9:
			var bits := _forecast_precision_bits
			var seq_f := int(_sky_rig.call("send_ephemeris_forecast", bits))
			_forecast_precision_bits = 64 if bits == 16 else 16
			if _forecast_btn != null:
				_forecast_btn.text = "[9] 玖 · 演万年历 (%d位)" % _forecast_precision_bits
			var msg_f := ("【敕令 #%d】已启 %d 位有限精度万年历算历推演。" % [seq_f, bits]) if seq_f >= 0 else ("【独步演武】已预演 %d 位万年历推演。" % bits)
			_append_log(msg_f)
			_show_toast(msg_f)
		0:
			var cur_ships := 0
			if _sky_rig.has_method("get_current_snapshot"):
				var raw_snap: Variant = _sky_rig.call("get_current_snapshot")
				if raw_snap is Dictionary:
					cur_ships = int((raw_snap as Dictionary).get("exodus_ships_completed", 0))
			if cur_ships >= 1000:
				var seq_ign := int(_sky_rig.call("send_ignite_exodus_fleet"))
				var msg_ign := ("【敕令 #%d】同步轨道三十乘三十千舰星阵轰然点火，启航远征。" % seq_ign) if seq_ign >= 0 else "【独步演武】同步轨道千舰星阵点火礼典已启。"
				_append_log(msg_ign)
				_show_toast(msg_ign)
			else:
				var seq_b := int(_sky_rig.call("send_build_exodus_ships", 100))
				var msg_b := ("【敕令 #%d】已敕令同步轨道船坞增造百艘星舰。" % seq_b) if seq_b >= 0 else "【独步演武】已演练同步轨道星舰铸造（百艘）。"
				_append_log(msg_b)
				_show_toast(msg_b)


func _toggle_soundscape_mute() -> void:
	var is_muted := false
	if _soundscape_node != null and _soundscape_node.has_method("toggle_muted"):
		is_muted = bool(_soundscape_node.call("toggle_muted"))
	elif _sky_rig != null and _sky_rig.has_method("toggle_sound_muted"):
		is_muted = bool(_sky_rig.call("toggle_sound_muted"))
	if _mute_btn != null:
		_mute_btn.text = "[M] 礼乐：止" if is_muted else "[M] 礼乐：鸣"
	var msg := "先秦礼乐与天象声景已止息。" if is_muted else "曾侯乙编钟礼乐与天象声景已奏鸣。"
	_append_log("【司乐】%s" % msg)
	_show_toast(msg)


func _on_connect_pressed() -> void:
	if _sky_rig == null:
		return
	var raw_url := _server_input.text.strip_edges() if _server_input != null else "172.16.0.128:9192"
	var handle := _handle_input.text.strip_edges() if _handle_input != null else "海人"
	var settle_idx := _settlement_option.selected if _settlement_option != null else 0
	var settle_id := "east-basin"
	if settle_idx >= 0 and settle_idx < SETTLEMENT_PRESETS.size():
		settle_id = str(SETTLEMENT_PRESETS[settle_idx]["id"])

	var normalized := SkyRigController.normalize_ws_url(raw_url)
	var ok := bool(_sky_rig.call("connect_with_identity", normalized, handle, settle_id))
	if ok:
		_append_log("【执圭入世】行者「%s」正降临%s，接通司天驿站 %s" % [handle, _format_settlement_short(settle_id), normalized])
		_show_toast("正在接通司天驿站 %s ..." % normalized)
		set_drawer_open(false)
	else:
		var err := str(_sky_rig.call("get_last_error")) if _sky_rig.has_method("get_last_error") else "驿路未通"
		_append_log("【驿路受阻】未能接通 %s：%s" % [normalized, err])
		_show_toast("驿路受阻：%s" % err)


func _on_sandbox_pressed() -> void:
	if _sky_rig != null and _sky_rig.has_method("enter_offline_sandbox"):
		_sky_rig.call("enter_offline_sandbox")
	_append_log("【独步荒原】已入离线观星沙盒（第 192 号文明天象演武）。")
	_show_toast("已步入离线观星沙盒，按 [Tab] 可随时重展屏风接入主服。")
	set_drawer_open(false)


# ---------------------------------------------------------------------------
# Auto-Updater Signals & Handlers (钦天版本核验匣)
# ---------------------------------------------------------------------------
func _on_check_updates_pressed() -> void:
	if _client_updater == null or not _client_updater.has_method("check_for_updates"):
		_append_log("【验印匣】版本核验司官尚未就位。")
		return
	var raw_url := _server_input.text.strip_edges() if _server_input != null else ""
	var normalized := SkyRigController.normalize_ws_url(raw_url) if not raw_url.is_empty() else ""
	_pending_update_url = ""
	_pending_update_sha256 = ""
	_pending_update_filename = ""
	_verified_update_path = ""
	if _updater_action_btn != null:
		_updater_action_btn.disabled = true
		_updater_action_btn.text = "「 下载验印 」"
	if _updater_progress != null:
		_updater_progress.visible = false
		_updater_progress.value = 0.0
	if _updater_status_label != null:
		_updater_status_label.text = "正优先向司天主服查询 /api/version 与 /updates/，若未设驿站将自动回退远阁..."
		_updater_status_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	_client_updater.call("check_for_updates", normalized)


func _on_updater_action_pressed() -> void:
	if _client_updater == null:
		return
	if not _verified_update_path.is_empty():
		_client_updater.call("apply_or_reveal_verified_update", _verified_update_path)
		_append_log("【验印匣】已启封 SHA-256 玉印核验通过之更新匣：%s" % _verified_update_path)
		return
	if not _pending_update_url.is_empty():
		if _updater_progress != null:
			_updater_progress.visible = true
			_updater_progress.value = 0.0
		if _updater_action_btn != null:
			_updater_action_btn.disabled = true
		if _updater_status_label != null:
			_updater_status_label.text = "正自驿站下载新匣并逐段核验 SHA-256 玉印..."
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
			_updater_status_label.text = "核验受阻（%s）：%s" % [source, err]
			_updater_status_label.add_theme_color_override("font_color", COL_VERMILION)
		_append_log("【验印匣】核验受阻（%s）：%s" % [source, err])
		return

	if not has_upd:
		if _updater_status_label != null:
			_updater_status_label.text = "当前已为最新星仪 v%s（验印来源：%s）" % [ClientUpdater.CURRENT_CLIENT_VERSION, source]
			_updater_status_label.add_theme_color_override("font_color", COL_JADE_BRIGHT)
		_append_log("【验印匣】已是最新星仪 v%s（来源：%s）。" % [ClientUpdater.CURRENT_CLIENT_VERSION, source])
	else:
		_append_log("【验印匣】探得新版星仪 %s（来源：%s）。" % [latest, source])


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
	var req_tag := "【须更天道契约】" if mandatory_protocol_upgrade else ""
	if _updater_status_label != null:
		_updater_status_label.text = "探得新版 %s%s — 择「下载验印」取匣并核 SHA-256" % [latest_version, req_tag]
		_updater_status_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	if _updater_action_btn != null:
		_updater_action_btn.disabled = download_url.is_empty()
		_updater_action_btn.text = "「 下载验印 」"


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
			_updater_status_label.text = "正在汲取新匣：%.2f MB / %.2f MB" % [dl_mb, tot_mb]
		else:
			_updater_status_label.text = "正在汲取新匣：%.2f MB" % dl_mb


func _on_update_verified_ready(local_archive_path: String, sha256_hex: String) -> void:
	_verified_update_path = local_archive_path
	if _updater_progress != null:
		_updater_progress.value = 100.0
	if _updater_status_label != null:
		_updater_status_label.text = "SHA-256 玉印核验无误（%s...），可启封更新。" % sha256_hex.substr(0, 12)
		_updater_status_label.add_theme_color_override("font_color", COL_JADE_BRIGHT)
	if _updater_action_btn != null:
		_updater_action_btn.disabled = false
		_updater_action_btn.text = "「 启封更新匣 」"
	_append_log("【验印匣】下载并核验无误：%s（SHA-256=%s）" % [local_archive_path, sha256_hex.substr(0, 16)])


func _on_update_failed(reason: String) -> void:
	if _updater_status_label != null:
		_updater_status_label.text = "更新匣异常：%s" % reason
		_updater_status_label.add_theme_color_override("font_color", COL_VERMILION)
	if _updater_action_btn != null:
		_updater_action_btn.disabled = _pending_update_url.is_empty()
	_append_log("【验印告警】%s" % reason)


func _on_walker_feedback(message: String) -> void:
	_append_log("【格物见闻】%s" % message)
	_show_toast(message)


func _on_exit_settlement_requested() -> void:
	_append_log("【红光归墟】本轮文明洞门上方已悬赤红 EXIT 铭光：静候后世火种自地壳残碑中复燃。")
	set_drawer_open(true)


func _on_epoch_transitioned(old_epoch: int, new_epoch: int) -> void:
	var line := "【纪元更迭】旧世 #%d 既终，新纪 #%d 肇启。" % [old_epoch, new_epoch]
	_append_log(line)
	_show_toast(line)


func _on_exit_portal_changed(active: bool) -> void:
	if active:
		var msg := "【红光鬼门】朝歌大石屋洞门已亮起赤红 EXIT 标志：该归墟者，当归墟矣。"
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


# ---------------------------------------------------------------------------
# Classical Chinese Formatting Helpers
# ---------------------------------------------------------------------------
static func _is_chaotic_era(raw: Variant) -> bool:
	if raw is int or raw is float:
		return int(raw) != 0
	return str(raw).strip_edges().to_upper().contains("CHAOTIC")


static func _to_classical_digit(n: int) -> String:
	if n >= 0 and n < CLASSICAL_DIGITS.size():
		return CLASSICAL_DIGITS[n]
	return str(n)


static func _format_civ_title(raw_label: String) -> String:
	var s := raw_label.strip_edges()
	var hash_idx := s.find("#")
	if hash_idx != -1:
		var num_str := s.substr(hash_idx + 1).strip_edges()
		if num_str.is_valid_int():
			var num_val := num_str.to_int()
			var padded := "%03d" % maxi(num_val, 0)
			if num_val == 192:
				return "第 一九二 号文明"
			return "第 %s 号文明" % padded
	if s.is_empty():
		return "第 000 号文明"
	return s


static func _format_settlement_short(sid: String) -> String:
	match sid.strip_edges().to_lower():
		"east-basin": return "东土 · 朝歌王畿"
		"west-rift": return "西荒 · 裂谷深渊"
		"polar-abyss": return "北冥 · 极渊寒井"
		_: return sid if not sid.is_empty() else "东土 · 朝歌王畿"


static func _format_conn_state(state: String, rtt_ms: float) -> String:
	match state.strip_edges().to_upper():
		"CONNECTED":
			if rtt_ms >= 0.0:
				return "司天联机 · %.0f ms" % rtt_ms
			return "司天联机"
		"CONNECTING":
			return "正在叩关..."
		"CLOSING", "DISCONNECTED":
			return "驿路中断"
		"ERROR":
			return "驿路受阻"
		_:
			return "独步演武"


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
		1: return "初夜·鹅毛瑞雪"
		2: return "十日·凝黑干冰雪"
		3: return "廿日·淡蓝氧氮云母雪"
		_: return "晴空朗日"


static func _format_tech_era(raw: String) -> String:
	match raw.strip_edges().to_upper():
		"BONFIRE_GNOMON": return "蒙昧篝火世"
		"WARRING_STATES_BRONZE": return "先秦青铜世"
		"EASTERN_HAN_CELESTIAL_SPHERE": return "东汉浑天世"
		"STEAM_RAIL_PARALLAX": return "蒸汽铁轨世"
		"RENAISSANCE_GOTHIC_SPIRE": return "哥特尖塔世"
		"QIN_EMPIRE_HUMAN_COMPUTER": return "大秦人列世"
		"MODERN_GLOBAL_NETWORK": return "电波互联世"
		"ATOMIC_INFORMATION_PENDULUM": return "原子单摆世"
		"INTERSTELLAR_EXODUS_SHIPYARD": return "千舰远征世"
		_: return raw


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
