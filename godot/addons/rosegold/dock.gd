@tool
extends VBoxContainer

var _compiler: Label
var _log: RichTextLabel
var _diags: ItemList
var _diag_rows: Array = []


func _ready() -> void:
	var title := Label.new()
	title.text = "RoseGold"
	add_child(title)

	_compiler = Label.new()
	_compiler.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(_compiler)

	var buttons := HBoxContainer.new()
	add_child(buttons)
	_add_button(buttons, "Check", check_project)
	_add_button(buttons, "Build", build_scripts)
	_add_button(buttons, "Format", format_scripts)

	_diags = ItemList.new()
	_diags.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_diags.custom_minimum_size = Vector2(0, 140)
	_diags.item_activated.connect(_open_diag)
	add_child(_diags)

	_log = RichTextLabel.new()
	_log.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_log.custom_minimum_size = Vector2(0, 120)
	_log.fit_content = false
	add_child(_log)

	refresh_compiler()
	check_project()


func refresh_compiler() -> void:
	var rg := find_rg()
	if rg.is_empty():
		_compiler.text = "Compiler: not found. Set ROSEGOLD_RG to the rg binary."
	else:
		_compiler.text = "Compiler: %s" % rg


func check_project() -> void:
	_diag_rows.clear()
	_diags.clear()
	var rg := find_rg()
	if rg.is_empty():
		_write_log("RoseGold compiler not found; set ROSEGOLD_RG to rg")
		refresh_compiler()
		return
	var files := list_scripts()
	if files.is_empty():
		_write_log("No .rg scripts in this project.")
		return
	var errors := 0
	for path in files:
		var output: Array = []
		var code := OS.execute(rg, ["check", "--json", path], output, true, false)
		var text := _join_output(output)
		var parsed: Variant = JSON.parse_string(text)
		if typeof(parsed) == TYPE_ARRAY:
			for item in parsed:
				if typeof(item) != TYPE_DICTIONARY:
					continue
				_add_diag(item)
				if str(item.get("severity", "error")).to_lower() == "error":
					errors += 1
		elif code != 0:
			errors += 1
			_write_log(text)
	_write_log("Checked %d script(s), %d error(s)." % [files.size(), errors])
	refresh_compiler()


func build_scripts() -> void:
	var rg := find_rg()
	if rg.is_empty():
		_write_log("RoseGold compiler not found; set ROSEGOLD_RG to rg")
		return
	var files := list_scripts()
	var failed := 0
	for path in files:
		var output: Array = []
		var code := OS.execute(rg, ["llvm", "--godot", path], output, true, false)
		if code != 0:
			failed += 1
			_write_log(_join_output(output))
	_copy_host_into_addon()
	_write_log("Built %d script(s), %d failed." % [files.size(), failed])
	check_project()


func format_scripts() -> void:
	var rg := find_rg()
	if rg.is_empty():
		_write_log("RoseGold compiler not found; set ROSEGOLD_RG to rg")
		return
	var output: Array = []
	var root := ProjectSettings.globalize_path("res://")
	var code := OS.execute(rg, ["fmt", "--write", root], output, true, false)
	_write_log(_join_output(output) if code != 0 else "Formatted RoseGold scripts.")
	var fs := EditorInterface.get_resource_filesystem()
	if fs != null:
		fs.scan()


func find_rg() -> String:
	var env := OS.get_environment("ROSEGOLD_RG")
	if not env.is_empty() and FileAccess.file_exists(env):
		return env
	var root := ProjectSettings.globalize_path("res://")
	var cursor := root
	for _i in 8:
		for rel in ["target/debug/rg", "target/release/rg", "target/debug/rg.exe", "target/release/rg.exe", "rg", "rg.exe"]:
			var cand := cursor.path_join(rel)
			if FileAccess.file_exists(cand):
				return cand
		var parent := cursor.get_base_dir()
		if parent == cursor or parent.is_empty():
			break
		cursor = parent
	var path_rg := "rg.exe" if OS.get_name() == "Windows" else "rg"
	var probe: Array = []
	if OS.execute(path_rg, ["version"], probe, true, false) == 0:
		return path_rg
	return ""


func list_scripts() -> PackedStringArray:
	var out: PackedStringArray = []
	_walk(ProjectSettings.globalize_path("res://"), out)
	return out


func _walk(dir_path: String, out: PackedStringArray) -> void:
	var dir := DirAccess.open(dir_path)
	if dir == null:
		return
	dir.list_dir_begin()
	var name := dir.get_next()
	while name != "":
		if name.begins_with("."):
			name = dir.get_next()
			continue
		var full := dir_path.path_join(name)
		if dir.current_is_dir():
			if name != "addons" and name != "bin":
				_walk(full, out)
		elif name.ends_with(".rg"):
			out.append(full)
		name = dir.get_next()
	dir.list_dir_end()


func _add_button(parent: Control, text: String, cb: Callable) -> void:
	var button := Button.new()
	button.text = text
	button.pressed.connect(cb)
	parent.add_child(button)


func _add_diag(item: Dictionary) -> void:
	_diag_rows.append(item)
	var sev := str(item.get("severity", "error"))
	var file := str(item.get("file", ""))
	var line := str(item.get("line", "1"))
	var message := str(item.get("message", ""))
	_diags.add_item("%s  %s:%s  %s" % [sev, file.get_file(), line, message])


func _open_diag(index: int) -> void:
	if index < 0 or index >= _diag_rows.size():
		return
	var item: Dictionary = _diag_rows[index]
	var file := str(item.get("file", ""))
	var line := int(item.get("line", 1))
	if file.is_empty():
		return
	var res_path := file
	if not file.begins_with("res://"):
		res_path = ProjectSettings.localize_path(file)
	EditorInterface.edit_resource(load(res_path))
	var script_editor := EditorInterface.get_script_editor()
	if script_editor != null:
		script_editor.goto_line(maxi(line - 1, 0))


func _copy_host_into_addon() -> void:
	var lib_name := "rosegold_godot.so"
	if OS.get_name() == "Windows":
		lib_name = "rosegold_godot.dll"
	elif OS.get_name() == "macOS":
		lib_name = "rosegold_godot.dylib"
	var src := ProjectSettings.globalize_path("res://bin").path_join(lib_name)
	var dest_dir := ProjectSettings.globalize_path("res://addons/rosegold/bin")
	DirAccess.make_dir_recursive_absolute(dest_dir)
	if FileAccess.file_exists(src):
		DirAccess.copy_absolute(src, dest_dir.path_join(lib_name))


func _join_output(output: Array) -> String:
	var parts: PackedStringArray = []
	for item in output:
		parts.append(str(item))
	return "\n".join(parts).strip_edges()


func _write_log(text: String) -> void:
	if _log == null:
		return
	_log.clear()
	_log.append_text(text)
