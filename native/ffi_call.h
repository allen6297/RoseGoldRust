/* Generated FFI call trampolines. Do not edit. */
#ifndef RG_FFI_CALL_H
#define RG_FFI_CALL_H
#include <stdint.h>
typedef struct RgFfiArg { int64_t i; double f; const char *s; int kind; } RgFfiArg;
int64_t rg_ffi_dispatch_call(void *fn, int id, int ret, RgFfiArg *args, double *fout, const char **sout);
void rg_ffi_dispatch_sret(void *fn, int id, uint64_t *buf, RgFfiArg *args);
void rg_ffi_dispatch_pair(void *fn, int id, int cls, uint64_t *out, RgFfiArg *args);
int rg_ffi_arg_sig(const RgFfiArg *args, int argc);
#endif
