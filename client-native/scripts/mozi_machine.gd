extends Node3D
class_name MoziUniverseMachine

## Mozi's 2-meter double-shell hollow geared bronze sphere ("Cosmic Machine")
## mounted atop the Zhaoge pyramid observatory platform, accompanied by a
## copper crystal-lens telescope and obsidian glare shield state.

@export var outer_shell_speed_rad: float = 0.24
@export var inner_shell_speed_rad: float = -0.41
@export var gear_ratio_primary: float = 2.6
@export var drive_active: bool = true
@export var telescope_azimuth_rad: float = 0.45
@export var telescope_elevation_rad: float = 0.62

@onready var _outer_shell: Node3D = get_node_or_null("OuterBronzeShell")
@onready var _inner_shell: Node3D = get_node_or_null("InnerStarShell")
@onready var _gear_drive_a: Node3D = get_node_or_null("GearAssembly/DriveGearA")
@onready var _gear_drive_b: Node3D = get_node_or_null("GearAssembly/DriveGearB")
@onready var _telescope_tube: Node3D = get_node_or_null("CopperTelescope/TubePivot")

var _phase: float = 0.0


func _ready() -> void:
	set_telescope_aim(telescope_azimuth_rad, telescope_elevation_rad)


func _process(delta: float) -> void:
	if not drive_active:
		return
	_phase += delta

	# Erratic dual-axis precession evoking chaotic celestial gears.
	if _outer_shell != null:
		_outer_shell.rotate_y(outer_shell_speed_rad * delta)
		_outer_shell.rotate_x(sin(_phase * 0.37) * 0.11 * delta)

	if _inner_shell != null:
		_inner_shell.rotate_y(inner_shell_speed_rad * delta)
		_inner_shell.rotate_z(cos(_phase * 0.53) * 0.18 * delta)

	if _gear_drive_a != null:
		_gear_drive_a.rotate_z(outer_shell_speed_rad * gear_ratio_primary * delta)
	if _gear_drive_b != null:
		_gear_drive_b.rotate_z(-outer_shell_speed_rad * gear_ratio_primary * 1.35 * delta)


func set_telescope_aim(azimuth_rad: float, elevation_rad: float) -> void:
	telescope_azimuth_rad = azimuth_rad
	telescope_elevation_rad = clampf(elevation_rad, 0.05, 1.48)
	if _telescope_tube != null:
		_telescope_tube.rotation = Vector3(-telescope_elevation_rad, telescope_azimuth_rad, 0.0)


func set_machine_active(active: bool) -> void:
	drive_active = active
