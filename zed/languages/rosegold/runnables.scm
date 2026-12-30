; Top-level main only. A nested `fn main` is not the file entry point.
(source_file
  (function_declaration
    name: (identifier) @run @rg_main
    (parameters) @_params) @function
  (#eq? @rg_main "main")
  (#eq? @_params "()")
  (#not-match? @function "(^|[[:space:]])@test([[:space:]]|$)")
  (#set! tag rg-main))

; Zero-argument functions, including nested modules.
; The CLI accepts a unique bare name and resolves it to `module.fn`.
; `@test` functions use the test button instead of a second run button.
((function_declaration
    name: (identifier) @run @rg_fn
    (parameters) @_params) @function
  (#not-eq? @rg_fn "main")
  (#eq? @_params "()")
  (#not-match? @function "(^|[[:space:]])@test([[:space:]]|$)")
  (#set! tag rg-fn))

; @test functions. `rosegold test` runs every @test in the file.
((function_declaration
    (attribute
      (identifier) @_attr)
    name: (identifier) @run)
  (#eq? @_attr "test")
  (#set! tag rg-test))
