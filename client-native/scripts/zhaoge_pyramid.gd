extends Node3D
class_name ZhaogePyramid

## Double-walled windowless megalithic pyramid ("Zhaoge Great Stone House"):
##   - Insulated inner brick & outer boulder walls, yin-yang sanctuary floor
##   - Central bronze cauldron with flickering thermal firelight
##   - Motorized sliding square ceiling observatory skylight casting dynamic
##     three-sun shafts onto the stone floor
##   - Glowing red EXIT tunnel portal triggered upon civilization doom

signal skylight_state_changed(is_open: bool)
signal exit_triggered

@export var skylight_open: bool = true
@export var skylight_slide_distance: float = 4.6
@export var skylight_speed: float = 2.5
@export var exit_portal_active: bool = false
@export var time_compression_factor: float = 1.0

@onready var _skylight_door_west: Node3D = get_node_or_null("RoofSkylight/DoorWest")
@onready var _skylight_door_east: Node3D = get_node_or_null("RoofSkylight/DoorEast")
@onready var _cauldron_light: OmniLight3D = get_node_or_null("BronzeCauldron/CauldronFireLight")
@onready var _exit_portal_root: Node3D = get_node_or_null("ExitTunnel/ExitPortal")
@onready var _exit_sign_label: Label3D = get_node_or_null("ExitTunnel/ExitPortal/ExitSignLabel")
@onready var _exit_glow_light: OmniLight3D = get_node_or_null("ExitTunnel/ExitPortal/ExitGlowLight")
@onready var _exit_area: Area3D = get_node_or_null("ExitTunnel/ExitPortal/ExitTrigger")

var _door_west_base_x: float = -2.2
var _door_east_base_x: float = 2.2
var _door_open_amount: float = 1.0
var _cauldron_base_energy: float = 3.2
var _anim_time: float = 0.0


func _ready() -> void:
	if _skylight_door_west != null:
		_door_west_base_x = _skylight_door_west.position.x
	if _skylight_door_east != null:
		_door_east_base_x = _skylight_door_east.position.x
	if _cauldron_light != null:
		_cauldron_base_energy = _cauldron_light.light_energy
	if _exit_area != null:
		_exit_area.body_entered.connect(_on_exit_body_entered)

	_door_open_amount = 1.0 if skylight_open else 0.0
	_apply_skylight_pose()
	_apply_exit_visuals()


func set_skylight_open(open: bool) -> void:
	if skylight_open == open:
		return
	skylight_open = open
	skylight_state_changed.emit(skylight_open)


func toggle_skylight() -> void:
	set_skylight_open(not skylight_open)


func set_exit_portal_active(active: bool) -> void:
	exit_portal_active = active
	_apply_exit_visuals()


func set_time_compression(factor: float) -> void:
	time_compression_factor = maxf(factor, 1.0)


func _process(delta: float) -> void:
	_anim_time += delta

	var target := 1.0 if skylight_open else 0.0
	_door_open_amount = move_toward(_door_open_amount, target, skylight_speed * delta * 0.45)
	_apply_skylight_pose()

	if _cauldron_light != null:
		var accel_boost := 1.0 + clampf((time_compression_factor - 1.0) * 0.05, 0.0, 1.4)
		var flicker := 0.88 + 0.12 * sin(_anim_time * 9.3 * accel_boost) + 0.07 * cos(_anim_time * 17.1 * accel_boost)
		_cauldron_light.light_energy = _cauldron_base_energy * flicker

	if exit_portal_active and _exit_glow_light != null:
		_exit_glow_light.light_energy = 3.8 + 1.4 * sin(_anim_time * 4.2)


func _apply_skylight_pose() -> void:
	var offset := _door_open_amount * skylight_slide_distance
	if _skylight_door_west != null:
		_skylight_door_west.position.x = _door_west_base_x - offset
	if _skylight_door_east != null:
		_skylight_door_east.position.x = _door_east_base_x + offset


func _apply_exit_visuals() -> void:
	if _exit_portal_root != null:
		_exit_portal_root.visible = true
	if _exit_sign_label != null:
		_exit_sign_label.modulate = Color(1.0, 0.14, 0.10) if exit_portal_active else Color(0.28, 0.08, 0.08)
	if _exit_glow_light != null:
		_exit_glow_light.visible = exit_portal_active


func _on_exit_body_entered(_body: Node3D) -> void:
	if exit_portal_active:
		exit_triggered.emit()
