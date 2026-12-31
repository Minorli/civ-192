extends Node
class_name ProceduralSoundscape

## Pure-procedural Pre-Qin Ritual Music & Celestial Soundscape Synthesizer
## for Civilization No. 192 (civ-192) v0.2.0.
## Uses Godot 4 AudioStreamPlayer + AudioStreamGenerator (zero binary audio assets):
##   - Marquis Yi of Zeng Bianzhong (曾侯乙编钟) pentatonic bronze-bell synthesis
##     with authentic almond-bell inharmonic partials (f0, 1.21*f0, 2.02*f0, 2.83*f0)
##   - Giant Metal Pendulum nadir strike: 65.41 Hz Low-C Yongzhong (大林钟/甬钟) + air swoosh
##   - Eternal Night: Northern cryogenic wind with resonant Xun/Xiao (埙/洞箫) breath
##     and crystalline high pentatonic Bianqing (编磬) jade stone-chime droplets
##   - Scorching Dual-Sun & Red EXIT Portal: 48 Hz ceremonial Jian-Gu (建鼓) ox-hide war drum
##   - Grand 1,000-Starship Exodus Ignition: Multi-octave Bianzhong + Bianqing imperial ceremony

const MIX_RATE_HZ: float = 22050.0
const BUFFER_LENGTH_SEC: float = 0.15
const DEFAULT_AMBIENT_DB: float = -14.0
const FALLBACK_PENDULUM_CADENCE_SEC: float = 5.7
const IGNITION_CEREMONY_DURATION_SEC: float = 11.5
const MAX_CHIME_VOICES: int = 10

# C-Gong Chinese Pentatonic Scale (宫 C, 商 D, 角 E, 徵 G, 羽 A)
const BIANZHONG_PENTATONIC_HZ := [
	130.81, 146.83, 164.81, 196.00, 220.00,
	261.63, 293.66, 329.63, 392.00, 440.00,
]

# High-register Bianqing jade chime frequencies (清宫/清商/清角/清徵/清羽)
const BIANQING_JADE_HZ := [
	523.25, 587.33, 659.25, 783.99, 880.00, 1046.50, 1174.66,
]

# Grand Exodus ceremony strike schedule (time_sec, freq_hz, amp, pan, is_jade)
const EXODUS_CEREMONY_SCORE := [
	[0.00, 65.41, 0.34, 0.50, 0],
	[0.18, 130.81, 0.24, 0.32, 0],
	[0.52, 196.00, 0.22, 0.68, 0],
	[0.95, 261.63, 0.20, 0.38, 0],
	[1.42, 293.66, 0.18, 0.62, 0],
	[1.90, 329.63, 0.20, 0.42, 0],
	[2.38, 392.00, 0.22, 0.58, 0],
	[2.85, 523.25, 0.16, 0.30, 1],
	[3.30, 659.25, 0.14, 0.70, 1],
	[3.85, 783.99, 0.15, 0.45, 1],
	[4.45, 1046.50, 0.13, 0.55, 1],
	[5.10, 130.81, 0.28, 0.50, 0],
	[5.65, 261.63, 0.22, 0.35, 0],
	[6.20, 392.00, 0.20, 0.65, 0],
]

@export var muted: bool = false
@export var ambient_volume_db: float = DEFAULT_AMBIENT_DB
@export_node_path("Node3D") var monuments_path: NodePath

var _player: AudioStreamPlayer = null
var _stream: AudioStreamGenerator = null
var _playback: AudioStreamGeneratorPlayback = null
var _monuments_node: Node = null
var _monuments_signal_bound: bool = false

# Live environment parameters pushed from SkyRigController
var _surface_temp_k: float = 274.0
var _snow_phase: int = 0
var _exit_portal_active: bool = false
var _exodus_ignited: bool = false
var _exodus_ships_completed: int = 0

# Smoothed continuous envelope gains
var _wind_gain: float = 0.0
var _xun_gain: float = 0.0
var _thermal_gain: float = 0.0
var _exit_gain: float = 0.0

# Discrete event envelopes & schedulers
var _swoosh_time: float = -1.0
var _swoosh_duration: float = 2.6
var _ceremony_time: float = -1.0
var _ceremony_next_idx: int = 0
var _fallback_pendulum_timer: float = 0.0
var _ambient_bell_timer: float = 3.2
var _jade_drop_timer: float = 1.4
var _drum_timer: float = 0.0
var _drum_active_time: float = -1.0
var _drum_amp: float = 0.0
var _drum_phase: float = 0.0

# Continuous oscillator & noise phases
var _phase_bed_c: float = 0.0
var _phase_bed_g: float = 0.0
var _phase_thermal: float = 0.0
var _phase_wind_lfo: float = 0.0
var _phase_swoosh: float = 0.0
var _phase_ceremony_bed_a: float = 0.0
var _phase_ceremony_bed_b: float = 0.0

# Pre-allocated polyphonic Bianzhong / Bianqing chime voice pool (zero per-sample alloc)
var _v_time: PackedFloat32Array = PackedFloat32Array()
var _v_dur: PackedFloat32Array = PackedFloat32Array()
var _v_freq: PackedFloat32Array = PackedFloat32Array()
var _v_amp: PackedFloat32Array = PackedFloat32Array()
var _v_pan: PackedFloat32Array = PackedFloat32Array()
var _v_jade: PackedInt32Array = PackedInt32Array()
var _v_p0: PackedFloat32Array = PackedFloat32Array()
var _v_p1: PackedFloat32Array = PackedFloat32Array()
var _v_p2: PackedFloat32Array = PackedFloat32Array()
var _v_p3: PackedFloat32Array = PackedFloat32Array()
var _next_voice_slot: int = 0

# Deterministic PRNG & stateful filters
var _rng_state: int = 0x5EEDC192
var _wind_lp_l: float = 0.0
var _wind_lp_r: float = 0.0
var _wind_bp_l: float = 0.0
var _wind_bp_r: float = 0.0
var _swoosh_lp: float = 0.0
var _drum_lp: float = 0.0

# Resonant Xun / Bamboo Xiao 2-pole filter states (tuned to 220 Hz A3 & 293.66 Hz D4)
var _xun_a_y1: float = 0.0
var _xun_a_y2: float = 0.0
var _xun_b_y1: float = 0.0
var _xun_b_y2: float = 0.0
var _xun_a_b1: float = 0.0
var _xun_a_b2: float = 0.0
var _xun_b_b1: float = 0.0
var _xun_b_b2: float = 0.0


func _ready() -> void:
	_init_voice_pool()
	_init_xun_resonators()
	_init_audio_stream()
	_bind_monuments_signal()


func _init_voice_pool() -> void:
	_v_time.resize(MAX_CHIME_VOICES)
	_v_dur.resize(MAX_CHIME_VOICES)
	_v_freq.resize(MAX_CHIME_VOICES)
	_v_amp.resize(MAX_CHIME_VOICES)
	_v_pan.resize(MAX_CHIME_VOICES)
	_v_jade.resize(MAX_CHIME_VOICES)
	_v_p0.resize(MAX_CHIME_VOICES)
	_v_p1.resize(MAX_CHIME_VOICES)
	_v_p2.resize(MAX_CHIME_VOICES)
	_v_p3.resize(MAX_CHIME_VOICES)
	for i in range(MAX_CHIME_VOICES):
		_v_time[i] = -1.0
		_v_dur[i] = 3.5
		_v_freq[i] = 261.63
		_v_amp[i] = 0.0
		_v_pan[i] = 0.5
		_v_jade[i] = 0
		_v_p0[i] = 0.0
		_v_p1[i] = 0.0
		_v_p2[i] = 0.0
		_v_p3[i] = 0.0


func _init_xun_resonators() -> void:
	# Two gentle resonant woodwind cavities (A3 220 Hz & D4 293.66 Hz) excited by wind noise
	var r_a: float = 0.9915
	var w_a: float = TAU * 220.0 / MIX_RATE_HZ
	_xun_a_b1 = 2.0 * r_a * cos(w_a)
	_xun_a_b2 = -(r_a * r_a)

	var r_b: float = 0.9920
	var w_b: float = TAU * 293.66 / MIX_RATE_HZ
	_xun_b_b1 = 2.0 * r_b * cos(w_b)
	_xun_b_b2 = -(r_b * r_b)


func _init_audio_stream() -> void:
	_stream = AudioStreamGenerator.new()
	_stream.mix_rate = MIX_RATE_HZ
	_stream.buffer_length = BUFFER_LENGTH_SEC

	_player = AudioStreamPlayer.new()
	_player.name = "ProceduralAudioPlayer"
	_player.stream = _stream
	_player.volume_db = ambient_volume_db
	add_child(_player)

	if not muted:
		_player.play()
		var pb: Variant = _player.get_stream_playback()
		if pb is AudioStreamGeneratorPlayback:
			_playback = pb as AudioStreamGeneratorPlayback


func _bind_monuments_signal() -> void:
	if monuments_path.is_empty():
		return
	_monuments_node = get_node_or_null(monuments_path)
	if _monuments_node != null and _monuments_node.has_signal("pendulum_nadir_swoosh"):
		var cb := Callable(self, "trigger_pendulum_swoosh")
		if not _monuments_node.is_connected("pendulum_nadir_swoosh", cb):
			_monuments_node.connect("pendulum_nadir_swoosh", cb)
		_monuments_signal_bound = true


func set_muted(is_muted: bool) -> void:
	muted = is_muted
	if _player == null:
		return
	if muted:
		_player.stop()
		_playback = null
	else:
		_player.volume_db = ambient_volume_db
		if not _player.playing:
			_player.play()
		var pb: Variant = _player.get_stream_playback()
		if pb is AudioStreamGeneratorPlayback:
			_playback = pb as AudioStreamGeneratorPlayback


func toggle_muted() -> bool:
	set_muted(not muted)
	return muted


func is_muted() -> bool:
	return muted


func update_environment(
	temp_kelvin: float,
	snow_phase: int,
	exit_active: bool,
	exodus_ignited: bool,
	fleet_ships: int
) -> void:
	_surface_temp_k = temp_kelvin
	_snow_phase = clampi(snow_phase, 0, 3)
	_exit_portal_active = exit_active
	_exodus_ships_completed = clampi(fleet_ships, 0, 1000)
	if exodus_ignited and not _exodus_ignited:
		trigger_exodus_ignition_chord()
	_exodus_ignited = exodus_ignited


func trigger_pendulum_swoosh() -> void:
	_swoosh_time = 0.0
	_phase_swoosh = 0.0
	# Monumental 65.41 Hz Low-C Yongzhong (大林钟/甬钟) bronze bell strike at pendulum nadir
	_spawn_chime(65.41, 0.28, 0.46, 5.2, false)


func trigger_exodus_ignition_chord() -> void:
	_ceremony_time = 0.0
	_ceremony_next_idx = 0


func trigger_bianzhong_chime(freq_hz: float = 261.63, amp: float = 0.18, is_jade: bool = false) -> void:
	var pan: float = 0.25 + 0.50 * (0.5 + 0.5 * _next_noise())
	var dur: float = 2.4 if is_jade else 4.2
	_spawn_chime(freq_hz, amp, pan, dur, is_jade)


func _spawn_chime(freq_hz: float, amp: float, pan: float, dur: float, is_jade: bool) -> void:
	var slot: int = _next_voice_slot
	for i in range(MAX_CHIME_VOICES):
		if _v_time[i] < 0.0:
			slot = i
			break
	_next_voice_slot = (slot + 1) % MAX_CHIME_VOICES
	_v_time[slot] = 0.0
	_v_dur[slot] = dur
	_v_freq[slot] = freq_hz
	_v_amp[slot] = amp
	_v_pan[slot] = clampf(pan, 0.1, 0.9)
	_v_jade[slot] = 1 if is_jade else 0
	_v_p0[slot] = 0.0
	_v_p1[slot] = 0.0
	_v_p2[slot] = 0.0
	_v_p3[slot] = 0.0


func _trigger_jian_gu_drum(amp: float) -> void:
	_drum_active_time = 0.0
	_drum_amp = amp
	_drum_phase = 0.0


func _process(delta: float) -> void:
	if not _monuments_signal_bound:
		_fallback_pendulum_timer += delta
		if _fallback_pendulum_timer >= FALLBACK_PENDULUM_CADENCE_SEC:
			_fallback_pendulum_timer = 0.0
			if not muted:
				trigger_pendulum_swoosh()

	if muted or _player == null:
		return

	_update_ritual_schedulers(delta)

	if _playback == null:
		var pb: Variant = _player.get_stream_playback()
		if pb is AudioStreamGeneratorPlayback:
			_playback = pb as AudioStreamGeneratorPlayback
		else:
			return

	var frames_available: int = _playback.get_frames_available()
	if frames_available <= 0:
		return

	var dt_sample: float = 1.0 / MIX_RATE_HZ
	var target_wind: float = 0.0
	if _snow_phase == 1:
		target_wind = 0.14
	elif _snow_phase == 2:
		target_wind = 0.34
	elif _snow_phase >= 3:
		target_wind = 0.46
	var target_xun: float = 0.24 if _snow_phase >= 2 else 0.0
	var target_thermal: float = clampf((_surface_temp_k - 360.0) / 420.0, 0.0, 1.0) * 0.42
	var target_exit: float = 0.24 if _exit_portal_active else 0.0

	var frame_chunk := PackedVector2Array()
	frame_chunk.resize(frames_available)

	for i in range(frames_available):
		_wind_gain += (target_wind - _wind_gain) * 0.0008
		_xun_gain += (target_xun - _xun_gain) * 0.0006
		_thermal_gain += (target_thermal - _thermal_gain) * 0.0008
		_exit_gain += (target_exit - _exit_gain) * 0.0010

		var out_l: float = 0.0
		var out_r: float = 0.0

		# 1. Imperial Bronze Harmonium Bed (65.41 Hz C2 + 98.00 Hz G2 perfect fifth)
		_phase_bed_c = fmod(_phase_bed_c + 65.41 * dt_sample, 1.0)
		_phase_bed_g = fmod(_phase_bed_g + 98.00 * dt_sample, 1.0)
		var bed_c: float = sin(_phase_bed_c * TAU)
		var bed_g: float = sin(_phase_bed_g * TAU)
		var idle_bed: float = 0.026 * (bed_c * 0.65 + bed_g * 0.35)
		out_l += idle_bed
		out_r += idle_bed

		# 2. Scorching Dual/Giant-Sun bronze thermal rumble (> 360 K)
		if _thermal_gain > 0.001:
			_phase_thermal = fmod(_phase_thermal + 43.65 * dt_sample, 1.0)
			var heat_sub: float = sin(_phase_thermal * TAU) * 0.65 + bed_c * 0.35
			var thermal_sig: float = heat_sub * _thermal_gain
			out_l += thermal_sig
			out_r += thermal_sig * 0.96

		# 3. Eternal Night howling wind + resonant Xun/Xiao (埙/洞箫) breath
		if _wind_gain > 0.001 or _xun_gain > 0.001:
			_phase_wind_lfo = fmod(_phase_wind_lfo + 0.14 * dt_sample, 1.0)
			var lfo: float = 0.5 + 0.5 * sin(_phase_wind_lfo * TAU)
			var cutoff: float = 0.032 + 0.058 * lfo
			var n_l: float = _next_noise()
			var n_r: float = _next_noise()
			_wind_lp_l += (n_l - _wind_lp_l) * cutoff
			_wind_lp_r += (n_r - _wind_lp_r) * (cutoff * 0.93)
			_wind_bp_l += (_wind_lp_l - _wind_bp_l) * (cutoff * 0.22)
			_wind_bp_r += (_wind_lp_r - _wind_bp_r) * (cutoff * 0.20)
			var howl_l: float = (_wind_lp_l - _wind_bp_l) * (0.72 + 0.35 * lfo) * _wind_gain
			var howl_r: float = (_wind_lp_r - _wind_bp_r) * (0.72 + 0.35 * (1.0 - lfo)) * _wind_gain
			out_l += howl_l
			out_r += howl_r

			if _xun_gain > 0.001:
				var breath_in: float = (_wind_lp_l - _wind_bp_l) * 0.045
				var xa: float = breath_in + _xun_a_b1 * _xun_a_y1 + _xun_a_b2 * _xun_a_y2
				_xun_a_y2 = _xun_a_y1
				_xun_a_y1 = clampf(xa, -2.0, 2.0)
				var xb: float = breath_in * 0.85 + _xun_b_b1 * _xun_b_y1 + _xun_b_b2 * _xun_b_y2
				_xun_b_y2 = _xun_b_y1
				_xun_b_y1 = clampf(xb, -2.0, 2.0)
				var xun_l: float = (_xun_a_y1 * (0.45 + 0.55 * lfo) + _xun_b_y1 * 0.35) * _xun_gain
				var xun_r: float = (_xun_b_y1 * (0.45 + 0.55 * (1.0 - lfo)) + _xun_a_y1 * 0.35) * _xun_gain
				out_l += xun_l
				out_r += xun_r

		# 4. Ceremonial 48 Hz Jian-Gu (建鼓) Ox-Hide War Drum (EXIT portal / Dual-Sun crisis)
		if _drum_active_time >= 0.0:
			var dt_d: float = _drum_active_time
			if dt_d >= 1.15:
				_drum_active_time = -1.0
			else:
				var pitch_hz: float = 48.0 + 30.0 * exp(-dt_d * 18.0)
				_drum_phase = fmod(_drum_phase + pitch_hz * dt_sample, 1.0)
				var body_env: float = exp(-dt_d * 4.4)
				var skin_env: float = exp(-dt_d * 34.0)
				var head_tone: float = sin(_drum_phase * TAU) * 0.78 + sin(_drum_phase * TAU * 1.59) * 0.22
				var raw_slap: float = _next_noise()
				_drum_lp += (raw_slap - _drum_lp) * 0.16
				var drum_sig: float = (head_tone * body_env + _drum_lp * skin_env * 0.55) * _drum_amp
				out_l += drum_sig
				out_r += drum_sig
				_drum_active_time += dt_sample

		# 5. Subtle dread bronze resonance when Red EXIT portal is open
		if _exit_gain > 0.001:
			var dread: float = (bed_c * 0.6 + sin(_phase_bed_g * TAU * 1.21) * 0.4) * _exit_gain * 0.42
			out_l += dread
			out_r += dread

		# 6. Giant Metal Pendulum air-cutting wind swoosh (paired with Yongzhong bell strike)
		if _swoosh_time >= 0.0:
			var u: float = _swoosh_time / _swoosh_duration
			if u >= 1.0:
				_swoosh_time = -1.0
			else:
				var env: float = sin(u * PI) * (1.0 - u * 0.68)
				var sw_hz: float = lerpf(54.0, 22.0, u)
				_phase_swoosh = fmod(_phase_swoosh + sw_hz * dt_sample, 1.0)
				var raw_air: float = _next_noise()
				_swoosh_lp += (raw_air - _swoosh_lp) * lerpf(0.16, 0.03, u)
				var sw_sig: float = (sin(_phase_swoosh * TAU) * 0.26 + _swoosh_lp * 0.78) * env * 0.44
				var pan: float = lerpf(0.24, 0.76, u)
				out_l += sw_sig * (1.0 - pan * 0.5)
				out_r += sw_sig * (0.5 + pan * 0.5)
				_swoosh_time += dt_sample

		# 7. Polyphonic Marquis Yi of Zeng Bianzhong (编钟) & Bianqing (编磬) Voices
		for v in range(MAX_CHIME_VOICES):
			var vt: float = _v_time[v]
			if vt < 0.0:
				continue
			if vt >= _v_dur[v]:
				_v_time[v] = -1.0
				continue

			var f0: float = _v_freq[v]
			var is_jade: bool = _v_jade[v] == 1
			var sig: float = 0.0

			if is_jade:
				# Bianqing jade stone chime: crystalline partials (1.0, 2.76, 5.40)
				_v_p0[v] = fmod(_v_p0[v] + f0 * dt_sample, 1.0)
				_v_p1[v] = fmod(_v_p1[v] + f0 * 2.76 * dt_sample, 1.0)
				_v_p2[v] = fmod(_v_p2[v] + f0 * 5.40 * dt_sample, 1.0)
				var e0: float = exp(-vt * 2.6)
				var e1: float = exp(-vt * 5.4)
				var e2: float = exp(-vt * 11.5)
				var atk: float = minf(vt * 260.0, 1.0)
				sig = atk * (
					sin(_v_p0[v] * TAU) * 0.66 * e0
					+ sin(_v_p1[v] * TAU) * 0.24 * e1
					+ sin(_v_p2[v] * TAU) * 0.10 * e2
				)
			else:
				# Bianzhong almond bronze bell: f0 + 1.21*f0 minor-third hum + 2.02*f0 + 2.83*f0
				_v_p0[v] = fmod(_v_p0[v] + f0 * dt_sample, 1.0)
				_v_p1[v] = fmod(_v_p1[v] + f0 * 1.21 * dt_sample, 1.0)
				_v_p2[v] = fmod(_v_p2[v] + f0 * 2.02 * dt_sample, 1.0)
				_v_p3[v] = fmod(_v_p3[v] + f0 * 2.83 * dt_sample, 1.0)
				var b0: float = exp(-vt * 0.95)
				var b1: float = exp(-vt * 1.55)
				var b2: float = exp(-vt * 2.65)
				var b3: float = exp(-vt * 4.40)
				var strike: float = exp(-vt * 85.0) * 0.18
				var batk: float = minf(vt * 190.0, 1.0)
				sig = batk * (
					sin(_v_p0[v] * TAU) * 0.54 * b0
					+ sin(_v_p1[v] * TAU) * 0.26 * b1
					+ sin(_v_p2[v] * TAU) * 0.14 * b2
					+ sin(_v_p3[v] * TAU) * 0.08 * b3
					+ sin(_v_p2[v] * TAU * 1.5) * strike
				)

			var v_out: float = sig * _v_amp[v]
			var v_pan: float = _v_pan[v]
			out_l += v_out * (1.0 - v_pan * 0.65)
			out_r += v_out * (0.35 + v_pan * 0.65)
			_v_time[v] = vt + dt_sample

		# 8. Grand Exodus Ignition Imperial Bronze Resonance Swell
		if _ceremony_time >= 0.0:
			var cu: float = _ceremony_time / IGNITION_CEREMONY_DURATION_SEC
			if cu < 1.0:
				_phase_ceremony_bed_a = fmod(_phase_ceremony_bed_a + 130.81 * dt_sample, 1.0)
				_phase_ceremony_bed_b = fmod(_phase_ceremony_bed_b + 196.00 * dt_sample, 1.0)
				var c_atk: float = clampf(_ceremony_time / 2.0, 0.0, 1.0)
				var c_rel: float = (1.0 - cu) * (1.0 - cu)
				var swell: float = (sin(_phase_ceremony_bed_a * TAU) * 0.55 + sin(_phase_ceremony_bed_b * TAU) * 0.45) * c_atk * c_rel * 0.16
				out_l += swell
				out_r += swell * 0.94

		# Subtle orbital shipyard bronze hum when assembling the 1,000-ship star array
		if _exodus_ships_completed >= 100 and not _exodus_ignited:
			var ready_ratio: float = clampf(float(_exodus_ships_completed) / 1000.0, 0.0, 1.0)
			var hum: float = sin(_phase_bed_g * TAU * 2.0) * 0.015 * ready_ratio
			out_l += hum
			out_r += hum

		frame_chunk[i] = Vector2(clampf(out_l, -0.92, 0.92), clampf(out_r, -0.92, 0.92))

	_playback.push_buffer(frame_chunk)


func _update_ritual_schedulers(delta: float) -> void:
	# 1. Grand Exodus Multi-Octave Bianzhong + Bianqing Ceremony Score
	if _ceremony_time >= 0.0:
		while _ceremony_next_idx < EXODUS_CEREMONY_SCORE.size():
			var ev: Array = EXODUS_CEREMONY_SCORE[_ceremony_next_idx]
			if _ceremony_time >= float(ev[0]):
				var is_jade: bool = int(ev[4]) == 1
				_spawn_chime(float(ev[1]), float(ev[2]), float(ev[3]), 3.0 if is_jade else 5.2, is_jade)
				_ceremony_next_idx += 1
			else:
				break
		_ceremony_time += delta
		if _ceremony_time >= IGNITION_CEREMONY_DURATION_SEC:
			_ceremony_time = -1.0

	# 2. Calm / Dawn Distant Bianzhong Pentatonic Chimes
	if _snow_phase == 0 and _surface_temp_k < 360.0 and not _exit_portal_active and _ceremony_time < 0.0:
		_ambient_bell_timer -= delta
		if _ambient_bell_timer <= 0.0:
			var idx: int = _next_int(BIANZHONG_PENTATONIC_HZ.size())
			var freq: float = BIANZHONG_PENTATONIC_HZ[idx]
			var pan: float = 0.22 + 0.56 * _next_unit()
			_spawn_chime(freq, 0.11, pan, 4.6, false)
			_ambient_bell_timer = 7.5 + 6.5 * _next_unit()

	# 3. Eternal Night Pale-Blue Mica Bianqing Jade Droplets (snow_phase >= 2)
	if _snow_phase >= 2:
		_jade_drop_timer -= delta
		if _jade_drop_timer <= 0.0:
			var j_idx: int = _next_int(BIANQING_JADE_HZ.size())
			var j_freq: float = BIANQING_JADE_HZ[j_idx]
			var j_amp: float = 0.08 if _snow_phase == 2 else 0.13
			var j_pan: float = 0.15 + 0.70 * _next_unit()
			_spawn_chime(j_freq, j_amp, j_pan, 2.2, true)
			var base_gap: float = 1.9 if _snow_phase >= 3 else 3.2
			_jade_drop_timer = base_gap + 2.1 * _next_unit()

	# 4. Ceremonial 48 Hz Jian-Gu War Drum Pulse (EXIT Portal / Scorching Dual-Sun)
	var drum_needed := _exit_portal_active or _surface_temp_k >= 360.0
	if drum_needed:
		_drum_timer -= delta
		if _drum_timer <= 0.0:
			var heat_ratio: float = clampf((_surface_temp_k - 360.0) / 380.0, 0.0, 1.0)
			var d_amp: float = maxf(0.32 if _exit_portal_active else 0.0, 0.24 + 0.20 * heat_ratio)
			_trigger_jian_gu_drum(d_amp)
			_drum_timer = 1.55 if _exit_portal_active else lerpf(1.75, 0.92, heat_ratio)
	else:
		_drum_timer = 0.25


func _next_noise() -> float:
	_rng_state = (_rng_state * 1103515245 + 12345) & 0x7FFFFFFF
	return (float(_rng_state) / 1073741823.5) - 1.0


func _next_unit() -> float:
	return clampf(0.5 + 0.5 * _next_noise(), 0.0, 1.0)


func _next_int(limit: int) -> int:
	if limit <= 1:
		return 0
	_rng_state = (_rng_state * 1103515245 + 12345) & 0x7FFFFFFF
	return int((_rng_state >> 8) % limit)
