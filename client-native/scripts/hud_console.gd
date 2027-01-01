extends CanvasLayer
class_name HudConsole

## Classical Chinese Guofeng HUD, Responsive Proportional Layout, Somatic Desktop
## Visor, Active Sovereign Directive & Fast-Travel Compass, Diegetic Right-Side
## Interactive Workstation Drawer, Three-Fold Lacquer Folding Screen Console,
## Mozi Bronze Sighting Tube Reticle, Bamboo-Slip Decree Dock, and SHA-256
## Verified Auto-Updater UI for Civilization No. 192 (civ-192).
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
const COL_FROST_CYAN := Color(0.580, 0.835, 0.920, 1.0)        # 寒霜苍青

const CLASSICAL_DIGITS := ["零", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖", "拾"]

const SETTLEMENT_PRESETS := [
	{"id": "east-basin", "label": "东土 · 朝歌王畿"},
	{"id": "west-rift", "label": "西荒 · 裂谷深渊"},
	{"id": "polar-abyss", "label": "北冥 · 极渊寒井"},
]

const WAYPOINT_PRESETS := [
	{"id": "zhaoge", "key": "F1", "label": "[F1] 朝歌石殿", "pos": Vector3(6.0, 0.2, 26.0)},
	{"id": "mozi", "key": "F2", "label": "[F2] 墨子天台", "pos": Vector3(0.0, 18.4, -8.5)},
	{"id": "dry_vault", "key": "F3", "label": "[F3] 干仓春湖", "pos": Vector3(46.0, 0.2, 0.0)},
	{"id": "stele", "key": "F4", "label": "[F4] 龟趺碑林", "pos": Vector3(-28.0, 0.2, 24.0)},
	{"id": "qin1", "key": "F5", "label": "[F5] 大秦军阵", "pos": Vector3(0.0, 0.2, -46.0)},
	{"id": "exodus", "key": "F6", "label": "[F6] 巨摆星阵", "pos": Vector3(-56.0, 0.2, -10.0)},
]

const QIN1_GATE_MODES := [
	{"id": "AND", "label": "与门 AND"},
	{"id": "OR", "label": "或门 OR"},
	{"id": "XOR", "label": "异或 XOR"},
	{"id": "HALF_ADDER", "label": "半加阵"},
	{"id": "FULL_ADDER", "label": "全加天历阵"},
]

const SANDBOX_SCENARIOS := [
	{"id": "STABLE_DAWN", "label": "恒纪曙光"},
	{"id": "FLYING_STAR_OMEN", "label": "飞星不动"},
	{"id": "GIANT_SUN_INFERNO", "label": "巨日烈焰"},
	{"id": "ETERNAL_NIGHT_SNOW", "label": "永夜三层雪"},
	{"id": "TRI_SOLAR_SYZYGY", "label": "三日连珠(失重)"},
	{"id": "GREAT_RIP_MOON", "label": "大撕裂巨月"},
	{"id": "EXODUS_FINALE", "label": "千舰星阵破晓"},
]

const CANONICAL_STELES := [
	{
		"tier": 3,
		"rank_cn": "叁阶",
		"title": "飞星偏振天道碑",
		"rubbing_cn": "【金石拓文】天有三阳，行无常度。远遁则光气敛而偏振成飞星，近掠则日冕张而炙焚八荒。飞星若不动于天穹，必径直扑我坤舆，大凶之兆也。",
		"payload": "Three suns execute chaotic three-body orbits; beyond critical distance solar corona turns transparent into a flying star.",
	},
	{
		"tier": 5,
		"rank_cn": "伍阶",
		"title": "秦一号微积分碑",
		"rubbing_cn": "【金石拓文】大秦集三千万甲士，执白黑二旗，分立与或非异或门部，以轻骑为总线，算三体微分运动之方程。暑热乱旗者斩，历成而传于后世。",
		"payload": "Differential motion equations computed by thirty million Qin-1 human-column logic gates across CPU, memory, and cavalry bus.",
	},
	{
		"tier": 7,
		"rank_cn": "柒阶",
		"title": "一九二号巨摆证伪碑",
		"rubbing_cn": "【金石拓文】第一百九十二号文明立巨型青铜单摆以证混沌。三体运动本无解析通解，十二行星已失其十一，唯余本星徘徊于火海寒渊之间。",
		"payload": "Civ #192 Giant Pendulum theorem: positive Lyapunov exponent proves the three-body calendar unsolvable; eleven of twelve planets lost.",
	},
	{
		"tier": 9,
		"rank_cn": "玖阶",
		"title": "三体远征千舰星阵碑",
		"rubbing_cn": "【金石拓文】目标既易：不再妄求万年之历，当于同步轨道列三十乘三十正方形千舰星阵。破晓点火之日，千日并辉，飞向单恒星新家园。",
		"payload": "Final objective changed: assemble 1000 starships in a 30x30 synchronous-orbit square star array and ignite toward a single-star system.",
	},
]

# ---------------------------------------------------------------------------
# Procedural Guofeng Vector Ornament & Diegetic Inner Classes
# ---------------------------------------------------------------------------

class SomaticVisorOverlay extends Control:
	var visor_font: Font = null
	var freeze_intensity: float = 0.0
	var heat_intensity: float = 0.0
	var weightless_intensity: float = 0.0
	var upward_pull: float = 0.0
	var breath_phase: float = 0.0
	var ember_time: float = 0.0
	var _was_active: bool = false

	func _init() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		set_anchors_preset(Control.PRESET_FULL_RECT)

	func update_somatic_state(delta: float, temp_k: float, grav_mag: float, grav_y: float) -> void:
		var damp: float = 1.0 - exp(-maxf(delta, 0.0) * 3.0)
		var target_freeze: float = clampf((260.0 - temp_k) / 110.0, 0.0, 1.0) if temp_k < 260.0 else 0.0
		var target_heat: float = clampf((temp_k - 335.0) / 180.0, 0.0, 1.0) if temp_k > 335.0 else 0.0
		var target_weightless: float = 0.0
		if grav_y > 0.05:
			target_weightless = 1.0
		elif grav_mag < 5.5:
			target_weightless = clampf((5.5 - grav_mag) / 4.5, 0.0, 1.0)
		var target_upward: float = 1.0 if grav_y > 0.05 else 0.0

		freeze_intensity = lerpf(freeze_intensity, target_freeze, damp)
		heat_intensity = lerpf(heat_intensity, target_heat, damp)
		weightless_intensity = lerpf(weightless_intensity, target_weightless, damp)
		upward_pull = lerpf(upward_pull, target_upward, damp)

		breath_phase = fmod(breath_phase + delta * 1.15, TAU)
		ember_time += delta * 0.42

		var active_now: bool = (freeze_intensity > 0.006) or (heat_intensity > 0.006) or (weightless_intensity > 0.006)
		if active_now or _was_active:
			_was_active = active_now
			queue_redraw()

	func _draw() -> void:
		var w: float = size.x
		var h: float = size.y
		if w < 120.0 or h < 120.0:
			return

		if freeze_intensity > 0.006:
			_draw_freeze_visor(w, h, freeze_intensity)
		if heat_intensity > 0.006:
			_draw_heat_visor(w, h, heat_intensity)
		if weightless_intensity > 0.006:
			_draw_weightless_visor(w, h, weightless_intensity)

	func _draw_freeze_visor(w: float, h: float, intensity: float) -> void:
		var corner_span: float = minf(w, h) * (0.14 + 0.14 * intensity)
		_draw_frost_corner(Vector2(0.0, 0.0), 1.0, 1.0, corner_span, intensity)
		_draw_frost_corner(Vector2(w, 0.0), -1.0, 1.0, corner_span, intensity)
		_draw_frost_corner(Vector2(0.0, h), 1.0, -1.0, corner_span, intensity)
		_draw_frost_corner(Vector2(w, h), -1.0, -1.0, corner_span, intensity)

		# Subtle rhythmic white breath-condensation mist arc at bottom-center
		var breath_wave: float = 0.45 + 0.55 * (0.5 + 0.5 * sin(breath_phase))
		var mist_center := Vector2(w * 0.5, h * 0.985)
		var base_r: float = minf(w * 0.24, 260.0) * (0.85 + 0.18 * breath_wave)
		for layer_idx in range(4):
			var frac: float = 1.0 - float(layer_idx) * 0.20
			var r_layer: float = base_r * frac
			var a_layer: float = intensity * breath_wave * (0.045 + float(layer_idx) * 0.022)
			draw_arc(
				mist_center,
				r_layer,
				PI * 1.10,
				PI * 1.90,
				36,
				Color(0.86, 0.95, 1.0, a_layer),
				14.0 * frac,
				true
			)

		if intensity > 0.24 and visor_font != null:
			var tag := "呼吸凝霜 · 严寒砭骨"
			var fs: int = 12
			var sz: Vector2 = visor_font.get_string_size(tag, HORIZONTAL_ALIGNMENT_LEFT, -1.0, fs)
			draw_string(
				visor_font,
				Vector2((w - sz.x) * 0.5, h - 102.0),
				tag,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1.0,
				fs,
				Color(0.76, 0.92, 0.98, clampf(intensity * 0.65 * breath_wave, 0.0, 0.72))
			)

	func _draw_frost_corner(origin: Vector2, sx: float, sy: float, span: float, intensity: float) -> void:
		for band in range(3):
			var s_mul: float = 1.0 - float(band) * 0.28
			var alpha: float = intensity * (0.065 + float(band) * 0.045)
			var tri := PackedVector2Array([
				origin,
				origin + Vector2(sx * span * s_mul, 0.0),
				origin + Vector2(0.0, sy * span * s_mul),
			])
			draw_colored_polygon(tri, Color(0.68, 0.89, 0.97, alpha))

		var needle_col := Color(0.82, 0.95, 1.0, intensity * 0.48)
		var sub_col := Color(0.70, 0.90, 0.98, intensity * 0.30)
		var angles := [0.22, 0.52, 0.78, 1.05, 1.35]
		for k in range(angles.size()):
			var ang: float = float(angles[k])
			var len_k: float = span * (0.62 + 0.30 * float((k + 1) % 2))
			var dir := Vector2(cos(ang) * sx, sin(ang) * sy)
			var tip := origin + dir * len_k
			draw_line(origin, tip, needle_col, 1.25, true)
			# Crystalline side barbs
			var mid_pt := origin + dir * (len_k * 0.58)
			var perp := Vector2(-dir.y, dir.x)
			draw_line(mid_pt, mid_pt + (dir * 0.22 + perp * 0.16) * len_k, sub_col, 1.0, true)
			draw_line(mid_pt, mid_pt + (dir * 0.22 - perp * 0.16) * len_k, sub_col, 1.0, true)

	func _draw_heat_visor(w: float, h: float, intensity: float) -> void:
		var edge_max: float = minf(w, h) * (0.06 + 0.08 * intensity)
		for band in range(4):
			var frac: float = 1.0 - float(band) * 0.22
			var thickness: float = edge_max * frac
			var alpha: float = intensity * (0.042 + float(band) * 0.025)
			var col := Color(0.86, 0.31, 0.13, alpha)
			draw_rect(Rect2(0.0, 0.0, w, thickness), col, true)
			draw_rect(Rect2(0.0, h - thickness, w, thickness), col, true)
			draw_rect(Rect2(0.0, 0.0, thickness, h), col, true)
			draw_rect(Rect2(w - thickness, 0.0, thickness, h), col, true)

		# Smoothly rising golden ember motes along left/right edges
		var mote_count: int = 18
		for i in range(mote_count):
			var fi: float = float(i)
			var on_right: bool = (i % 2) == 1
			var speed: float = 0.18 + 0.04 * float(i % 5)
			var progress: float = fmod(ember_time * speed + fi * 0.173, 1.0)
			var y_pos: float = h * (0.94 - progress * 0.84)
			var sway: float = sin(ember_time * 2.2 + fi * 1.3) * 14.0
			var edge_inset: float = 16.0 + float((i * 19) % 44)
			var x_pos: float = (w - edge_inset - sway) if on_right else (edge_inset + sway)
			var fade: float = sin(progress * PI) * intensity
			var r_mote: float = 1.8 + 1.4 * float(i % 3) * 0.5
			draw_circle(Vector2(x_pos, y_pos), r_mote * 2.2, Color(0.92, 0.42, 0.14, fade * 0.24))
			draw_circle(Vector2(x_pos, y_pos), r_mote, Color(0.98, 0.78, 0.38, fade * 0.72))

		if intensity > 0.24 and visor_font != null:
			var tag := "烈日灼肤 · 炽热预警"
			var fs: int = 12
			var sz: Vector2 = visor_font.get_string_size(tag, HORIZONTAL_ALIGNMENT_LEFT, -1.0, fs)
			draw_string(
				visor_font,
				Vector2((w - sz.x) * 0.5, 98.0),
				tag,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1.0,
				fs,
				Color(0.96, 0.62, 0.34, clampf(intensity * 0.78, 0.0, 0.85))
			)

	func _draw_weightless_visor(w: float, h: float, intensity: float) -> void:
		var y_top: float = h * 0.20
		var y_bot: float = h * 0.80
		var left_x: float = 18.0
		var right_x: float = w - 18.0
		var line_col := Color(0.898, 0.757, 0.482, intensity * 0.46)
		var major_col := Color(0.937, 0.845, 0.620, intensity * 0.76)

		draw_line(Vector2(left_x, y_top), Vector2(left_x, y_bot), line_col, 1.2, true)
		draw_line(Vector2(right_x, y_top), Vector2(right_x, y_bot), line_col, 1.2, true)

		var step_px: float = 20.0
		var drift_px: float = fmod(ember_time * 34.0 * (0.25 + 0.75 * upward_pull), step_px)
		var tick_idx: int = 0
		var y: float = y_bot - drift_px
		while y >= y_top:
			var is_major: bool = (tick_idx % 4) == 0
			var tick_len: float = 14.0 if is_major else 7.0
			var col := major_col if is_major else line_col
			draw_line(Vector2(left_x, y), Vector2(left_x + tick_len, y), col, 1.4 if is_major else 1.0, true)
			draw_line(Vector2(right_x - tick_len, y), Vector2(right_x, y), col, 1.4 if is_major else 1.0, true)
			y -= step_px
			tick_idx += 1

		if intensity > 0.22 and visor_font != null:
			var tag := "天潮失重 · 浮空示廓"
			var fs: int = 12
			var sz: Vector2 = visor_font.get_string_size(tag, HORIZONTAL_ALIGNMENT_LEFT, -1.0, fs)
			draw_string(
				visor_font,
				Vector2((w - sz.x) * 0.5, 116.0),
				tag,
				HORIZONTAL_ALIGNMENT_LEFT,
				-1.0,
				fs,
				Color(0.92, 0.80, 0.52, clampf(intensity * 0.82, 0.0, 0.88))
			)


class ForecastChartControl extends Control:
	var chart_font: Font = null
	var temp_curve: PackedFloat32Array = PackedFloat32Array()
	var precision_bits: int = 16
	var horizon_days: float = 30.0
	var predicted_chaotic: bool = false
	var eclipse_blind_spot: bool = false
	var chaos_divergence: float = 0.0

	func _init() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		custom_minimum_size = Vector2(0.0, 154.0)
		size_flags_horizontal = Control.SIZE_EXPAND_FILL

	func set_forecast_data(forecast: Dictionary) -> void:
		precision_bits = int(forecast.get("precision_bits", 16))
		horizon_days = float(forecast.get("horizon_days", 30.0))
		var era_raw: Variant = forecast.get("predicted_era", "STABLE_ERA")
		if era_raw is int or era_raw is float:
			predicted_chaotic = int(era_raw) != 0
		else:
			predicted_chaotic = str(era_raw).strip_edges().to_upper().contains("CHAOTIC")
		eclipse_blind_spot = bool(forecast.get("eclipse_blind_spot_risk", false))
		chaos_divergence = float(forecast.get("chaos_divergence_index", 0.0))

		var curve_pts := PackedFloat32Array()
		var raw_curve: Variant = forecast.get("predicted_temp_kelvin_curve", [])
		if raw_curve is PackedFloat32Array:
			curve_pts = raw_curve as PackedFloat32Array
		elif raw_curve is Array:
			for v in (raw_curve as Array):
				if v is float or v is int:
					curve_pts.append(float(v))
		temp_curve = curve_pts
		queue_redraw()

	func _draw() -> void:
		var w: float = size.x
		var h: float = size.y
		if w < 60.0 or h < 60.0:
			return

		draw_rect(Rect2(0.0, 0.0, w, h), Color(0.036, 0.029, 0.025, 0.96), true)
		draw_rect(Rect2(0.5, 0.5, w - 1.0, h - 1.0), Color(0.561, 0.420, 0.224, 0.85), false, 1.0)

		var fnt: Font = chart_font if chart_font != null else get_theme_default_font()
		var pad_l: float = 40.0
		var pad_r: float = 12.0
		var pad_t: float = 24.0
		var pad_b: float = 22.0
		var pw: float = maxf(w - pad_l - pad_r, 10.0)
		var ph: float = maxf(h - pad_t - pad_b, 10.0)

		# Header status strip inside chart
		if fnt != null:
			var era_cn := "乱纪" if predicted_chaotic else "恒纪"
			var hdr_txt := "%d位推演 · 断：%s · 混沌偏离 %.2f" % [precision_bits, era_cn, chaos_divergence]
			draw_string(fnt, Vector2(8.0, 16.0), hdr_txt, HORIZONTAL_ALIGNMENT_LEFT, w - 16.0, 11, Color(0.898, 0.757, 0.482, 0.95))

		if temp_curve.size() < 2:
			if fnt != null:
				var empty_txt := "点击「推演万年历寒暑图」绘算未来寒暑曲线"
				draw_string(fnt, Vector2(12.0, h * 0.54), empty_txt, HORIZONTAL_ALIGNMENT_LEFT, w - 24.0, 12, Color(0.675, 0.616, 0.537, 0.85))
			return

		var min_k: float = 170.0
		var max_k: float = 430.0
		for v in temp_curve:
			min_k = minf(min_k, v - 22.0)
			max_k = maxf(max_k, v + 22.0)
		var span_k: float = maxf(max_k - min_k, 40.0)

		# Plot grid border
		draw_rect(Rect2(pad_l, pad_t, pw, ph), Color(0.561, 0.420, 0.224, 0.30), false, 1.0)

		# Freezing line (273 K - jade-cyan) & Boiling line (373 K - cinnabar-red)
		var y_freeze: float = pad_t + ph * (1.0 - clampf((273.15 - min_k) / span_k, 0.0, 1.0))
		var y_boil: float = pad_t + ph * (1.0 - clampf((373.15 - min_k) / span_k, 0.0, 1.0))
		draw_line(Vector2(pad_l, y_freeze), Vector2(pad_l + pw, y_freeze), Color(0.455, 0.785, 0.745, 0.78), 1.2, true)
		draw_line(Vector2(pad_l, y_boil), Vector2(pad_l + pw, y_boil), Color(0.820, 0.255, 0.196, 0.82), 1.2, true)

		if fnt != null:
			draw_string(fnt, Vector2(4.0, y_freeze + 4.0), "273K", HORIZONTAL_ALIGNMENT_LEFT, 36.0, 10, Color(0.55, 0.84, 0.80, 0.90))
			draw_string(fnt, Vector2(4.0, y_boil + 4.0), "373K", HORIZONTAL_ALIGNMENT_LEFT, 36.0, 10, Color(0.88, 0.35, 0.26, 0.92))

		var poly := PackedVector2Array()
		var n: int = temp_curve.size()
		for i in range(n):
			var tx: float = pad_l + (float(i) / float(n - 1)) * pw
			var norm_y: float = clampf((temp_curve[i] - min_k) / span_k, 0.0, 1.0)
			var ty: float = pad_t + ph * (1.0 - norm_y)
			poly.append(Vector2(tx, ty))

		# Subtle shaded fill under temperature curve
		var fill_poly := PackedVector2Array(poly)
		fill_poly.append(Vector2(pad_l + pw, pad_t + ph))
		fill_poly.append(Vector2(pad_l, pad_t + ph))
		draw_colored_polygon(fill_poly, Color(0.784, 0.608, 0.329, 0.13))

		draw_polyline(poly, Color(0.898, 0.757, 0.482, 0.96), 2.0, true)

		for i in range(n):
			var pt := poly[i]
			var val_k: float = temp_curve[i]
			var dot_col := Color(0.898, 0.757, 0.482, 0.95)
			if val_k >= 373.15:
				dot_col = Color(0.90, 0.30, 0.22, 1.0)
			elif val_k <= 273.15:
				dot_col = Color(0.55, 0.84, 0.92, 1.0)
			draw_circle(pt, 2.3, dot_col)

		if fnt != null:
			var warn_txt := "冰点273K(青) · 沸点373K(朱)"
			var warn_col := Color(0.675, 0.616, 0.537, 0.92)
			if eclipse_blind_spot:
				warn_txt = "【第184号文明日食盲区告警】掩星致算历失准"
				warn_col = Color(0.92, 0.34, 0.24, 1.0)
			elif chaos_divergence >= 0.35:
				warn_txt = "【混沌发散警示】有限精度难以逾越李雅普诺夫视界"
				warn_col = Color(0.92, 0.62, 0.28, 0.98)
			draw_string(fnt, Vector2(8.0, h - 6.0), warn_txt, HORIZONTAL_ALIGNMENT_LEFT, w - 16.0, 10, warn_col)


class ExodusGridControl extends Control:
	var grid_font: Font = null
	var ships_completed: int = 0
	var fleet_ignited: bool = false
	var pulse_phase: float = 0.0

	func _init() -> void:
		mouse_filter = Control.MOUSE_FILTER_IGNORE
		custom_minimum_size = Vector2(0.0, 184.0)
		size_flags_horizontal = Control.SIZE_EXPAND_FILL

	func set_exodus_state(ships: int, ignited: bool, phase: float) -> void:
		var changed := (ships_completed != ships) or (fleet_ignited != ignited) or ignited
		ships_completed = clampi(ships, 0, 1000)
		fleet_ignited = ignited
		pulse_phase = phase
		if changed:
			queue_redraw()

	func _draw() -> void:
		var w: float = size.x
		var h: float = size.y
		if w < 80.0 or h < 80.0:
			return

		draw_rect(Rect2(0.0, 0.0, w, h), Color(0.030, 0.025, 0.022, 0.98), true)
		draw_rect(Rect2(0.5, 0.5, w - 1.0, h - 1.0), Color(0.561, 0.420, 0.224, 0.88), false, 1.0)

		if fleet_ignited:
			var glow_a: float = 0.14 + 0.06 * sin(pulse_phase * 2.8)
			draw_rect(Rect2(2.0, h * 0.65, w - 4.0, h * 0.33), Color(0.95, 0.72, 0.32, glow_a), true)

		var footer_h: float = 22.0
		var side: float = minf(w - 24.0, h - footer_h - 14.0)
		side = maxf(side, 60.0)
		var ox: float = (w - side) * 0.5
		var oy: float = 8.0 + ((h - footer_h - 12.0) - side) * 0.5

		# Square 30x30 synchronous-orbit guide frame
		draw_rect(Rect2(ox - 3.0, oy - 3.0, side + 6.0, side + 6.0), Color(0.784, 0.608, 0.329, 0.36), false, 1.0)

		var step: float = side / 29.0
		var lit_dots: int = clampi(int(round(float(ships_completed) * 900.0 / 1000.0)), 0, 900)
		var pulse_bright: float = 0.86 + 0.14 * sin(pulse_phase * 4.0)
		var lit_col := Color(1.0, 0.94, 0.72, pulse_bright) if fleet_ignited else Color(0.898, 0.757, 0.482, 0.94)
		var dim_col := Color(0.32, 0.25, 0.18, 0.45)

		for row in range(30):
			var py: float = oy + float(row) * step
			for col in range(30):
				var idx: int = row * 30 + col
				var px: float = ox + float(col) * step
				if idx < lit_dots:
					if fleet_ignited:
						draw_rect(Rect2(px - 1.7, py - 1.7, 3.4, 3.4), Color(0.95, 0.70, 0.28, 0.34), true)
					draw_rect(Rect2(px - 1.0, py - 1.0, 2.2, 2.2), lit_col, true)
				else:
					draw_rect(Rect2(px - 0.65, py - 0.65, 1.3, 1.3), dim_col, true)

		var fnt: Font = grid_font if grid_font != null else get_theme_default_font()
		if fnt != null:
			var status_str := "千舰既燃 · 破晓启航" if fleet_ignited else ("阵成待命 · 破晓点火" if ships_completed >= 1000 else "铸舰集结中")
			var cap := "30x30 同步轨道星阵 · %d / 1000 舰（%s）" % [ships_completed, status_str]
			draw_string(fnt, Vector2(8.0, h - 6.0), cap, HORIZONTAL_ALIGNMENT_LEFT, w - 16.0, 11, Color(0.898, 0.757, 0.482, 0.95))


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

		if draw_top_glow:
			draw_line(
				Vector2(10.0, 2.5),
				Vector2(w - 10.0, 2.5),
				Color(rivet_color.r, rivet_color.g, rivet_color.b, 0.22),
				2.0,
				true
			)

		draw_rect(Rect2(0.75, 0.75, w - 1.5, h - 1.5), outer_color, false, 1.5)
		if draw_inner_hairline and w > 24.0 and h > 20.0:
			draw_rect(Rect2(4.5, 4.5, w - 9.0, h - 9.0), inlay_color, false, 1.0)

		if draw_fretwork:
			var cs: float = minf(corner_size, minf(w * 0.32, h * 0.38))
			if cs >= 6.0:
				_draw_meander_corner(Vector2(2.0, 2.0), 1.0, 1.0, cs)
				_draw_meander_corner(Vector2(w - 2.0, 2.0), -1.0, 1.0, cs)
				_draw_meander_corner(Vector2(2.0, h - 2.0), 1.0, -1.0, cs)
				_draw_meander_corner(Vector2(w - 2.0, h - 2.0), -1.0, -1.0, cs)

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
		var outer_pts := PackedVector2Array([
			origin + Vector2(sx * cs, 0.0),
			origin,
			origin + Vector2(0.0, sy * cs),
		])
		draw_polyline(outer_pts, gold, 2.0, true)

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
		custom_minimum_size = Vector2(0.0, 10.0)
		size_flags_horizontal = Control.SIZE_EXPAND_FILL

	func _draw() -> void:
		var w: float = size.x
		var cy: float = size.y * 0.5
		if w < 30.0:
			return
		var mid: float = w * 0.5
		var span: float = minf(24.0, w * 0.16)

		draw_line(Vector2(2.0, cy), Vector2(mid - span, cy), Color(line_color.r, line_color.g, line_color.b, 0.45), 1.0, true)
		draw_line(Vector2(mid + span, cy), Vector2(w - 2.0, cy), Color(line_color.r, line_color.g, line_color.b, 0.45), 1.0, true)

		var left_hook := PackedVector2Array([
			Vector2(mid - span, cy),
			Vector2(mid - span * 0.55, cy - 2.6),
			Vector2(mid - 7.0, cy),
			Vector2(mid - span * 0.55, cy + 2.6),
			Vector2(mid - span, cy),
		])
		var right_hook := PackedVector2Array([
			Vector2(mid + span, cy),
			Vector2(mid + span * 0.55, cy - 2.6),
			Vector2(mid + 7.0, cy),
			Vector2(mid + span * 0.55, cy + 2.6),
			Vector2(mid + span, cy),
		])
		draw_polyline(left_hook, line_color, 1.1, true)
		draw_polyline(right_hook, line_color, 1.1, true)

		var pts := PackedVector2Array([
			Vector2(mid, cy - 3.6),
			Vector2(mid + 4.0, cy),
			Vector2(mid, cy + 3.6),
			Vector2(mid - 4.0, cy),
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

		draw_rect(Rect2(1.0, 1.0, w - 2.0, h - 2.0), seal_bg, true)
		draw_rect(Rect2(0.5, 0.5, w - 1.0, h - 1.0), Color(0.05, 0.03, 0.02, 0.65), false, 1.0)
		draw_rect(Rect2(3.0, 3.0, w - 6.0, h - 6.0), Color(ink_color.r, ink_color.g, ink_color.b, 0.88), false, 1.2)
		if w >= 32.0:
			draw_rect(Rect2(5.2, 5.2, w - 10.4, h - 10.4), Color(ink_color.r, ink_color.g, ink_color.b, 0.35), false, 0.8)

		var fnt: Font = seal_font if seal_font != null else get_theme_default_font()
		if fnt == null or seal_text.is_empty():
			return

		var n: int = seal_text.length()
		if n == 1:
			var fs1: int = int(clampf(w * 0.52, 10.0, 22.0))
			_draw_centered_char(fnt, seal_text, Vector2(w * 0.5, h * 0.5), fs1)
		elif n == 2:
			var fs2: int = int(clampf(h * 0.36, 9.0, 16.0))
			_draw_centered_char(fnt, seal_text.substr(0, 1), Vector2(w * 0.5, h * 0.30), fs2)
			_draw_centered_char(fnt, seal_text.substr(1, 1), Vector2(w * 0.5, h * 0.71), fs2)
		else:
			var fs4: int = int(clampf(w * 0.31, 8.0, 14.0))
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

		var gap: float = 7.0
		var arm: float = 16.0 if not zoomed else 46.0
		draw_line(c + Vector2(-arm, 0.0), c + Vector2(-gap, 0.0), primary, 1.4, true)
		draw_line(c + Vector2(gap, 0.0), c + Vector2(arm, 0.0), primary, 1.4, true)
		draw_line(c + Vector2(0.0, -arm), c + Vector2(0.0, -gap), primary, 1.4, true)
		draw_line(c + Vector2(0.0, gap), c + Vector2(0.0, arm), primary, 1.4, true)
		draw_arc(c, 3.2, 0.0, TAU, 16, primary, 1.1, true)

		if not zoomed:
			return

		var r_outer: float = 164.0
		var r_grad: float = 146.0
		var r_inner: float = 116.0
		var ring_col := alert if omen_active else bronze

		draw_arc(c, r_outer, 0.0, TAU, 72, ring_col, 2.0, true)
		draw_arc(c, r_grad, 0.0, TAU, 72, Color(gold.r, gold.g, gold.b, 0.45), 1.0, true)
		draw_arc(c, r_inner, 0.0, TAU, 64, Color(bronze.r, bronze.g, bronze.b, 0.42), 1.2, true)

		var oct_pts := PackedVector2Array()
		for k in range(9):
			var ang: float = (float(k) * TAU / 8.0) + (PI / 8.0)
			oct_pts.append(c + Vector2(cos(ang), sin(ang)) * (r_outer + 10.0))
		draw_polyline(oct_pts, Color(bronze.r, bronze.g, bronze.b, 0.55), 1.3, true)

		for m in range(28):
			var ang_m: float = float(m) * TAU / 28.0 - PI * 0.5
			var dir := Vector2(cos(ang_m), sin(ang_m))
			var is_major := (m % 7) == 0
			var r0: float = r_grad - (9.0 if is_major else 4.5)
			var r1: float = r_outer - 2.0
			draw_line(c + dir * r0, c + dir * r1, primary if is_major else Color(gold.r, gold.g, gold.b, 0.52), 1.5 if is_major else 1.0, true)

		for step in [24.0, 40.0, 68.0, 96.0]:
			var tick: float = 3.5 if step < 60.0 else 5.0
			draw_line(c + Vector2(step, -tick), c + Vector2(step, tick), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)
			draw_line(c + Vector2(-step, -tick), c + Vector2(-step, tick), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)
			draw_line(c + Vector2(-tick, step), c + Vector2(tick, step), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)
			draw_line(c + Vector2(-tick, -step), c + Vector2(tick, -step), Color(gold.r, gold.g, gold.b, 0.55), 1.0, true)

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

# Runtime HUD & Gameplay Agency State
var _drawer_open: bool = true
var _workstation_open: bool = false
var _workstation_tab: int = 0
var _directive_collapsed: bool = false
var _stele_cycle_index: int = 0
var _stele_reader_index: int = 0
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
var _last_settlements_summary: String = ""

# Active Objective Progression Tracking
var _surveyed_star_count: int = 0
var _qin1_run_done: bool = false
var _survival_decree_done: bool = false
var _stele_action_done: bool = false

# Interactive Qin-1 & Survival Workbench State
var _qin1_a: int = 1
var _qin1_b: int = 1
var _qin1_cin: int = 0
var _qin1_gate_mode: String = "FULL_ADDER"
var _qin1_fault_active: bool = false
var _qin1_fault_soldier_idx: int = 412
var _dehydrate_ratio_pct: int = 85
var _active_sandbox_scenario: String = "STABLE_DAWN"
var _active_time_scale: float = 1.0

var _pending_update_url: String = ""
var _pending_update_sha256: String = ""
var _pending_update_filename: String = ""
var _verified_update_path: String = ""

# Root & Somatic Visor
var _root_control: Control = null
var _somatic_visor: SomaticVisorOverlay = null

# Top Celestial Astrolabe Banner widgets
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
var _tactical_mode_btn: Button = null
var _workstation_toggle_btn: Button = null
var _fullscreen_btn: Button = null
var _screen_toggle_btn: Button = null

# Left Directive & Fast-Travel Compass widgets
var _directive_panel: PanelContainer = null
var _directive_body: VBoxContainer = null
var _directive_collapse_btn: Button = null
var _directive_stage_label: Label = null
var _directive_title_label: Label = null
var _directive_desc_label: Label = null

# Right Diegetic Workstation Drawer widgets
var _workstation_panel: PanelContainer = null
var _ws_tab_buttons: Array[Button] = []
var _ws_tab_pages: Array[Control] = []

# Tab 0: Qin-1 & Ephemeris widgets
var _qin1_a_btn: Button = null
var _qin1_b_btn: Button = null
var _qin1_cin_btn: Button = null
var _qin1_gate_buttons: Dictionary = {}
var _qin1_readout_label: Label = null
var _qin1_fault_label: Label = null
var _precision_buttons: Dictionary = {}
var _forecast_chart: ForecastChartControl = null

# Tab 1: Survival & Sandbox Director widgets
var _dehydrate_ratio_label: Label = null
var _dehydrate_preview_label: Label = null
var _dehydrate_slider: HSlider = null
var _survival_env_hint_label: Label = null
var _sandbox_director_box: VBoxContainer = null
var _online_director_box: VBoxContainer = null
var _online_status_label: Label = null
var _scenario_buttons: Dictionary = {}
var _timescale_buttons: Dictionary = {}

# Tab 2: Stele Reader & 30x30 Exodus Shipyard widgets
var _stele_count_label: Label = null
var _stele_rubbing_title: Label = null
var _stele_rubbing_body: Label = null
var _exodus_grid: ExodusGridControl = null
var _ws_exodus_ignite_btn: Button = null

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
	_refresh_qin1_workbench_ui()
	_refresh_dehydrate_preview()
	_refresh_stele_reader()
	_refresh_fullscreen_button()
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
	_ui_theme.default_font_size = 13

	for ctrl_type in ["Label", "Button", "OptionButton", "LineEdit", "RichTextLabel", "PopupMenu"]:
		_ui_theme.set_font("font", ctrl_type, _classic_body_font)

	_ui_theme.set_font("normal_font", "RichTextLabel", _classic_body_font)
	_ui_theme.set_font("bold_font", "RichTextLabel", _serif_title_font)

	var popup_bg := _make_flat_style(COL_EBONY_BG, COL_BRONZE_OUTER, 6, 6, 1)
	var popup_hover := _make_flat_style(COL_SLIP_HOVER, COL_GOLD_INLAY, 6, 4, 1)
	_ui_theme.set_stylebox("panel", "PopupMenu", popup_bg)
	_ui_theme.set_stylebox("hover", "PopupMenu", popup_hover)
	_ui_theme.set_color("font_color", "PopupMenu", COL_WHITE_JADE)
	_ui_theme.set_color("font_hover_color", "PopupMenu", COL_GOLD_BRIGHT)
	_ui_theme.set_color("font_accelerator_color", "PopupMenu", COL_BAMBOO_MUTED)
	_ui_theme.set_font_size("font_size", "PopupMenu", 13)

	var slider_bg := _make_flat_style(COL_LACQUER_BG, COL_BRONZE_OUTER, 2, 4, 1)
	var slider_fill := _make_flat_style(COL_CINNABAR, COL_GOLD_BRIGHT, 2, 4, 1)
	_ui_theme.set_stylebox("slider", "HSlider", slider_bg)
	_ui_theme.set_stylebox("grabber_area", "HSlider", slider_fill)
	_ui_theme.set_stylebox("grabber_area_highlight", "HSlider", slider_fill)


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
		if _walker.has_signal("tactical_mode_changed"):
			_walker.connect("tactical_mode_changed", Callable(self, "_on_tactical_mode_changed"))
		if _walker.has_signal("star_surveyed"):
			_walker.connect("star_surveyed", Callable(self, "_on_star_surveyed"))
		if _walker.has_signal("workstation_requested"):
			_walker.connect("workstation_requested", Callable(self, "_on_workstation_requested"))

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

	# Z-order 0: Somatic "Desktop V-Suit" Environmental Visor
	_somatic_visor = SomaticVisorOverlay.new()
	_somatic_visor.name = "SomaticVisorOverlay"
	_somatic_visor.visor_font = _serif_title_font
	_root_control.add_child(_somatic_visor)

	_build_top_astrolabe_banner()
	_build_directive_and_compass()
	_build_center_mozi_reticle()
	_build_workstation_drawer()
	_build_bottom_decree_dock()
	_build_lacquer_folding_screen()


# ---------------------------------------------------------------------------
# Zone 1: Top Celestial Astrolabe Banner (司天监 · 浑天星晷横卷)
# ---------------------------------------------------------------------------
func _build_top_astrolabe_banner() -> void:
	var beam := _create_framed_panel(COL_LACQUER_BG, 10, 6, 12.0, true, true, true)
	beam.name = "TopTelemetryBar"
	beam.anchor_left = 0.01
	beam.anchor_top = 0.0
	beam.anchor_right = 0.99
	beam.anchor_bottom = 0.0
	beam.offset_left = 0.0
	beam.offset_top = 8.0
	beam.offset_right = 0.0
	beam.offset_bottom = 78.0
	beam.mouse_filter = Control.MOUSE_FILTER_PASS
	_root_control.add_child(beam)

	var content_margin := beam.get_node("ContentMargin") as MarginContainer
	content_margin.mouse_filter = Control.MOUSE_FILTER_PASS

	var plaques := HBoxContainer.new()
	plaques.add_theme_constant_override("separation", 8)
	plaques.mouse_filter = Control.MOUSE_FILTER_PASS
	content_margin.add_child(plaques)

	# Plaque 1: 纪元玉牌
	var p1 := HBoxContainer.new()
	p1.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p1.size_flags_stretch_ratio = 1.00
	p1.add_theme_constant_override("separation", 8)
	p1.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p1)

	_era_seal = CinnabarSealControl.new("恒纪", 36.0, COL_JADE, _serif_title_font)
	p1.add_child(_era_seal)

	var p1_text := VBoxContainer.new()
	p1_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p1_text.alignment = BoxContainer.ALIGNMENT_CENTER
	p1_text.add_theme_constant_override("separation", 2)
	p1_text.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p1.add_child(p1_text)

	_civ_title_label = _make_ellipsis_label("第 一九二 号文明", 15, COL_GOLD_BRIGHT, true)
	p1_text.add_child(_civ_title_label)

	_era_sub_label = _make_ellipsis_label("先秦青铜世 · 周文王执政 · 东土朝歌", 11, COL_BAMBOO_MUTED, false)
	p1_text.add_child(_era_sub_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Plaque 2: 三体天象仪
	var p2 := VBoxContainer.new()
	p2.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p2.size_flags_stretch_ratio = 1.00
	p2.alignment = BoxContainer.ALIGNMENT_CENTER
	p2.add_theme_constant_override("separation", 2)
	p2.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p2)

	var p2_top := HBoxContainer.new()
	p2_top.add_theme_constant_override("separation", 6)
	p2_top.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p2.add_child(p2_top)

	_stars_primary_label = _make_ellipsis_label("真阳 壹 · 飞星 贰", 14, COL_WHITE_JADE, true)
	p2_top.add_child(_stars_primary_label)

	_omen_badge_panel = PanelContainer.new()
	_omen_badge_panel.visible = false
	_omen_badge_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_omen_badge_panel.add_theme_stylebox_override("panel", _make_flat_style(COL_CINNABAR, COL_GOLD_BRIGHT, 5, 1, 1))
	p2_top.add_child(_omen_badge_panel)

	_omen_badge_label = Label.new()
	_omen_badge_label.add_theme_font_override("font", _serif_title_font)
	_omen_badge_label.add_theme_font_size_override("font_size", 11)
	_omen_badge_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_omen_badge_label.text = "飞星不动·大凶"
	_omen_badge_panel.add_child(_omen_badge_label)

	_sky_phase_label = _make_ellipsis_label("晴空朗日 · 算历：未编", 11, COL_GOLD_INLAY, false)
	p2.add_child(_sky_phase_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Plaque 3: 寒暑圭表与潮汐
	var p3 := VBoxContainer.new()
	p3.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p3.size_flags_stretch_ratio = 1.15
	p3.alignment = BoxContainer.ALIGNMENT_CENTER
	p3.add_theme_constant_override("separation", 2)
	p3.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p3)

	_thermal_line_label = _make_ellipsis_label("寒暑：+0.9 °C (274 K) · 辐照 1361 W/m²", 12, COL_WHITE_JADE, false)
	p3.add_child(_thermal_line_label)

	_gravity_line_label = _make_ellipsis_label("重力：9.80 m/s² · 更漏：一倍常速", 11, COL_BAMBOO_MUTED, false)
	p3.add_child(_gravity_line_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Plaque 4: 远征与司天驿站
	var p4 := VBoxContainer.new()
	p4.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	p4.size_flags_stretch_ratio = 0.98
	p4.alignment = BoxContainer.ALIGNMENT_CENTER
	p4.add_theme_constant_override("separation", 2)
	p4.mouse_filter = Control.MOUSE_FILTER_IGNORE
	plaques.add_child(p4)

	_exodus_top_label = _make_ellipsis_label("星阵：300/1000 舰 · 残碑 2/3", 12, COL_GOLD_INLAY, false)
	p4.add_child(_exodus_top_label)

	_net_top_label = _make_ellipsis_label("独步演武 · [Alt] 唤鼠点控", 11, COL_BAMBOO_MUTED, false)
	p4.add_child(_net_top_label)

	plaques.add_child(_make_vertical_bronze_rule())

	# Quick Interactive Mode Buttons (2x2 compact matrix fits cleanly in 70px height)
	var quick_grid := GridContainer.new()
	quick_grid.columns = 2
	quick_grid.add_theme_constant_override("h_separation", 5)
	quick_grid.add_theme_constant_override("v_separation", 4)
	quick_grid.size_flags_horizontal = Control.SIZE_SHRINK_END
	quick_grid.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	plaques.add_child(quick_grid)

	_tactical_mode_btn = _make_compact_button("[C] 堪舆俯瞰", false, 98.0, 24.0)
	_tactical_mode_btn.pressed.connect(_toggle_tactical_mode)
	quick_grid.add_child(_tactical_mode_btn)

	_workstation_toggle_btn = _make_compact_button("[Q] 司天工坊", true, 98.0, 24.0)
	_workstation_toggle_btn.pressed.connect(_toggle_workstation)
	quick_grid.add_child(_workstation_toggle_btn)

	_fullscreen_btn = _make_compact_button("[F11] 全屏", false, 98.0, 24.0)
	_fullscreen_btn.pressed.connect(_toggle_fullscreen)
	quick_grid.add_child(_fullscreen_btn)

	_screen_toggle_btn = _make_compact_button("[Tab] 屏风", false, 98.0, 24.0)
	_screen_toggle_btn.pressed.connect(_toggle_drawer)
	quick_grid.add_child(_screen_toggle_btn)


# ---------------------------------------------------------------------------
# Zone 1B: Left Active Sovereign Directive & Fast-Travel Compass (司天急务与九州御道)
# ---------------------------------------------------------------------------
func _build_directive_and_compass() -> void:
	_directive_panel = _create_framed_panel(COL_LACQUER_BG, 10, 8, 11.0, true, false, true)
	_directive_panel.name = "DirectiveCompassPanel"
	_directive_panel.anchor_left = 0.012
	_directive_panel.anchor_top = 0.0
	_directive_panel.anchor_right = 0.012
	_directive_panel.anchor_bottom = 0.0
	_directive_panel.offset_left = 0.0
	_directive_panel.offset_top = 86.0
	_directive_panel.offset_right = 310.0
	_directive_panel.offset_bottom = 86.0
	_directive_panel.custom_minimum_size = Vector2(296.0, 0.0)
	_root_control.add_child(_directive_panel)

	var margin := _directive_panel.get_node("ContentMargin") as MarginContainer
	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 6)
	margin.add_child(vbox)

	# Header Row
	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 7)
	vbox.add_child(hdr)

	hdr.add_child(CinnabarSealControl.new("急务", 26.0, COL_CINNABAR, _serif_title_font))

	var hdr_title := _make_ellipsis_label("司天急务与九州御道", 14, COL_GOLD_BRIGHT, true)
	hdr.add_child(hdr_title)

	_directive_collapse_btn = _make_compact_button("[H] 收", false, 52.0, 22.0)
	_directive_collapse_btn.pressed.connect(_toggle_directive_collapsed)
	hdr.add_child(_directive_collapse_btn)

	# Collapsible Body
	_directive_body = VBoxContainer.new()
	_directive_body.add_theme_constant_override("separation", 6)
	vbox.add_child(_directive_body)

	_directive_body.add_child(GuofengDivider.new())

	_directive_stage_label = _make_ellipsis_label("当前敕命进度：第 壹 / 伍 阶", 11, COL_JADE_BRIGHT, false)
	_directive_body.add_child(_directive_stage_label)

	_directive_title_label = Label.new()
	_directive_title_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_directive_title_label.add_theme_font_override("font", _serif_title_font)
	_directive_title_label.add_theme_font_size_override("font_size", 13)
	_directive_title_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	_directive_title_label.text = "壹 · 观象授时"
	_directive_body.add_child(_directive_title_label)

	_directive_desc_label = Label.new()
	_directive_desc_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_directive_desc_label.add_theme_font_size_override("font_size", 12)
	_directive_desc_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_directive_desc_label.text = "右键举墨子窥管，左键测绘天穹三星（已测 0 / 3 星）— 或按 [C] 切换堪舆俯瞰直击奇观"
	_directive_body.add_child(_directive_desc_label)

	_directive_body.add_child(GuofengDivider.new())

	var wp_hdr := _make_ellipsis_label("九州御道直达（点击或按 F1-F6）", 11, COL_GOLD_INLAY, true)
	_directive_body.add_child(wp_hdr)

	var wp_grid := GridContainer.new()
	wp_grid.columns = 2
	wp_grid.add_theme_constant_override("h_separation", 5)
	wp_grid.add_theme_constant_override("v_separation", 4)
	_directive_body.add_child(wp_grid)

	for wp in WAYPOINT_PRESETS:
		var wp_id := str(wp["id"])
		var wp_btn := _make_compact_button(str(wp["label"]), false, 0.0, 26.0)
		wp_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		wp_btn.pressed.connect(_teleport_to_landmark.bind(wp_id))
		wp_grid.add_child(wp_btn)

	var hint_lbl := Label.new()
	hint_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint_lbl.add_theme_font_size_override("font_size", 11)
	hint_lbl.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	hint_lbl.text = "按住 [Alt] 唤出鼠标直点政令 · [C] 俯瞰点选建筑 · [Q] 司天工坊"
	_directive_body.add_child(hint_lbl)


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
	_reticle_overlay.offset_left = -190.0
	_reticle_overlay.offset_top = -190.0
	_reticle_overlay.offset_right = 190.0
	_reticle_overlay.offset_bottom = 190.0
	_root_control.add_child(_reticle_overlay)

	# Contextual [E] / Hovered Landmark Prompt Tablet (proportional width)
	_prompt_panel = _create_framed_panel(COL_LACQUER_BG, 12, 6, 9.0, true, false, false)
	_prompt_panel.name = "InteractionPrompt"
	_prompt_panel.visible = false
	_prompt_panel.anchor_left = 0.24
	_prompt_panel.anchor_top = 0.5
	_prompt_panel.anchor_right = 0.76
	_prompt_panel.anchor_bottom = 0.5
	_prompt_panel.offset_left = 0.0
	_prompt_panel.offset_top = 64.0
	_prompt_panel.offset_right = 0.0
	_prompt_panel.offset_bottom = 108.0
	_prompt_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_prompt_panel)

	var prompt_margin := _prompt_panel.get_node("ContentMargin") as MarginContainer
	prompt_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var prompt_row := HBoxContainer.new()
	prompt_row.alignment = BoxContainer.ALIGNMENT_CENTER
	prompt_row.add_theme_constant_override("separation", 8)
	prompt_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	prompt_margin.add_child(prompt_row)

	var e_seal := CinnabarSealControl.new("格物", 28.0, COL_CINNABAR, _serif_title_font)
	prompt_row.add_child(e_seal)

	_prompt_label = _make_ellipsis_label("", 13, COL_WHITE_JADE, false)
	_prompt_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_prompt_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	prompt_row.add_child(_prompt_label)

	# Star Examination Jade Slip (proportional anchors — never clips on 1280x720)
	_inspector_panel = _create_framed_panel(COL_LACQUER_BG, 12, 10, 12.0, true, true, true)
	_inspector_panel.name = "StarInspectorPanel"
	_inspector_panel.visible = false
	_inspector_panel.anchor_left = 0.66
	_inspector_panel.anchor_top = 0.24
	_inspector_panel.anchor_right = 0.98
	_inspector_panel.anchor_bottom = 0.62
	_inspector_panel.offset_left = 0.0
	_inspector_panel.offset_top = 0.0
	_inspector_panel.offset_right = 0.0
	_inspector_panel.offset_bottom = 0.0
	_inspector_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_inspector_panel)

	var insp_margin := _inspector_panel.get_node("ContentMargin") as MarginContainer
	insp_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var insp_vbox := VBoxContainer.new()
	insp_vbox.add_theme_constant_override("separation", 5)
	insp_vbox.mouse_filter = Control.MOUSE_FILTER_IGNORE
	insp_margin.add_child(insp_vbox)

	var insp_hdr := HBoxContainer.new()
	insp_hdr.add_theme_constant_override("separation", 8)
	insp_hdr.mouse_filter = Control.MOUSE_FILTER_IGNORE
	insp_vbox.add_child(insp_hdr)

	insp_hdr.add_child(CinnabarSealControl.new("观象", 28.0, COL_CINNABAR, _serif_title_font))

	_inspector_title_label = _make_ellipsis_label("墨子玉衡窥管 · 星辰考据", 14, COL_GOLD_BRIGHT, true)
	insp_hdr.add_child(_inspector_title_label)

	insp_vbox.add_child(GuofengDivider.new())

	_inspector_label = Label.new()
	_inspector_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_inspector_label.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_inspector_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_inspector_label.add_theme_font_size_override("font_size", 12)
	_inspector_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	insp_vbox.add_child(_inspector_label)


# ---------------------------------------------------------------------------
# Zone 2B: Diegetic Right-Side Interactive Workstation Drawer (司天格物工坊)
# ---------------------------------------------------------------------------
func _build_workstation_drawer() -> void:
	_workstation_panel = _create_framed_panel(COL_LACQUER_BG, 14, 10, 14.0, true, true, true)
	_workstation_panel.name = "WorkstationDrawer"
	_workstation_panel.visible = false
	_workstation_panel.anchor_left = 0.64
	_workstation_panel.anchor_right = 0.988
	_workstation_panel.anchor_top = 0.09
	_workstation_panel.anchor_bottom = 0.87
	_workstation_panel.offset_left = 0.0
	_workstation_panel.offset_right = 0.0
	_workstation_panel.offset_top = 0.0
	_workstation_panel.offset_bottom = 0.0
	_root_control.add_child(_workstation_panel)

	var margin := _workstation_panel.get_node("ContentMargin") as MarginContainer
	var main_vbox := VBoxContainer.new()
	main_vbox.add_theme_constant_override("separation", 7)
	margin.add_child(main_vbox)

	# Workstation Header
	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 8)
	main_vbox.add_child(hdr)

	hdr.add_child(CinnabarSealControl.new("工坊", 30.0, COL_CINNABAR, _serif_title_font))

	var title_box := VBoxContainer.new()
	title_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_box.add_theme_constant_override("separation", 1)
	hdr.add_child(title_box)

	title_box.add_child(_make_ellipsis_label("司天格物工坊", 16, COL_GOLD_BRIGHT, true))
	title_box.add_child(_make_ellipsis_label("不遮荒原 · 实操推演 · 敕令直达", 11, COL_BAMBOO_MUTED, false))

	var close_btn := _make_compact_button("收匣 [Q]", false, 72.0, 28.0)
	close_btn.pressed.connect(set_workstation_open.bind(false))
	hdr.add_child(close_btn)

	# 3 Switchable Guofeng Tabs
	var tab_row := HBoxContainer.new()
	tab_row.add_theme_constant_override("separation", 6)
	main_vbox.add_child(tab_row)

	var tab_titles := ["「 秦阵算历 」", "「 干仓司命 」", "「 金石远征 」"]
	_ws_tab_buttons.clear()
	for idx in range(tab_titles.size()):
		var tbtn := _make_compact_button(tab_titles[idx], idx == 0, 0.0, 30.0)
		tbtn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		tbtn.pressed.connect(_select_workstation_tab.bind(idx))
		tab_row.add_child(tbtn)
		_ws_tab_buttons.append(tbtn)

	main_vbox.add_child(GuofengDivider.new())

	_ws_tab_pages.clear()
	_ws_tab_pages.append(_build_workstation_tab_qin1(main_vbox))
	_ws_tab_pages.append(_build_workstation_tab_survival(main_vbox))
	_ws_tab_pages.append(_build_workstation_tab_stele_exodus(main_vbox))
	_select_workstation_tab(0)


func _make_ws_scroll_page(parent: Control) -> Array:
	var scroll := ScrollContainer.new()
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	parent.add_child(scroll)

	var body := VBoxContainer.new()
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation", 7)
	scroll.add_child(body)
	return [scroll, body]


func _build_workstation_tab_qin1(parent: Control) -> Control:
	var pair := _make_ws_scroll_page(parent)
	var scroll := pair[0] as ScrollContainer
	var body := pair[1] as VBoxContainer

	body.add_child(_make_ellipsis_label("秦一号人列门电路排布（3,072 甲士实操阵列）", 13, COL_GOLD_INLAY, true))

	# Flag Input Toggles (A, B, Cin)
	var flag_row := HBoxContainer.new()
	flag_row.add_theme_constant_override("separation", 5)
	body.add_child(flag_row)

	_qin1_a_btn = _make_compact_button("甲营旗 A: 黑1", true, 0.0, 30.0)
	_qin1_a_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_qin1_a_btn.pressed.connect(_toggle_qin1_bit.bind("a"))
	flag_row.add_child(_qin1_a_btn)

	_qin1_b_btn = _make_compact_button("乙营旗 B: 黑1", true, 0.0, 30.0)
	_qin1_b_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_qin1_b_btn.pressed.connect(_toggle_qin1_bit.bind("b"))
	flag_row.add_child(_qin1_b_btn)

	_qin1_cin_btn = _make_compact_button("进位旗 Cin: 白0", false, 0.0, 30.0)
	_qin1_cin_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_qin1_cin_btn.pressed.connect(_toggle_qin1_bit.bind("cin"))
	flag_row.add_child(_qin1_cin_btn)

	# Gate Formation Selector
	var gate_grid := GridContainer.new()
	gate_grid.columns = 3
	gate_grid.add_theme_constant_override("h_separation", 5)
	gate_grid.add_theme_constant_override("v_separation", 5)
	body.add_child(gate_grid)

	_qin1_gate_buttons.clear()
	for gm in QIN1_GATE_MODES:
		var gid := str(gm["id"])
		var gbtn := _make_compact_button(str(gm["label"]), gid == _qin1_gate_mode, 0.0, 28.0)
		gbtn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		gbtn.pressed.connect(_select_qin1_gate.bind(gid))
		gate_grid.add_child(gbtn)
		_qin1_gate_buttons[gid] = gbtn

	# Live Readout Box
	var readout_box := PanelContainer.new()
	readout_box.add_theme_stylebox_override("panel", _make_flat_style(COL_EBONY_BG, COL_BRONZE_OUTER, 9, 7, 1))
	body.add_child(readout_box)

	var ro_vbox := VBoxContainer.new()
	ro_vbox.add_theme_constant_override("separation", 3)
	readout_box.add_child(ro_vbox)

	_qin1_readout_label = Label.new()
	_qin1_readout_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_qin1_readout_label.add_theme_font_size_override("font_size", 12)
	_qin1_readout_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	ro_vbox.add_child(_qin1_readout_label)

	_qin1_fault_label = Label.new()
	_qin1_fault_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_qin1_fault_label.add_theme_font_size_override("font_size", 12)
	_qin1_fault_label.add_theme_color_override("font_color", COL_JADE_BRIGHT)
	ro_vbox.add_child(_qin1_fault_label)

	# Fault Injection & Cavalry Correction Buttons
	var fault_row := HBoxContainer.new()
	fault_row.add_theme_constant_override("separation", 6)
	body.add_child(fault_row)

	var fault_btn := _make_compact_button("「 模拟酷暑乱旗 」", false, 0.0, 28.0)
	fault_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fault_btn.pressed.connect(_on_inject_qin1_fault)
	fault_row.add_child(fault_btn)

	var fix_btn := _make_compact_button("「 遣轻骑兵纠偏 」", false, 0.0, 28.0)
	fix_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fix_btn.pressed.connect(_on_correct_qin1_fault)
	fault_row.add_child(fix_btn)

	var commit_btn := _make_decree_primary_button("「 击鼓合阵 · 呈报算历 」")
	commit_btn.custom_minimum_size = Vector2(0.0, 38.0)
	commit_btn.pressed.connect(_commit_qin1_circuit)
	body.add_child(commit_btn)

	body.add_child(GuofengDivider.new())

	# Ephemeris Calendar Precision & Curve Chart
	body.add_child(_make_ellipsis_label("《万年历》有限精度推演与寒暑曲线", 13, COL_GOLD_INLAY, true))

	var prec_row := HBoxContainer.new()
	prec_row.add_theme_constant_override("separation", 5)
	body.add_child(prec_row)

	_precision_buttons.clear()
	for bits in [8, 16, 32, 64]:
		var pbtn := _make_compact_button("%d位" % bits, bits == _forecast_precision_bits, 0.0, 26.0)
		pbtn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		pbtn.pressed.connect(_select_forecast_precision.bind(bits))
		prec_row.add_child(pbtn)
		_precision_buttons[bits] = pbtn

	var run_fc_btn := _make_slip_button("「 推演万年历寒暑图 」", true)
	run_fc_btn.custom_minimum_size = Vector2(0.0, 32.0)
	run_fc_btn.pressed.connect(_run_ephemeris_forecast)
	body.add_child(run_fc_btn)

	_forecast_chart = ForecastChartControl.new()
	_forecast_chart.chart_font = _classic_body_font
	body.add_child(_forecast_chart)

	return scroll


func _build_workstation_tab_survival(parent: Control) -> Control:
	var pair := _make_ws_scroll_page(parent)
	var scroll := pair[0] as ScrollContainer
	var body := pair[1] as VBoxContainer

	body.add_child(_make_ellipsis_label("干仓司命 · 生理脱水配比调衡", 13, COL_GOLD_INLAY, true))

	_dehydrate_ratio_label = _make_ellipsis_label("脱水入仓配比：85%", 14, COL_GOLD_BRIGHT, true)
	body.add_child(_dehydrate_ratio_label)

	_dehydrate_slider = HSlider.new()
	_dehydrate_slider.min_value = 20.0
	_dehydrate_slider.max_value = 95.0
	_dehydrate_slider.step = 5.0
	_dehydrate_slider.value = float(_dehydrate_ratio_pct)
	_dehydrate_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_dehydrate_slider.value_changed.connect(_on_dehydrate_slider_changed)
	body.add_child(_dehydrate_slider)

	_dehydrate_preview_label = Label.new()
	_dehydrate_preview_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_dehydrate_preview_label.add_theme_font_size_override("font_size", 12)
	_dehydrate_preview_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	body.add_child(_dehydrate_preview_label)

	_survival_env_hint_label = Label.new()
	_survival_env_hint_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_survival_env_hint_label.add_theme_font_size_override("font_size", 11)
	_survival_env_hint_label.add_theme_color_override("font_color", COL_JADE_BRIGHT)
	_survival_env_hint_label.text = "当前地表温候适宜，恒纪元可浸泡复生繁衍科技。"
	body.add_child(_survival_env_hint_label)

	var act_btn := _make_decree_primary_button("「 按配比脱水入仓 」")
	act_btn.custom_minimum_size = Vector2(0.0, 36.0)
	act_btn.pressed.connect(_on_dehydrate_ratio_pressed)
	body.add_child(act_btn)

	var surv_row := HBoxContainer.new()
	surv_row.add_theme_constant_override("separation", 6)
	body.add_child(surv_row)

	var reh_btn := _make_compact_button("「 春水湖开仓浸泡 」", false, 0.0, 30.0)
	reh_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	reh_btn.pressed.connect(_execute_decree.bind(2))
	surv_row.add_child(reh_btn)

	var upg_btn := _make_compact_button("「 深筑地下干仓 」", false, 0.0, 30.0)
	upg_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	upg_btn.pressed.connect(_execute_decree.bind(8))
	surv_row.add_child(upg_btn)

	body.add_child(GuofengDivider.new())

	body.add_child(_make_ellipsis_label("天道试炼司命台（七大原著奇观与更漏流速）", 13, COL_GOLD_INLAY, true))

	# Offline Sandbox Director Container
	_sandbox_director_box = VBoxContainer.new()
	_sandbox_director_box.add_theme_constant_override("separation", 6)
	body.add_child(_sandbox_director_box)

	var sb_hint := Label.new()
	sb_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	sb_hint.add_theme_font_size_override("font_size", 11)
	sb_hint.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	sb_hint.text = "当前为独步演武沙盒：点击下方任意天象奇观立即切换三体天穹、寒暑与潮汐重力！"
	_sandbox_director_box.add_child(sb_hint)

	var scen_grid := GridContainer.new()
	scen_grid.columns = 2
	scen_grid.add_theme_constant_override("h_separation", 5)
	scen_grid.add_theme_constant_override("v_separation", 5)
	_sandbox_director_box.add_child(scen_grid)

	_scenario_buttons.clear()
	for sc in SANDBOX_SCENARIOS:
		var sid := str(sc["id"])
		var sbtn := _make_compact_button(str(sc["label"]), sid == _active_sandbox_scenario, 0.0, 28.0)
		sbtn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		sbtn.pressed.connect(_trigger_sandbox_scenario.bind(sid, str(sc["label"])))
		scen_grid.add_child(sbtn)
		_scenario_buttons[sid] = sbtn

	var spd_lbl := _make_ellipsis_label("沙漏更漏流速控制", 12, COL_GOLD_INLAY, false)
	_sandbox_director_box.add_child(spd_lbl)

	var spd_row := HBoxContainer.new()
	spd_row.add_theme_constant_override("separation", 5)
	_sandbox_director_box.add_child(spd_row)

	_timescale_buttons.clear()
	var speeds := [
		{"scale": 1.0, "label": "常速 1x"},
		{"scale": 5.0, "label": "疾行 5x"},
		{"scale": 15.0, "label": "飞逝 15x"},
	]
	for sp in speeds:
		var sc_val: float = float(sp["scale"])
		var sp_btn := _make_compact_button(str(sp["label"]), is_equal_approx(sc_val, _active_time_scale), 0.0, 28.0)
		sp_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		sp_btn.pressed.connect(_set_sandbox_time_scale.bind(sc_val))
		spd_row.add_child(sp_btn)
		_timescale_buttons[sc_val] = sp_btn

	# Online Status Director Container
	_online_director_box = VBoxContainer.new()
	_online_director_box.visible = false
	_online_director_box.add_theme_constant_override("separation", 6)
	body.add_child(_online_director_box)

	_online_status_label = Label.new()
	_online_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_online_status_label.add_theme_font_size_override("font_size", 12)
	_online_status_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_online_status_label.text = "当前已联机接入 512-bit 司天主服，天象由服务端真实三体相空间独裁演化。"
	_online_director_box.add_child(_online_status_label)

	var sw_sb_btn := _make_slip_button("「 切入本地天道演武体验七大灾变 」", false)
	sw_sb_btn.custom_minimum_size = Vector2(0.0, 32.0)
	sw_sb_btn.pressed.connect(_on_switch_to_sandbox_from_workstation)
	_online_director_box.add_child(sw_sb_btn)

	return scroll


func _build_workstation_tab_stele_exodus(parent: Control) -> Control:
	var pair := _make_ws_scroll_page(parent)
	var scroll := pair[0] as ScrollContainer
	var body := pair[1] as VBoxContainer

	body.add_child(_make_ellipsis_label("金石碑拓匣 · 跨纪元物种记忆考古", 13, COL_GOLD_INLAY, true))

	_stele_count_label = _make_ellipsis_label("龟趺碑院存世：已掘 2 通 · 深埋待掘 3 通", 12, COL_JADE_BRIGHT, false)
	body.add_child(_stele_count_label)

	# Stele browsing controls
	var nav_row := HBoxContainer.new()
	nav_row.add_theme_constant_override("separation", 5)
	body.add_child(nav_row)

	var prev_btn := _make_compact_button("上通碑拓", false, 78.0, 26.0)
	prev_btn.pressed.connect(_cycle_stele_reader.bind(-1))
	nav_row.add_child(prev_btn)

	_stele_rubbing_title = _make_ellipsis_label("叁阶 · 飞星偏振天道碑", 13, COL_GOLD_BRIGHT, true)
	_stele_rubbing_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	nav_row.add_child(_stele_rubbing_title)

	var next_btn := _make_compact_button("下通碑拓", false, 78.0, 26.0)
	next_btn.pressed.connect(_cycle_stele_reader.bind(1))
	nav_row.add_child(next_btn)

	# Black-lacquer Stone-Rubbing Frame
	var rubbing_panel := PanelContainer.new()
	rubbing_panel.add_theme_stylebox_override("panel", _make_flat_style(Color(0.032, 0.027, 0.024, 0.98), COL_GOLD_INLAY, 10, 8, 1))
	body.add_child(rubbing_panel)

	_stele_rubbing_body = Label.new()
	_stele_rubbing_body.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_stele_rubbing_body.add_theme_font_size_override("font_size", 12)
	_stele_rubbing_body.add_theme_color_override("font_color", COL_WHITE_JADE)
	rubbing_panel.add_child(_stele_rubbing_body)

	var stele_btns := HBoxContainer.new()
	stele_btns.add_theme_constant_override("separation", 6)
	body.add_child(stele_btns)

	var exc_btn := _make_compact_button("「 发掘深层残碑 」", false, 0.0, 30.0)
	exc_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	exc_btn.pressed.connect(_execute_decree.bind(7))
	stele_btns.add_child(exc_btn)

	var eng_btn := _make_compact_button("「 勒石镌刻新碑 」", true, 0.0, 30.0)
	eng_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	eng_btn.pressed.connect(_on_engrave_current_reader_stele)
	stele_btns.add_child(eng_btn)

	body.add_child(GuofengDivider.new())

	# 30x30 Exodus Shipyard Section
	body.add_child(_make_ellipsis_label("同步轨道船坞 · 三十乘三十千舰星阵", 13, COL_GOLD_INLAY, true))

	_exodus_grid = ExodusGridControl.new()
	_exodus_grid.grid_font = _classic_body_font
	body.add_child(_exodus_grid)

	var ship_btns := HBoxContainer.new()
	ship_btns.add_theme_constant_override("separation", 6)
	body.add_child(ship_btns)

	var build_btn := _make_compact_button("「 增造百艘远征舰 」", false, 0.0, 32.0)
	build_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	build_btn.pressed.connect(_on_build_exodus_batch)
	ship_btns.add_child(build_btn)

	_ws_exodus_ignite_btn = _make_compact_button("「 千舰破晓点火 」", true, 0.0, 32.0)
	_ws_exodus_ignite_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_ws_exodus_ignite_btn.pressed.connect(_on_ignite_exodus_pressed)
	ship_btns.add_child(_ws_exodus_ignite_btn)

	return scroll


# ---------------------------------------------------------------------------
# Zone 3: Bottom Tiger-Tally & Bamboo-Slip Decree Dock (大秦虎符 · 司天政令木简)
# ---------------------------------------------------------------------------
func _build_bottom_decree_dock() -> void:
	_toast_panel = _create_framed_panel(COL_EBONY_BG, 14, 6, 8.0, true, false, false)
	_toast_panel.name = "ToastPanel"
	_toast_panel.visible = false
	_toast_panel.anchor_left = 0.14
	_toast_panel.anchor_top = 1.0
	_toast_panel.anchor_right = 0.86
	_toast_panel.anchor_bottom = 1.0
	_toast_panel.offset_left = 0.0
	_toast_panel.offset_top = -140.0
	_toast_panel.offset_right = 0.0
	_toast_panel.offset_bottom = -100.0
	_toast_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_root_control.add_child(_toast_panel)

	var toast_margin := _toast_panel.get_node("ContentMargin") as MarginContainer
	toast_margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_toast_label = _make_ellipsis_label("", 13, COL_GOLD_BRIGHT, false)
	_toast_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_toast_label.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	toast_margin.add_child(_toast_label)

	var dock := _create_framed_panel(COL_LACQUER_BG, 10, 7, 12.0, true, true, true)
	dock.name = "BottomDecreeBar"
	dock.anchor_left = 0.03
	dock.anchor_top = 1.0
	dock.anchor_right = 0.97
	dock.anchor_bottom = 1.0
	dock.offset_left = 0.0
	dock.offset_top = -94.0
	dock.offset_right = 0.0
	dock.offset_bottom = -8.0
	_root_control.add_child(dock)

	var dock_margin := dock.get_node("ContentMargin") as MarginContainer
	var dock_hbox := HBoxContainer.new()
	dock_hbox.add_theme_constant_override("separation", 8)
	dock_margin.add_child(dock_hbox)

	# Left Imperial Tiger-Tally Seal
	var tally_box := VBoxContainer.new()
	tally_box.alignment = BoxContainer.ALIGNMENT_CENTER
	tally_box.add_theme_constant_override("separation", 2)
	dock_hbox.add_child(tally_box)
	tally_box.add_child(CinnabarSealControl.new("虎符", 32.0, COL_CINNABAR, _serif_title_font))
	var tally_lbl := Label.new()
	tally_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	tally_lbl.add_theme_font_override("font", _serif_title_font)
	tally_lbl.add_theme_font_size_override("font_size", 10)
	tally_lbl.add_theme_color_override("font_color", COL_GOLD_INLAY)
	tally_lbl.text = "司天政令"
	tally_box.add_child(tally_lbl)

	dock_hbox.add_child(_make_vertical_bronze_rule())

	# Center 2x5 Compact Carved Bamboo-Slip Decrees (1150px .. 3840px safe)
	var slips_vbox := VBoxContainer.new()
	slips_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	slips_vbox.alignment = BoxContainer.ALIGNMENT_CENTER
	slips_vbox.add_theme_constant_override("separation", 5)
	dock_hbox.add_child(slips_vbox)

	var row1 := HBoxContainer.new()
	row1.alignment = BoxContainer.ALIGNMENT_CENTER
	row1.add_theme_constant_override("separation", 5)
	slips_vbox.add_child(row1)

	var decrees_row1 := [
		{"text": "[1] 脱水入仓", "idx": 1},
		{"text": "[2] 春水浸泡", "idx": 2},
		{"text": "[3] 勒石刻碑", "idx": 3},
		{"text": "[4] 秦阵排布", "idx": 4},
		{"text": "[5] 山河微扰", "idx": 5},
	]
	for item in decrees_row1:
		var btn := _make_slip_button(str(item["text"]), false)
		btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		btn.custom_minimum_size = Vector2(0.0, 29.0)
		var d_idx := int(item["idx"])
		btn.pressed.connect(_execute_decree.bind(d_idx))
		row1.add_child(btn)

	var row2 := HBoxContainer.new()
	row2.alignment = BoxContainer.ALIGNMENT_CENTER
	row2.add_theme_constant_override("separation", 5)
	slips_vbox.add_child(row2)

	var btn_sky := _make_slip_button("[6] 启闭天窗", false)
	btn_sky.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn_sky.custom_minimum_size = Vector2(0.0, 29.0)
	btn_sky.pressed.connect(_execute_decree.bind(6))
	row2.add_child(btn_sky)

	var btn_exc := _make_slip_button("[7] 发掘残碑", false)
	btn_exc.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn_exc.custom_minimum_size = Vector2(0.0, 29.0)
	btn_exc.pressed.connect(_execute_decree.bind(7))
	row2.add_child(btn_exc)

	var btn_vault := _make_slip_button("[8] 深筑地窖", false)
	btn_vault.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	btn_vault.custom_minimum_size = Vector2(0.0, 29.0)
	btn_vault.pressed.connect(_execute_decree.bind(8))
	row2.add_child(btn_vault)

	_forecast_btn = _make_slip_button("[9] 演万年历", false)
	_forecast_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_forecast_btn.custom_minimum_size = Vector2(0.0, 29.0)
	_forecast_btn.pressed.connect(_execute_decree.bind(9))
	row2.add_child(_forecast_btn)

	_exodus_btn = _make_slip_button("[0] 千舰远征", true)
	_exodus_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_exodus_btn.custom_minimum_size = Vector2(0.0, 29.0)
	_exodus_btn.pressed.connect(_execute_decree.bind(0))
	row2.add_child(_exodus_btn)

	dock_hbox.add_child(_make_vertical_bronze_rule())

	# Right Ritual Music Toggle Slip
	_mute_btn = _make_slip_button("[M] 礼乐：鸣", false)
	_mute_btn.custom_minimum_size = Vector2(96.0, 62.0)
	_mute_btn.pressed.connect(_toggle_soundscape_mute)
	dock_hbox.add_child(_mute_btn)


# ---------------------------------------------------------------------------
# Zone 4: Three-Panel Classical Lacquer Folding Screen (三折玄漆错金屏风主案)
# ---------------------------------------------------------------------------
func _build_lacquer_folding_screen() -> void:
	_drawer_backdrop = ColorRect.new()
	_drawer_backdrop.name = "ModalBackdrop"
	_drawer_backdrop.set_anchors_preset(Control.PRESET_FULL_RECT)
	_drawer_backdrop.color = Color(0.028, 0.021, 0.017, 0.76)
	_root_control.add_child(_drawer_backdrop)

	_drawer_panel = _create_framed_panel(COL_LACQUER_BG, 18, 14, 20.0, true, true, true)
	_drawer_panel.name = "ConsoleDrawer"
	_drawer_panel.anchor_left = 0.035
	_drawer_panel.anchor_right = 0.965
	_drawer_panel.anchor_top = 0.05
	_drawer_panel.anchor_bottom = 0.94
	_drawer_panel.offset_left = 0.0
	_drawer_panel.offset_top = 0.0
	_drawer_panel.offset_right = 0.0
	_drawer_panel.offset_bottom = 0.0
	_drawer_backdrop.add_child(_drawer_panel)

	var screen_margin := _drawer_panel.get_node("ContentMargin") as MarginContainer
	var main_vbox := VBoxContainer.new()
	main_vbox.add_theme_constant_override("separation", 8)
	screen_margin.add_child(main_vbox)

	# Grand Header Plaque
	var header := HBoxContainer.new()
	header.add_theme_constant_override("separation", 12)
	main_vbox.add_child(header)

	header.add_child(CinnabarSealControl.new("钦天司历", 44.0, COL_CINNABAR, _serif_title_font))

	var title_box := VBoxContainer.new()
	title_box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	title_box.alignment = BoxContainer.ALIGNMENT_CENTER
	title_box.add_theme_constant_override("separation", 2)
	header.add_child(title_box)

	title_box.add_child(_make_ellipsis_label("第 一 九 二 号 文 明", 22, COL_GOLD_BRIGHT, true))
	title_box.add_child(_make_ellipsis_label("司天监浑仪总枢 · 三体纪元演化录 · 五百一十二位天道黑盒", 12, COL_BAMBOO_MUTED, false))

	var enter_btn := _make_slip_button("「 收拢屏风 · 步入荒原 」", false)
	enter_btn.custom_minimum_size = Vector2(204.0, 38.0)
	enter_btn.pressed.connect(set_drawer_open.bind(false))
	header.add_child(enter_btn)

	main_vbox.add_child(GuofengDivider.new())

	# Three-Fold Screen Columns (each body wrapped in a vertical ScrollContainer!)
	var folds := HBoxContainer.new()
	folds.size_flags_vertical = Control.SIZE_EXPAND_FILL
	folds.add_theme_constant_override("separation", 12)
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

	var pop_title := _make_ellipsis_label("九州聚落人口与干仓火险志", 13, COL_GOLD_INLAY, true)
	left_fold_vbox.add_child(pop_title)

	_settlements_label = Label.new()
	_settlements_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_settlements_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_settlements_label.add_theme_font_size_override("font_size", 12)
	_settlements_label.add_theme_color_override("font_color", COL_WHITE_JADE)
	_settlements_label.text = "静候接入司天驿站，同步东土朝歌、西荒裂谷与北冥寒井三洲人口、宗师与干仓火险..."
	left_fold_vbox.add_child(_settlements_label)

	# -----------------------------------------------------------------------
	# 中屏（执圭入世与政令钦定）
	# -----------------------------------------------------------------------
	var mid_fold_vbox := _make_screen_fold("敕令", "中屏 · 执圭入世与政令钦定", folds, 1.02)

	var connect_btn := _make_decree_primary_button("「 执圭入世 · 联机降临 」")
	connect_btn.custom_minimum_size = Vector2(0.0, 44.0)
	connect_btn.pressed.connect(_on_connect_pressed)
	mid_fold_vbox.add_child(connect_btn)

	var sandbox_btn := _make_slip_button("「 独步荒原 · 离线观星 」", false)
	sandbox_btn.custom_minimum_size = Vector2(0.0, 36.0)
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
	upd_hdr.add_child(CinnabarSealControl.new("司印", 28.0, COL_JADE, _serif_title_font))

	upd_hdr.add_child(_make_ellipsis_label("钦天版本核验匣", 14, COL_GOLD_BRIGHT, true))

	_updater_status_label = Label.new()
	_updater_status_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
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
	upd_btns.add_theme_constant_override("separation", 6)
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
	pioneer_box.add_theme_stylebox_override("panel", _make_flat_style(COL_LACQUER_BG, COL_BRONZE_OUTER, 9, 6, 1))
	right_fold_vbox.add_child(pioneer_box)

	_pioneer_banner_label = Label.new()
	_pioneer_banner_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_pioneer_banner_label.add_theme_font_override("font", _serif_title_font)
	_pioneer_banner_label.add_theme_font_size_override("font_size", 12)
	_pioneer_banner_label.add_theme_color_override("font_color", COL_GOLD_BRIGHT)
	_pioneer_banner_label.text = "先驱尊称：尚待执圭降临，留名青史"
	pioneer_box.add_child(_pioneer_banner_label)

	var log_frame := PanelContainer.new()
	log_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	log_frame.custom_minimum_size = Vector2(0.0, 220.0)
	log_frame.add_theme_stylebox_override("panel", _make_flat_style(Color(0.042, 0.034, 0.029, 0.96), COL_BRONZE_OUTER, 9, 7, 1))
	right_fold_vbox.add_child(log_frame)

	_chronicle_log = RichTextLabel.new()
	_chronicle_log.bbcode_enabled = false
	_chronicle_log.scroll_following = true
	_chronicle_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_chronicle_log.add_theme_font_override("normal_font", _classic_body_font)
	_chronicle_log.add_theme_font_size_override("normal_font_size", 12)
	_chronicle_log.add_theme_color_override("default_color", COL_WHITE_JADE)
	log_frame.add_child(_chronicle_log)

	# Bottom classical inscription legend (wrapped so it never stretches narrow windows)
	var legend := Label.new()
	legend.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	legend.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	legend.add_theme_font_size_override("font_size", 11)
	legend.add_theme_color_override("font_color", COL_BAMBOO_MUTED)
	legend.text = "行止要诀：W/A/S/D 步履 · Shift 疾行 · Space 纵跃 · V 易视 · C 堪舆俯瞰 · Q 司天工坊 · Alt 唤鼠直点 · Z/右键 墨子窥管 · F1-F6 九州御道 · F11 全屏 · Tab 屏风"
	main_vbox.add_child(legend)


# ---------------------------------------------------------------------------
# Panel & Button Builders with Procedural Guofeng Fretwork Overlays
# ---------------------------------------------------------------------------
func _make_ellipsis_label(text: String, font_size: int, col: Color, use_serif: bool) -> Label:
	var lbl := Label.new()
	lbl.text = text
	lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lbl.clip_text = true
	lbl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	if use_serif:
		lbl.add_theme_font_override("font", _serif_title_font)
	lbl.add_theme_font_size_override("font_size", font_size)
	lbl.add_theme_color_override("font_color", col)
	return lbl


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
	var fold := _create_framed_panel(COL_EBONY_BG, 12, 10, 12.0, true, true, false)
	fold.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fold.size_flags_vertical = Control.SIZE_EXPAND_FILL
	fold.size_flags_stretch_ratio = stretch
	parent.add_child(fold)

	var margin := fold.get_node("ContentMargin") as MarginContainer
	var outer_vbox := VBoxContainer.new()
	outer_vbox.add_theme_constant_override("separation", 6)
	margin.add_child(outer_vbox)

	var hdr := HBoxContainer.new()
	hdr.add_theme_constant_override("separation", 7)
	outer_vbox.add_child(hdr)

	hdr.add_child(CinnabarSealControl.new(seal_txt, 28.0, COL_CINNABAR, _serif_title_font))
	hdr.add_child(_make_ellipsis_label(heading, 14, COL_GOLD_BRIGHT, true))

	outer_vbox.add_child(GuofengDivider.new())

	# Wrap inner body in vertical ScrollContainer so ZERO controls ever clip off bottom
	var body_scroll := ScrollContainer.new()
	body_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	outer_vbox.add_child(body_scroll)

	var body_vbox := VBoxContainer.new()
	body_vbox.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	body_vbox.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body_vbox.add_theme_constant_override("separation", 7)
	body_scroll.add_child(body_vbox)

	return body_vbox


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
	lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	lbl.add_theme_font_size_override("font_size", 11)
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


func _make_compact_button(label_text: String, cinnabar_accent: bool, min_w: float, min_h: float) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.clip_text = true
	btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	if min_w > 0.0 or min_h > 0.0:
		btn.custom_minimum_size = Vector2(min_w, min_h)
	_style_compact_button(btn, cinnabar_accent)
	return btn


func _style_compact_button(btn: Button, cinnabar_accent: bool) -> void:
	var border := COL_GOLD_BRIGHT if cinnabar_accent else COL_BRONZE_OUTER
	var normal_bg := COL_CINNABAR_DARK if cinnabar_accent else COL_SLIP_BG
	var hover_bg := COL_CINNABAR_HOVER if cinnabar_accent else COL_SLIP_HOVER
	var pressed_bg := COL_CINNABAR if cinnabar_accent else COL_SLIP_PRESSED

	btn.add_theme_font_override("font", _serif_title_font if cinnabar_accent else _classic_body_font)
	btn.add_theme_font_size_override("font_size", 11)
	btn.add_theme_stylebox_override("normal", _make_flat_style(normal_bg, border, 6, 3, 1))
	btn.add_theme_stylebox_override("hover", _make_flat_style(hover_bg, COL_GOLD_BRIGHT, 6, 3, 1))
	btn.add_theme_stylebox_override("pressed", _make_flat_style(pressed_bg, COL_GOLD_BRIGHT, 6, 3, 1))
	btn.add_theme_stylebox_override("focus", _make_flat_style(hover_bg, COL_GOLD_BRIGHT, 6, 3, 1))
	btn.add_theme_stylebox_override("disabled", _make_flat_style(Color(0.06, 0.05, 0.045, 0.65), Color(0.32, 0.25, 0.16, 0.6), 6, 3, 1))
	btn.add_theme_color_override("font_color", COL_GOLD_BRIGHT if cinnabar_accent else COL_WHITE_JADE)
	btn.add_theme_color_override("font_hover_color", COL_GOLD_BRIGHT)
	btn.add_theme_color_override("font_pressed_color", COL_WHITE_JADE)
	btn.add_theme_color_override("font_disabled_color", Color(0.48, 0.44, 0.38, 0.7))


func _make_slip_button(label_text: String, cinnabar_accent: bool) -> Button:
	var btn := Button.new()
	btn.text = label_text
	btn.clip_text = true
	btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_style_slip_control(btn, cinnabar_accent)

	var orn := GuofengFrameOverlay.new()
	orn.corner_size = 6.5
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
	btn.clip_text = true
	btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	btn.add_theme_font_override("font", _serif_title_font)
	btn.add_theme_font_size_override("font_size", 14)
	btn.add_theme_stylebox_override("normal", _make_flat_style(COL_CINNABAR_DARK, COL_GOLD_INLAY, 10, 7, 2))
	btn.add_theme_stylebox_override("hover", _make_flat_style(COL_CINNABAR_HOVER, COL_GOLD_BRIGHT, 10, 7, 2))
	btn.add_theme_stylebox_override("pressed", _make_flat_style(COL_CINNABAR, COL_WHITE_JADE, 10, 7, 2))
	btn.add_theme_stylebox_override("focus", _make_flat_style(COL_CINNABAR_HOVER, COL_GOLD_BRIGHT, 10, 7, 2))
	btn.add_theme_color_override("font_color", COL_WHITE_JADE)
	btn.add_theme_color_override("font_hover_color", COL_GOLD_BRIGHT)
	btn.add_theme_color_override("font_pressed_color", COL_WHITE_JADE)

	var orn := GuofengFrameOverlay.new()
	orn.corner_size = 9.5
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
	btn.add_theme_font_size_override("font_size", 12)
	btn.add_theme_stylebox_override("normal", _make_flat_style(normal_bg, border, 7, 4, 1))
	btn.add_theme_stylebox_override("hover", _make_flat_style(hover_bg, COL_GOLD_BRIGHT, 7, 4, 1))
	btn.add_theme_stylebox_override("pressed", _make_flat_style(pressed_bg, COL_GOLD_BRIGHT, 7, 4, 1))
	btn.add_theme_stylebox_override("focus", _make_flat_style(hover_bg, COL_GOLD_BRIGHT, 7, 4, 1))
	btn.add_theme_stylebox_override("disabled", _make_flat_style(Color(0.06, 0.05, 0.045, 0.65), Color(0.32, 0.25, 0.16, 0.6), 7, 4, 1))
	btn.add_theme_color_override("font_color", COL_GOLD_BRIGHT if cinnabar_accent else COL_WHITE_JADE)
	btn.add_theme_color_override("font_hover_color", COL_GOLD_BRIGHT)
	btn.add_theme_color_override("font_pressed_color", COL_WHITE_JADE)
	btn.add_theme_color_override("font_disabled_color", Color(0.48, 0.44, 0.38, 0.7))


func _style_line_edit(le: LineEdit) -> void:
	le.add_theme_font_size_override("font_size", 12)
	le.add_theme_stylebox_override("normal", _make_flat_style(Color(0.040, 0.032, 0.028, 0.98), COL_BRONZE_OUTER, 8, 6, 1))
	le.add_theme_stylebox_override("focus", _make_flat_style(Color(0.068, 0.054, 0.044, 1.0), COL_GOLD_BRIGHT, 8, 6, 1))
	le.add_theme_color_override("font_color", COL_WHITE_JADE)
	le.add_theme_color_override("font_placeholder_color", COL_BAMBOO_MUTED)
	le.add_theme_color_override("caret_color", COL_GOLD_BRIGHT)


# ---------------------------------------------------------------------------
# Mouse Mode, Drawer, Workstation & Fullscreen Lifecycle
# ---------------------------------------------------------------------------
func _is_walker_tactical() -> bool:
	return _walker != null and _walker.has_method("is_tactical_mode") and bool(_walker.call("is_tactical_mode"))


func _is_walker_alt_cursor() -> bool:
	return _walker != null and _walker.has_method("is_alt_cursor_active") and bool(_walker.call("is_alt_cursor_active"))


func _should_cursor_be_visible() -> bool:
	return _drawer_open or _workstation_open or _is_walker_tactical() or _is_walker_alt_cursor()


func _sync_mouse_mode() -> void:
	if _should_cursor_be_visible():
		if Input.mouse_mode != Input.MOUSE_MODE_VISIBLE:
			Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	else:
		if Input.mouse_mode != Input.MOUSE_MODE_CAPTURED:
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func set_drawer_open(open: bool) -> void:
	_drawer_open = open
	if _drawer_backdrop != null:
		_drawer_backdrop.visible = open
	if _reticle_overlay != null:
		_reticle_overlay.visible = (not open) and (not _is_walker_tactical())
	if _walker != null and _walker.has_method("set_controls_locked"):
		_walker.call("set_controls_locked", open)
	_sync_mouse_mode()


func _toggle_drawer() -> void:
	set_drawer_open(not _drawer_open)


func set_workstation_open(open: bool, target_tab: int = -1) -> void:
	if open and _drawer_open:
		set_drawer_open(false)
	_workstation_open = open
	if _workstation_panel != null:
		_workstation_panel.visible = open
	if target_tab >= 0 and target_tab < _ws_tab_pages.size():
		_select_workstation_tab(target_tab)
	if _workstation_toggle_btn != null:
		_workstation_toggle_btn.text = "[Q] 收工坊" if open else "[Q] 司天工坊"
	_sync_mouse_mode()


func _toggle_workstation() -> void:
	set_workstation_open(not _workstation_open)


func _select_workstation_tab(tab_idx: int) -> void:
	_workstation_tab = clampi(tab_idx, 0, maxi(_ws_tab_pages.size() - 1, 0))
	for i in range(_ws_tab_pages.size()):
		_ws_tab_pages[i].visible = (i == _workstation_tab)
	for j in range(_ws_tab_buttons.size()):
		_style_compact_button(_ws_tab_buttons[j], j == _workstation_tab)


func _toggle_directive_collapsed() -> void:
	_directive_collapsed = not _directive_collapsed
	if _directive_body != null:
		_directive_body.visible = not _directive_collapsed
	if _directive_collapse_btn != null:
		_directive_collapse_btn.text = "[H] 展" if _directive_collapsed else "[H] 收"
	if _directive_panel != null:
		_directive_panel.reset_size()


func _toggle_tactical_mode() -> void:
	if _walker == null:
		return
	if _walker.has_method("toggle_tactical_mode"):
		_walker.call("toggle_tactical_mode")
	elif _walker.has_method("set_tactical_mode"):
		_walker.call("set_tactical_mode", not _is_walker_tactical())
	else:
		_show_toast("当前行者组件尚未启用堪舆俯瞰镜头。")


func _toggle_fullscreen() -> void:
	var mode := DisplayServer.window_get_mode()
	if mode == DisplayServer.WINDOW_MODE_FULLSCREEN or mode == DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_MAXIMIZED)
	else:
		DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN)
	_refresh_fullscreen_button()


func _refresh_fullscreen_button() -> void:
	if _fullscreen_btn == null:
		return
	var mode := DisplayServer.window_get_mode()
	var is_fs := (mode == DisplayServer.WINDOW_MODE_FULLSCREEN or mode == DisplayServer.WINDOW_MODE_EXCLUSIVE_FULLSCREEN)
	_fullscreen_btn.text = "[F11] 窗口" if is_fs else "[F11] 全屏"


func _teleport_to_landmark(landmark_id: String) -> void:
	if _drawer_open:
		set_drawer_open(false)
	var label_cn := landmark_id
	var fallback_pos := Vector3(6.0, 0.2, 26.0)
	for wp in WAYPOINT_PRESETS:
		if str(wp["id"]) == landmark_id:
			label_cn = str(wp["label"])
			fallback_pos = wp["pos"] as Vector3
			break

	if _walker != null and _walker.has_method("teleport_to_landmark"):
		_walker.call("teleport_to_landmark", landmark_id)
	elif _walker != null and _walker is Node3D:
		(_walker as Node3D).global_position = fallback_pos
		_show_toast("九州御道直达：%s" % label_cn)
	_append_log("【九州御道】已直达 %s。" % label_cn)


func _input(event: InputEvent) -> void:
	if event is InputEventKey:
		var ke := event as InputEventKey
		if ke.pressed and not ke.echo:
			if ke.physical_keycode == KEY_F11:
				_toggle_fullscreen()
				get_viewport().set_input_as_handled()
				return

			if ke.physical_keycode == KEY_TAB:
				set_drawer_open(not _drawer_open)
				get_viewport().set_input_as_handled()
				return

			if ke.physical_keycode == KEY_ESCAPE:
				if _workstation_open and not _drawer_open:
					set_workstation_open(false)
				else:
					set_drawer_open(not _drawer_open)
				get_viewport().set_input_as_handled()
				return

			var focus_owner := get_viewport().gui_get_focus_owner()
			if focus_owner is LineEdit:
				return

			match ke.physical_keycode:
				KEY_Q:
					_toggle_workstation()
					get_viewport().set_input_as_handled()
				KEY_H:
					_toggle_directive_collapsed()
					get_viewport().set_input_as_handled()
				KEY_F1:
					_teleport_to_landmark("zhaoge")
					get_viewport().set_input_as_handled()
				KEY_F2:
					_teleport_to_landmark("mozi")
					get_viewport().set_input_as_handled()
				KEY_F3:
					_teleport_to_landmark("dry_vault")
					get_viewport().set_input_as_handled()
				KEY_F4:
					_teleport_to_landmark("stele")
					get_viewport().set_input_as_handled()
				KEY_F5:
					_teleport_to_landmark("qin1")
					get_viewport().set_input_as_handled()
				KEY_F6:
					_teleport_to_landmark("exodus")
					get_viewport().set_input_as_handled()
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
	if (not _should_cursor_be_visible()) and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED and event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.pressed and mb.button_index == MOUSE_BUTTON_LEFT:
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _process(delta: float) -> void:
	_pulse_time += delta
	if _toast_timer > 0.0:
		_toast_timer -= delta
		if _toast_timer <= 0.0 and _toast_panel != null:
			_toast_panel.visible = false

	if _workstation_open and not _drawer_open and Input.mouse_mode != Input.MOUSE_MODE_VISIBLE:
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE

	_refresh_top_telemetry(delta)
	_refresh_walker_overlays()

	_poll_accum += delta
	if _poll_accum >= 0.15:
		_poll_accum = 0.0
		_poll_bridge_updates()


# ---------------------------------------------------------------------------
# Live Astrolabe Telemetry, Somatic Visor, Directive & Reticle Refresh
# ---------------------------------------------------------------------------
func _refresh_top_telemetry(delta: float) -> void:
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
		_era_sub_label.text = "%s · %s · %.1f年 · %s" % [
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
		_stars_primary_label.text = "真阳 %s · 飞星 %s" % [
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
	var sky_phase := snow_text if cat_text.is_empty() else ("%s·%s" % [cat_text, snow_text])

	if snap.has("calendar_forecast") and snap["calendar_forecast"] is Dictionary:
		var incoming_fc := snap["calendar_forecast"] as Dictionary
		if not incoming_fc.is_empty():
			_last_forecast = incoming_fc
			if _forecast_chart != null:
				_forecast_chart.set_forecast_data(_last_forecast)

	var forecast_short := "算历：未编"
	if not _last_forecast.is_empty():
		var f_bits := int(_last_forecast.get("precision_bits", 16))
		var f_era := "乱纪" if _is_chaotic_era(_last_forecast.get("predicted_era", "STABLE_ERA")) else "恒纪"
		var f_ecl := "(日食盲区)" if bool(_last_forecast.get("eclipse_blind_spot_risk", false)) else ""
		forecast_short = "算历:%d位·%s%s" % [f_bits, f_era, f_ecl]

	if _sky_phase_label != null:
		_sky_phase_label.text = "%s · %s" % [sky_phase, forecast_short]
		_sky_phase_label.add_theme_color_override("font_color", COL_VERMILION if (any_omen or not cat_text.is_empty()) else COL_GOLD_INLAY)

	var temp_k := float(snap.get("surface_temp_kelvin", 274.0))
	var temp_c := temp_k - 273.15
	var flux := float(snap.get("surface_radiative_flux_wm2", 1361.0))
	var grav_vec := _extract_gravity(snap)
	var grav_mag := grav_vec.length()
	var time_factor := maxf(float(snap.get("time_compression_factor", 1.0)), 1.0)

	# Drive Somatic Desktop V-Suit Visor smoothly (zero strobing)
	if _somatic_visor != null:
		_somatic_visor.update_somatic_state(delta, temp_k, grav_mag, grav_vec.y)

	var danger := any_omen or grav_vec.y > 0.05 or temp_k >= 380.0 or temp_k <= 180.0
	if _thermal_line_label != null:
		_thermal_line_label.text = "寒暑：%+.1f °C (%.0f K) · %.0f W/m²" % [temp_c, temp_k, flux]
		_thermal_line_label.add_theme_color_override("font_color", COL_VERMILION if danger else COL_WHITE_JADE)

	var grav_desc := "重力：%.2f m/s²" % grav_mag
	if grav_vec.y > 0.05:
		grav_desc = "重力：%.2f(天潮倒悬)" % grav_mag
	elif grav_mag < 3.5:
		grav_desc = "重力：%.2f(浮空)" % grav_mag

	var hourglass_desc := "更漏：1x" if time_factor <= 1.5 else ("更漏：%.1fx" % time_factor)

	if _gravity_line_label != null:
		_gravity_line_label.text = "%s · %s" % [grav_desc, hourglass_desc]
		_gravity_line_label.add_theme_color_override("font_color", COL_VERMILION if grav_vec.y > 0.05 else COL_BAMBOO_MUTED)

	var exodus_ships := int(snap.get("exodus_ships_completed", 0))
	var exodus_ignited := bool(snap.get("exodus_fleet_ignited", false))
	var disc_monoliths := int(snap.get("discovered_monolith_count", 0))
	var unexc_monoliths := int(snap.get("unexcavated_monolith_count", 0))

	var exodus_desc := "星阵：%d/1000舰" % exodus_ships
	if exodus_ignited:
		exodus_desc += "(已燃)"
	elif exodus_ships >= 1000:
		exodus_desc += "(待命)"

	if _exodus_top_label != null:
		_exodus_top_label.text = "%s · 残碑 %d/%d" % [exodus_desc, disc_monoliths, unexc_monoliths]
		_exodus_top_label.add_theme_color_override("font_color", COL_JADE_BRIGHT if exodus_ignited else COL_GOLD_INLAY)

	if _exodus_btn != null:
		if exodus_ignited:
			_exodus_btn.text = "[0] 星阵已燃"
		elif exodus_ships >= 1000:
			_exodus_btn.text = "[0] 千舰点火"
		else:
			_exodus_btn.text = "[0] 造舰(%d)" % exodus_ships

	var net_cn := _format_conn_state(conn_state, rtt_ms)
	if _net_top_label != null:
		_net_top_label.text = "%s · [Alt] 唤鼠" % net_cn
		_net_top_label.add_theme_color_override("font_color", COL_JADE_BRIGHT if conn_state == "CONNECTED" else COL_BAMBOO_MUTED)

	if _net_status_label != null:
		var live_url := str(_sky_rig.get("server_ws_url"))
		_net_status_label.text = "驿路契约：%s\n驿站坐标：%s" % [net_cn, live_url]
		_net_status_label.add_theme_color_override("font_color", COL_JADE_BRIGHT if conn_state == "CONNECTED" else COL_BAMBOO_MUTED)

	# Refresh Workstation Dynamic Displays
	if _survival_env_hint_label != null:
		if temp_k <= 273.15:
			_survival_env_hint_label.text = "严寒警报（%.1f K）：春水湖已冰封，此时不可浸泡复生，宜维持高比例脱水入仓。" % temp_k
			_survival_env_hint_label.add_theme_color_override("font_color", COL_FROST_CYAN)
		elif temp_k >= 340.0:
			_survival_env_hint_label.text = "酷暑警报（%.1f K）：烈日炙烤地表，请立即调高脱水配比并深筑地下干仓！" % temp_k
			_survival_env_hint_label.add_theme_color_override("font_color", COL_VERMILION)
		else:
			_survival_env_hint_label.text = "温候适宜（%.1f K）：春水湖解冻可浸泡复生，适度降低脱水比例可加速格物演进。" % temp_k
			_survival_env_hint_label.add_theme_color_override("font_color", COL_JADE_BRIGHT)

	var is_sandbox := (conn_state == "OFFLINE_SANDBOX")
	if _sandbox_director_box != null:
		_sandbox_director_box.visible = is_sandbox
	if _online_director_box != null:
		_online_director_box.visible = not is_sandbox
		if not is_sandbox and _online_status_label != null:
			var summary := _last_settlements_summary if not _last_settlements_summary.is_empty() else "已接入 512-bit 司天主服，天象与三洲存亡由全服实时共治。"
			_online_status_label.text = "当前天象：%s · %s\n%s" % ["乱纪元" if is_chaotic else "恒纪元", sky_phase, summary]

	if _stele_count_label != null:
		_stele_count_label.text = "龟趺碑院存世：已掘 %d 通 · 深埋待掘 %d 通" % [disc_monoliths, unexc_monoliths]

	if _exodus_grid != null:
		_exodus_grid.set_exodus_state(exodus_ships, exodus_ignited, _pulse_time)

	if _ws_exodus_ignite_btn != null:
		_ws_exodus_ignite_btn.text = "「 星阵已破晓 」" if exodus_ignited else "「 千舰破晓点火 」"

	_refresh_directive_progress(exodus_ships, exodus_ignited)


func _refresh_directive_progress(exodus_ships: int, exodus_ignited: bool) -> void:
	if _directive_stage_label == null or _directive_title_label == null or _directive_desc_label == null:
		return

	var stage_idx: int = 1
	if _surveyed_star_count < 3:
		stage_idx = 1
		_directive_title_label.text = "壹 · 观象授时"
		_directive_desc_label.text = "右键举墨子窥管，左键测绘天穹三星（已测 %d / 3 星）— 或按 [C] 切换堪舆俯瞰直击奇观" % _surveyed_star_count
	elif not _qin1_run_done:
		stage_idx = 2
		_directive_title_label.text = "贰 · 秦阵推历"
		_directive_desc_label.text = "按 [Q] 开启司天工坊，亲手排布秦一号门电路并推演《万年历》寒暑曲线"
	elif not _survival_decree_done:
		stage_idx = 3
		_directive_title_label.text = "叁 · 备荒存续"
		_directive_desc_label.text = "依据算历曲线调配脱水入仓比例；恒纪元春水化冻时开仓浸泡繁衍科技"
	elif not _stele_action_done:
		stage_idx = 4
		_directive_title_label.text = "肆 · 金石传火"
		_directive_desc_label.text = "赴龟趺碑院发掘前代残碑、勒石存世，积累跨纪元物种记忆"
	else:
		stage_idx = 5
		_directive_title_label.text = "伍 · 三体远征"
		if exodus_ignited:
			_directive_desc_label.text = "同步轨道千舰星阵已破晓点火（1000 / 1000），文明火种飞向新恒星！"
		else:
			_directive_desc_label.text = "铸造 1000 艘同步轨道星舰（%d / 1000）并于巨摆前破晓点火" % exodus_ships

	_directive_stage_label.text = "当前急务：第 %s / 伍 阶" % _to_classical_digit(stage_idx)


func _refresh_walker_overlays() -> void:
	if _walker == null:
		return

	var is_tactical := _is_walker_tactical()
	var is_zoomed := false
	if _walker.has_method("is_telescope_zoomed"):
		is_zoomed = bool(_walker.call("is_telescope_zoomed"))

	var star_info: Dictionary = {}
	if not _drawer_open and not is_tactical and _walker.has_method("get_inspected_star_telemetry"):
		var raw_star: Variant = _walker.call("get_inspected_star_telemetry")
		if raw_star is Dictionary:
			star_info = raw_star as Dictionary

	var is_omen := bool(star_info.get("stationary_omen", false))
	if _reticle_overlay != null:
		var show_reticle := (not _drawer_open) and (not is_tactical)
		_reticle_overlay.visible = show_reticle
		if show_reticle:
			_reticle_overlay.set_reticle_state(is_zoomed, is_omen, _pulse_time)

	var prompt := ""
	if not _drawer_open:
		if is_tactical and _walker.has_method("get_hovered_landmark_prompt"):
			prompt = str(_walker.call("get_hovered_landmark_prompt"))
		elif _walker.has_method("get_interaction_prompt"):
			prompt = str(_walker.call("get_interaction_prompt"))

	if _prompt_panel != null and _prompt_label != null:
		_prompt_panel.visible = not prompt.is_empty()
		if not prompt.is_empty():
			_prompt_label.text = prompt

	if _inspector_panel != null and _inspector_label != null:
		var show_inspector := (
			(not _drawer_open)
			and (not _workstation_open)
			and (not is_tactical)
			and bool(star_info.get("valid", false))
			and (is_zoomed or bool(star_info.get("locked", false)))
		)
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
				_inspector_title_label.text = "墨子玉衡窥管 · 左键测绘记录" if is_zoomed else "目视星象玉简 · [Z/右键] 放大"

			var idx_cn := _to_classical_digit(int(star_info.get("star_index", 0)) + 1)
			_inspector_label.text = "星次名号：太微第 %s 星\n光学偏振：%s\n方位 / 仰角：%.1f° / %+.1f°\n视径 / 星等：%.3f° · %.2f 等\n司天判词：%s" % [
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
# Workstation Interactive Handlers (Qin-1, Survival, Sandbox, Stele, Exodus)
# ---------------------------------------------------------------------------
func _toggle_qin1_bit(which: String) -> void:
	match which:
		"a":
			_qin1_a = 1 - _qin1_a
		"b":
			_qin1_b = 1 - _qin1_b
		"cin":
			_qin1_cin = 1 - _qin1_cin
	_refresh_qin1_workbench_ui()


func _select_qin1_gate(gate_mode: String) -> void:
	_qin1_gate_mode = gate_mode
	_refresh_qin1_workbench_ui()


func _refresh_qin1_workbench_ui() -> void:
	if _qin1_a_btn != null:
		_qin1_a_btn.text = "甲营旗 A: %s" % ("黑1" if _qin1_a == 1 else "白0")
		_style_compact_button(_qin1_a_btn, _qin1_a == 1)
	if _qin1_b_btn != null:
		_qin1_b_btn.text = "乙营旗 B: %s" % ("黑1" if _qin1_b == 1 else "白0")
		_style_compact_button(_qin1_b_btn, _qin1_b == 1)
	if _qin1_cin_btn != null:
		_qin1_cin_btn.text = "进位旗 Cin: %s" % ("黑1" if _qin1_cin == 1 else "白0")
		_style_compact_button(_qin1_cin_btn, _qin1_cin == 1)

	for gid in _qin1_gate_buttons.keys():
		var gbtn := _qin1_gate_buttons[gid] as Button
		if gbtn != null:
			_style_compact_button(gbtn, str(gid) == _qin1_gate_mode)

	var sum_bit: int = 0
	var carry_bit: int = 0
	var gate_desc: String = "全加天历五门阵"
	match _qin1_gate_mode:
		"AND":
			sum_bit = _qin1_a & _qin1_b
			carry_bit = 0
			gate_desc = "与门三卒阵 (1 门 · 3,072 甲士)"
		"OR":
			sum_bit = _qin1_a | _qin1_b
			carry_bit = 0
			gate_desc = "或门三卒阵 (1 门 · 3,072 甲士)"
		"XOR":
			sum_bit = _qin1_a ^ _qin1_b
			carry_bit = 0
			gate_desc = "异或门阵 (1 门 · 3,072 甲士)"
		"HALF_ADDER":
			sum_bit = _qin1_a ^ _qin1_b
			carry_bit = _qin1_a & _qin1_b
			gate_desc = "半加双门阵 (2 门 · 3,072 甲士)"
		_:
			sum_bit = _qin1_a ^ _qin1_b ^ _qin1_cin
			carry_bit = (_qin1_a & _qin1_b) | (_qin1_cin & (_qin1_a ^ _qin1_b))
			gate_desc = "全加天历五门阵 (5 门 · 3,072 甲士)"

	if _qin1_readout_label != null:
		var sum_flag := "黑旗1" if sum_bit == 1 else "白旗0"
		var carry_flag := "黑旗1" if carry_bit == 1 else "白旗0"
		_qin1_readout_label.text = "合阵输出：Sum = %d (%s) · Carry = %d (%s)\n执旗门部：%s" % [
			sum_bit,
			sum_flag,
			carry_bit,
			carry_flag,
			gate_desc,
		]

	if _qin1_fault_label != null:
		if _qin1_fault_active:
			_qin1_fault_label.text = "错旗告警：中军第 %d 号旗手酷暑昏厥乱旗，请即遣轻骑兵纠偏！" % _qin1_fault_soldier_idx
			_qin1_fault_label.add_theme_color_override("font_color", COL_VERMILION)
		else:
			_qin1_fault_label.text = "错旗告警：三千零七十二甲士军纪严明，白黑旗阵无谬。"
			_qin1_fault_label.add_theme_color_override("font_color", COL_JADE_BRIGHT)


func _on_inject_qin1_fault() -> void:
	_qin1_fault_active = true
	if _sky_rig != null and _sky_rig.has_method("inject_qin1_soldier_fault"):
		var injected_idx: int = int(_sky_rig.call("inject_qin1_soldier_fault"))
		if injected_idx >= 0:
			_qin1_fault_soldier_idx = injected_idx
	else:
		var qin_node := get_tree().root.find_child("Qin1FormationField", true, false)
		if qin_node != null and qin_node.has_method("trigger_fault"):
			qin_node.call("trigger_fault", _qin1_fault_soldier_idx, 1.0)
	_refresh_qin1_workbench_ui()
	var msg := "【秦阵告警】酷暑致第 %d 号门部旗手昏厥错旗，可赴大秦军阵观赤光或即刻遣轻骑兵纠偏！" % _qin1_fault_soldier_idx
	_append_log(msg)
	_show_toast(msg)


func _on_correct_qin1_fault() -> void:
	_qin1_fault_active = false
	if _sky_rig != null and _sky_rig.has_method("correct_qin1_soldier_fault"):
		_sky_rig.call("correct_qin1_soldier_fault")
	else:
		var qin_node := get_tree().root.find_child("Qin1FormationField", true, false)
		if qin_node != null and qin_node.has_method("clear_fault"):
			qin_node.call("clear_fault")
	_refresh_qin1_workbench_ui()
	var msg := "【轻骑纠偏】大秦轻骑兵总线已斩除错旗并补位，三千甲士重归严整！"
	_append_log(msg)
	_show_toast(msg)


func _commit_qin1_circuit() -> void:
	_qin1_run_done = true
	var seq: int = -1
	if _sky_rig != null:
		if _sky_rig.has_method("send_qin1_circuit"):
			seq = int(_sky_rig.call("send_qin1_circuit", _qin1_gate_mode, _qin1_a, _qin1_b, _qin1_cin))
		elif _sky_rig.has_method("send_qin1_adder_test"):
			seq = int(_sky_rig.call("send_qin1_adder_test", _qin1_a, _qin1_b))
	var msg := ""
	if seq >= 0:
		msg = "【敕令 #%d】击鼓合阵：%s (A=%d, B=%d, Cin=%d) 已呈报司天主服。" % [seq, _qin1_gate_mode, _qin1_a, _qin1_b, _qin1_cin]
	else:
		msg = "【独步演武】击鼓合阵：%s (A=%d, B=%d, Cin=%d) 已于大秦军阵旗浪实演！" % [_qin1_gate_mode, _qin1_a, _qin1_b, _qin1_cin]
	_append_log(msg)
	_show_toast(msg)


func _select_forecast_precision(bits: int) -> void:
	_forecast_precision_bits = bits
	for k in _precision_buttons.keys():
		var pbtn := _precision_buttons[k] as Button
		if pbtn != null:
			_style_compact_button(pbtn, int(k) == bits)
	if _forecast_btn != null:
		_forecast_btn.text = "[9] 演历(%d位)" % bits


func _run_ephemeris_forecast() -> void:
	_qin1_run_done = true
	var seq: int = -1
	if _sky_rig != null and _sky_rig.has_method("send_ephemeris_forecast"):
		seq = int(_sky_rig.call("send_ephemeris_forecast", _forecast_precision_bits))

	# Check if sky_rig already updated snapshot calendar_forecast synchronously (offline mode)
	var updated_from_rig := false
	if _sky_rig != null and _sky_rig.has_method("get_current_snapshot"):
		var raw_snap: Variant = _sky_rig.call("get_current_snapshot")
		if raw_snap is Dictionary:
			var snap := raw_snap as Dictionary
			if snap.has("calendar_forecast") and snap["calendar_forecast"] is Dictionary:
				var fc := snap["calendar_forecast"] as Dictionary
				if not fc.is_empty() and int(fc.get("precision_bits", 0)) == _forecast_precision_bits:
					_last_forecast = fc
					updated_from_rig = true

	if not updated_from_rig and seq < 0:
		_last_forecast = _synthesize_offline_forecast(_forecast_precision_bits)

	if _forecast_chart != null and not _last_forecast.is_empty():
		_forecast_chart.set_forecast_data(_last_forecast)

	var msg := ("【敕令 #%d】已启 %d 位有限精度《万年历》寒暑推演。" % [seq, _forecast_precision_bits]) if seq >= 0 else ("【独步演武】已完成 %d 位有限精度《万年历》寒暑推演。" % _forecast_precision_bits)
	_append_log(msg)
	_show_toast(msg)


func _synthesize_offline_forecast(bits: int) -> Dictionary:
	var base_k: float = 284.0
	var is_chaotic: bool = false
	if _sky_rig != null and _sky_rig.has_method("get_current_snapshot"):
		var raw_snap: Variant = _sky_rig.call("get_current_snapshot")
		if raw_snap is Dictionary:
			var snap := raw_snap as Dictionary
			base_k = float(snap.get("surface_temp_kelvin", 284.0))
			is_chaotic = _is_chaotic_era(snap.get("era", "STABLE_ERA"))

	var curve: Array[float] = []
	var div_idx: float = 0.68 if bits <= 8 else (0.44 if bits <= 16 else (0.26 if bits <= 32 else 0.14))
	if is_chaotic:
		div_idx = clampf(div_idx + 0.25, 0.0, 0.99)
	for i in range(24):
		var t: float = float(i) / 23.0
		var swing: float = sin(t * TAU * 1.4 + _pulse_time * 0.2) * (28.0 + 95.0 * div_idx * t)
		var drift: float = (42.0 if base_k > 310.0 else (-38.0 if base_k < 255.0 else 16.0)) * t
		curve.append(clampf(base_k + swing + drift, 85.0, 560.0))

	return {
		"precision_bits": bits,
		"horizon_days": 30.0,
		"predicted_era": "CHAOTIC_ERA" if (is_chaotic or div_idx > 0.40) else "STABLE_ERA",
		"predicted_temp_kelvin_curve": curve,
		"eclipse_blind_spot_risk": bits <= 16,
		"chaos_divergence_index": div_idx,
	}


func _on_dehydrate_slider_changed(val: float) -> void:
	_dehydrate_ratio_pct = int(round(val))
	_refresh_dehydrate_preview()


func _refresh_dehydrate_preview() -> void:
	if _dehydrate_ratio_label != null:
		_dehydrate_ratio_label.text = "脱水入仓配比：%d%%（留守苏醒 %d%%）" % [_dehydrate_ratio_pct, 100 - _dehydrate_ratio_pct]
	if _dehydrate_preview_label != null:
		if _dehydrate_ratio_pct >= 75:
			_dehydrate_preview_label.text = "【深藏保种】可最大限度抵御乱纪元烈焰与严寒，但苏醒人力稀少、科技演进较缓。"
		elif _dehydrate_ratio_pct >= 45:
			_dehydrate_preview_label.text = "【中庸备荒】兼顾干仓火种存续与格物研发效率，适合温候未明之过渡纪元。"
		else:
			_dehydrate_preview_label.text = "【全城繁衍】恒纪元科研与造舰极速推进，但若突发飞星大灾将蒙受惨重伤亡。"


func _on_dehydrate_ratio_pressed() -> void:
	_survival_decree_done = true
	var ratio: float = float(_dehydrate_ratio_pct) / 100.0
	var seq: int = -1
	if _sky_rig != null and _sky_rig.has_method("send_dehydrate"):
		seq = int(_sky_rig.call("send_dehydrate", ratio))
	var msg := ("【敕令 #%d】已颁全城 %d%% 生理脱水入仓令。" % [seq, _dehydrate_ratio_pct]) if seq >= 0 else ("【独步演武】已按 %d%% 配比演练全城脱水入仓。" % _dehydrate_ratio_pct)
	_append_log(msg)
	_show_toast(msg)


func _trigger_sandbox_scenario(scenario_id: String, scenario_cn: String) -> void:
	_active_sandbox_scenario = scenario_id
	for sid in _scenario_buttons.keys():
		var btn := _scenario_buttons[sid] as Button
		if btn != null:
			_style_compact_button(btn, str(sid) == scenario_id)

	if _sky_rig != null and _sky_rig.has_method("trigger_sandbox_scenario"):
		_sky_rig.call("trigger_sandbox_scenario", scenario_id)
		var msg := "【天道试炼】已切换奇观「%s」：请仰观三体天穹、地表寒暑与潮汐重力演化！" % scenario_cn
		_append_log(msg)
		_show_toast(msg)
	else:
		_show_toast("天道演武试炼接口尚未就绪：%s" % scenario_cn)


func _set_sandbox_time_scale(scale_val: float) -> void:
	_active_time_scale = scale_val
	for k in _timescale_buttons.keys():
		var btn := _timescale_buttons[k] as Button
		if btn != null:
			_style_compact_button(btn, is_equal_approx(float(k), scale_val))

	if _sky_rig != null and _sky_rig.has_method("set_sandbox_time_scale"):
		_sky_rig.call("set_sandbox_time_scale", scale_val)
	var msg := "【沙漏更漏】离线演武时间流速已调至 %.0f 倍。" % scale_val
	_append_log(msg)
	_show_toast(msg)


func _on_switch_to_sandbox_from_workstation() -> void:
	if _sky_rig != null and _sky_rig.has_method("enter_offline_sandbox"):
		_sky_rig.call("enter_offline_sandbox")
	_append_log("【独步荒原】已切入本地天道演武沙盒，可随心触发七大三体奇观。")
	_show_toast("已切入本地天道演武，点击七大奇观即刻体验！")


func _cycle_stele_reader(delta_idx: int) -> void:
	var n: int = CANONICAL_STELES.size()
	_stele_reader_index = (_stele_reader_index + delta_idx + n) % n
	_stele_cycle_index = _stele_reader_index
	if _stele_option != null:
		_stele_option.select(_stele_cycle_index)
	_refresh_stele_reader()


func _refresh_stele_reader() -> void:
	var st: Dictionary = CANONICAL_STELES[_stele_reader_index % CANONICAL_STELES.size()]
	if _stele_rubbing_title != null:
		_stele_rubbing_title.text = "%s · %s" % [str(st["rank_cn"]), str(st["title"])]
	if _stele_rubbing_body != null:
		_stele_rubbing_body.text = "%s\n\n【星历译注】%s" % [str(st["rubbing_cn"]), str(st["payload"])]


func _on_engrave_current_reader_stele() -> void:
	_stele_cycle_index = _stele_reader_index
	_execute_decree(3)


func _on_build_exodus_batch() -> void:
	if _sky_rig == null:
		return
	var seq := int(_sky_rig.call("send_build_exodus_ships", 100))
	var msg := ("【敕令 #%d】已敕令同步轨道船坞增造百艘星舰。" % seq) if seq >= 0 else "【独步演武】已于同步轨道船坞增造百艘远征星舰！"
	_append_log(msg)
	_show_toast(msg)


func _on_ignite_exodus_pressed() -> void:
	if _sky_rig == null:
		return
	var seq := int(_sky_rig.call("send_ignite_exodus_fleet"))
	var msg := ("【敕令 #%d】同步轨道三十乘三十千舰星阵破晓点火，千日并辉！" % seq) if seq >= 0 else "【独步演武】同步轨道三十乘三十千舰星阵破晓点火，千日淹没晨曦！"
	_append_log(msg)
	_show_toast(msg)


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
				if _forecast_chart != null:
					_forecast_chart.set_forecast_data(_last_forecast)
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
		var compact_lines := PackedStringArray()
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
			var awake_n := int(s.get("awake_population", 0))
			var rolls_n := int(s.get("dehydrated_rolls", 0))
			var cap_n := int(s.get("vault_capacity", 0))
			lines.append("「%s」[%s] · %s\n  宗师：%s · 干仓 %s 阶 · %s\n  苏醒 %d · 皮卷 %d/%d · %+.1f °C · 火险 %.0f%%" % [
				_format_settlement_short(sid),
				alive_tag,
				tech_era_cn,
				sage,
				_to_classical_digit(vault_tier),
				radio_tag,
				awake_n,
				rolls_n,
				cap_n,
				temp_c,
				float(s.get("vault_fire_risk", 0.0)) * 100.0,
			])
			compact_lines.append("%s[%s] 苏醒%d / 皮卷%d" % [_format_settlement_short(sid), alive_tag, awake_n, rolls_n])
		if _settlements_label != null and not lines.is_empty():
			_settlements_label.text = "\n\n".join(lines)
		if not compact_lines.is_empty():
			_last_settlements_summary = "\n".join(compact_lines)

	var err_text := str(notes.get("last_error", "")).strip_edges()
	if not err_text.is_empty() and err_text != _last_logged_error:
		_last_logged_error = err_text
		_append_log("【驿路告警】%s" % err_text)


func _on_stele_selected(idx: int) -> void:
	_stele_cycle_index = idx
	_stele_reader_index = idx
	_refresh_stele_reader()


func _execute_decree(idx: int) -> void:
	if _sky_rig == null:
		return

	match idx:
		1:
			_on_dehydrate_ratio_pressed()
		2:
			_survival_decree_done = true
			var seq := int(_sky_rig.call("send_rehydrate"))
			var msg := ("【敕令 #%d】已颁春水湖开仓浸泡复生令。" % seq) if seq >= 0 else "【独步演武】已演练春水湖开仓浸泡复生。"
			_append_log(msg)
			_show_toast(msg)
		3:
			_stele_action_done = true
			var stele_idx := _stele_cycle_index % CANONICAL_STELES.size()
			var st: Dictionary = CANONICAL_STELES[stele_idx]
			var tier := int(st["tier"])
			var rank_cn := str(st["rank_cn"])
			var title := str(st["title"])
			var payload := str(st["payload"])
			var seq := int(_sky_rig.call("send_engrave_monolith", tier, title, payload, 34.2, 108.9))
			_stele_cycle_index = (stele_idx + 1) % CANONICAL_STELES.size()
			_stele_reader_index = _stele_cycle_index
			if _stele_option != null:
				_stele_option.select(_stele_cycle_index)
			_refresh_stele_reader()
			var msg := ("【敕令 #%d】已勒石镌刻 %s 抗毁石碑：%s" % [seq, rank_cn, title]) if seq >= 0 else ("【独步演武】已预演 %s 石碑铭刻：%s" % [rank_cn, title])
			_append_log(msg)
			_show_toast(msg)
		4:
			set_workstation_open(true, 0)
			_commit_qin1_circuit()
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
			_stele_action_done = true
			var seq_exc := int(_sky_rig.call("send_excavate_monolith", 0))
			var msg_exc := ("【敕令 #%d】已遣工匠发掘远古地壳残碑。" % seq_exc) if seq_exc >= 0 else "【独步演武】已演练远古碑林探槽勘探。"
			_append_log(msg_exc)
			_show_toast(msg_exc)
		8:
			_survival_decree_done = true
			var seq_v := int(_sky_rig.call("send_upgrade_vault"))
			var msg_v := ("【敕令 #%d】已颁令深筑加固地下干仓。" % seq_v) if seq_v >= 0 else "【独步演武】已演练地下干仓层级深筑。"
			_append_log(msg_v)
			_show_toast(msg_v)
		9:
			set_workstation_open(true, 0)
			_run_ephemeris_forecast()
		0:
			var cur_ships := 0
			if _sky_rig.has_method("get_current_snapshot"):
				var raw_snap: Variant = _sky_rig.call("get_current_snapshot")
				if raw_snap is Dictionary:
					cur_ships = int((raw_snap as Dictionary).get("exodus_ships_completed", 0))
			if cur_ships >= 1000:
				_on_ignite_exodus_pressed()
			else:
				_on_build_exodus_batch()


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
	_append_log("【独步荒原】已入离线观星沙盒（按 [Q] 可于司天工坊体验七大天象奇观）。")
	_show_toast("已步入离线观星沙盒，按 [Q] 开启司天工坊，按 [C] 切换堪舆俯瞰！")
	set_drawer_open(false)


# ---------------------------------------------------------------------------
# Walker & World Signal Handlers
# ---------------------------------------------------------------------------
func _on_tactical_mode_changed(is_tactical: bool) -> void:
	if _tactical_mode_btn != null:
		_tactical_mode_btn.text = "[C] 具身行者" if is_tactical else "[C] 堪舆俯瞰"
		_style_compact_button(_tactical_mode_btn, is_tactical)
	if _reticle_overlay != null:
		_reticle_overlay.visible = (not _drawer_open) and (not is_tactical)
	_sync_mouse_mode()


func _on_star_surveyed(star_info: Dictionary, surveyed_count: int) -> void:
	_surveyed_star_count = maxi(_surveyed_star_count, surveyed_count)
	var idx_cn := _to_classical_digit(int(star_info.get("star_index", 0)) + 1)
	var pol := str(star_info.get("polarization_state", "FLYING_STAR"))
	var kind_cn := "太一真阳" if pol == "SOLAR_CORONA" else "偏振飞星"
	var el_deg := float(star_info.get("elevation_deg", 0.0))
	var az_deg := float(star_info.get("azimuth_deg", 0.0))
	var msg := "【观象测绘 %d/3】已录太微第 %s 星（%s · 方位 %.1f° / 仰角 %+.1f°）入司天星表！" % [
		_surveyed_star_count,
		idx_cn,
		kind_cn,
		az_deg,
		el_deg,
	]
	_append_log(msg)
	_show_toast(msg)


func _on_workstation_requested(station_id: String) -> void:
	var sid := station_id.strip_edges().to_lower()
	var target_tab: int = 0
	if sid == "qin1" or sid == "mozi":
		target_tab = 0
	elif sid == "dry_vault" or sid == "zhaoge":
		target_tab = 1
	elif sid == "stele" or sid == "exodus":
		target_tab = 2
	set_workstation_open(true, target_tab)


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
