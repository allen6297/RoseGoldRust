#ifndef RG_RUNTIME_H
#define RG_RUNTIME_H

#include "rg_value.h"

/* Script path used to resolve `extern` libraries next to the .rg file. */
void rg_ffi_set_script(const char *path);

/* Register a struct or class layout used by FFI packing. */
void rg_ffi_type(const char *name, const char **fields, const char **types, int32_t n);

/* Invoke an `extern rust|c|cpp|lua` function.
 * `params` is a `|`-separated parameter type list.
 * `ret` is the return type, or empty for Void.
 */
void rg_ffi_invoke(RGValue *dest, RGValue *args, int32_t argc, const char *lang, const char *lib,
        const char *symbol, const char *params, const char *ret);

#endif
