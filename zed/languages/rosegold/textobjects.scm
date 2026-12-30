(function_declaration) @function.around
(method_declaration) @function.around
(function_declaration (block) @function.inside)
(method_declaration (block) @function.inside)

(class_declaration) @class.around
(struct_declaration) @class.around
(data_declaration) @class.around
(enum_declaration) @class.around
(trait_declaration) @class.around
(impl_declaration) @class.around

(class_declaration (class_body) @class.inside)
(struct_declaration (struct_body) @class.inside)

[
  (line_comment)
  (doc_comment)
  (hash_comment)
  (block_comment)
]+ @comment.around
