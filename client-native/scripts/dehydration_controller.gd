extends Node3D
class_name DehydrationController

## Dry Vault ("Gan Cang") & physiological dehydration / rehydration controller.
## Strictly follows Book 1 Three-Body Game canon:
##   - Dehydration folds bodies into dry leather rolls (strictly physiological)
##   - Mass storage inside stone/Gothic spire Dry Vault
##   - Blue-green spontaneous combustion fire hazard during scorching / overdry epochs
##   - Lakeside rehydration revival strictly gated by liquid water temperature (> 273.15 K)

signal dehydration_completed(population_ratio: float)
signal rehydration_completed(batch_id: String)
signal rehydration_rejected(reason: String)
signal combustion_hazard_changed(active: bool, intensity: float)

enum BodyState {
	HYDRATED = 0,
	DRAINING = 1,
	FOLDED_LEATHER_ROLL = 2,
	REHYDRATING = 3,
}

const FREEZING_POINT_K: float = 273.15
const SPONTANEOUS_IGNITION_K: float = 420.0

@export var body_state: BodyState = BodyState.HYDRATED
@export var surface_temp_kelvin: float = 288.0
@export var drain_duration_sec: float = 8.0
@export var stored_leather_rolls: int = 128
@export var combustion_active: bool = false

@onready var _figure_standing: Node3D = get_node_or_null("CitizenAvatar/StandingMesh")
@onready var _figure_roll: Node3D = get_node_or_null("CitizenAvatar/LeatherRollMesh")
@onready var _vault_stacks: Node3D = get_node_or_null("DryVaultSpire/LeatherRollStacks")
@onready var _combustion_light: OmniLight3D = get_node_or_null("DryVaultSpire/CombustionFireLight")
@onready var _lake_surface: MeshInstance3D = get_node_or_null("RehydrationLake/WaterSurface")

var _transition_progress: float = 0.0
var _fire_time: float = 0.0


func _ready() -> void:
	_apply_body_pose(0.0)
	_apply_combustion_visuals(0.0)


func set_surface_temperature(temp_k: float) -> void:
	surface_temp_kelvin = temp_k
	var should_ignite := temp_k >= SPONTANEOUS_IGNITION_K and stored_leather_rolls > 0
	if should_ignite != combustion_active:
		combustion_active = should_ignite
		combustion_hazard_changed.emit(combustion_active, _compute_fire_intensity())


func trigger_dehydrate(population_ratio: float = 1.0) -> void:
	if body_state == BodyState.FOLDED_LEATHER_ROLL or body_state == BodyState.DRAINING:
		return
	body_state = BodyState.DRAINING
	_transition_progress = 0.0
	stored_leather_rolls += int(clampf(population_ratio, 0.0, 1.0) * 64.0)


func trigger_rehydrate(batch_id: String = "vault-batch-001") -> bool:
	if surface_temp_kelvin <= FREEZING_POINT_K:
		rehydration_rejected.emit("LAKE_FROZEN")
		return false
	if body_state == BodyState.HYDRATED or body_state == BodyState.REHYDRATING:
		return false
	body_state = BodyState.REHYDRATING
	_transition_progress = 0.0
	stored_leather_rolls = maxi(stored_leather_rolls - 64, 0)
	rehydration_completed.emit(batch_id)
	return true


func set_spontaneous_combustion(active: bool) -> void:
	combustion_active = active
	combustion_hazard_changed.emit(combustion_active, _compute_fire_intensity())


func _process(delta: float) -> void:
	_fire_time += delta

	match body_state:
		BodyState.DRAINING:
			_transition_progress = minf(_transition_progress + delta / maxf(drain_duration_sec, 0.1), 1.0)
			_apply_body_pose(_transition_progress)
			if _transition_progress >= 1.0:
				body_state = BodyState.FOLDED_LEATHER_ROLL
				dehydration_completed.emit(1.0)
		BodyState.REHYDRATING:
			_transition_progress = minf(_transition_progress + delta / maxf(drain_duration_sec * 0.75, 0.1), 1.0)
			_apply_body_pose(1.0 - _transition_progress)
			if _transition_progress >= 1.0:
				body_state = BodyState.HYDRATED

	_apply_combustion_visuals(_compute_fire_intensity())

	if _lake_surface != null:
		var lake_mat := _lake_surface.material_override as StandardMaterial3D
		if lake_mat != null:
			var frozen := surface_temp_kelvin <= FREEZING_POINT_K
			lake_mat.albedo_color = Color(0.68, 0.84, 0.96, 0.92) if frozen else Color(0.08, 0.24, 0.34, 0.84)
			lake_mat.roughness = 0.18 if frozen else 0.06


func _apply_body_pose(fold_t: float) -> void:
	if _figure_standing != null:
		_figure_standing.visible = fold_t < 0.92
		_figure_standing.scale = Vector3(1.0, maxf(1.0 - fold_t * 0.88, 0.12), maxf(1.0 - fold_t * 0.45, 0.55))
	if _figure_roll != null:
		_figure_roll.visible = fold_t > 0.25
		var s := clampf((fold_t - 0.25) / 0.75, 0.1, 1.0)
		_figure_roll.scale = Vector3(s, s, s)
	if _vault_stacks != null:
		_vault_stacks.visible = stored_leather_rolls > 0


func _compute_fire_intensity() -> float:
	if not combustion_active:
		return 0.0
	var over_temp := clampf((surface_temp_kelvin - SPONTANEOUS_IGNITION_K) / 300.0, 0.25, 1.0)
	var flicker := 0.82 + 0.18 * sin(_fire_time * 13.7) + 0.12 * cos(_fire_time * 23.1)
	return over_temp * flicker


func _apply_combustion_visuals(intensity: float) -> void:
	if _combustion_light == null:
		return
	_combustion_light.visible = intensity > 0.01
	# Canonical eerie blue-green phosphorus / dry-fiber spontaneous combustion glow.
	_combustion_light.light_color = Color(0.18, 0.88, 0.76)
	_combustion_light.light_energy = intensity * 5.2
