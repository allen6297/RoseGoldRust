@tool
extends VBoxContainer

var _status: Label
var _error: Label
var _stack: ItemList
var _members: ItemList


func _ready() -> void:
	_status = Label.new()
	_status.text = "RoseGold debugger idle"
	add_child(_status)

	_error = Label.new()
	_error.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(_error)

	var stack_label := Label.new()
	stack_label.text = "Call stack"
	add_child(stack_label)
	_stack = ItemList.new()
	_stack.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_stack.custom_minimum_size = Vector2(0, 120)
	add_child(_stack)

	var members_label := Label.new()
	members_label.text = "Members"
	add_child(members_label)
	_members = ItemList.new()
	_members.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_members.custom_minimum_size = Vector2(0, 120)
	add_child(_members)


func apply_state(message: String, data: Array) -> void:
	if _status == null:
		return
	if message == "rosegold:status" and data.size() > 0:
		_status.text = "RoseGold debugger %s" % str(data[0])
		return
	if message == "rosegold:error" or message == "rosegold:break" or message == "rosegold:stack":
		_status.text = "RoseGold debugger paused" if message != "rosegold:stack" else _status.text
		if data.size() > 0:
			_error.text = str(data[0])
		_fill_stack(data[1] if data.size() > 1 else [])
		_fill_members(data[2] if data.size() > 2 else [])
		return
	if data.size() > 0:
		_status.text = str(data[0])


func _fill_stack(rows: Variant) -> void:
	_stack.clear()
	if typeof(rows) != TYPE_ARRAY:
		return
	for row in rows:
		if typeof(row) == TYPE_DICTIONARY:
			_stack.add_item("%s:%s  %s" % [str(row.get("file", "")), str(row.get("line", "")), str(row.get("func", ""))])
		else:
			_stack.add_item(str(row))


func _fill_members(rows: Variant) -> void:
	_members.clear()
	if typeof(rows) != TYPE_ARRAY:
		return
	for row in rows:
		if typeof(row) == TYPE_DICTIONARY:
			_members.add_item("%s = %s" % [str(row.get("name", "")), str(row.get("value", ""))])
		else:
			_members.add_item(str(row))
