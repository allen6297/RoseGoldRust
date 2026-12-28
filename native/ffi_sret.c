/* AArch64 by-value struct returns for RoseGold FFI.
 * Integer and mixed aggregates larger than 16 bytes use a hidden result
 * pointer in x8. Homogeneous float aggregates of 3 or 4 doubles return in
 * d0-d3. Other platforms keep the first-argument sret trampolines.
 */

#include <stddef.h>
#include <stdint.h>

#if defined(__aarch64__)

void rg_ffi_call_sret_aarch64(void *fn, uint64_t *buf, int32_t nargs, const int32_t *kinds,
        const uint64_t *ints, const double *floats, int32_t hfa_n) {
    uint64_t xr[6] = {0, 0, 0, 0, 0, 0};
    uint64_t dr[6] = {0, 0, 0, 0, 0, 0};
    int32_t i;
    int32_t n = nargs;
    if (n < 0) {
        n = 0;
    }
    if (n > 6) {
        n = 6;
    }
    for (i = 0; i < n; i++) {
        int32_t kind = kinds != NULL ? kinds[i] : 0;
        if (kind == 1) {
            union {
                double d;
                uint64_t u;
            } conv;
            conv.d = floats != NULL ? floats[i] : 0.0;
            dr[i] = conv.u;
        } else {
            xr[i] = ints != NULL ? ints[i] : 0;
        }
    }
    if (hfa_n >= 3 && hfa_n <= 4 && buf != NULL) {
        __asm__ __volatile__(
                "stp x19, x20, [sp, #-32]!\n"
                "stp x21, x22, [sp, #16]\n"
                "mov x19, %[fn]\n"
                "mov x20, %[buf]\n"
                "mov x21, %[xp]\n"
                "mov x22, %[dp]\n"
                "ldr x0, [x21, #0]\n"
                "ldr x1, [x21, #8]\n"
                "ldr x2, [x21, #16]\n"
                "ldr x3, [x21, #24]\n"
                "ldr x4, [x21, #32]\n"
                "ldr x5, [x21, #40]\n"
                "ldr d0, [x22, #0]\n"
                "ldr d1, [x22, #8]\n"
                "ldr d2, [x22, #16]\n"
                "ldr d3, [x22, #24]\n"
                "ldr d4, [x22, #32]\n"
                "ldr d5, [x22, #40]\n"
                "blr x19\n"
                "str d0, [x20, #0]\n"
                "str d1, [x20, #8]\n"
                "str d2, [x20, #16]\n"
                "str d3, [x20, #24]\n"
                "ldp x21, x22, [sp, #16]\n"
                "ldp x19, x20, [sp], #32\n"
                :
                : [fn] "r"(fn), [buf] "r"(buf), [xp] "r"(xr), [dp] "r"(dr)
                : "x0", "x1", "x2", "x3", "x4", "x5", "x6", "x7", "x8", "x9", "x10", "x11", "x12",
                "x13", "x14", "x15", "x16", "x17", "x19", "x20", "x21", "x22", "x30", "d0", "d1",
                "d2", "d3", "d4", "d5", "d6", "d7", "memory", "cc");
        return;
    }
    __asm__ __volatile__(
            "stp x19, x20, [sp, #-32]!\n"
            "stp x21, x22, [sp, #16]\n"
            "mov x19, %[fn]\n"
            "mov x20, %[buf]\n"
            "mov x21, %[xp]\n"
            "mov x22, %[dp]\n"
            "mov x8, x20\n"
            "ldr x0, [x21, #0]\n"
            "ldr x1, [x21, #8]\n"
            "ldr x2, [x21, #16]\n"
            "ldr x3, [x21, #24]\n"
            "ldr x4, [x21, #32]\n"
            "ldr x5, [x21, #40]\n"
            "ldr d0, [x22, #0]\n"
            "ldr d1, [x22, #8]\n"
            "ldr d2, [x22, #16]\n"
            "ldr d3, [x22, #24]\n"
            "ldr d4, [x22, #32]\n"
            "ldr d5, [x22, #40]\n"
            "blr x19\n"
            "ldp x21, x22, [sp, #16]\n"
            "ldp x19, x20, [sp], #32\n"
            :
            : [fn] "r"(fn), [buf] "r"(buf), [xp] "r"(xr), [dp] "r"(dr)
            : "x0", "x1", "x2", "x3", "x4", "x5", "x6", "x7", "x8", "x9", "x10", "x11", "x12", "x13",
            "x14", "x15", "x16", "x17", "x19", "x20", "x21", "x22", "x30", "d0", "d1", "d2", "d3",
            "d4", "d5", "d6", "d7", "memory", "cc");
}

#else

void rg_ffi_call_sret_aarch64(void *fn, uint64_t *buf, int32_t nargs, const int32_t *kinds,
        const uint64_t *ints, const double *floats, int32_t hfa_n) {
    (void)fn;
    (void)buf;
    (void)nargs;
    (void)kinds;
    (void)ints;
    (void)floats;
    (void)hfa_n;
}

#endif
