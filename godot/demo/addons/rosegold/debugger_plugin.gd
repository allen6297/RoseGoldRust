@tool
extends EditorDebuggerPlugin

var _tabs: Dictionary = {}


func shutdown() -> void:
	_tabs.clear()


func _has_capture(capture: String) -> bool:
	return capture == "rosegold"


func _capture(message: String, data: Array, session_id: int) -> bool:
	if not message.begins_with("rosegold:"):
		return false
	var tab: Control = _tabs.get(session_id)
	if tab != null and tab.has_method("apply_state"):
		tab.apply_state(message, data)
	return true


func _setup_session(session_id: int) -> void:
	var tab: Control = load("res://addons/rosegold/debugger_tab.gd").new()
	tab.name = "RoseGold"
	_tabs[session_id] = tab
	get_session(session_id).add_session_tab(tab)
