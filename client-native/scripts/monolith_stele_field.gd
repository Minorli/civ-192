extends Node3D
class_name MonolithSteleField

## Deep-crust excavated archaeological monolith stele trench for Civilization No. 192.
## Granite & titanium steles engraved with geometric grooves glow faintly while
## unexcavated ancestral monoliths remain buried across the planetary crust.

signal monolith_counts_changed(discovered: int, unexcavated: int)

@export var discovered_monolith_count: int = 0
@export var unexcavated_monolith_count: int = 3
@export var glow_base_color: Color = Color(0.76, 0.62, 0.36, 1.0)
@export var glow_excavated_color: Color = Color(0.28, 0.42, 0.56, 1.0)

@onready var _groove_light: OmniLight3D = get_node_or_null("TrenchExcavationGlow")
@onready var _stele_primary: MeshInstance3D = get_node_or_null("Steles/SteleCenter/GrooveStrip")

var _pulse_time: float = 0.0
var _groove_mat: StandardMaterial3D = null


func _ready() -> void:
	if _stele_primary != null:
		var mat := _stele_primary.get_active_material(0)
		if mat is StandardMaterial3D:
			_groove_mat = mat as StandardMaterial3D
	_apply_visual_state(0.0)


func set_monolith_counts(discovered: int, unexcavated: int) -> void:
	var clean_disc := maxi(discovered, 0)
	var clean_unexc := maxi(unexcavated, 0)
	if clean_disc == discovered_monolith_count and clean_unexc == unexcavated_monolith_count:
		return
	discovered_monolith_count = clean_disc
	unexcavated_monolith_count = clean_unexc
	monolith_counts_changed.emit(discovered_monolith_count, unexcavated_monolith_count)


func get_discovered_count() -> int:
	return discovered_monolith_count


func get_unexcavated_count() -> int:
	return unexcavated_monolith_count


func get_next_monolith_id() -> int:
	return discovered_monolith_count + 1


func _process(delta: float) -> void:
	_pulse_time += delta
	_apply_visual_state(_pulse_time)


func _apply_visual_state(t: float) -> void:
	var has_unexcavated := unexcavated_monolith_count > 0
	var pulse := 0.55 + 0.45 * sin(t * (2.1 if has_unexcavated else 0.7))

	if _groove_mat != null:
		_groove_mat.emission_enabled = true
		if has_unexcavated:
			_groove_mat.emission = glow_base_color
			_groove_mat.emission_energy_multiplier = 0.8 + pulse * 1.85
		else:
			_groove_mat.emission = glow_excavated_color
			_groove_mat.emission_energy_multiplier = 0.25 + pulse * 0.25

	if _groove_light != null:
		if has_unexcavated:
			_groove_light.light_color = glow_base_color
			_groove_light.light_energy = 0.75 + pulse * 1.25
			_groove_light.visible = true
		else:
			_groove_light.light_color = glow_excavated_color
			_groove_light.light_energy = 0.22
			_groove_light.visible = true
