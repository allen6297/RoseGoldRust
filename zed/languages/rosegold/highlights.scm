; Comments
(doc_comment) @comment.doc
(line_comment) @comment
(hash_comment) @comment
(block_comment) @comment

; Literals
(string) @string
(f_string) @string
(escape_sequence) @string.escape
(integer) @number
(float) @number
(true) @boolean
(false) @boolean
(null) @constant.builtin

; Keywords
[
  "fn"
  "import"
  "from"
  "as"
  "is"
  "pub"
  "abstract"
  "final"
  "static"
  "private"
  "protected"
  "mod"
  "class"
  "trait"
  "extends"
  "for"
  "in"
  "super"
  "enum"
  "match"
  "switch"
  "var"
  "const"
  "export"
  "struct"
  "data"
  "impl"
  "signal"
  "return"
  "pass"
  "break"
  "continue"
  "if"
  "elif"
  "else"
  "while"
  "try"
  "do"
  "throws"
  "throw"
  "catch"
  "async"
  "await"
] @keyword

((identifier) @keyword
  (#any-of? @keyword "macro" "extern" "class_name" "singleton" "new"))

(visibility) @keyword

; Attributes
(attribute "@" @attribute)
(attribute (identifier) @attribute)

; Declarations
(function_declaration name: (identifier) @function)
(method_declaration name: (identifier) @function)
(trait_method name: (identifier) @function)
(macro_declaration name: (identifier) @function)
(extern_declaration name: (identifier) @function)

(struct_declaration name: (identifier) @type)
(data_declaration name: (identifier) @type)
(class_declaration name: (identifier) @type)
(trait_declaration name: (identifier) @type)
(enum_declaration name: (identifier) @type)
(mod_declaration name: (identifier) @type)
(file_mod_declaration (module_path (identifier) @type))
(class_name_declaration (identifier) @type)
(singleton_declaration (identifier) @type)

(enum_variant name: (identifier) @variant)
(struct_field name: (identifier) @property)
(class_field name: (identifier) @property)
(const_declaration name: (identifier) @constant)
(signal_declaration name: (identifier) @function)

(parameter name: (identifier) @variable.parameter)
(type_parameter (identifier) @type)

(type (identifier) @type)
((type (identifier) @type.builtin)
  (#any-of? @type.builtin
    "Int" "Float" "String" "Str" "Bool" "Void" "Ptr" "Array" "Map" "Range" "Future"))

; Calls and members
(postfix_expression
  (primary_expression (identifier) @function)
  (call_suffix))
(member_suffix (identifier) @function)

(macro_suffix "!" @punctuation.special)
(macro_hole) @variable.parameter
(node_path) @string.special
(unique_node) @string.special

; `self` and `super` are anonymous tokens in the grammar, not named nodes.
"self" @variable.special
"super" @variable.special

; Operators and punctuation
[
  "+" "-" "*" "/" "%"
  "==" "!=" "<" ">" "<=" ">="
  "&&" "||" "!" "~"
  "&" "|" "^" "<<" ">>"
  "=" "+=" "-=" "*=" "/=" "%="
  "&=" "|=" "^=" "<<=" ">>="
  ".." "..="
] @operator

[
  "(" ")"
  "[" "]"
  "{" "}"
] @punctuation.bracket

[
  ","
  ";"
  ":"
  "."
] @punctuation.delimiter
