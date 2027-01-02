/**
 * Tree-sitter grammar for RoseGold (`.rg`).
 *
 * Mirrors the hand-written parser in `crates/rosegold-syntax`: declarations,
 * Godot forms, macros, f-strings, and the expression grammar.
 */

const PREC = {
  RANGE: 1,
  OR: 2,
  AND: 3,
  EQUALITY: 4,
  COMPARE: 5,
  BIT_OR: 6,
  BIT_XOR: 7,
  BIT_AND: 8,
  SHIFT: 9,
  ADD: 10,
  MUL: 11,
  CAST: 12,
  UNARY: 13,
  CALL: 14,
};

module.exports = grammar({
  name: "rosegold",

  extras: ($) => [/\s/, $.line_comment, $.doc_comment, $.hash_comment, $.block_comment],

  word: ($) => $.identifier,

  conflicts: ($) => [
    [$.function_type],
    [$.type, $.primary_expression],
    [$.type, $.generic_type],
    [$.type, $.parameter],
    [$.function_type, $.parameters],
    [$.node_path, $.macro_hole],
    [$.call_suffix],
    [
      $.function_declaration,
      $.struct_declaration,
      $.data_declaration,
      $.class_declaration,
      $.enum_declaration,
    ],
    [$.struct_field, $.method_declaration],
    [$.class_field, $.method_declaration, $.class_declaration],
    [$.class_declaration, $.method_declaration],
    [$.index_suffix, $.generic_call_suffix, $.generic_struct_suffix, $.type_arguments],
  ],

  rules: {
    source_file: ($) => repeat($._item),

    _item: ($) =>
      choice(
        $.import_declaration,
        $.from_import_declaration,
        $.function_declaration,
        $.struct_declaration,
        $.data_declaration,
        $.class_declaration,
        $.trait_declaration,
        $.enum_declaration,
        $.impl_declaration,
        $.mod_declaration,
        $.file_mod_declaration,
        $.const_declaration,
        $.signal_declaration,
        $.macro_declaration,
        $.extern_declaration,
        $.class_name_declaration,
        $.singleton_declaration,
      ),

    // --- comments -------------------------------------------------------

    doc_comment: ($) => token(prec(2, seq("///", /.*/))),
    line_comment: ($) => token(prec(1, seq("//", /.*/))),
    hash_comment: ($) => token(seq("#", /.*/)),
    block_comment: ($) =>
      token(seq("/#", repeat(choice(/[^#]/, seq("#", /[^\/]/))), "#/")),

    identifier: ($) => /[A-Za-z_][A-Za-z0-9_]*/,

    // --- literals -------------------------------------------------------

    integer: ($) => /\d+/,
    float: ($) => /\d+\.\d+/,
    true: ($) => "true",
    false: ($) => "false",
    null: ($) => "null",

    // One token so `//` and `#` inside quotes are not treated as comments.
    string: ($) =>
      token(seq('"', repeat(choice(/[^"\\]/, /\\(x[0-9A-Fa-f]{2}|[^x]|x)/)), '"')),
    escape_sequence: ($) => token(seq("\\", choice(/x[0-9A-Fa-f]{2}/, /./))),

    f_string: ($) =>
      seq(
        alias(token(seq("f", '"')), "f_string_start"),
        repeat(
          choice(
            $.escape_sequence,
            $.f_string_content,
            $.interpolation,
            alias("{{", $.escape_sequence),
            alias("}}", $.escape_sequence),
          ),
        ),
        token.immediate('"'),
      ),
    f_string_content: ($) => token.immediate(prec(1, /[^{}"\\]+/)),
    interpolation: ($) => seq("{", $._expression, "}"),

    // --- types ----------------------------------------------------------

    type: ($) =>
      prec(1, choice($.function_type, $.generic_type, $.identifier)),

    function_type: ($) =>
      seq(
        "fn",
        "(",
        optional(commaSep1($.type)),
        ")",
        optional(seq(":", $.type)),
      ),

    generic_type: ($) =>
      prec(
        1,
        seq(
          $.identifier,
          choice(
            seq("[", commaSep1($.type), "]"),
            seq("<", commaSep1($.type), ">"),
          ),
        ),
      ),

    type_parameters: ($) =>
      choice(
        seq("[", commaSep1($.type_parameter), "]"),
        seq("<", commaSep1($.type_parameter), ">"),
      ),

    type_parameter: ($) =>
      seq($.identifier, optional(seq(":", $.type, repeat(seq("+", $.type))))),

    // Expression-position type arguments use brackets (`identity[Int](9)`).
    // Angle brackets stay in type position (`Array<T>`) so `<` remains comparison.
    type_arguments: ($) => prec(1, seq("[", commaSep1($.type), "]")),

    // --- declarations ---------------------------------------------------

    visibility: ($) => choice("pub", "private", "protected"),

    attribute: ($) =>
      seq(
        "@",
        $.identifier,
        optional(seq("(", commaSep($.identifier), ")")),
      ),

    import_declaration: ($) =>
      seq(
        "import",
        $.module_path,
        optional(seq("as", $.identifier)),
        repeat(seq(",", $.module_path, optional(seq("as", $.identifier)))),
        ";",
      ),

    from_import_declaration: ($) =>
      seq(
        "from",
        $.module_path,
        "import",
        $.identifier,
        optional(seq("as", $.identifier)),
        ";",
      ),

    module_path: ($) =>
      seq($.identifier, repeat(seq(choice(".", "::"), $.identifier))),

    function_declaration: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility)),
        optional("async"),
        "fn",
        field("name", $.identifier),
        optional($.type_parameters),
        $.parameters,
        optional("throws"),
        optional(seq(":", $.type)),
        $.block,
      ),

    parameters: ($) =>
      seq(
        "(",
        optional(
          choice(
            "...",
            seq(commaSep1($.parameter), optional(seq(",", "..."))),
          ),
        ),
        ")",
      ),

    parameter: ($) =>
      seq(
        field("name", $.identifier),
        optional(seq(":", $.type)),
        optional(seq("=", $._expression)),
      ),

    struct_declaration: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility)),
        "struct",
        field("name", $.identifier),
        optional($.type_parameters),
        optional(seq("impl", commaSep1($.type))),
        $.struct_body,
      ),

    data_declaration: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility)),
        "data",
        field("name", $.identifier),
        optional($.type_parameters),
        optional(seq("impl", commaSep1($.type))),
        $.struct_body,
      ),

    struct_body: ($) =>
      seq("{", repeat(choice($.struct_field, $.method_declaration, $.signal_declaration)), "}"),

    struct_field: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility)),
        optional("var"),
        field("name", $.identifier),
        optional(seq(":", $.type)),
        optional(seq("=", $._expression)),
        ";",
      ),

    class_declaration: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility, "abstract", "final")),
        choice("class", alias("class_name", $.identifier)),
        field("name", $.identifier),
        optional($.type_parameters),
        optional(seq("extends", $.type)),
        optional(seq("impl", commaSep1($.type))),
        $.class_body,
      ),

    class_body: ($) =>
      seq(
        "{",
        repeat(
          choice(
            $.class_field,
            $.method_declaration,
            $.signal_declaration,
            $.const_declaration,
            $.nested_impl,
            $.class_declaration,
          ),
        ),
        "}",
      ),

    class_field: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility, $.export_clause)),
        "var",
        field("name", $.identifier),
        optional(seq(":", $.type)),
        optional(seq("=", $._expression)),
        repeat($.field_accessor),
        ";",
      ),

    export_clause: ($) =>
      seq(
        "export",
        optional(
          seq(
            choice($.identifier, "enum"),
            optional(seq("(", commaSep($._expression), ")")),
          ),
        ),
      ),

    field_accessor: ($) =>
      choice(
        seq(alias("set", $.identifier), "(", $.identifier, ")", $.block),
        seq(alias("get", $.identifier), $.block),
      ),

    method_declaration: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility, "abstract", "final", "static")),
        optional("async"),
        "fn",
        field("name", $.identifier),
        optional($.type_parameters),
        $.parameters,
        optional("throws"),
        optional(seq(":", $.type)),
        choice($.block, ";"),
      ),

    nested_impl: ($) =>
      seq(
        "impl",
        optional($.type_parameters),
        $.type,
        "{",
        repeat($.method_declaration),
        "}",
      ),

    trait_declaration: ($) =>
      seq(
        optional($.visibility),
        "trait",
        field("name", $.identifier),
        optional($.type_parameters),
        "{",
        repeat(choice($.trait_method, $.signal_declaration)),
        "}",
      ),

    trait_method: ($) =>
      seq(
        optional("pub"),
        "fn",
        field("name", $.identifier),
        $.parameters,
        optional("throws"),
        optional(seq(":", $.type)),
        ";",
      ),

    enum_declaration: ($) =>
      seq(
        repeat(choice($.attribute, $.visibility)),
        "enum",
        field("name", $.identifier),
        optional($.type_parameters),
        "{",
        commaSep($.enum_variant),
        optional(","),
        "}",
      ),

    enum_variant: ($) =>
      seq(
        optional("pub"),
        field("name", $.identifier),
        optional(
          seq(
            "(",
            commaSep1(
              choice(
                $.type,
                seq(field("name", $.identifier), ":", $.type),
              ),
            ),
            ")",
          ),
        ),
      ),

    impl_declaration: ($) =>
      seq(
        optional($.visibility),
        "impl",
        optional($.type_parameters),
        $.type,
        optional(seq("for", $.type)),
        "{",
        repeat($.method_declaration),
        "}",
      ),

    mod_declaration: ($) =>
      seq(
        optional($.visibility),
        "mod",
        field("name", $.identifier),
        "{",
        repeat($._item),
        "}",
      ),

    file_mod_declaration: ($) => seq("mod", $.module_path, ";"),

    const_declaration: ($) =>
      seq(
        optional($.visibility),
        "const",
        field("name", $.identifier),
        optional(seq(":", $.type)),
        "=",
        $._expression,
        ";",
      ),

    signal_declaration: ($) =>
      seq(
        optional($.visibility),
        "signal",
        field("name", $.identifier),
        $.parameters,
        ";",
      ),

    macro_declaration: ($) =>
      seq(
        optional($.visibility),
        alias("macro", $.identifier),
        field("name", $.identifier),
        choice(
          seq("{", repeat1($.macro_rule), "}"),
          $.macro_rule,
        ),
      ),

    macro_rule: ($) =>
      seq("(", optional($.macro_pattern), ")", "=", $._expression, ";"),

    macro_pattern: ($) =>
      choice(
        seq(commaSep1($.macro_binder), optional(seq(",", $.macro_repeat))),
        $.macro_repeat,
      ),

    macro_binder: ($) =>
      seq("$", $.identifier, ":", choice(alias("expr", $.identifier), alias("literal", $.identifier))),

    macro_repeat: ($) =>
      seq(
        "$",
        "(",
        "$",
        $.identifier,
        ":",
        choice(alias("expr", $.identifier), alias("literal", $.identifier)),
        ")",
        optional(","),
        "*",
      ),

    extern_declaration: ($) =>
      seq(
        optional($.visibility),
        alias("extern", $.identifier),
        choice(
          alias("rust", $.identifier),
          alias("c", $.identifier),
          alias("cpp", $.identifier),
          alias("lua", $.identifier),
        ),
        $.string,
        $.string,
        "fn",
        field("name", $.identifier),
        optional($.type_parameters),
        $.parameters,
        optional("throws"),
        optional(seq(":", $.type)),
        ";",
      ),

    class_name_declaration: ($) =>
      seq(alias("class_name", $.identifier), $.identifier, ";"),

    singleton_declaration: ($) =>
      seq(alias("singleton", $.identifier), $.identifier, ";"),

    // --- statements -----------------------------------------------------

    block: ($) => seq("{", repeat($._statement), "}"),

    _statement: ($) =>
      choice(
        $.var_declaration,
        $.const_declaration,
        $.assignment_statement,
        $.return_statement,
        $.if_statement,
        $.while_statement,
        $.for_statement,
        $.match_statement,
        $.do_statement,
        $.throw_statement,
        $.pass_statement,
        $.break_statement,
        $.continue_statement,
        $.expression_statement,
      ),

    var_declaration: ($) =>
      seq(
        "var",
        field("name", $.identifier),
        optional(seq(":", $.type)),
        "=",
        $._expression,
        ";",
      ),

    assignment_statement: ($) =>
      seq(
        $.postfix_expression,
        choice(
          "=",
          "+=",
          "-=",
          "*=",
          "/=",
          "%=",
          "&=",
          "|=",
          "^=",
          "<<=",
          ">>=",
        ),
        $._expression,
        ";",
      ),

    return_statement: ($) => seq("return", optional($._expression), ";"),
    throw_statement: ($) => seq("throw", $._expression, ";"),
    pass_statement: ($) => seq("pass", ";"),
    break_statement: ($) => seq("break", ";"),
    continue_statement: ($) => seq("continue", ";"),
    expression_statement: ($) => seq($._expression, ";"),

    if_statement: ($) =>
      prec.dynamic(
        1,
        seq(
          "if",
          $._expression,
          $.block,
          repeat(seq("elif", $._expression, $.block)),
          optional(seq("else", $.block)),
        ),
      ),

    while_statement: ($) =>
      prec.dynamic(1, seq("while", $._expression, $.block)),

    for_statement: ($) =>
      prec.dynamic(
        1,
        seq("for", field("name", $.identifier), "in", $._expression, $.block),
      ),

    match_statement: ($) =>
      prec.dynamic(
        1,
        seq(
          choice("match", "switch"),
          $._expression,
          "{",
          repeat($.match_arm),
          "}",
          optional(";"),
        ),
      ),

    match_arm: ($) => seq($.pattern, $.block),

    pattern: ($) =>
      choice(
        $.integer,
        $.float,
        $.string,
        $.true,
        $.false,
        "_",
        seq(
          $.module_path,
          optional(
            seq(
              "(",
              commaSep1(
                choice(
                  $.identifier,
                  seq($.identifier, ":", $.identifier),
                ),
              ),
              ")",
            ),
          ),
        ),
      ),

    do_statement: ($) =>
      seq("do", $.block, optional(seq("catch", $.identifier, $.block))),

    // --- expressions ----------------------------------------------------

    _expression: ($) =>
      choice(
        $.assignment_expression,
        $.range_expression,
        $.binary_expression,
        $.unary_expression,
        $.cast_expression,
        $.is_expression,
        $.postfix_expression,
        $.if_expression,
        $.await_expression,
        $.try_expression,
        $.new_expression,
      ),

    assignment_expression: ($) =>
      prec.right(
        0,
        seq(
          $.postfix_expression,
          "=",
          $._expression,
        ),
      ),

    range_expression: ($) =>
      prec.left(PREC.RANGE, seq($._expression, choice("..", "..="), $._expression)),

    binary_expression: ($) => {
      const table = [
        [PREC.OR, "||"],
        [PREC.AND, "&&"],
        [PREC.EQUALITY, choice("==", "!=")],
        [PREC.COMPARE, choice("<", ">", "<=", ">=")],
        [PREC.BIT_OR, "|"],
        [PREC.BIT_XOR, "^"],
        [PREC.BIT_AND, "&"],
        [PREC.SHIFT, choice("<<", ">>")],
        [PREC.ADD, choice("+", "-")],
        [PREC.MUL, choice("*", "/", "%")],
      ];
      return choice(
        ...table.map(([precedence, operator]) =>
          prec.left(precedence, seq($._expression, operator, $._expression)),
        ),
      );
    },

    is_expression: ($) =>
      prec.left(PREC.COMPARE, seq($._expression, "is", $.type)),

    cast_expression: ($) =>
      prec.left(PREC.CAST, seq($._expression, "as", $.type)),

    unary_expression: ($) =>
      prec(PREC.UNARY, seq(choice("-", "!", "~"), $._expression)),

    await_expression: ($) => prec(PREC.UNARY, seq("await", $._expression)),
    try_expression: ($) => prec(PREC.UNARY, seq("try", $._expression)),
    new_expression: ($) => prec(PREC.UNARY, seq($.identifier, $.type)),

    postfix_expression: ($) =>
      prec.left(
        PREC.CALL,
        seq($.primary_expression, repeat($._postfix_op)),
      ),

    _postfix_op: ($) =>
      choice(
        $.call_suffix,
        $.generic_call_suffix,
        $.member_suffix,
        $.index_suffix,
        $.struct_literal_suffix,
        $.generic_struct_suffix,
        $.macro_suffix,
      ),

    call_suffix: ($) =>
      seq(
        $.arguments,
        optional($.lambda),
        optional(prec.dynamic(-1, $.builder_block)),
      ),
    trailing_closure: ($) => $.lambda,
    builder_block: ($) =>
      seq("{", repeat(seq($._expression, ";")), "}"),
    generic_call_suffix: ($) => seq($.type_arguments, $.arguments),
    generic_struct_suffix: ($) => seq($.type_arguments, $.struct_literal_suffix),
    arguments: ($) => seq("(", commaSep($._expression), ")"),
    member_suffix: ($) => seq(".", choice($.identifier, "break")),
    index_suffix: ($) => prec(2, seq("[", $._expression, "]")),
    struct_literal_suffix: ($) =>
      seq(
        "{",
        optional(commaSep1(seq(field("name", $.identifier), ":", $._expression))),
        optional(","),
        "}",
      ),
    macro_suffix: ($) =>
      seq(
        "!",
        choice(
          seq("(", commaSep($._expression), ")"),
          seq("[", commaSep($._expression), "]"),
          seq("{", commaSep($._expression), "}"),
        ),
      ),

    if_expression: ($) =>
      prec.right(
        seq(
          "if",
          $._expression,
          "{",
          $._expression,
          "}",
          choice(
            seq("elif", $._expression, "{", $._expression, "}", optional($.if_expression_tail)),
            seq("else", "{", $._expression, "}"),
          ),
        ),
      ),

    if_expression_tail: ($) =>
      choice(
        seq("elif", $._expression, "{", $._expression, "}", optional($.if_expression_tail)),
        seq("else", "{", $._expression, "}"),
      ),

    lambda: ($) =>
      seq(
        optional("async"),
        "fn",
        optional($.type_parameters),
        $.parameters,
        optional("throws"),
        optional(seq(":", $.type)),
        $.block,
      ),

    primary_expression: ($) =>
      prec(2, choice(
        $.identifier,
        "self",
        "super",
        $.integer,
        $.float,
        $.string,
        $.f_string,
        $.true,
        $.false,
        $.null,
        $.array,
        $.map,
        $.parenthesized_expression,
        $.node_path,
        $.unique_node,
        $.macro_hole,
        $.lambda,
      )),

    parenthesized_expression: ($) => seq("(", $._expression, ")"),

    array: ($) => seq("[", commaSep($._expression), optional(","), "]"),

    map: ($) =>
      seq(
        "{",
        commaSep(seq($._expression, ":", $._expression)),
        optional(","),
        "}",
      ),

    node_path: ($) =>
      prec(
        1,
        seq(
          "$",
          choice(
            $.string,
            seq($.identifier, repeat(seq("/", $.identifier))),
          ),
        ),
      ),

    unique_node: ($) => seq("%", choice($.identifier, $.string)),

    macro_hole: ($) =>
      choice(
        seq("$", $.identifier, optional(seq(":", alias("text", $.identifier)))),
        seq("$", "(", "$", $.identifier, ")", optional(","), "*"),
      ),

  },
});

function commaSep(rule) {
  return optional(commaSep1(rule));
}

function commaSep1(rule) {
  return seq(rule, repeat(seq(",", rule)));
}
