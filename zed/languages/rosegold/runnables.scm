; main
((function_declaration
    name: (identifier) @run @rg_main
    (parameters) @_params)
  (#eq? @rg_main "main")
  (#eq? @_params "()")
  (#set! tag rg-main))

; Zero-argument free functions, including nested modules.
((function_declaration
    name: (identifier) @run @rg_fn
    (parameters) @_params)
  (#not-eq? @rg_fn "main")
  (#eq? @_params "()")
  (#set! tag rg-fn))

; @test functions. `rg test` runs every @test in the file.
((function_declaration
    (attribute
      (identifier) @_attr)
    name: (identifier) @run)
  (#eq? @_attr "test")
  (#set! tag rg-test))
