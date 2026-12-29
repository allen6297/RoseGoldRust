#ifndef RG_VALUE_H
#define RG_VALUE_H

#include <stdint.h>

enum {
    RG_VOID = 0,
    RG_BOOL = 1,
    RG_INT = 2,
    RG_FLOAT = 3,
    RG_STRING = 4,
    RG_ARRAY = 5,
    RG_RANGE = 6,
    RG_MAP = 7,
    RG_STRUCT = 8,
    RG_ENUM_TYPE = 9,
    RG_ENUM = 10,
    RG_FN = 11,
    RG_FUTURE = 12,
    RG_SIGNAL = 13,
    RG_OBJECT = 14
};

enum {
    RG_GODOT_EMIT = 1,
    RG_GODOT_CONNECT = 2,
    RG_GODOT_DISCONNECT = 3,
    RG_GODOT_CONNECT_ONCE = 4
};

enum {
    RG_BIN_ADD = 1,
    RG_BIN_SUB = 2,
    RG_BIN_MUL = 3,
    RG_BIN_DIV = 4,
    RG_BIN_MOD = 5,
    RG_BIN_EQ = 6,
    RG_BIN_NE = 7,
    RG_BIN_LT = 8,
    RG_BIN_GT = 9,
    RG_BIN_LE = 10,
    RG_BIN_GE = 11,
    RG_BIN_SHL = 12,
    RG_BIN_SHR = 13,
    RG_BIN_BIT_AND = 14,
    RG_BIN_BIT_XOR = 15,
    RG_BIN_BIT_OR = 16
};

enum {
    RG_UN_NEG = 1,
    RG_UN_NOT = 2,
    RG_UN_BIT_NOT = 3
};

enum {
    RG_M_LEN = 1,
    RG_M_PUSH = 2,
    RG_M_POP = 3,
    RG_M_HAS = 4,
    RG_M_KEYS = 5,
    RG_M_REMOVE = 6,
    RG_M_INSERT = 7,
    RG_M_VALUES = 8
};

typedef struct RGValue {
    uint8_t kind;
    int64_t i;
    const char *p;
} RGValue;

typedef void *(*RGSlotGet)(int64_t id);
typedef void (*RGSlotPut)(int64_t id, void *ptr);
typedef void (*RGSlotDel)(int64_t id);
typedef void (*RGGodotSignalFn)(int64_t object_id, const char *name, int32_t op,
        const RGValue *args, int32_t argc);
typedef void (*RGGodotCallFn)(int64_t object_id, const char *name, const RGValue *args, int32_t argc,
        RGValue *dest);
typedef void (*RGGodotFnFn)(const RGValue *fn, const char *name, const RGValue *args, int32_t argc,
        RGValue *dest);
typedef int32_t (*RGGodotValueFn)(const char *type, const RGValue *self, const char *name,
        const RGValue *args, int32_t argc, RGValue *dest);
/* unary != 0 evaluates op on a alone. Returns 1 when the operator is valid. */
typedef int32_t (*RGGodotEvalFn)(int32_t op, int32_t unary, const RGValue *a, const RGValue *b, RGValue *dest);
/* One line of text, without a trailing newline. Godot's print adds the newline. */
typedef void (*RGPrintFn)(const char *text);
/* write == 0 fills value from the live property. write == 1 pushes value to the node. */
typedef void (*RGGodotPropFn)(int64_t object_id, const char *name, RGValue *value, int32_t write);
typedef void (*RGGodotSingletonFn)(RGValue *dest, const char *name);
typedef void (*RGGodotStaticFn)(const char *class_name, const char *method, const RGValue *args, int32_t argc,
        RGValue *dest);

void rg_set_void(RGValue *v);
void rg_set_bool(RGValue *v, int32_t b);
void rg_set_int(RGValue *v, int64_t n);
void rg_set_float(RGValue *v, double x);
void rg_set_string(RGValue *v, const char *s);
void rg_copy(RGValue *dst, const RGValue *src);
void rg_drop(RGValue *v);
void rg_zero(RGValue *v, int32_t n);
void rg_print(RGValue *base, int32_t argc);
void rg_set_print(RGPrintFn fn);
int64_t rg_to_exit(const RGValue *v);
int32_t rg_truthy(const RGValue *v);
void rg_bin(RGValue *dest, const RGValue *a, const RGValue *b, int32_t op);
void rg_unary(RGValue *dest, const RGValue *src, int32_t op);
void rg_array(RGValue *dest, RGValue *base, int32_t argc);
void rg_range(RGValue *dest, const RGValue *start, const RGValue *end, int32_t inclusive);
void rg_index_get(RGValue *dest, const RGValue *obj, const RGValue *idx);
void rg_index_set(RGValue *obj, const RGValue *idx, const RGValue *value);
void rg_iter_items(RGValue *dest, const RGValue *iter);
void rg_len(RGValue *dest, const RGValue *src);
void rg_map_key_at(RGValue *dest, const RGValue *map, int32_t index);
void rg_assert(RGValue *dest, RGValue *args, int32_t argc);
void rg_test_ok(const char *name);
void rg_test_fail(const char *name, const RGValue *err);
void rg_test_summary(int32_t passed, int32_t total);
void rg_map(RGValue *dest, RGValue *base, int32_t argc);
void rg_method(RGValue *dest, RGValue *base, int32_t argc, int32_t op);
void rg_struct(RGValue *dest, const char *name, RGValue *base, int32_t n, const char **fields, int32_t is_data);
void rg_member(RGValue *dest, const RGValue *obj, const char *name);
void rg_member_raw(RGValue *dest, const RGValue *obj, const char *name);
void rg_field_set(RGValue *obj, const char *name, const RGValue *val);
void rg_field_set_raw(RGValue *obj, const char *name, const RGValue *val);
void rg_register_method(const char *type, const char *method, void (*fn)(RGValue *, RGValue *, int32_t));
void rg_register_async_method(const char *type, const char *method, void (*fn)(RGValue *, RGValue *, int32_t));
void rg_register_parent(const char *child, const char *parent);
void rg_call_method(RGValue *dest, RGValue *base, int32_t argc, const char *name);
void rg_enum_type(RGValue *dest, const char *name);
void rg_register_enum(const char *type, const char *variant, int32_t arity, const char **fields);
void rg_match_lit(RGValue *dest, const RGValue *value, const RGValue *pat);
void rg_match_var(RGValue *dest, const RGValue *value, const char *name);
void rg_payload(RGValue *dest, const RGValue *value, int32_t index, const char *field);
void rg_fn_ref(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), int32_t arity, const char *name);
void rg_fmt(RGValue *dest, RGValue *args, int32_t argc);
void rg_assert_src(RGValue *dest, RGValue *args, int32_t argc);
void rg_debug_derived(RGValue *dest, RGValue *args, int32_t argc);
void rg_clone_derived(RGValue *dest, RGValue *args, int32_t argc);
void rg_eq_derived(RGValue *dest, RGValue *args, int32_t argc);
void rg_fn_host(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), int64_t id);
int64_t rg_fn_host_id(const RGValue *v);
void rg_closure(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), int32_t arity, RGValue *caps, int32_t ncaps);
void rg_call_val(RGValue *dest, RGValue *base, int32_t argc);
int32_t rg_fn_same(const RGValue *a, const RGValue *b);
uint32_t rg_fn_hash(const RGValue *v);
void rg_throw(RGValue *v);
int32_t rg_has_throw(void);
void rg_catch(RGValue *dest);
void rg_check_uncaught(void);
void rg_set_fatal_hook(void (*hook)(const char *msg));
void rg_spawn(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), RGValue *args, int32_t argc);
void rg_await(RGValue *dest, const RGValue *src);
void rg_signal(RGValue *dest, const char *name, int32_t arity);
void rg_register_type_signal(const char *type, const char *name, int32_t arity);
void rg_flush_deferred(void);
void rg_set_argv(int32_t argc, char **argv);
void rg_host_call(RGValue *dest, const char *module, const char *name, RGValue *args, int32_t argc);
void rg_set_object(RGValue *v, int64_t object_id);
int64_t rg_object_id(const RGValue *v);
void *rg_object_ptr(const RGValue *v);
void rg_object_bind_slots(RGSlotGet get, RGSlotPut put, RGSlotDel del);
void rg_object_slot_put(int64_t id, void *ptr);
void rg_object_slot_del(int64_t id);
void rg_godot_bind(RGValue *inst, int64_t object_id);
void rg_set_godot_signal(RGGodotSignalFn fn);
void rg_set_godot_call(RGGodotCallFn fn);
void rg_set_godot_fn(RGGodotFnFn fn);
void rg_set_godot_value(RGGodotValueFn fn);
void rg_set_godot_eval(RGGodotEvalFn fn);
void rg_godot_call(RGValue *dest, const char *name, RGValue *args, int32_t argc);
void rg_set_godot_prop(RGGodotPropFn fn);
void rg_set_godot_singleton(RGGodotSingletonFn fn);
void rg_godot_singleton(RGValue *dest, const char *name);
void rg_set_godot_static(RGGodotStaticFn fn);
void rg_godot_static(RGValue *dest, const char *class_name, const char *method, RGValue *args, int32_t argc);
void rg_godot_props_begin(void);
void rg_register_local(const char *type, const char *field);
const char *rg_struct_name(const RGValue *v);
int32_t rg_struct_has(const RGValue *v, const char *name);

void rg_ffi_set_script(const char *path);
void rg_ffi_type(const char *name, const char **fields, const char **types, int32_t n);
void rg_ffi_invoke(RGValue *dest, RGValue *args, int32_t argc, const char *lang, const char *lib,
        const char *symbol, const char *params, const char *ret);

#endif
