@tool
extends EditorPlugin

const ADDON_DIR := "res://addons/rosegold"
const DockScript := preload("res://addons/rosegold/dock.gd")
const DebuggerScript := preload("res://addons/rosegold/debugger_plugin.gd")

var _dock: Control
var _debugger: EditorDebuggerPlugin


func _enter_tree() -> void:
	_ensure_host_library()
	_dock = DockScript.new()
	_dock.name = "RoseGold"
	add_control_to_dock(DOCK_SLOT_RIGHT_UL, _dock)
	_debugger = DebuggerScript.new()
	add_debugger_plugin(_debugger)
	add_tool_menu_item("RoseGold: Check Project", _check_project)
	add_tool_menu_item("RoseGold: Build Scripts", _build_scripts)
	add_tool_menu_item("RoseGold: Format Scripts", _format_scripts)
	var fs := EditorInterface.get_resource_filesystem()
	if fs != null and not fs.filesystem_changed.is_connected(_on_filesystem_changed):
		fs.filesystem_changed.connect(_on_filesystem_changed)


func _exit_tree() -> void:
	remove_tool_menu_item("RoseGold: Check Project")
	remove_tool_menu_item("RoseGold: Build Scripts")
	remove_tool_menu_item("RoseGold: Format Scripts")
	if _debugger != null:
		if _debugger.has_method("shutdown"):
			_debugger.shutdown()
		remove_debugger_plugin(_debugger)
		_debugger = null
	if _dock != null:
		remove_control_from_docks(_dock)
		_dock.queue_free()
		_dock = null
	var fs := EditorInterface.get_resource_filesystem()
	if fs != null and fs.filesystem_changed.is_connected(_on_filesystem_changed):
		fs.filesystem_changed.disconnect(_on_filesystem_changed)


func _check_project() -> void:
	if _dock != null and _dock.has_method("check_project"):
		_dock.check_project()


func _build_scripts() -> void:
	if _dock != null and _dock.has_method("build_scripts"):
		_dock.build_scripts()


func _format_scripts() -> void:
	if _dock != null and _dock.has_method("format_scripts"):
		_dock.format_scripts()


func _on_filesystem_changed() -> void:
	if _dock != null and _dock.has_method("refresh_compiler"):
		_dock.refresh_compiler()


func _ensure_host_library() -> void:
	var dest_dir := ProjectSettings.globalize_path(ADDON_DIR.path_join("bin"))
	DirAccess.make_dir_recursive_absolute(dest_dir)
	var lib_name := _host_library_name()
	var dest := dest_dir.path_join(lib_name)
	if FileAccess.file_exists(dest):
		return
	var project_bin := ProjectSettings.globalize_path("res://bin").path_join(lib_name)
	if FileAccess.file_exists(project_bin):
		DirAccess.copy_absolute(project_bin, dest)


func _host_library_name() -> String:
	if OS.get_name() == "Windows":
		return "rosegold_godot.dll"
	if OS.get_name() == "macOS":
		return "rosegold_godot.dylib"
	return "rosegold_godot.so"
