/// Lexer keywords, plus parser words that act as keywords (`extern`, `macro`,
/// `class_name`, `singleton`) and the language identifier `self`.
pub const KEYWORDS: &[&str] = &[
    "fn",
    "var",
    "const",
    "export",
    "static",
    "struct",
    "data",
    "class",
    "trait",
    "extends",
    "enum",
    "mod",
    "impl",
    "pub",
    "private",
    "protected",
    "abstract",
    "extern",
    "macro",
    "final",
    "match",
    "switch",
    "for",
    "in",
    "super",
    "signal",
    "import",
    "from",
    "as",
    "is",
    "return",
    "pass",
    "break",
    "continue",
    "if",
    "elif",
    "else",
    "while",
    "self",
    "true",
    "false",
    "null",
    "try",
    "do",
    "throws",
    "throw",
    "catch",
    "async",
    "await",
    "class_name",
    "singleton",
];

pub const ATTRIBUTES: &[(&str, &str)] = &[
    ("test", "@test — marks a test function"),
    (
        "deprecated",
        "@deprecated — warns when the function is called",
    ),
    ("constexpr", "@constexpr — calls can fold at compile time"),
    (
        "ufcs",
        "@ufcs — callable as a method on the first parameter",
    ),
    (
        "optional",
        "@optional — a struct or class literal may omit this field",
    ),
    (
        "onready",
        "@onready — initialize this class field when the node is ready",
    ),
    (
        "derive",
        "@derive(Debug, Clone, Eq) — paste methods from the type's fields",
    ),
];

pub const EXPORT_HINTS: &[(&str, &str)] = &[
    ("var", "export var"),
    ("range", "export range(min, max)"),
    ("enum", "export enum(\"a\", \"b\")"),
    ("flags", "export flags(\"a\", \"b\")"),
    ("file", "export file(\"*.png\")"),
    ("dir", "export dir"),
    ("multiline", "export multiline"),
];

pub const TYPES: &[&str] = &[
    "Int", "Float", "String", "Str", "Bool", "Void", "Ptr", "Array", "Map", "Range", "Future",
    "UUID", "Vec2", "Vec3", "Window", "Color",
];

pub fn is_keyword(name: &str) -> bool {
    KEYWORDS.contains(&name)
}

pub fn keyword_doc(name: &str) -> Option<&'static str> {
    Some(match name {
        "fn" => "Declare a function.",
        "var" => "Declare a variable or field.",
        "const" => "Declare a constant.",
        "export" => "Export a class field to the Godot inspector.",
        "static" => "Declare a static method.",
        "struct" => "Declare a struct.",
        "data" => "Declare an immutable data type.",
        "class" => "Declare a class.",
        "trait" => "Declare a trait.",
        "extends" => "Name a class parent.",
        "enum" => "Declare an enum.",
        "mod" => "Declare a nested module.",
        "impl" => "Implement a trait.",
        "pub" => "Public visibility.",
        "private" => "Private visibility.",
        "protected" => "Protected visibility.",
        "abstract" => "Declare an abstract class or method.",
        "extern" => "Declare an FFI function: extern rust|c|cpp|lua \"lib\" \"symbol\" fn ...",
        "macro" => "Declare a pattern macro.",
        "final" => "Declare a final class or method.",
        "match" => "Match a value against patterns.",
        "switch" => "Switch on a value.",
        "for" => "Loop over an array or range.",
        "in" => "Name the sequence in a for loop.",
        "super" => "Refer to the parent class.",
        "signal" => "Declare a signal.",
        "import" => "Import a module.",
        "from" => "Import names from a module.",
        "as" => "Alias an import.",
        "is" => "Test a value's type.",
        "return" => "Return from a function.",
        "pass" => "Empty statement.",
        "break" => "Exit a loop.",
        "continue" => "Skip to the next loop iteration.",
        "if" => "Conditional branch.",
        "elif" => "Additional conditional branch.",
        "else" => "Fallback branch.",
        "while" => "Loop while a condition holds.",
        "self" => "The current instance.",
        "true" => "Boolean true.",
        "false" => "Boolean false.",
        "null" => "Empty value.",
        "try" => "Propagate a thrown value.",
        "do" => "Run a block that may throw.",
        "throws" => "Mark a function that may throw.",
        "throw" => "Throw a value.",
        "catch" => "Handle a thrown value.",
        "async" => "Declare an async function.",
        "await" => "Wait for a Future.",
        "class_name" => "Register this script's class name for other Godot scripts.",
        "singleton" => "Declare a Godot singleton name.",
        _ => return None,
    })
}

pub fn attribute_doc(name: &str) -> Option<&'static str> {
    ATTRIBUTES
        .iter()
        .find(|(attr, _)| *attr == name)
        .map(|(_, doc)| *doc)
}
