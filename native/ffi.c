/* Native `extern` FFI for the LLVM runtime. Included from runtime.c. */

#include "ffi_call.h"
#include "lua/lua.h"
#include "lua/lauxlib.h"
#include "lua/lualib.h"

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#else
#include <dlfcn.h>
#endif

#define RG_FFI_MAX_LIBS 64
#define RG_FFI_MAX_TYPES 128
#define RG_FFI_MAX_LUA 32
#define RG_FFI_CB_POOL 4
#define RG_FFI_CB_SLOTS 6820
#define RG_FFI_MAX_KEEP 256
#define RG_FFI_MAX_DEPTH 64
#define RG_FFI_MAX_SLOTS 1000000

typedef struct RgFfiLib {
    char *path;
    void *handle;
} RgFfiLib;

typedef struct RgFfiType {
    char *name;
    int32_t n;
    char **fields;
    char **types;
} RgFfiType;

typedef struct RgFfiLua {
    char *path;
    lua_State *L;
} RgFfiLua;

typedef struct RgFfiKeep {
    void **ptrs;
    int32_t n;
    int32_t cap;
} RgFfiKeep;

typedef struct RgFfiBuf {
    uint64_t *slots;
    int32_t n;
    int32_t cap;
} RgFfiBuf;

typedef struct RgFfiWrite {
    RGValue value;
    char *ty;
    uint64_t *slots;
    int32_t nslots;
    RgFfiKeep keep;
} RgFfiWrite;

typedef struct RgFfiCb {
    RGValue func;
    int ret;
    char *ret_string;
    int live;
} RgFfiCb;

static char *g_ffi_script;
static RgFfiLib g_ffi_libs[RG_FFI_MAX_LIBS];
static int32_t g_ffi_nlibs;
static RgFfiType g_ffi_types[RG_FFI_MAX_TYPES];
static int32_t g_ffi_ntypes;
static RgFfiLua g_ffi_luas[RG_FFI_MAX_LUA];
static int32_t g_ffi_nluas;
static RgFfiCb g_ffi_cbs[RG_FFI_CB_SLOTS];
static char *g_ffi_cb_error;
static int32_t g_ffi_lua_fn_n;
static lua_State *g_ffi_lua_fn_L[256];
static int g_ffi_lua_fn_ref[256];
static char g_ffi_lua_fn_digits[256][8];
static int g_ffi_lua_fn_ret[256];

void *rg_ffi_cb_ptr(int slot);

static void rg_ffi_fail(const char *msg) {
    rg_die(msg != NULL ? msg : "ffi error");
}

static char *rg_ffi_strdup(const char *s) {
    return rg_strdup(s != NULL ? s : "");
}

static const char *rg_ffi_own_string(const char *s) {
    return rg_ffi_strdup(s != NULL ? s : "");
}

static int rg_ffi_streq(const char *a, const char *b);

static const char *g_ffi_visit[RG_FFI_MAX_DEPTH];
static int g_ffi_visit_n;

static void rg_ffi_visit_push(const char *ty) {
    int i;
    if (ty == NULL || ty[0] == 0) {
        return;
    }
    for (i = 0; i < g_ffi_visit_n; i++) {
        if (rg_ffi_streq(g_ffi_visit[i], ty)) {
            rg_ffi_fail("ffi struct contains itself");
        }
    }
    if (g_ffi_visit_n >= RG_FFI_MAX_DEPTH) {
        rg_ffi_fail("ffi struct nesting is too deep");
    }
    g_ffi_visit[g_ffi_visit_n++] = ty;
}

static void rg_ffi_visit_pop(void) {
    if (g_ffi_visit_n > 0) {
        g_ffi_visit_n--;
    }
}

static uint64_t *rg_ffi_zero_slots(int slots) {
    uint64_t *buf;
    if (slots < 1 || slots > RG_FFI_MAX_SLOTS) {
        rg_ffi_fail("ffi struct layout is invalid");
    }
    buf = (uint64_t *) calloc((size_t) slots, sizeof(uint64_t));
    if (buf == NULL) {
        rg_ffi_fail("out of memory");
    }
    return buf;
}

static int rg_ffi_streq(const char *a, const char *b) {
    if (a == NULL) {
        a = "";
    }
    if (b == NULL) {
        b = "";
    }
    return strcmp(a, b) == 0;
}

static int rg_ffi_starts(const char *s, const char *pre) {
    size_t n;
    if (s == NULL || pre == NULL) {
        return 0;
    }
    n = strlen(pre);
    return strncmp(s, pre, n) == 0;
}

static int rg_ffi_is_scalar(const char *ty) {
    return rg_ffi_streq(ty, "Int") || rg_ffi_streq(ty, "Float") || rg_ffi_streq(ty, "String")
            || rg_ffi_streq(ty, "Ptr") || rg_ffi_streq(ty, "Bool");
}

static int rg_ffi_is_fn(const char *ty) {
    return rg_ffi_starts(ty, "fn(");
}

static const char *rg_ffi_array_elem(const char *ty, char *buf, size_t cap) {
    size_t n;
    if (ty == NULL || !rg_ffi_starts(ty, "Array[") || ty[strlen(ty) - 1] != ']') {
        return NULL;
    }
    n = strlen(ty);
    if (n < 8 || n - 7 >= cap) {
        return NULL;
    }
    memcpy(buf, ty + 6, n - 7);
    buf[n - 7] = 0;
    return buf;
}

static RgFfiType *rg_ffi_find_type(const char *name) {
    int32_t i;
    for (i = 0; i < g_ffi_ntypes; i++) {
        if (rg_ffi_streq(g_ffi_types[i].name, name)) {
            return &g_ffi_types[i];
        }
    }
    return NULL;
}

void rg_ffi_set_script(const char *path) {
    free(g_ffi_script);
    g_ffi_script = rg_ffi_strdup(path != NULL ? path : "");
}

void rg_ffi_type(const char *name, const char **fields, const char **types, int32_t n) {
    RgFfiType *ty;
    int32_t i;
    if (name == NULL || name[0] == 0 || n < 0) {
        return;
    }
    ty = rg_ffi_find_type(name);
    if (ty != NULL) {
        return;
    }
    if (g_ffi_ntypes >= RG_FFI_MAX_TYPES) {
        rg_ffi_fail("too many ffi types");
    }
    ty = &g_ffi_types[g_ffi_ntypes++];
    ty->name = rg_ffi_strdup(name);
    ty->n = n;
    ty->fields = NULL;
    ty->types = NULL;
    if (n > 0) {
        ty->fields = (char **) calloc((size_t) n, sizeof(char *));
        ty->types = (char **) calloc((size_t) n, sizeof(char *));
        if (ty->fields == NULL || ty->types == NULL) {
            rg_ffi_fail("out of memory");
        }
        for (i = 0; i < n; i++) {
            ty->fields[i] = rg_ffi_strdup(fields != NULL ? fields[i] : "");
            ty->types[i] = rg_ffi_strdup(types != NULL ? types[i] : "");
        }
    }
}

static void rg_ffi_keep_add(RgFfiKeep *keep, void *ptr) {
    if (ptr == NULL) {
        return;
    }
    if (keep->n >= keep->cap) {
        int32_t cap = keep->cap < 8 ? 8 : keep->cap * 2;
        void **next = (void **) realloc(keep->ptrs, (size_t) cap * sizeof(void *));
        if (next == NULL) {
            rg_ffi_fail("out of memory");
        }
        keep->ptrs = next;
        keep->cap = cap;
    }
    keep->ptrs[keep->n++] = ptr;
}

static void rg_ffi_keep_free(RgFfiKeep *keep) {
    int32_t i;
    for (i = 0; i < keep->n; i++) {
        free(keep->ptrs[i]);
    }
    free(keep->ptrs);
    keep->ptrs = NULL;
    keep->n = 0;
    keep->cap = 0;
}

static void rg_ffi_buf_push(RgFfiBuf *buf, uint64_t slot) {
    if (buf->n >= buf->cap) {
        int32_t cap = buf->cap < 8 ? 8 : buf->cap * 2;
        uint64_t *next = (uint64_t *) realloc(buf->slots, (size_t) cap * sizeof(uint64_t));
        if (next == NULL) {
            rg_ffi_fail("out of memory");
        }
        buf->slots = next;
        buf->cap = cap;
    }
    buf->slots[buf->n++] = slot;
}

static int rg_ffi_slot_width_ty(const char *ty);

static int rg_ffi_slot_width_ty(const char *ty) {
    char elem[128];
    RgFfiType *st;
    int32_t i;
    int width = 0;
    if (ty == NULL || rg_ffi_is_scalar(ty) || rg_ffi_is_fn(ty)) {
        return 1;
    }
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        return 1;
    }
    st = rg_ffi_find_type(ty);
    if (st == NULL) {
        return 1;
    }
    rg_ffi_visit_push(ty);
    for (i = 0; i < st->n; i++) {
        int child = rg_ffi_slot_width_ty(st->types[i]);
        if (child < 1 || width > RG_FFI_MAX_SLOTS - child) {
            rg_ffi_fail("ffi struct layout is invalid");
        }
        width += child;
    }
    rg_ffi_visit_pop();
    if (width < 1) {
        rg_ffi_fail("ffi struct or class has no fields");
    }
    return width;
}

static void rg_ffi_pack_value(const char *ty, const RGValue *value, RgFfiBuf *buf, RgFfiKeep *keep);

static uint64_t rg_ffi_scalar_bits(const char *ty, const RGValue *value, RgFfiKeep *keep) {
    union {
        double d;
        uint64_t u;
    } bits;
    if (rg_ffi_streq(ty, "Float")) {
        if (value != NULL && value->kind == RG_FLOAT) {
            bits.d = 0;
            memcpy(&bits.d, &value->i, sizeof(double));
            /* RG_FLOAT stores bits in i via rg_set_float */
        }
        if (value != NULL && value->kind == RG_FLOAT) {
            return (uint64_t) value->i;
        }
        if (value != NULL && value->kind == RG_INT) {
            bits.d = (double) value->i;
            return bits.u;
        }
        rg_ffi_fail("ffi field expects Float");
    }
    if (rg_ffi_streq(ty, "String")) {
        char *copy;
        const char *s = "";
        if (value != NULL && value->kind == RG_STRING && value->p != NULL) {
            s = value->p;
        } else if (value == NULL || value->kind != RG_STRING) {
            rg_ffi_fail("ffi field expects String");
        }
        copy = rg_ffi_strdup(s);
        rg_ffi_keep_add(keep, copy);
        return (uint64_t) (uintptr_t) copy;
    }
    if (rg_ffi_streq(ty, "Bool")) {
        if (value == NULL || value->kind != RG_BOOL) {
            rg_ffi_fail("ffi field expects Bool");
        }
        return value->i != 0 ? 1 : 0;
    }
    if (rg_ffi_streq(ty, "Ptr") || rg_ffi_streq(ty, "Int")) {
        if (value != NULL && (value->kind == RG_INT || value->kind == RG_BOOL)) {
            return (uint64_t) value->i;
        }
        rg_ffi_fail(rg_ffi_streq(ty, "Ptr") ? "ffi field expects Ptr" : "ffi field expects Int");
    }
    rg_ffi_fail("ffi field type cannot cross ffi");
    return 0;
}

static void rg_ffi_pack_array(const char *elem, const RGValue *value, RgFfiBuf *buf, RgFfiKeep *keep) {
    RGArray *arr = rg_as_array(value);
    int32_t i;
    if (arr == NULL) {
        rg_ffi_fail("ffi argument expects an Array");
    }
    for (i = 0; i < arr->len; i++) {
        rg_ffi_pack_value(elem, &arr->items[i], buf, keep);
    }
    if (buf->n == 0) {
        rg_ffi_buf_push(buf, 0);
    }
}

static void rg_ffi_pack_value(const char *ty, const RGValue *value, RgFfiBuf *buf, RgFfiKeep *keep) {
    char elem[128];
    RgFfiType *st;
    int32_t i;
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        rg_ffi_pack_array(elem, value, buf, keep);
        return;
    }
    if (rg_ffi_is_scalar(ty)) {
        rg_ffi_buf_push(buf, rg_ffi_scalar_bits(ty, value, keep));
        return;
    }
    st = rg_ffi_find_type(ty);
    if (st == NULL) {
        rg_ffi_fail("ffi argument is not a struct or class");
    }
    if (value == NULL || value->kind != RG_STRUCT) {
        rg_ffi_fail("ffi argument expects struct or class");
    }
    if (!rg_ffi_streq(rg_struct_name(value), ty)) {
        rg_ffi_fail("ffi argument expects struct or class");
    }
    rg_ffi_visit_push(ty);
    for (i = 0; i < st->n; i++) {
        RGValue child;
        memset(&child, 0, sizeof(child));
        char side_elem[128];
        rg_set_void(&child);
        rg_member(&child, value, st->fields[i]);
        if (rg_ffi_array_elem(st->types[i], side_elem, sizeof(side_elem)) != NULL) {
            RgFfiBuf side;
            uint64_t *copy;
            memset(&side, 0, sizeof(side));
            rg_ffi_pack_array(side_elem, &child, &side, keep);
            copy = (uint64_t *) malloc((size_t) side.n * sizeof(uint64_t));
            if (copy == NULL) {
                rg_ffi_fail("out of memory");
            }
            memcpy(copy, side.slots, (size_t) side.n * sizeof(uint64_t));
            rg_ffi_keep_add(keep, copy);
            rg_ffi_buf_push(buf, (uint64_t) (uintptr_t) copy);
            free(side.slots);
        } else {
            rg_ffi_pack_value(st->types[i], &child, buf, keep);
        }
    }
    rg_ffi_visit_pop();
}

static void rg_ffi_load_scalar(RGValue *dest, const char *ty, uint64_t bits) {
    union {
        uint64_t u;
        double d;
    } conv;
    if (rg_ffi_streq(ty, "Float")) {
        conv.u = bits;
        rg_set_float(dest, conv.d);
        return;
    }
    if (rg_ffi_streq(ty, "Bool")) {
        rg_set_bool(dest, bits != 0);
        return;
    }
    if (rg_ffi_streq(ty, "String")) {
        const char *s = (const char *) (uintptr_t) bits;
        rg_set_string_take(dest, (char *) rg_ffi_own_string(s));
        return;
    }
    rg_set_int(dest, (int64_t) bits);
}

static int rg_ffi_unpack_value(const char *ty, const uint64_t *slots, RGValue *dest);

static int rg_ffi_unpack_value(const char *ty, const uint64_t *slots, RGValue *dest) {
    char elem[128];
    RgFfiType *st;
    int32_t i;
    int at = 0;
    if (rg_ffi_is_scalar(ty)) {
        rg_ffi_load_scalar(dest, ty, slots[0]);
        return 1;
    }
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        RGArray *arr = rg_as_array(dest);
        const uint64_t *data = (const uint64_t *) (uintptr_t) slots[0];
        int width = rg_ffi_slot_width_ty(elem);
        if (arr != NULL && data != NULL && width > 0) {
            for (i = 0; i < arr->len; i++) {
                rg_ffi_unpack_value(elem, data + i * width, &arr->items[i]);
            }
        }
        return 1;
    }
    st = rg_ffi_find_type(ty);
    if (st == NULL) {
        rg_ffi_fail("ffi struct layout is missing");
    }
    if (dest->kind != RG_STRUCT) {
        RGValue *vals = (RGValue *) calloc((size_t) (st->n > 0 ? st->n : 1), sizeof(RGValue));
        const char **fields = (const char **) calloc((size_t) (st->n > 0 ? st->n : 1), sizeof(char *));
        if (vals == NULL || fields == NULL) {
            rg_ffi_fail("out of memory");
        }
        for (i = 0; i < st->n; i++) {
            fields[i] = st->fields[i];
            rg_set_void(&vals[i]);
        }
        rg_struct(dest, ty, vals, st->n, fields, 0);
        free(vals);
        free(fields);
    }
    rg_ffi_visit_push(ty);
    for (i = 0; i < st->n; i++) {
        RGValue child;
        memset(&child, 0, sizeof(child));
        rg_set_void(&child);
        rg_member(&child, dest, st->fields[i]);
        at += rg_ffi_unpack_value(st->types[i], slots + at, &child);
        rg_field_set(dest, st->fields[i], &child);
    }
    rg_ffi_visit_pop();
    return at;
}

static int rg_ffi_contains_array(const char *ty) {
    char elem[128];
    RgFfiType *st;
    int32_t i;
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        return 1;
    }
    st = rg_ffi_find_type(ty);
    if (st == NULL) {
        return 0;
    }
    rg_ffi_visit_push(ty);
    for (i = 0; i < st->n; i++) {
        if (rg_ffi_contains_array(st->types[i])) {
            rg_ffi_visit_pop();
            return 1;
        }
    }
    rg_ffi_visit_pop();
    return 0;
}

static void rg_ffi_flatten(const char *ty, char out[][16], int *n, int cap) {
    char elem[128];
    RgFfiType *st;
    int32_t i;
    if (*n >= cap) {
        return;
    }
    if (rg_ffi_is_scalar(ty)) {
        snprintf(out[*n], 16, "%s", ty);
        (*n)++;
        return;
    }
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        return;
    }
    st = rg_ffi_find_type(ty);
    if (st == NULL) {
        return;
    }
    rg_ffi_visit_push(ty);
    for (i = 0; i < st->n; i++) {
        rg_ffi_flatten(st->types[i], out, n, cap);
    }
    rg_ffi_visit_pop();
}

static int rg_ffi_pair_class(const char *ty) {
    char slots[2][16];
    int n = 0;
    rg_ffi_flatten(ty, slots, &n, 2);
    if (n != 2) {
        rg_ffi_fail("ffi 2-slot return layout is invalid");
    }
    if (!rg_ffi_streq(slots[0], "Float") && !rg_ffi_streq(slots[1], "Float")) {
        return 0;
    }
    if (rg_ffi_streq(slots[0], "Float") && rg_ffi_streq(slots[1], "Float")) {
        return 1;
    }
    if (!rg_ffi_streq(slots[0], "Float") && rg_ffi_streq(slots[1], "Float")) {
        return 2;
    }
    return 3;
}

static int rg_ffi_only_float(const char *ty) {
    char slots[8][16];
    int n = 0;
    rg_ffi_flatten(ty, slots, &n, 8);
    return n == 1 && rg_ffi_streq(slots[0], "Float");
}

static int rg_ffi_hfa_doubles(const char *ty) {
    char slots[8][16];
    int n = 0;
    int i;
    rg_ffi_flatten(ty, slots, &n, 8);
    if (n < 3 || n > 4) {
        return 0;
    }
    for (i = 0; i < n; i++) {
        if (!rg_ffi_streq(slots[i], "Float")) {
            return 0;
        }
    }
    return n;
}

static const char *rg_ffi_suffix(void) {
#if defined(_WIN32)
    return ".dll";
#elif defined(__APPLE__)
    return ".dylib";
#else
    return ".so";
#endif
}

static int rg_ffi_file_exists(const char *path) {
    FILE *fp;
    if (path == NULL) {
        return 0;
    }
    fp = fopen(path, "rb");
    if (fp == NULL) {
        return 0;
    }
    fclose(fp);
    return 1;
}

static void rg_ffi_dirname(const char *path, char *out, size_t cap) {
    size_t n;
    const char *slash;
    if (path == NULL || path[0] == 0) {
        snprintf(out, cap, ".");
        return;
    }
    slash = strrchr(path, '/');
#if defined(_WIN32)
    {
        const char *b = strrchr(path, '\\');
        if (b != NULL && (slash == NULL || b > slash)) {
            slash = b;
        }
    }
#endif
    if (slash == NULL) {
        snprintf(out, cap, ".");
        return;
    }
    n = (size_t) (slash - path);
    if (n == 0) {
        snprintf(out, cap, "/");
        return;
    }
    if (n >= cap) {
        n = cap - 1;
    }
    memcpy(out, path, n);
    out[n] = 0;
}

static int rg_ffi_has_dotdot(const char *rel) {
    const char *p = rel;
    while (p != NULL && *p != 0) {
        if ((p[0] == '.') && (p[1] == '.')
                && (p[2] == 0 || p[2] == '/' || p[2] == '\\')
                && (p == rel || p[-1] == '/' || p[-1] == '\\')) {
            return 1;
        }
        p++;
    }
    return 0;
}

static int rg_ffi_is_abs(const char *rel) {
    if (rel == NULL || rel[0] == 0) {
        return 0;
    }
    if (rel[0] == '/' || rel[0] == '\\') {
        return 1;
    }
#if defined(_WIN32)
    if (((rel[0] >= 'A' && rel[0] <= 'Z') || (rel[0] >= 'a' && rel[0] <= 'z')) && rel[1] == ':') {
        return 1;
    }
#endif
    return 0;
}

static void rg_ffi_resolve_lib(const char *rel, char *out, size_t cap) {
    char dir[1024];
    char stem[512];
    char cand[1280];
    const char *base;
    const char *dot;
    const char *suffix;
    if (rel == NULL || rel[0] == 0) {
        rg_ffi_fail("ffi library path is empty");
    }
    if (rg_ffi_is_abs(rel)) {
        rg_ffi_fail("ffi library must be a relative path next to the script");
    }
    if (rg_ffi_has_dotdot(rel)) {
        rg_ffi_fail("ffi library path cannot contain '..'");
    }
    rg_ffi_dirname(g_ffi_script != NULL ? g_ffi_script : "", dir, sizeof(dir));
    snprintf(cand, sizeof(cand), "%s/%s", dir, rel);
    if (rg_ffi_file_exists(cand)) {
        snprintf(out, cap, "%s", cand);
        return;
    }
    base = strrchr(rel, '/');
#if defined(_WIN32)
    {
        const char *b = strrchr(rel, '\\');
        if (b != NULL && (base == NULL || b > base)) {
            base = b;
        }
    }
#endif
    base = base != NULL ? base + 1 : rel;
    dot = strrchr(base, '.');
    suffix = rg_ffi_suffix();
    if (dot != NULL
            && (rg_ffi_streq(dot, ".dll") || rg_ffi_streq(dot, ".so") || rg_ffi_streq(dot, ".dylib"))) {
        size_t n = (size_t) (dot - base);
        if (n >= sizeof(stem)) {
            n = sizeof(stem) - 1;
        }
        memcpy(stem, base, n);
        stem[n] = 0;
        snprintf(cand, sizeof(cand), "%s/%s%s", dir, stem, suffix);
        if (rg_ffi_file_exists(cand)) {
            snprintf(out, cap, "%s", cand);
            return;
        }
#if !defined(_WIN32)
        snprintf(cand, sizeof(cand), "%s/lib%s%s", dir, stem, suffix);
        if (rg_ffi_file_exists(cand)) {
            snprintf(out, cap, "%s", cand);
            return;
        }
#endif
    }
    snprintf(cand, sizeof(cand), "cannot load ffi library %s/%s", dir, rel);
    rg_ffi_fail(cand);
}

static void *rg_ffi_open(const char *path) {
    int32_t i;
    for (i = 0; i < g_ffi_nlibs; i++) {
        if (rg_ffi_streq(g_ffi_libs[i].path, path)) {
            return g_ffi_libs[i].handle;
        }
    }
    if (g_ffi_nlibs >= RG_FFI_MAX_LIBS) {
        rg_ffi_fail("too many ffi libraries");
    }
#if defined(_WIN32)
    {
        HMODULE handle = LoadLibraryA(path);
        if (handle == NULL) {
            char msg[1400];
            snprintf(msg, sizeof(msg), "cannot load ffi library %s", path);
            rg_ffi_fail(msg);
        }
        g_ffi_libs[g_ffi_nlibs].path = rg_ffi_strdup(path);
        g_ffi_libs[g_ffi_nlibs].handle = (void *) handle;
    }
#else
    {
        void *handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
        if (handle == NULL) {
            char msg[1400];
            snprintf(msg, sizeof(msg), "cannot load ffi library %s: %s", path, dlerror());
            rg_ffi_fail(msg);
        }
        g_ffi_libs[g_ffi_nlibs].path = rg_ffi_strdup(path);
        g_ffi_libs[g_ffi_nlibs].handle = handle;
    }
#endif
    g_ffi_nlibs++;
    return g_ffi_libs[g_ffi_nlibs - 1].handle;
}

static void *rg_ffi_sym(void *handle, const char *symbol, const char *path) {
    void *fn;
#if defined(_WIN32)
    fn = (void *) GetProcAddress((HMODULE) handle, symbol);
#else
    fn = dlsym(handle, symbol);
#endif
    if (fn == NULL) {
        char msg[512];
        snprintf(msg, sizeof(msg), "ffi symbol '%s' is missing in %s", symbol != NULL ? symbol : "",
                path != NULL ? path : "");
        rg_ffi_fail(msg);
    }
    return fn;
}

static int rg_ffi_cb_sig(const int *kinds, int argc, int ret) {
    static const int base[5] = {0, 5, 25, 105, 425};
    int index = 0;
    int i;
    if (argc < 0 || argc > 4 || ret < 0 || ret > 4) {
        return -1;
    }
    for (i = 0; i < argc; i++) {
        if (kinds[i] < 0 || kinds[i] > 3) {
            return -1;
        }
        index = index * 4 + kinds[i];
    }
    return base[argc] + index * 5 + ret;
}

static int rg_ffi_scalar_code(const char *ty) {
    if (rg_ffi_streq(ty, "Int")) {
        return 0;
    }
    if (rg_ffi_streq(ty, "Float")) {
        return 1;
    }
    if (rg_ffi_streq(ty, "Ptr")) {
        return 2;
    }
    if (rg_ffi_streq(ty, "String")) {
        return 3;
    }
    rg_ffi_fail("ffi callback arguments must be Int, Float, Ptr, or String");
    return 0;
}

static int rg_ffi_return_code(const char *ty) {
    if (ty == NULL || ty[0] == 0 || rg_ffi_streq(ty, "Void")) {
        return 0;
    }
    if (rg_ffi_streq(ty, "Int")) {
        return 1;
    }
    if (rg_ffi_streq(ty, "Float")) {
        return 2;
    }
    if (rg_ffi_streq(ty, "Ptr")) {
        return 3;
    }
    if (rg_ffi_streq(ty, "String")) {
        return 4;
    }
    rg_ffi_fail("ffi callback must return Int, Float, String, Ptr, or nothing");
    return 0;
}

static void rg_ffi_split_fn(const char *ty, char params[][32], int *argc, char *ret, size_t retcap) {
    const char *rest;
    const char *end;
    const char *p;
    int n = 0;
    if (!rg_ffi_is_fn(ty)) {
        rg_ffi_fail("ffi callback type is not a function");
    }
    rest = ty + 3;
    end = strchr(rest, ')');
    if (end == NULL) {
        rg_ffi_fail("ffi callback type is not a function");
    }
    p = rest;
    while (p < end) {
        const char *comma = p;
        size_t len;
        while (comma < end && *comma != ',') {
            comma++;
        }
        while (p < comma && (*p == ' ' || *p == '\t')) {
            p++;
        }
        len = (size_t) (comma - p);
        while (len > 0 && (p[len - 1] == ' ' || p[len - 1] == '\t')) {
            len--;
        }
        if (len > 0) {
            if (n >= 4) {
                rg_ffi_fail("ffi callback takes at most 4 arguments");
            }
            if (len >= 32) {
                len = 31;
            }
            memcpy(params[n], p, len);
            params[n][len] = 0;
            n++;
        }
        p = comma < end ? comma + 1 : end;
    }
    *argc = n;
    ret[0] = 0;
    if (end[1] == ':') {
        const char *r = end + 2;
        while (*r == ' ' || *r == '\t') {
            r++;
        }
        snprintf(ret, retcap, "%s", r);
    }
}

static void *rg_ffi_bind_cb(const RGValue *func, const char *ty, int *slot_out) {
    char params[4][32];
    char ret[32];
    int kinds[4];
    int argc = 0;
    int retc;
    int sig;
    int nth;
    int i;
    if (func == NULL || func->kind != RG_FN) {
        rg_ffi_fail("ffi callback expects a function");
    }
    rg_ffi_split_fn(ty, params, &argc, ret, sizeof(ret));
    for (i = 0; i < argc; i++) {
        kinds[i] = rg_ffi_scalar_code(params[i]);
    }
    retc = rg_ffi_return_code(ret);
    sig = rg_ffi_cb_sig(kinds, argc, retc);
    if (sig < 0) {
        rg_ffi_fail("ffi callback shape is not supported");
    }
    for (nth = 0; nth < RG_FFI_CB_POOL; nth++) {
        int slot = sig * RG_FFI_CB_POOL + nth;
        if (g_ffi_cbs[slot].live) {
            continue;
        }
        rg_copy(&g_ffi_cbs[slot].func, func);
        g_ffi_cbs[slot].ret = retc;
        g_ffi_cbs[slot].live = 1;
        free(g_ffi_cbs[slot].ret_string);
        g_ffi_cbs[slot].ret_string = NULL;
        *slot_out = slot;
        return rg_ffi_cb_ptr(slot);
    }
    rg_ffi_fail("too many live ffi callbacks of this shape");
    return NULL;
}

static void rg_ffi_release_cb(int slot) {
    if (slot < 0 || slot >= RG_FFI_CB_SLOTS) {
        return;
    }
    g_ffi_cbs[slot].live = 0;
    rg_set_void(&g_ffi_cbs[slot].func);
}

void rg_ffi_cb_fire(int slot, int argc, const int *kinds, const int64_t *iargs, const double *fargs,
        const char *const *sargs, int ret, int64_t *iout, double *fout, const char **sout) {
    RGValue frame[5];
    memset(frame, 0, sizeof(frame));
    RGValue result;
    memset(&result, 0, sizeof(result));
    int i;
    (void) ret;
    if (slot < 0 || slot >= RG_FFI_CB_SLOTS || !g_ffi_cbs[slot].live) {
        free(g_ffi_cb_error);
        g_ffi_cb_error = rg_ffi_strdup("ffi callback is not active");
        return;
    }
    rg_copy(&frame[0], &g_ffi_cbs[slot].func);
    for (i = 0; i < argc; i++) {
        int kind = kinds != NULL ? kinds[i] : 0;
        if (kind == 1) {
            rg_set_float(&frame[i + 1], fargs != NULL ? fargs[i] : 0);
        } else if (kind == 3) {
            rg_set_string_take(&frame[i + 1], (char *) rg_ffi_own_string(sargs != NULL ? sargs[i] : NULL));
        } else {
            rg_set_int(&frame[i + 1], iargs != NULL ? iargs[i] : 0);
        }
    }
    rg_set_void(&result);
    rg_call_val(&result, frame, argc + 1);
    if (rg_has_throw()) {
        RGValue err;
        memset(&err, 0, sizeof(err));
        rg_catch(&err);
        free(g_ffi_cb_error);
        g_ffi_cb_error = rg_ffi_strdup("ffi callback threw");
        return;
    }
    switch (g_ffi_cbs[slot].ret) {
    case 0:
        break;
    case 2:
        if (result.kind == RG_FLOAT) {
            union {
                int64_t i;
                double d;
            } conv;
            conv.i = result.i;
            *fout = conv.d;
        } else if (result.kind == RG_INT) {
            *fout = (double) result.i;
        } else {
            free(g_ffi_cb_error);
            g_ffi_cb_error = rg_ffi_strdup("ffi callback did not return a Float");
        }
        break;
    case 3:
        *iout = result.i;
        break;
    case 4:
        if (result.kind == RG_STRING) {
            free(g_ffi_cbs[slot].ret_string);
            g_ffi_cbs[slot].ret_string = rg_ffi_strdup(result.p != NULL ? result.p : "");
            *sout = g_ffi_cbs[slot].ret_string;
        } else {
            free(g_ffi_cb_error);
            g_ffi_cb_error = rg_ffi_strdup("ffi callback did not return a String");
        }
        break;
    default:
        if (result.kind == RG_INT || result.kind == RG_BOOL) {
            *iout = result.i;
        } else {
            free(g_ffi_cb_error);
            g_ffi_cb_error = rg_ffi_strdup("ffi callback did not return an Int");
        }
        break;
    }
}

static void rg_ffi_split_params(const char *params, char out[][64], int *n) {
    const char *p = params != NULL ? params : "";
    int count = 0;
    *n = 0;
    if (p[0] == 0) {
        return;
    }
    while (*p != 0) {
        const char *comma = strchr(p, '|');
        size_t len = comma != NULL ? (size_t) (comma - p) : strlen(p);
        while (len > 0 && (*p == ' ' || *p == '\t')) {
            p++;
            len--;
        }
        while (len > 0 && (p[len - 1] == ' ' || p[len - 1] == '\t')) {
            len--;
        }
        if (count >= 6) {
            rg_ffi_fail("ffi function takes at most 6 arguments");
        }
        if (len >= 64) {
            len = 63;
        }
        memcpy(out[count], p, len);
        out[count][len] = 0;
        count++;
        if (comma == NULL) {
            break;
        }
        p = comma + 1;
    }
    *n = count;
}

static int rg_ffi_arg_kind(const char *ty) {
    if (rg_ffi_streq(ty, "Float")) {
        return 1;
    }
    if (rg_ffi_streq(ty, "String")) {
        return 2;
    }
    return 0;
}

static void rg_ffi_returned_call(RGValue *out, RGValue *args, int32_t argc);

static void rg_ffi_wrap_fn(RGValue *dest, int64_t ptr, const char *digits, int ret) {
    RGFnVal *f = (RGFnVal *) malloc(sizeof(RGFnVal));
    char name[64];
    if (f == NULL) {
        rg_ffi_fail("out of memory");
    }
    f->refs = 1;
    snprintf(name, sizeof(name), "#ffi#%lld#%s#%d", (long long) ptr, digits != NULL ? digits : "", ret);
    f->fn = rg_ffi_returned_call;
    f->arity = digits != NULL ? (int32_t) strlen(digits) : 0;
    f->ncaps = 1;
    f->caps = (RGValue *) calloc(1, sizeof(RGValue));
    f->name = rg_ffi_strdup(name);
    if (f->caps == NULL) {
        rg_ffi_fail("out of memory");
    }
    rg_set_string(&f->caps[0], f->name);
    rg_drop(dest);
    dest->kind = RG_FN;
    dest->i = 0;
    dest->p = (const char *) f;
}

static int64_t rg_ffi_call_bits(int64_t ptr, const int *kinds, int argc, const int64_t *iargs, const double *fargs,
        const char *const *sargs, int ret, double *fout, const char **sout) {
    (void) sargs;
    /* Returned C function pointers use callback kinds: 0 Int, 1 Float, 2 Ptr, 3 String. */
    int k0 = argc > 0 ? kinds[0] : 0;
    int k1 = argc > 1 ? kinds[1] : 0;
    int k2 = argc > 2 ? kinds[2] : 0;
    int k3 = argc > 3 ? kinds[3] : 0;
#define A0i iargs[0]
#define A1i iargs[1]
#define A2i iargs[2]
#define A3i iargs[3]
#define A0f fargs[0]
#define A1f fargs[1]
#define A2f fargs[2]
#define A3f fargs[3]
#define A0s sargs[0]
#define A1s sargs[1]
#define A2s sargs[2]
#define A3s sargs[3]
    if (argc == 0) {
        if (ret == 0) {
            ((void (*)(void)) (uintptr_t) ptr)();
            return 0;
        }
        if (ret == 2) {
            *fout = ((double (*)(void)) (uintptr_t) ptr)();
            return 0;
        }
        if (ret == 4) {
            *sout = ((const char *(*)(void)) (uintptr_t) ptr)();
            return 0;
        }
        return ((int64_t (*)(void)) (uintptr_t) ptr)();
    }
    if (argc == 2 && k0 != 1 && k0 != 3 && k1 != 1 && k1 != 3) {
        if (ret == 2) {
            *fout = ((double (*)(int64_t, int64_t)) (uintptr_t) ptr)(A0i, A1i);
            return 0;
        }
        if (ret == 0) {
            ((void (*)(int64_t, int64_t)) (uintptr_t) ptr)(A0i, A1i);
            return 0;
        }
        if (ret == 4) {
            *sout = ((const char *(*)(int64_t, int64_t)) (uintptr_t) ptr)(A0i, A1i);
            return 0;
        }
        return ((int64_t (*)(int64_t, int64_t)) (uintptr_t) ptr)(A0i, A1i);
    }
    if (argc == 1 && k0 != 1 && k0 != 3) {
        if (ret == 2) {
            *fout = ((double (*)(int64_t)) (uintptr_t) ptr)(A0i);
            return 0;
        }
        return ((int64_t (*)(int64_t)) (uintptr_t) ptr)(A0i);
    }
    if (argc == 1 && k0 == 1) {
        if (ret == 2) {
            *fout = ((double (*)(double)) (uintptr_t) ptr)(A0f);
            return 0;
        }
        return ((int64_t (*)(double)) (uintptr_t) ptr)(A0f);
    }
    if (argc == 3 && k0 != 1 && k1 != 1 && k2 != 1 && k0 != 3 && k1 != 3 && k2 != 3) {
        return ((int64_t (*)(int64_t, int64_t, int64_t)) (uintptr_t) ptr)(A0i, A1i, A2i);
    }
    if (argc == 4 && k0 != 1 && k1 != 1 && k2 != 1 && k3 != 1 && k0 != 3 && k1 != 3 && k2 != 3 && k3 != 3) {
        return ((int64_t (*)(int64_t, int64_t, int64_t, int64_t)) (uintptr_t) ptr)(A0i, A1i, A2i, A3i);
    }
    if (argc == 2 && k0 == 1 && k1 == 1) {
        *fout = ((double (*)(double, double)) (uintptr_t) ptr)(A0f, A1f);
        return 0;
    }
    rg_ffi_fail("ffi function shape is not supported");
    return 0;
}

static void rg_ffi_call_returned_ptr(RGValue *dest, int64_t ptr, const char *digits, int ret, RGValue *args,
        int32_t argc) {
    int kinds[4];
    int i;
    int64_t iargs[4];
    double fargs[4];
    const char *sargs[4];
    double fout = 0;
    const char *sout = NULL;
    int64_t got;
    if (argc < 0) {
        argc = 0;
    }
    if ((int) strlen(digits != NULL ? digits : "") != argc) {
        rg_ffi_fail("ffi function argument count does not match");
    }
    for (i = 0; i < argc && i < 4; i++) {
        kinds[i] = digits[i] - '0';
        iargs[i] = 0;
        fargs[i] = 0;
        sargs[i] = "";
        if (kinds[i] == 1) {
            if (args[i].kind == RG_FLOAT) {
                union {
                    int64_t iv;
                    double d;
                } conv;
                conv.iv = args[i].i;
                fargs[i] = conv.d;
            } else {
                fargs[i] = (double) args[i].i;
            }
        } else if (kinds[i] == 3) {
            sargs[i] = args[i].kind == RG_STRING && args[i].p != NULL ? args[i].p : "";
        } else {
            iargs[i] = args[i].i;
        }
    }
    got = rg_ffi_call_bits(ptr, kinds, argc, iargs, fargs, sargs, ret, &fout, &sout);
    if (ret == 0) {
        rg_set_void(dest);
    } else if (ret == 2) {
        rg_set_float(dest, fout);
    } else if (ret == 4) {
        if (sout != NULL) { rg_set_string_take(dest, rg_ffi_strdup(sout)); } else { rg_set_string(dest, ""); }
    } else {
        rg_set_int(dest, got);
    }
}

static void rg_ffi_returned_call(RGValue *out, RGValue *args, int32_t argc) {
    const char *name;
    const char *p;
    int64_t ptr = 0;
    char digits[8];
    int ret = 1;
    int nargs;
    if (out == NULL || args == NULL || argc < 1) {
        rg_ffi_fail("ffi function pointer call is missing wrapper state");
    }
    name = args[argc - 1].kind == RG_STRING && args[argc - 1].p != NULL ? args[argc - 1].p : "";
    if (!rg_ffi_starts(name, "#ffi#")) {
        rg_ffi_fail("ffi function pointer is invalid");
    }
    name += 5;
    while (*name >= '0' && *name <= '9') {
        ptr = ptr * 10 + (*name - '0');
        name++;
    }
    if (*name == '#') {
        name++;
    }
    p = name;
    digits[0] = 0;
    while (*p != 0 && *p != '#' && (p - name) < 7) {
        digits[p - name] = *p;
        p++;
    }
    digits[p - name] = 0;
    if (*p == '#') {
        ret = atoi(p + 1);
    }
    nargs = argc - 1;
    rg_ffi_call_returned_ptr(out, ptr, digits, ret, args, nargs);
}

static void rg_ffi_lua_push_value(lua_State *L, const char *ty, const RGValue *value);
static void rg_ffi_lua_to_value(lua_State *L, const char *ty, RGValue *dest);

static lua_State *rg_ffi_lua_state(const char *path) {
    int32_t i;
    for (i = 0; i < g_ffi_nluas; i++) {
        if (rg_ffi_streq(g_ffi_luas[i].path, path)) {
            return g_ffi_luas[i].L;
        }
    }
    if (g_ffi_nluas >= RG_FFI_MAX_LUA) {
        rg_ffi_fail("too many lua ffi states");
    }
    {
        lua_State *L = luaL_newstate();
        if (L == NULL) {
            rg_ffi_fail("cannot create lua state");
        }
        luaL_openlibs(L);
        if (luaL_dofile(L, path) != LUA_OK) {
            char msg[1400];
            snprintf(msg, sizeof(msg), "lua error in %s: %s", path, lua_tostring(L, -1));
            rg_ffi_fail(msg);
        }
        g_ffi_luas[g_ffi_nluas].path = rg_ffi_strdup(path);
        g_ffi_luas[g_ffi_nluas].L = L;
        g_ffi_nluas++;
        return L;
    }
}

static int rg_ffi_lua_cb(lua_State *L) {
    RGValue *func = (RGValue *) lua_touserdata(L, lua_upvalueindex(1));
    int argc = (int) lua_tointeger(L, lua_upvalueindex(2));
    int ret = (int) lua_tointeger(L, lua_upvalueindex(3));
    const char *kinds = lua_tostring(L, lua_upvalueindex(4));
    RGValue frame[5];
    memset(frame, 0, sizeof(frame));
    RGValue result;
    memset(&result, 0, sizeof(result));
    int i;
    rg_copy(&frame[0], func);
    for (i = 0; i < argc; i++) {
        int kind = kinds != NULL ? kinds[i] - '0' : 0;
        if (kind == 1) {
            rg_set_float(&frame[i + 1], lua_tonumber(L, i + 1));
        } else if (kind == 3) {
            rg_set_string_take(&frame[i + 1], (char *) rg_ffi_own_string(lua_tostring(L, i + 1)));
        } else if (kind == 2) {
            rg_set_int(&frame[i + 1], (int64_t) lua_tointeger(L, i + 1));
        } else {
            rg_set_int(&frame[i + 1], (int64_t) lua_tointeger(L, i + 1));
        }
    }
    rg_set_void(&result);
    rg_call_val(&result, frame, argc + 1);
    if (ret == 0) {
        return 0;
    }
    if (ret == 2) {
        union {
            int64_t i;
            double d;
        } conv;
        conv.i = result.i;
        lua_pushnumber(L, result.kind == RG_FLOAT ? conv.d : (double) result.i);
        return 1;
    }
    if (ret == 4) {
        lua_pushstring(L, result.kind == RG_STRING && result.p != NULL ? result.p : "");
        return 1;
    }
    lua_pushinteger(L, result.i);
    return 1;
}

static void rg_ffi_lua_push_struct(lua_State *L, const char *ty, const RGValue *value) {
    RgFfiType *st = rg_ffi_find_type(ty);
    int32_t i;
    if (st == NULL) {
        rg_ffi_fail("lua ffi struct layout is missing");
    }
    lua_newtable(L);
    for (i = 0; i < st->n; i++) {
        RGValue child;
        memset(&child, 0, sizeof(child));
        rg_set_void(&child);
        rg_member(&child, value, st->fields[i]);
        rg_ffi_lua_push_value(L, st->types[i], &child);
        lua_setfield(L, -2, st->fields[i]);
    }
}

static void rg_ffi_lua_push_value(lua_State *L, const char *ty, const RGValue *value) {
    char elem[128];
    if (rg_ffi_streq(ty, "Bool")) {
        lua_pushboolean(L, value != NULL && value->i != 0);
        return;
    }
    if (rg_ffi_streq(ty, "Float")) {
        union {
            int64_t i;
            double d;
        } conv;
        conv.i = value != NULL ? value->i : 0;
        lua_pushnumber(L, value != NULL && value->kind == RG_FLOAT ? conv.d : (double) conv.i);
        return;
    }
    if (rg_ffi_streq(ty, "String")) {
        lua_pushstring(L, value != NULL && value->p != NULL ? value->p : "");
        return;
    }
    if (rg_ffi_streq(ty, "Int") || rg_ffi_streq(ty, "Ptr")) {
        lua_pushinteger(L, value != NULL ? value->i : 0);
        return;
    }
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        RGArray *arr = rg_as_array(value);
        int32_t i;
        lua_newtable(L);
        if (arr != NULL) {
            for (i = 0; i < arr->len; i++) {
                rg_ffi_lua_push_value(L, elem, &arr->items[i]);
                lua_seti(L, -2, i + 1);
            }
        }
        return;
    }
    rg_ffi_lua_push_struct(L, ty, value);
}

static void rg_ffi_lua_read_struct(lua_State *L, const char *ty, RGValue *dest) {
    RgFfiType *st = rg_ffi_find_type(ty);
    int32_t i;
    if (st == NULL || !lua_istable(L, -1)) {
        rg_ffi_fail("lua struct result was not a table");
    }
    if (dest->kind != RG_STRUCT) {
        RGValue tmp;
        memset(&tmp, 0, sizeof(tmp));
        rg_set_void(&tmp);
        uint64_t *zeros = rg_ffi_zero_slots(rg_ffi_slot_width_ty(ty));
        rg_ffi_unpack_value(ty, zeros, &tmp);
        free(zeros);
        rg_copy(dest, &tmp);
    }
    for (i = 0; i < st->n; i++) {
        RGValue child;
        memset(&child, 0, sizeof(child));
        lua_getfield(L, -1, st->fields[i]);
        rg_set_void(&child);
        rg_member(&child, dest, st->fields[i]);
        rg_ffi_lua_to_value(L, st->types[i], &child);
        rg_field_set(dest, st->fields[i], &child);
        lua_pop(L, 1);
    }
}

static void rg_ffi_lua_to_value(lua_State *L, const char *ty, RGValue *dest) {
    char elem[128];
    if (rg_ffi_streq(ty, "Bool")) {
        rg_set_bool(dest, lua_toboolean(L, -1));
        return;
    }
    if (rg_ffi_streq(ty, "Float")) {
        rg_set_float(dest, lua_tonumber(L, -1));
        return;
    }
    if (rg_ffi_streq(ty, "String")) {
        rg_set_string_take(dest, (char *) rg_ffi_own_string(lua_tostring(L, -1)));
        return;
    }
    if (rg_ffi_streq(ty, "Ptr") || rg_ffi_streq(ty, "Int")) {
        rg_set_int(dest, (int64_t) lua_tointeger(L, -1));
        return;
    }
    if (rg_ffi_array_elem(ty, elem, sizeof(elem)) != NULL) {
        RGArray *arr = rg_as_array(dest);
        int32_t i;
        if (arr == NULL || !lua_istable(L, -1)) {
            return;
        }
        for (i = 0; i < arr->len; i++) {
            lua_geti(L, -1, i + 1);
            rg_ffi_lua_to_value(L, elem, &arr->items[i]);
            lua_pop(L, 1);
        }
        return;
    }
    rg_ffi_lua_read_struct(L, ty, dest);
}

static void rg_ffi_invoke_lua(RGValue *dest, RGValue *args, int32_t argc, const char *lib, const char *symbol,
        const char *params, const char *ret) {
    char path[1280];
    char tys[6][64];
    int n = 0;
    lua_State *L;
    int i;
    int nret;
    rg_ffi_resolve_lib(lib, path, sizeof(path));
    L = rg_ffi_lua_state(path);
    rg_ffi_split_params(params, tys, &n);
    if (n != argc) {
        rg_ffi_fail("ffi argument count does not match");
    }
    lua_getglobal(L, symbol);
    if (!lua_isfunction(L, -1)) {
        char msg[256];
        snprintf(msg, sizeof(msg), "lua function '%s' is missing", symbol != NULL ? symbol : "");
        rg_ffi_fail(msg);
    }
    for (i = 0; i < argc; i++) {
        if (rg_ffi_is_fn(tys[i])) {
            RGValue *held = (RGValue *) malloc(sizeof(RGValue));
            char fnparams[4][32];
            char fnret[32];
            char digits[8];
            int fnargc = 0;
            int k;
            if (held == NULL) {
                rg_ffi_fail("out of memory");
            }
            rg_copy(held, &args[i]);
            rg_ffi_split_fn(tys[i], fnparams, &fnargc, fnret, sizeof(fnret));
            digits[0] = 0;
            for (k = 0; k < fnargc; k++) {
                digits[k] = (char) ('0' + rg_ffi_scalar_code(fnparams[k]));
            }
            digits[fnargc] = 0;
            lua_pushlightuserdata(L, held);
            lua_pushinteger(L, fnargc);
            lua_pushinteger(L, rg_ffi_return_code(fnret));
            lua_pushstring(L, digits);
            lua_pushcclosure(L, rg_ffi_lua_cb, 4);
        } else {
            rg_ffi_lua_push_value(L, tys[i], &args[i]);
        }
    }
    nret = (ret == NULL || ret[0] == 0 || rg_ffi_streq(ret, "Void")) ? 0 : 1;
    if (lua_pcall(L, argc, nret, 0) != LUA_OK) {
        char msg[512];
        snprintf(msg, sizeof(msg), "lua function '%s' failed: %s", symbol != NULL ? symbol : "",
                lua_tostring(L, -1));
        rg_ffi_fail(msg);
    }
    for (i = 0; i < argc; i++) {
        /* Lua tables are mutated in place only if we kept references. We pushed copies.
           Re-call is not possible; write back by reading... we didn't keep table refs.
           Push again? Too late. Need to keep tables. */
        (void) i;
    }
    /* Writeback: Lua FFI in the interpreter mutates tables then copies back.
       We pushed tables without retaining them. Fix by retaining below. */
    if (nret == 0) {
        rg_set_void(dest);
        return;
    }
    if (rg_ffi_is_fn(ret)) {
        rg_ffi_fail("lua function results are not supported yet");
    }
    if (rg_ffi_find_type(ret) != NULL) {
        rg_ffi_lua_to_value(L, ret, dest);
        lua_pop(L, 1);
        return;
    }
    rg_ffi_lua_to_value(L, ret, dest);
    lua_pop(L, 1);
}

void rg_ffi_invoke(RGValue *dest, RGValue *args, int32_t argc, const char *lang, const char *lib,
        const char *symbol, const char *params, const char *ret) {
    char tys[6][64];
    int n = 0;
    int i;
    RgFfiArg cargs[6];
    RgFfiWrite writes[6];
    int nwrites = 0;
    int cbslots[6];
    int ncbs = 0;
    char path[1280];
    void *handle;
    void *fn;
    int sid;
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (lang != NULL && rg_ffi_streq(lang, "lua")) {
        /* Lua writeback needs retained tables. Use a dedicated path. */
        char path2[1280];
        char tys2[6][64];
        int n2 = 0;
        lua_State *L;
        int tables[6];
        rg_ffi_resolve_lib(lib, path2, sizeof(path2));
        L = rg_ffi_lua_state(path2);
        rg_ffi_split_params(params, tys2, &n2);
        if (n2 != argc) {
            rg_ffi_fail("ffi argument count does not match");
        }
        lua_getglobal(L, symbol);
        if (!lua_isfunction(L, -1)) {
            char msg[256];
            snprintf(msg, sizeof(msg), "lua function '%s' is missing", symbol != NULL ? symbol : "");
            rg_ffi_fail(msg);
        }
        for (i = 0; i < argc; i++) {
            tables[i] = LUA_NOREF;
            if (rg_ffi_is_fn(tys2[i])) {
                RGValue *held = (RGValue *) malloc(sizeof(RGValue));
                char fnparams[4][32];
                char fnret[32];
                char digits[8];
                int fnargc = 0;
                int k;
                if (held == NULL) {
                    rg_ffi_fail("out of memory");
                }
                rg_copy(held, args != NULL ? &args[i] : NULL);
                rg_ffi_split_fn(tys2[i], fnparams, &fnargc, fnret, sizeof(fnret));
                for (k = 0; k < fnargc; k++) {
                    digits[k] = (char) ('0' + rg_ffi_scalar_code(fnparams[k]));
                }
                digits[fnargc] = 0;
                lua_pushlightuserdata(L, held);
                lua_pushinteger(L, fnargc);
                lua_pushinteger(L, rg_ffi_return_code(fnret));
                lua_pushstring(L, digits);
                lua_pushcclosure(L, rg_ffi_lua_cb, 4);
            } else {
                rg_ffi_lua_push_value(L, tys2[i], args != NULL ? &args[i] : NULL);
                if (!rg_ffi_is_scalar(tys2[i]) && !rg_ffi_is_fn(tys2[i])) {
                    lua_pushvalue(L, -1);
                    tables[i] = luaL_ref(L, LUA_REGISTRYINDEX);
                }
            }
        }
        {
            int nret = (ret == NULL || ret[0] == 0 || rg_ffi_streq(ret, "Void")) ? 0 : 1;
            if (lua_pcall(L, argc, nret, 0) != LUA_OK) {
                char msg[512];
                snprintf(msg, sizeof(msg), "lua function '%s' failed: %s", symbol != NULL ? symbol : "",
                        lua_tostring(L, -1));
                rg_ffi_fail(msg);
            }
            for (i = 0; i < argc; i++) {
                if (tables[i] != LUA_NOREF && args != NULL) {
                    lua_rawgeti(L, LUA_REGISTRYINDEX, tables[i]);
                    rg_ffi_lua_to_value(L, tys2[i], &args[i]);
                    lua_pop(L, 1);
                    luaL_unref(L, LUA_REGISTRYINDEX, tables[i]);
                }
            }
            if (nret == 1) {
                if (ret != NULL && rg_ffi_find_type(ret) != NULL) {
                    if (dest->kind != RG_STRUCT) {
                        uint64_t *zeros = rg_ffi_zero_slots(rg_ffi_slot_width_ty(ret));
                        rg_ffi_unpack_value(ret, zeros, dest);
                        free(zeros);
                    }
                    rg_ffi_lua_to_value(L, ret, dest);
                } else if (ret != NULL && rg_ffi_streq(ret, "Bool")) {
                    rg_set_bool(dest, lua_toboolean(L, -1));
                } else {
                    rg_ffi_lua_to_value(L, ret != NULL ? ret : "", dest);
                }
                lua_pop(L, 1);
            }
        }
        return;
    }
    (void) rg_ffi_invoke_lua;
    if (argc < 0) {
        argc = 0;
    }
    if (argc > 6) {
        rg_ffi_fail("ffi function takes at most 6 arguments");
    }
    rg_ffi_split_params(params, tys, &n);
    if (n != argc) {
        rg_ffi_fail("ffi argument count does not match");
    }
    memset(cargs, 0, sizeof(cargs));
    memset(writes, 0, sizeof(writes));
    memset(cbslots, 0, sizeof(cbslots));
    for (i = 0; i < argc; i++) {
        const RGValue *arg = args != NULL ? &args[i] : NULL;
        cargs[i].kind = rg_ffi_arg_kind(tys[i]);
        if (rg_ffi_is_fn(tys[i])) {
            int slot = -1;
            void *cb = rg_ffi_bind_cb(arg, tys[i], &slot);
            cargs[i].kind = 0;
            cargs[i].i = (int64_t) (uintptr_t) cb;
            cbslots[ncbs++] = slot;
            continue;
        }
        if (!rg_ffi_is_scalar(tys[i])) {
            RgFfiBuf buf;
            RgFfiKeep keep;
            memset(&buf, 0, sizeof(buf));
            memset(&keep, 0, sizeof(keep));
            rg_ffi_pack_value(tys[i], arg, &buf, &keep);
            writes[nwrites].value = arg != NULL ? *arg : (RGValue){0};
            if (arg != NULL) {
                rg_copy(&writes[nwrites].value, arg);
            }
            writes[nwrites].ty = rg_ffi_strdup(tys[i]);
            writes[nwrites].slots = buf.slots;
            writes[nwrites].nslots = buf.n;
            writes[nwrites].keep = keep;
            cargs[i].kind = 0;
            cargs[i].i = (int64_t) (uintptr_t) buf.slots;
            nwrites++;
            continue;
        }
        if (rg_ffi_streq(tys[i], "Float")) {
            union {
                int64_t i;
                double d;
            } conv;
            if (arg != NULL && arg->kind == RG_FLOAT) {
                conv.i = arg->i;
                cargs[i].f = conv.d;
            } else {
                cargs[i].f = arg != NULL ? (double) arg->i : 0;
            }
        } else if (rg_ffi_streq(tys[i], "String")) {
            const char *s = "";
            char *copy;
            if (arg != NULL && arg->kind == RG_STRING && arg->p != NULL) {
                s = arg->p;
            }
            copy = rg_ffi_strdup(s);
            /* keep via writes keep? use a write slot with empty type */
            writes[nwrites].ty = rg_ffi_strdup("");
            writes[nwrites].slots = NULL;
            memset(&writes[nwrites].keep, 0, sizeof(writes[nwrites].keep));
            rg_ffi_keep_add(&writes[nwrites].keep, copy);
            nwrites++;
            cargs[i].s = copy;
        } else if (rg_ffi_streq(tys[i], "Bool")) {
            cargs[i].i = arg != NULL && arg->i != 0 ? 1 : 0;
        } else {
            cargs[i].i = arg != NULL ? arg->i : 0;
        }
    }
    rg_ffi_resolve_lib(lib, path, sizeof(path));
    handle = rg_ffi_open(path);
    fn = rg_ffi_sym(handle, symbol, path);
    sid = rg_ffi_arg_sig(cargs, argc);
    free(g_ffi_cb_error);
    g_ffi_cb_error = NULL;
    if (ret != NULL && rg_ffi_is_fn(ret)) {
        double fout = 0;
        const char *sout = NULL;
        int64_t got = rg_ffi_dispatch_call(fn, sid, 1, cargs, &fout, &sout);
        char params_fn[4][32];
        char ret_fn[32];
        char digits[8];
        int fnargc = 0;
        int k;
        if (got == 0) {
            rg_ffi_fail("ffi function returned a null function");
        }
        rg_ffi_split_fn(ret, params_fn, &fnargc, ret_fn, sizeof(ret_fn));
        for (k = 0; k < fnargc; k++) {
            digits[k] = (char) ('0' + rg_ffi_scalar_code(params_fn[k]));
        }
        digits[fnargc] = 0;
        rg_ffi_wrap_fn(dest, got, digits, rg_ffi_return_code(ret_fn));
    } else if (ret != NULL && rg_ffi_find_type(ret) != NULL) {
        int slots = rg_ffi_slot_width_ty(ret);
        uint64_t *outslots = rg_ffi_zero_slots(slots);
        if (rg_ffi_contains_array(ret)) {
            free(outslots);
            rg_ffi_fail("ffi struct returned by value cannot contain an array");
        }
        if (slots == 1) {
            double fout = 0;
            const char *sout = NULL;
            if (rg_ffi_only_float(ret)) {
                rg_ffi_dispatch_call(fn, sid, 2, cargs, &fout, &sout);
                union {
                    double d;
                    uint64_t u;
                } conv;
                conv.d = fout;
                outslots[0] = conv.u;
            } else {
                outslots[0] = (uint64_t) rg_ffi_dispatch_call(fn, sid, 1, cargs, &fout, &sout);
            }
        } else if (slots == 2) {
            rg_ffi_dispatch_pair(fn, sid, rg_ffi_pair_class(ret), outslots, cargs);
        } else {
            rg_ffi_dispatch_sret(fn, sid, outslots, cargs, argc, rg_ffi_hfa_doubles(ret));
        }
        rg_ffi_unpack_value(ret, outslots, dest);
        free(outslots);
    } else if (ret == NULL || ret[0] == 0 || rg_ffi_streq(ret, "Void")) {
        double fout = 0;
        const char *sout = NULL;
        rg_ffi_dispatch_call(fn, sid, 0, cargs, &fout, &sout);
        rg_set_void(dest);
    } else if (rg_ffi_streq(ret, "Float")) {
        double fout = 0;
        const char *sout = NULL;
        rg_ffi_dispatch_call(fn, sid, 2, cargs, &fout, &sout);
        rg_set_float(dest, fout);
    } else if (rg_ffi_streq(ret, "String")) {
        double fout = 0;
        const char *sout = NULL;
        rg_ffi_dispatch_call(fn, sid, 3, cargs, &fout, &sout);
        if (sout == NULL) {
            rg_ffi_fail("ffi function returned a null string");
        }
        rg_set_string_take(dest, rg_ffi_strdup(sout));
    } else if (rg_ffi_streq(ret, "Bool")) {
        double fout = 0;
        const char *sout = NULL;
        int64_t got = rg_ffi_dispatch_call(fn, sid, 1, cargs, &fout, &sout);
        rg_set_bool(dest, got != 0);
    } else {
        double fout = 0;
        const char *sout = NULL;
        int64_t got = rg_ffi_dispatch_call(fn, sid, 1, cargs, &fout, &sout);
        rg_set_int(dest, got);
    }
    for (i = 0; i < nwrites; i++) {
        if (writes[i].ty != NULL && writes[i].ty[0] != 0 && writes[i].slots != NULL) {
            char elem[128];
            if (rg_ffi_array_elem(writes[i].ty, elem, sizeof(elem)) != NULL) {
                RGArray *arr = rg_as_array(&writes[i].value);
                int width = rg_ffi_slot_width_ty(elem);
                int32_t k;
                if (arr != NULL && width > 0) {
                    for (k = 0; k < arr->len; k++) {
                        rg_ffi_unpack_value(elem, writes[i].slots + k * width, &arr->items[k]);
                    }
                }
            } else {
                rg_ffi_unpack_value(writes[i].ty, writes[i].slots, &writes[i].value);
            }
        }
        rg_ffi_keep_free(&writes[i].keep);
        free(writes[i].slots);
        free(writes[i].ty);
    }
    for (i = 0; i < ncbs; i++) {
        rg_ffi_release_cb(cbslots[i]);
    }
    if (g_ffi_cb_error != NULL) {
        rg_ffi_fail(g_ffi_cb_error);
    }
}

/* Called from rg_call_val when the function name starts with #ffi#. */
int rg_ffi_try_call(RGValue *dest, const RGValue *callee, RGValue *args, int32_t argc) {
    RGFnVal *f = rg_as_fn(callee);
    const char *name;
    const char *p;
    int64_t ptr;
    char digits[8];
    int ret;
    if (f == NULL || f->name == NULL || !rg_ffi_starts(f->name, "#ffi#")) {
        return 0;
    }
    name = f->name + 5;
    ptr = 0;
    while (*name >= '0' && *name <= '9') {
        ptr = ptr * 10 + (*name - '0');
        name++;
    }
    if (*name == '#') {
        name++;
    }
    p = name;
    digits[0] = 0;
    while (*p != 0 && *p != '#' && (p - name) < 7) {
        digits[p - name] = *p;
        p++;
    }
    digits[p - name] = 0;
    ret = 1;
    if (*p == '#') {
        ret = atoi(p + 1);
    }
    rg_ffi_call_returned_ptr(dest, ptr, digits, ret, args, argc);
    if (ret == 3 && dest->kind == RG_INT) {
        /* Ptr is represented as Int in the LLVM runtime. */
    }
    return 1;
}
