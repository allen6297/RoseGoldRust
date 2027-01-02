#if !defined(_WIN32)
#ifndef _DEFAULT_SOURCE
#define _DEFAULT_SOURCE 1
#endif
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#endif

#include "runtime.h"

#include <ctype.h>
#include <errno.h>
#include <limits.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(_WIN32)
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <windowsx.h>
#include <direct.h>
#include <io.h>
#include <sys/stat.h>
#else
#include <fcntl.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#include <strings.h>
#endif

#define RG_MAX_RANGE 1000000
#define RG_MAX_SLEEP_MS 60000
#define RG_MAX_REPEAT_BYTES (16L * 1024L * 1024L)

typedef struct RGStr {
    uint32_t refs;
    char data[1];
} RGStr;

typedef struct RGArray {
    uint32_t refs;
    int32_t len;
    int32_t cap;
    RGValue *items;
} RGArray;

typedef struct RGRange {
    uint32_t refs;
    int64_t end;
    int32_t inclusive;
} RGRange;

typedef struct RGMapEntry {
    char *key;
    RGValue value;
} RGMapEntry;

typedef struct RGMap {
    uint32_t refs;
    int32_t len;
    int32_t cap;
    RGMapEntry *entries;
    int32_t *index;
    int32_t index_cap;
} RGMap;

typedef struct RGStruct {
    uint32_t refs;
    char *name;
    int32_t len;
    int32_t is_data;
    char **fields;
    RGValue *values;
    int32_t nsigs;
    int32_t csigs;
    char **sig_names;
    struct RGSignal **sigs;
    int64_t object_id;
} RGStruct;

typedef void (*RGFn)(RGValue *out, RGValue *args, int32_t argc);

typedef struct RGMethodReg {
    const char *type;
    const char *method;
    RGFn fn;
    int is_async;
} RGMethodReg;

typedef struct RGParentReg {
    const char *child;
    const char *parent;
} RGParentReg;

typedef struct RGEnum {
    uint32_t refs;
    char *type;
    char *variant;
    int32_t n;
    RGValue *payload;
    char **fields;
} RGEnum;

typedef struct RGEnumReg {
    const char *type;
    const char *variant;
    int32_t arity;
    const char **fields;
} RGEnumReg;

typedef struct RGFnVal {
    uint32_t refs;
    RGFn fn;
    int32_t arity;
    int32_t ncaps;
    RGValue *caps;
    char *name;
} RGFnVal;

typedef struct RGSignal {
    uint32_t refs;
    char *name;
    int32_t arity;
    int32_t nlisten;
    int32_t clisten;
    RGValue *listeners;
    int32_t *once;
    int64_t object_id;
} RGSignal;

static RGValue g_view_redraw;

typedef struct RGTypeSigReg {
    const char *type;
    const char *name;
    int32_t arity;
} RGTypeSigReg;

typedef struct RGDeferred {
    RGSignal *sig;
    RGValue *args;
    int32_t argc;
    struct RGDeferred *next;
} RGDeferred;

enum {
    RG_FUT_PENDING = 0,
    RG_FUT_READY = 1,
    RG_FUT_FAILED = 2
};

typedef struct RGFuture {
    uint32_t refs;
    int32_t state;
    RGValue result;
    RGValue error;
} RGFuture;

typedef struct RGTask {
    RGFn fn;
    RGValue *args;
    int32_t argc;
    RGFuture *fut;
    struct RGTask *next;
} RGTask;

typedef struct RGTimer {
    int64_t deadline_ms;
    RGFuture *fut;
    struct RGTimer *next;
} RGTimer;

typedef struct RGJoin {
    int32_t kind;
    int32_t done;
    int32_t n;
    RGFuture *out;
    RGFuture **ins;
    struct RGJoin *next;
} RGJoin;

typedef struct RGFrameJob {
    int64_t win_id;
    RGFuture *fut;
    struct RGFrameJob *next;
} RGFrameJob;

#define RG_UI_CLIP_MAX 16

typedef struct RGClip {
    int32_t x0;
    int32_t y0;
    int32_t x1;
    int32_t y1;
} RGClip;

typedef struct RGWin {
    int64_t id;
    int32_t alive;
    int32_t mapped;
    int32_t w;
    int32_t h;
    char *title;
    int32_t mx;
    int32_t my;
    int32_t down;
    int32_t click;
    int32_t rclick;
    int32_t keyp;
    int32_t scrollp;
    int32_t key_code;
    int32_t sdx;
    int32_t sdy;
    int32_t cursor;
    int32_t wheel_acc;
    char *key_text;
    int32_t nclips;
    RGClip clips[RG_UI_CLIP_MAX];
    int32_t fb_w;
    int32_t fb_h;
    uint32_t *fb;
    RGValue frame_fn;
    int32_t has_frame;
    int32_t needs_frame;
#if defined(_WIN32)
    HWND hwnd;
    int32_t dpi;
#elif defined(__APPLE__)
    void *hwnd;
#else
    unsigned long hwnd;
#endif
    struct RGWin *next;
} RGWin;

static RGTask *g_tasks_head;
static RGTask *g_tasks_tail;
static RGTimer *g_timers;
static RGJoin *g_joins;
static RGFrameJob *g_frames;
static RGWin *g_wins;
static int64_t g_next_win = 1;
static const char *g_clip = "";
static int32_t g_argc;
static char **g_argv;
static int32_t g_rng_seeded;
static uint64_t g_rng_state;
static RGSlotGet g_slot_get;
static RGSlotPut g_slot_put;
static RGSlotDel g_slot_del;
static RGGodotSignalFn g_godot_signal;
static RGGodotCallFn g_godot_call;
static RGGodotFnFn g_godot_fn;
static RGGodotValueFn g_godot_value;
static RGGodotEvalFn g_godot_eval;
static RGGodotPropFn g_godot_prop;
static int g_prop_depth;
static RGPrintFn g_print_fn;
static FILE *g_write_fp;

static void rg_die(const char *msg);

static void rg_clear(RGValue *v) {
    if (v == NULL) {
        return;
    }
    v->kind = RG_VOID;
    v->i = 0;
    v->p = NULL;
}

static RGStr *rg_str_hdr(const char *p) {
    if (p == NULL) {
        return NULL;
    }
    return (RGStr *) (void *) ((char *) p - offsetof(RGStr, data));
}

static char *rg_str_new(const char *s) {
    size_t n;
    RGStr *h;
    if (s == NULL) {
        s = "";
    }
    n = strlen(s);
    h = (RGStr *) malloc(offsetof(RGStr, data) + n + 1);
    if (h == NULL) {
        rg_die("out of memory");
    }
    h->refs = 1;
    memcpy(h->data, s, n + 1);
    return h->data;
}

static void rg_retain(const RGValue *v);
void rg_drop(RGValue *v);

void rg_set_void(RGValue *v) {
    if (v == NULL) {
        return;
    }
    rg_drop(v);
}

void rg_set_bool(RGValue *v, int32_t b) {
    if (v == NULL) {
        return;
    }
    rg_drop(v);
    v->kind = RG_BOOL;
    v->i = b ? 1 : 0;
    v->p = NULL;
}

void rg_set_int(RGValue *v, int64_t n) {
    if (v == NULL) {
        return;
    }
    rg_drop(v);
    v->kind = RG_INT;
    v->i = n;
    v->p = NULL;
}

void rg_set_float(RGValue *v, double x) {
    if (v == NULL) {
        return;
    }
    rg_drop(v);
    v->kind = RG_FLOAT;
    memcpy(&v->i, &x, sizeof(x));
    v->p = NULL;
}


static void rg_set_string_take(RGValue *v, char *s) {
    rg_set_string(v, s != NULL ? s : "");
    free(s);
}

void rg_set_string(RGValue *v, const char *s) {
    char *owned;
    if (v == NULL) {
        return;
    }
    owned = rg_str_new(s);
    rg_drop(v);
    v->kind = RG_STRING;
    v->i = 0;
    v->p = owned;
}

void rg_copy(RGValue *dst, const RGValue *src) {
    RGValue tmp;
    memset(&tmp, 0, sizeof(tmp));
    if (dst == NULL) {
        return;
    }
    if (src == NULL) {
        rg_set_void(dst);
        return;
    }
    if (dst == src) {
        return;
    }
    tmp = *src;
    rg_retain(&tmp);
    rg_drop(dst);
    *dst = tmp;
}

static void (*g_fatal_hook)(const char *msg);

void rg_set_fatal_hook(void (*hook)(const char *msg)) {
    g_fatal_hook = hook;
}

static void rg_die(const char *msg) {
    if (g_fatal_hook != NULL) {
        g_fatal_hook(msg != NULL ? msg : "runtime error");
        return;
    }
    fprintf(stderr, "%s\n", msg);
    exit(1);
}

static int g_thrown;
static int g_runtime_throw;
static RGValue g_exc;

void rg_throw(RGValue *v);
int32_t rg_has_throw(void);
void rg_catch(RGValue *dest);
void rg_check_uncaught(void);
static void rg_fail(const char *msg);

static RGArray *rg_alloc_array(int32_t n);
static void rg_set_array(RGValue *dest, RGArray *arr);

static RGArray *rg_as_array(const RGValue *v) {
    if (v == NULL || v->kind != RG_ARRAY || v->p == NULL) {
        return NULL;
    }
    return (RGArray *) (void *) v->p;
}

static RGRange *rg_as_range(const RGValue *v) {
    if (v == NULL || v->kind != RG_RANGE || v->p == NULL) {
        return NULL;
    }
    return (RGRange *) (void *) v->p;
}

static RGMap *rg_as_map(const RGValue *v) {
    if (v == NULL || v->kind != RG_MAP || v->p == NULL) {
        return NULL;
    }
    return (RGMap *) (void *) v->p;
}

static RGStruct *rg_as_struct(const RGValue *v) {
    if (v == NULL || v->kind != RG_STRUCT || v->p == NULL) {
        return NULL;
    }
    return (RGStruct *) (void *) v->p;
}

static RGMethodReg *g_methods;
static int32_t g_nmethods;
static int32_t g_cmethods;
static RGParentReg *g_parents;
static int32_t g_nparents;
static int32_t g_cparents;
static RGTypeSigReg *g_typesigs;
static int32_t g_ntypesigs;
static int32_t g_ctypesigs;
static RGSignal **g_gsigs;
static int32_t g_ngsigs;
static int32_t g_cgsigs;
static RGDeferred *g_deferred_head;
static RGDeferred *g_deferred_tail;
static int32_t g_emit_depth;
static RGEnumReg *g_enums;
static int32_t g_nenums;
static int32_t g_cenums;

static RGEnum *rg_as_enum(const RGValue *v) {
    if (v == NULL || v->kind != RG_ENUM || v->p == NULL) {
        return NULL;
    }
    return (RGEnum *) (void *) v->p;
}

static RGFnVal *rg_as_fn(const RGValue *v) {
    if (v == NULL || v->kind != RG_FN || v->p == NULL) {
        return NULL;
    }
    return (RGFnVal *) (void *) v->p;
}

static RGSignal *rg_as_signal(const RGValue *v) {
    if (v == NULL || v->kind != RG_SIGNAL || v->p == NULL) {
        return NULL;
    }
    return (RGSignal *) (void *) v->p;
}

static RGFuture *rg_as_future(const RGValue *v);

static void rg_retain_signal(RGSignal *sig) {
    if (sig != NULL) {
        sig->refs++;
    }
}

static void rg_retain_future(RGFuture *fut) {
    if (fut != NULL) {
        fut->refs++;
    }
}

static void rg_drop_n(RGValue *vals, int32_t n) {
    int32_t i;
    if (vals == NULL) {
        return;
    }
    for (i = 0; i < n; i++) {
        rg_drop(&vals[i]);
    }
}

static void rg_retain(const RGValue *v) {
    if (v == NULL || v->p == NULL) {
        return;
    }
    switch (v->kind) {
        case RG_STRING: {
            RGStr *h = rg_str_hdr(v->p);
            if (h != NULL) {
                h->refs++;
            }
            break;
        }
        case RG_ARRAY: {
            RGArray *arr = (RGArray *) (void *) v->p;
            arr->refs++;
            break;
        }
        case RG_RANGE: {
            RGRange *r = (RGRange *) (void *) v->p;
            r->refs++;
            break;
        }
        case RG_MAP: {
            RGMap *m = (RGMap *) (void *) v->p;
            m->refs++;
            break;
        }
        case RG_STRUCT: {
            RGStruct *s = (RGStruct *) (void *) v->p;
            s->refs++;
            break;
        }
        case RG_ENUM: {
            RGEnum *en = (RGEnum *) (void *) v->p;
            en->refs++;
            break;
        }
        case RG_FN: {
            RGFnVal *f = (RGFnVal *) (void *) v->p;
            f->refs++;
            break;
        }
        case RG_FUTURE: {
            RGFuture *fut = (RGFuture *) (void *) v->p;
            fut->refs++;
            break;
        }
        case RG_SIGNAL: {
            RGSignal *sig = (RGSignal *) (void *) v->p;
            sig->refs++;
            break;
        }
        default:
            break;
    }
}

void rg_zero(RGValue *v, int32_t n) {
    if (v == NULL || n <= 0) {
        return;
    }
    memset(v, 0, (size_t) n * sizeof(RGValue));
}

void rg_drop(RGValue *v) {
    uint8_t kind;
    const char *p;
    if (v == NULL) {
        return;
    }
    kind = v->kind;
    p = v->p;
    rg_clear(v);
    if (p == NULL) {
        return;
    }
    switch (kind) {
        case RG_STRING: {
            RGStr *h = rg_str_hdr(p);
            if (h != NULL && h->refs > 0) {
                h->refs--;
                if (h->refs == 0) {
                    free(h);
                }
            }
            break;
        }
        case RG_ARRAY: {
            RGArray *arr = (RGArray *) (void *) p;
            if (arr->refs > 0) {
                arr->refs--;
            }
            if (arr->refs == 0) {
                rg_drop_n(arr->items, arr->len);
                free(arr->items);
                free(arr);
            }
            break;
        }
        case RG_RANGE: {
            RGRange *r = (RGRange *) (void *) p;
            if (r->refs > 0) {
                r->refs--;
            }
            if (r->refs == 0) {
                free(r);
            }
            break;
        }
        case RG_MAP: {
            RGMap *m = (RGMap *) (void *) p;
            int32_t i;
            if (m->refs > 0) {
                m->refs--;
            }
            if (m->refs == 0) {
                for (i = 0; i < m->len; i++) {
                    free(m->entries[i].key);
                    rg_drop(&m->entries[i].value);
                }
                free(m->entries);
                free(m->index);
                free(m);
            }
            break;
        }
        case RG_STRUCT: {
            RGStruct *s = (RGStruct *) (void *) p;
            int32_t i;
            if (s->refs > 0) {
                s->refs--;
            }
            if (s->refs == 0) {
                for (i = 0; i < s->len; i++) {
                    free(s->fields != NULL ? s->fields[i] : NULL);
                    if (s->values != NULL) {
                        rg_drop(&s->values[i]);
                    }
                }
                free(s->fields);
                free(s->values);
                for (i = 0; i < s->nsigs; i++) {
                    free(s->sig_names != NULL ? s->sig_names[i] : NULL);
                    if (s->sigs != NULL && s->sigs[i] != NULL) {
                        RGValue tmp;
                        rg_clear(&tmp);
                        tmp.kind = RG_SIGNAL;
                        tmp.p = (const char *) s->sigs[i];
                        rg_drop(&tmp);
                    }
                }
                free(s->sig_names);
                free(s->sigs);
                free(s->name);
                free(s);
            }
            break;
        }
        case RG_ENUM: {
            RGEnum *en = (RGEnum *) (void *) p;
            int32_t i;
            if (en->refs > 0) {
                en->refs--;
            }
            if (en->refs == 0) {
                rg_drop_n(en->payload, en->n);
                free(en->payload);
                if (en->fields != NULL) {
                    for (i = 0; i < en->n; i++) {
                        free(en->fields[i]);
                    }
                }
                free(en->fields);
                free(en->type);
                free(en->variant);
                free(en);
            }
            break;
        }
        case RG_FN: {
            RGFnVal *f = (RGFnVal *) (void *) p;
            if (f->refs > 0) {
                f->refs--;
            }
            if (f->refs == 0) {
                rg_drop_n(f->caps, f->ncaps);
                free(f->caps);
                free(f->name);
                free(f);
            }
            break;
        }
        case RG_FUTURE: {
            RGFuture *fut = (RGFuture *) (void *) p;
            if (fut->refs > 0) {
                fut->refs--;
            }
            if (fut->refs == 0) {
                rg_drop(&fut->result);
                rg_drop(&fut->error);
                free(fut);
            }
            break;
        }
        case RG_SIGNAL: {
            RGSignal *sig = (RGSignal *) (void *) p;
            if (sig->refs > 0) {
                sig->refs--;
            }
            if (sig->refs == 0) {
                rg_drop_n(sig->listeners, sig->nlisten);
                free(sig->listeners);
                free(sig->once);
                free(sig->name);
                free(sig);
            }
            break;
        }
        default:
            break;
    }
}

static void rg_signal_method(RGValue *dest, RGValue *base, int32_t argc, const char *name);
static void rg_signal_emit_now(RGSignal *sig, RGValue *args, int32_t argc);
static void rg_signal_listen_remove(RGSignal *sig, const RGValue *fn);
static RGSignal *rg_struct_signal(RGStruct *s, const char *name);
static RGFuture *rg_as_future(const RGValue *v);
static RGFuture *rg_new_future(void);
static void rg_put_future(RGValue *dest, RGFuture *fut);
static void rg_drop_future_ptr(RGFuture *fut);
static void rg_future_cancel(RGFuture *fut);
static int32_t rg_ui_alive_id(int64_t id);
static void rg_ui_call(RGValue *dest, const char *name, RGValue *args, int32_t argc);
static int32_t rg_eq_op(const RGValue *a, const RGValue *b);
static char *rg_display_text(const RGValue *v);

static void rg_make_enum(RGValue *dest, const char *type, const char *variant, RGValue *base, int32_t argc);

static char *rg_strdup(const char *s) {
    if (s == NULL) {
        s = "";
    }
    size_t n = strlen(s);
    char *out = (char *) malloc(n + 1);
    if (out == NULL) {
        rg_die("out of memory");
    }
    memcpy(out, s, n + 1);
    return out;
}

void rg_throw(RGValue *v) {
    if (v == NULL) {
        return;
    }
    g_thrown = 1;
    g_runtime_throw = 0;
    rg_copy(&g_exc, v);
}

static void rg_fail(const char *msg) {
    RGValue err;
    memset(&err, 0, sizeof(err));
    if (g_thrown) {
        return;
    }
    rg_clear(&err);
    rg_set_string(&err, msg != NULL ? msg : "runtime error");
    g_thrown = 1;
    g_runtime_throw = 1;
    rg_copy(&g_exc, &err);
    rg_drop(&err);
}

int32_t rg_has_throw(void) {
    return g_thrown;
}

void rg_catch(RGValue *dest) {
    rg_copy(dest, &g_exc);
    g_thrown = 0;
    g_runtime_throw = 0;
    rg_drop(&g_exc);
}

void rg_check_uncaught(void) {
    const char *msg;
    if (!g_thrown) {
        return;
    }
    msg = g_exc.kind == RG_STRING && g_exc.p != NULL ? g_exc.p : "uncaught throw";
    if (g_runtime_throw) {
        fprintf(stderr, "%s\n", msg);
    } else {
        fprintf(stderr, "uncaught throw: %s\n", msg);
    }
    if (g_fatal_hook != NULL) {
        g_fatal_hook(msg);
        return;
    }
    exit(1);
}

static char *rg_strndup(const char *s, size_t n) {
    char *out;
    if (s == NULL) {
        s = "";
        n = 0;
    }
    out = (char *) malloc(n + 1);
    if (out == NULL) {
        rg_die("out of memory");
    }
    memcpy(out, s, n);
    out[n] = '\0';
    return out;
}

static uint32_t rg_hash_key(const char *key) {
    uint32_t h = 2166136261u;
    if (key == NULL) {
        return h;
    }
    for (; *key != '\0'; key++) {
        h ^= (unsigned char) *key;
        h *= 16777619u;
    }
    return h;
}

static void rg_map_reindex(RGMap *m) {
    int32_t cap = 8;
    int32_t i;
    if (m == NULL) {
        return;
    }
    while (cap < m->len * 2 + 1) {
        if (cap > (1 << 30)) {
            rg_die("out of memory");
        }
        cap *= 2;
    }
    free(m->index);
    m->index = (int32_t *) malloc((size_t) cap * sizeof(int32_t));
    if (m->index == NULL) {
        rg_die("out of memory");
    }
    m->index_cap = cap;
    for (i = 0; i < cap; i++) {
        m->index[i] = -1;
    }
    for (i = 0; i < m->len; i++) {
        uint32_t slot = rg_hash_key(m->entries[i].key) & (uint32_t) (cap - 1);
        while (m->index[slot] >= 0) {
            slot = (slot + 1) & (uint32_t) (cap - 1);
        }
        m->index[slot] = i;
    }
}

static RGMap *rg_alloc_map(int32_t cap) {
    RGMap *m = (RGMap *) malloc(sizeof(RGMap));
    if (m == NULL) {
        rg_die("out of memory");
    }
    m->refs = 1;
    m->len = 0;
    m->cap = cap < 0 ? 0 : cap;
    m->entries = NULL;
    m->index = NULL;
    m->index_cap = 0;
    if (m->cap > 0) {
        m->entries = (RGMapEntry *) calloc((size_t) m->cap, sizeof(RGMapEntry));
        if (m->entries == NULL) {
            rg_die("out of memory");
        }
    }
    return m;
}

static void rg_set_map(RGValue *dest, RGMap *m) {
    if (dest == NULL) {
        return;
    }
    rg_drop(dest);
    dest->kind = RG_MAP;
    dest->i = 0;
    dest->p = (const char *) m;
}

static void rg_map_reserve(RGMap *m, int32_t need) {
    if (m == NULL || need <= m->cap) {
        return;
    }
    int32_t cap = m->cap < 4 ? 4 : m->cap;
    while (cap < need) {
        if (cap > (1 << 30)) {
            rg_die("out of memory");
        }
        cap *= 2;
    }
    RGMapEntry *entries = (RGMapEntry *) realloc(m->entries, (size_t) cap * sizeof(RGMapEntry));
    if (entries == NULL) {
        rg_die("out of memory");
    }
    m->entries = entries;
    m->cap = cap;
}

static int32_t rg_map_find(const RGMap *m, const char *key) {
    uint32_t slot;
    int32_t seen;
    if (m == NULL || key == NULL) {
        return -1;
    }
    if (m->index == NULL || m->index_cap < 1) {
        for (int32_t i = 0; i < m->len; i++) {
            if (m->entries[i].key != NULL && strcmp(m->entries[i].key, key) == 0) {
                return i;
            }
        }
        return -1;
    }
    slot = rg_hash_key(key) & (uint32_t) (m->index_cap - 1);
    for (seen = 0; seen < m->index_cap; seen++) {
        int32_t i = m->index[slot];
        if (i < 0) {
            return -1;
        }
        if (m->entries[i].key != NULL && strcmp(m->entries[i].key, key) == 0) {
            return i;
        }
        slot = (slot + 1) & (uint32_t) (m->index_cap - 1);
    }
    return -1;
}

static void rg_map_put(RGMap *m, const char *key, const RGValue *val) {
    int32_t i = rg_map_find(m, key);
    if (i >= 0) {
        rg_copy(&m->entries[i].value, val);
        return;
    }
    rg_map_reserve(m, m->len + 1);
    m->entries[m->len].key = rg_strdup(key);
    rg_clear(&m->entries[m->len].value);
    rg_copy(&m->entries[m->len].value, val);
    m->len++;
    rg_map_reindex(m);
}

static const char *rg_method_key(const RGValue *v, char *buf, size_t n) {
    if (v == NULL) {
        rg_fail("map key must be String");
        return "";
    }
    if (v->kind == RG_STRING) {
        return v->p != NULL ? v->p : "";
    }
    if (v->kind == RG_INT) {
        snprintf(buf, n, "%lld", (long long) v->i);
        return buf;
    }
    if (v->kind == RG_BOOL) {
        return v->i ? "true" : "false";
    }
    rg_fail("map key must be String");
    return "";
}

static RGArray *rg_array_reserve(RGArray *arr, int32_t need) {
    RGValue *items;
    int32_t cap;
    if (arr == NULL) {
        arr = rg_alloc_array(0);
    }
    if (need <= arr->cap) {
        return arr;
    }
    cap = arr->cap < 4 ? 4 : arr->cap;
    while (cap < need) {
        if (cap > (1 << 30)) {
            rg_die("out of memory");
        }
        cap *= 2;
    }
    items = (RGValue *) realloc(arr->items, (size_t) cap * sizeof(RGValue));
    if (items == NULL) {
        rg_die("out of memory");
    }
    if (cap > arr->cap) {
        memset(items + arr->cap, 0, (size_t) (cap - arr->cap) * sizeof(RGValue));
    }
    arr->items = items;
    arr->cap = cap;
    return arr;
}

static RGArray *rg_array_push(RGArray *arr, const RGValue *v) {
    arr = rg_array_reserve(arr, (arr == NULL ? 0 : arr->len) + 1);
    rg_copy(&arr->items[arr->len], v);
    arr->len++;
    return arr;
}

static void rg_key_missing(const char *key) {
    char msg[512];
    snprintf(msg, sizeof(msg), "key '%s' not found", key != NULL ? key : "");
    rg_fail(msg);
}

static RGArray *rg_alloc_array(int32_t n) {
    RGArray *arr;
    if (n < 0) {
        n = 0;
    }
    arr = (RGArray *) malloc(sizeof(RGArray));
    if (arr == NULL) {
        rg_die("out of memory");
    }
    arr->refs = 1;
    arr->len = n;
    arr->cap = n;
    arr->items = NULL;
    if (n > 0) {
        arr->items = (RGValue *) calloc((size_t) n, sizeof(RGValue));
        if (arr->items == NULL) {
            rg_die("out of memory");
        }
    }
    return arr;
}

static void rg_set_array(RGValue *dest, RGArray *arr) {
    if (dest == NULL) {
        return;
    }
    rg_drop(dest);
    dest->kind = RG_ARRAY;
    dest->i = 0;
    dest->p = (const char *) arr;
}

static void rg_index_oob(int64_t i) {
    char msg[64];
    snprintf(msg, sizeof(msg), "index %lld out of bounds", (long long) i);
    rg_fail(msg);
}

static double rg_f64(const RGValue *v) {
    if (v->kind == RG_FLOAT) {
        double x;
        memcpy(&x, &v->i, sizeof(x));
        return x;
    }
    return (double) v->i;
}

static int rg_numeric(const RGValue *v) {
    return v != NULL && (v->kind == RG_INT || v->kind == RG_FLOAT);
}

static int rg_utf8_next(const unsigned char **p, const unsigned char *end, uint32_t *cp) {
    unsigned char c;
    uint32_t u;
    int n;
    int i;
    if (*p >= end) {
        return 0;
    }
    c = **p;
    if (c < 0x80) {
        *cp = c;
        *p += 1;
        return 1;
    }
    if ((c & 0xE0) == 0xC0) {
        u = c & 0x1F;
        n = 1;
    } else if ((c & 0xF0) == 0xE0) {
        u = c & 0x0F;
        n = 2;
    } else if ((c & 0xF8) == 0xF0) {
        u = c & 0x07;
        n = 3;
    } else {
        *cp = 0xFFFD;
        *p += 1;
        return 1;
    }
    if (*p + n >= end) {
        *cp = 0xFFFD;
        *p += 1;
        return 1;
    }
    for (i = 1; i <= n; i++) {
        unsigned char cc = (*p)[i];
        if ((cc & 0xC0) != 0x80) {
            *cp = 0xFFFD;
            *p += 1;
            return 1;
        }
        u = (u << 6) | (cc & 0x3F);
    }
    *p += n + 1;
    *cp = u;
    return 1;
}

static int rg_utf8_valid(const unsigned char *s, size_t n) {
    size_t i = 0;
    if (s == NULL) {
        return n == 0;
    }
    while (i < n) {
        unsigned char c = s[i];
        size_t need;
        uint32_t cp;
        size_t j;
        if (c < 0x80) {
            i += 1;
            continue;
        }
        if ((c & 0xE0) == 0xC0) {
            need = 1;
            cp = c & 0x1F;
            if (c < 0xC2) {
                return 0;
            }
        } else if ((c & 0xF0) == 0xE0) {
            need = 2;
            cp = c & 0x0F;
        } else if ((c & 0xF8) == 0xF0) {
            need = 3;
            cp = c & 0x07;
            if (c > 0xF4) {
                return 0;
            }
        } else {
            return 0;
        }
        if (i + need >= n) {
            return 0;
        }
        for (j = 1; j <= need; j++) {
            unsigned char cc = s[i + j];
            if ((cc & 0xC0) != 0x80) {
                return 0;
            }
            cp = (cp << 6) | (cc & 0x3F);
        }
        if (need == 2 && cp < 0x800) {
            return 0;
        }
        if (need == 3 && cp < 0x10000) {
            return 0;
        }
        if (cp >= 0xD800 && cp <= 0xDFFF) {
            return 0;
        }
        if (cp > 0x10FFFF) {
            return 0;
        }
        i += need + 1;
    }
    return 1;
}

static uint16_t *rg_utf16_units(const char *s, size_t *nunits) {
    const unsigned char *p;
    const unsigned char *end;
    size_t cap = 8;
    size_t n = 0;
    uint16_t *units;
    uint32_t cp;
    if (s == NULL) {
        s = "";
    }
    units = (uint16_t *) malloc(cap * sizeof(uint16_t));
    if (units == NULL) {
        rg_die("out of memory");
    }
    p = (const unsigned char *) s;
    end = p + strlen(s);
    while (rg_utf8_next(&p, end, &cp)) {
        if (n + 2 > cap) {
            uint16_t *grown;
            cap *= 2;
            grown = (uint16_t *) realloc(units, cap * sizeof(uint16_t));
            if (grown == NULL) {
                free(units);
                rg_die("out of memory");
            }
            units = grown;
        }
        if (cp <= 0xFFFF) {
            units[n++] = (uint16_t) cp;
        } else {
            cp -= 0x10000;
            units[n++] = (uint16_t) (0xD800 + (cp >> 10));
            units[n++] = (uint16_t) (0xDC00 + (cp & 0x3FF));
        }
    }
    *nunits = n;
    return units;
}

static int64_t rg_utf16_len(const char *s) {
    size_t n = 0;
    uint16_t *units = rg_utf16_units(s, &n);
    free(units);
    return (int64_t) n;
}

static size_t rg_utf16_encode_unit(uint16_t u, char *out) {
    if (u >= 0xD800 && u <= 0xDFFF) {
        out[0] = (char) 0xEF;
        out[1] = (char) 0xBF;
        out[2] = (char) 0xBD;
        return 3;
    }
    if (u <= 0x7F) {
        out[0] = (char) u;
        return 1;
    }
    if (u <= 0x7FF) {
        out[0] = (char) (0xC0 | (u >> 6));
        out[1] = (char) (0x80 | (u & 0x3F));
        return 2;
    }
    out[0] = (char) (0xE0 | (u >> 12));
    out[1] = (char) (0x80 | ((u >> 6) & 0x3F));
    out[2] = (char) (0x80 | (u & 0x3F));
    return 3;
}

static char *rg_utf16_from_units(const uint16_t *units, size_t n) {
    size_t i = 0;
    size_t len = 0;
    char *out;
    char tmp[4];
    while (i < n) {
        uint16_t u = units[i];
        if (u >= 0xD800 && u <= 0xDBFF && i + 1 < n && units[i + 1] >= 0xDC00 && units[i + 1] <= 0xDFFF) {
            len += 4;
            i += 2;
        } else {
            len += rg_utf16_encode_unit(u, tmp);
            i += 1;
        }
    }
    out = (char *) malloc(len + 1);
    if (out == NULL) {
        rg_die("out of memory");
    }
    i = 0;
    len = 0;
    while (i < n) {
        uint16_t u = units[i];
        if (u >= 0xD800 && u <= 0xDBFF && i + 1 < n && units[i + 1] >= 0xDC00 && units[i + 1] <= 0xDFFF) {
            uint32_t cp = 0x10000 + (((uint32_t) (u - 0xD800) << 10) | (uint32_t) (units[i + 1] - 0xDC00));
            out[len++] = (char) (0xF0 | (cp >> 18));
            out[len++] = (char) (0x80 | ((cp >> 12) & 0x3F));
            out[len++] = (char) (0x80 | ((cp >> 6) & 0x3F));
            out[len++] = (char) (0x80 | (cp & 0x3F));
            i += 2;
        } else {
            len += rg_utf16_encode_unit(u, out + len);
            i += 1;
        }
    }
    out[len] = '\0';
    return out;
}

static char *rg_utf16_index_char(const char *s, int64_t index) {
    size_t n = 0;
    uint16_t *units = rg_utf16_units(s, &n);
    char *out;
    if (index < 0 || (uint64_t) index >= n) {
        free(units);
        return NULL;
    }
    out = rg_utf16_from_units(&units[(size_t) index], 1);
    free(units);
    return out;
}

static char *rg_utf16_slice(const char *s, int64_t start, int64_t end) {
    size_t n = 0;
    uint16_t *units = rg_utf16_units(s, &n);
    int64_t len = (int64_t) n;
    char *out;
    if (start < 0) {
        start = 0;
    }
    if (start > len) {
        start = len;
    }
    if (end < 0) {
        end = 0;
    }
    if (end > len) {
        end = len;
    }
    if (end < start) {
        end = start;
    }
    out = rg_utf16_from_units(units + start, (size_t) (end - start));
    free(units);
    return out;
}

static int64_t rg_utf16_cmp(const char *a, const char *b) {
    size_t na = 0;
    size_t nb = 0;
    uint16_t *ua;
    uint16_t *ub;
    size_t i;
    size_t n;
    ua = rg_utf16_units(a, &na);
    ub = rg_utf16_units(b, &nb);
    n = na < nb ? na : nb;
    for (i = 0; i < n; i++) {
        if (ua[i] < ub[i]) {
            free(ua);
            free(ub);
            return -1;
        }
        if (ua[i] > ub[i]) {
            free(ua);
            free(ub);
            return 1;
        }
    }
    free(ua);
    free(ub);
    if (na < nb) {
        return -1;
    }
    if (na > nb) {
        return 1;
    }
    return 0;
}

static int64_t rg_utf16_find(const char *hay, const char *needle) {
    const char *hit;
    const unsigned char *p;
    const unsigned char *end;
    uint32_t cp;
    int64_t n = 0;
    if (hay == NULL) {
        hay = "";
    }
    if (needle == NULL) {
        needle = "";
    }
    hit = strstr(hay, needle);
    if (hit == NULL) {
        return -1;
    }
    p = (const unsigned char *) hay;
    end = (const unsigned char *) hit;
    while (p < end && rg_utf8_next(&p, end, &cp)) {
        n += cp > 0xFFFF ? 2 : 1;
    }
    return n;
}

static int rg_num_eq(double a, double b) {
    return a == b || fabs(a - b) < 1e-9;
}

int32_t rg_truthy(const RGValue *v) {
    if (v == NULL) {
        return 0;
    }
    switch (v->kind) {
        case RG_BOOL:
        case RG_INT:
            return v->i != 0;
        case RG_FLOAT:
            return rg_f64(v) != 0.0;
        case RG_STRING:
            return v->p != NULL && v->p[0] != '\0';
        case RG_VOID:
            return 0;
        default:
            return 1;
    }
}

typedef struct RGSeen {
    const void **items;
    int32_t n;
    int32_t cap;
} RGSeen;

static int32_t rg_seen_add(RGSeen *seen, const void *p) {
    int32_t i;
    if (p == NULL || seen == NULL) {
        return 1;
    }
    for (i = 0; i < seen->n; i++) {
        if (seen->items[i] == p) {
            return 0;
        }
    }
    if (seen->n >= seen->cap) {
        int32_t cap = seen->cap < 8 ? 8 : seen->cap * 2;
        const void **next = (const void **) realloc(seen->items, (size_t) cap * sizeof(const void *));
        if (next == NULL) {
            return 0;
        }
        seen->items = next;
        seen->cap = cap;
    }
    seen->items[seen->n++] = p;
    return 1;
}

static void rg_seen_remove(RGSeen *seen, const void *p) {
    int32_t i;
    if (p == NULL || seen == NULL) {
        return;
    }
    for (i = seen->n - 1; i >= 0; i--) {
        if (seen->items[i] == p) {
            seen->items[i] = seen->items[seen->n - 1];
            seen->n--;
            return;
        }
    }
}

typedef struct RGEqSeen {
    uintptr_t *a;
    uintptr_t *b;
    int32_t n;
    int32_t cap;
} RGEqSeen;

static int32_t rg_eq_pair_seen(RGEqSeen *seen, const void *pa, const void *pb) {
    uintptr_t a = (uintptr_t) pa;
    uintptr_t b = (uintptr_t) pb;
    uintptr_t lo = a <= b ? a : b;
    uintptr_t hi = a <= b ? b : a;
    int32_t i;
    if (seen == NULL) {
        return 0;
    }
    for (i = 0; i < seen->n; i++) {
        if (seen->a[i] == lo && seen->b[i] == hi) {
            return 1;
        }
    }
    if (seen->n >= seen->cap) {
        int32_t cap = seen->cap < 8 ? 8 : seen->cap * 2;
        uintptr_t *next_a = (uintptr_t *) realloc(seen->a, (size_t) cap * sizeof(uintptr_t));
        uintptr_t *next_b;
        if (next_a == NULL) {
            return 1;
        }
        seen->a = next_a;
        next_b = (uintptr_t *) realloc(seen->b, (size_t) cap * sizeof(uintptr_t));
        if (next_b == NULL) {
            return 1;
        }
        seen->b = next_b;
        seen->cap = cap;
    }
    seen->a[seen->n] = lo;
    seen->b[seen->n] = hi;
    seen->n++;
    return 0;
}

static int32_t rg_eq_seen(const RGValue *a, const RGValue *b, RGEqSeen *seen);

static int32_t rg_eq(const RGValue *a, const RGValue *b) {
    RGEqSeen seen;
    memset(&seen, 0, sizeof(seen));
    int32_t same;
    same = rg_eq_seen(a, b, &seen);
    free(seen.a);
    free(seen.b);
    return same;
}

static int32_t rg_eq_seen(const RGValue *a, const RGValue *b, RGEqSeen *seen) {
    if (a == NULL || b == NULL) {
        return a == b;
    }
    if (rg_numeric(a) && rg_numeric(b) && a->kind != b->kind) {
        return rg_num_eq(rg_f64(a), rg_f64(b));
    }
    if (a->kind != b->kind) {
        return 0;
    }
    switch (a->kind) {
        case RG_VOID:
            return 1;
        case RG_BOOL:
        case RG_INT:
            return a->i == b->i;
        case RG_FLOAT:
            return rg_num_eq(rg_f64(a), rg_f64(b));
        case RG_STRING: {
            const char *as = a->p != NULL ? a->p : "";
            const char *bs = b->p != NULL ? b->p : "";
            return strcmp(as, bs) == 0;
        }
        case RG_RANGE: {
            RGRange *ra = rg_as_range(a);
            RGRange *rb = rg_as_range(b);
            if (ra == NULL || rb == NULL) {
                return ra == rb && a->i == b->i;
            }
            return a->i == b->i && ra->end == rb->end && ra->inclusive == rb->inclusive;
        }
        case RG_ARRAY: {
            RGArray *aa = rg_as_array(a);
            RGArray *bb = rg_as_array(b);
            if (aa == bb) {
                return 1;
            }
            if (aa == NULL || bb == NULL || aa->len != bb->len) {
                return 0;
            }
            if (rg_eq_pair_seen(seen, aa, bb)) {
                return 1;
            }
            for (int32_t i = 0; i < aa->len; i++) {
                if (!rg_eq_seen(&aa->items[i], &bb->items[i], seen)) {
                    return 0;
                }
            }
            return 1;
        }
        case RG_MAP: {
            RGMap *ma = rg_as_map(a);
            RGMap *mb = rg_as_map(b);
            if (ma == mb) {
                return 1;
            }
            if (ma == NULL || mb == NULL || ma->len != mb->len) {
                return 0;
            }
            if (rg_eq_pair_seen(seen, ma, mb)) {
                return 1;
            }
            for (int32_t i = 0; i < ma->len; i++) {
                const char *key = ma->entries[i].key != NULL ? ma->entries[i].key : "";
                int32_t j = rg_map_find(mb, key);
                if (j < 0 || !rg_eq_seen(&ma->entries[i].value, &mb->entries[j].value, seen)) {
                    return 0;
                }
            }
            return 1;
        }
        case RG_STRUCT: {
            RGStruct *sa = rg_as_struct(a);
            RGStruct *sb = rg_as_struct(b);
            if (sa == sb) {
                return 1;
            }
            if (sa == NULL || sb == NULL || sa->len != sb->len) {
                return 0;
            }
            const char *na = sa->name != NULL ? sa->name : "";
            const char *nb = sb->name != NULL ? sb->name : "";
            if (strcmp(na, nb) != 0) {
                return 0;
            }
            if (rg_eq_pair_seen(seen, sa, sb)) {
                return 1;
            }
            for (int32_t i = 0; i < sa->len; i++) {
                const char *key = sa->fields != NULL && sa->fields[i] != NULL ? sa->fields[i] : "";
                int32_t j = -1;
                for (int32_t k = 0; k < sb->len; k++) {
                    const char *ok = sb->fields != NULL && sb->fields[k] != NULL ? sb->fields[k] : "";
                    if (strcmp(key, ok) == 0) {
                        j = k;
                        break;
                    }
                }
                if (j < 0 || !rg_eq_seen(&sa->values[i], &sb->values[j], seen)) {
                    return 0;
                }
            }
            return 1;
        }
        case RG_ENUM_TYPE: {
            const char *as = a->p != NULL ? a->p : "";
            const char *bs = b->p != NULL ? b->p : "";
            return strcmp(as, bs) == 0;
        }
        case RG_ENUM: {
            RGEnum *ea = rg_as_enum(a);
            RGEnum *eb = rg_as_enum(b);
            if (ea == eb) {
                return 1;
            }
            if (ea == NULL || eb == NULL || ea->n != eb->n) {
                return 0;
            }
            const char *ta = ea->type != NULL ? ea->type : "";
            const char *tb = eb->type != NULL ? eb->type : "";
            const char *va = ea->variant != NULL ? ea->variant : "";
            const char *vb = eb->variant != NULL ? eb->variant : "";
            if (strcmp(ta, tb) != 0 || strcmp(va, vb) != 0) {
                return 0;
            }
            for (int32_t i = 0; i < ea->n; i++) {
                if (!rg_eq_seen(&ea->payload[i], &eb->payload[i], seen)) {
                    return 0;
                }
            }
            return 1;
        }
        case RG_FN: {
            RGFnVal *fa = rg_as_fn(a);
            RGFnVal *fb = rg_as_fn(b);
            if (fa == NULL || fb == NULL) {
                return fa == fb;
            }
            if (fa->ncaps > 0 || fb->ncaps > 0) {
                return fa == fb;
            }
            if (fa->name != NULL && fa->name[0] != '\0' && fb->name != NULL && fb->name[0] != '\0') {
                return strcmp(fa->name, fb->name) == 0;
            }
            return fa->fn == fb->fn && fa->arity == fb->arity;
        }
        case RG_FUTURE:
        case RG_SIGNAL:
            return a->p == b->p;
        default:
            return 0;
    }
}

static void rg_num_text(const RGValue *v, char *buf, size_t n) {
    if (v != NULL && v->kind == RG_INT) {
        snprintf(buf, n, "%lld", (long long) v->i);
        return;
    }
    double x = 0;
    if (v != NULL) {
        memcpy(&x, &v->i, sizeof(x));
    }
    if (x == (double) (long long) x) {
        snprintf(buf, n, "%lld", (long long) x);
    } else {
        snprintf(buf, n, "%g", x);
    }
}

void rg_bin(RGValue *dest, const RGValue *a, const RGValue *b, int32_t op) {
    if (dest == NULL || a == NULL || b == NULL) {
        rg_fail("operands must be numbers");
        return;
    }
    if (op == RG_BIN_ADD && ((a->kind == RG_STRING && (b->kind == RG_STRING || b->kind == RG_INT || b->kind == RG_FLOAT))
            || ((a->kind == RG_INT || a->kind == RG_FLOAT) && b->kind == RG_STRING))) {
        char num[64];
        const char *as;
        const char *bs;
        size_t n;
        char *out;
        if (a->kind == RG_STRING) {
            as = a->p != NULL ? a->p : "";
        } else {
            rg_num_text(a, num, sizeof(num));
            as = num;
        }
        if (b->kind == RG_STRING) {
            bs = b->p != NULL ? b->p : "";
        } else {
            rg_num_text(b, num, sizeof(num));
            bs = num;
        }
        n = strlen(as) + strlen(bs);
        out = (char *) malloc(n + 1);
        if (out == NULL) {
            rg_die("out of memory");
        }
        memcpy(out, as, strlen(as));
        memcpy(out + strlen(as), bs, strlen(bs) + 1);
        rg_set_string_take(dest, out);
        return;
    }
    if (op == RG_BIN_EQ) {
        rg_set_bool(dest, rg_eq_op(a, b));
        return;
    }
    if (op == RG_BIN_NE) {
        rg_set_bool(dest, !rg_eq_op(a, b));
        return;
    }
    if (!rg_numeric(a) || !rg_numeric(b)) {
        if (g_godot_eval != NULL && g_godot_eval(op, 0, a, b, dest)) {
            return;
        }
        rg_fail("operands must be numbers");
        return;
    }
    int both_int = a->kind == RG_INT && b->kind == RG_INT;
    if (both_int) {
        int64_t x = a->i;
        int64_t y = b->i;
        int64_t z;
        switch (op) {
            case RG_BIN_ADD:
                if (__builtin_add_overflow(x, y, &z)) {
                    rg_fail("integer overflow");
                    return;
                }
                rg_set_int(dest, z);
                return;
            case RG_BIN_SUB:
                if (__builtin_sub_overflow(x, y, &z)) {
                    rg_fail("integer overflow");
                    return;
                }
                rg_set_int(dest, z);
                return;
            case RG_BIN_MUL:
                if (__builtin_mul_overflow(x, y, &z)) {
                    rg_fail("integer overflow");
                    return;
                }
                rg_set_int(dest, z);
                return;
            case RG_BIN_DIV:
                if (y == 0) {
                    rg_fail("division by zero");
                    return;
                }
                if (x == INT64_MIN && y == -1) {
                    rg_fail("integer overflow");
                    return;
                }
                rg_set_int(dest, x / y);
                return;
            case RG_BIN_MOD:
                if (y == 0) {
                    rg_fail("modulo by zero");
                    return;
                }
                if (x == INT64_MIN && y == -1) {
                    rg_fail("integer overflow");
                    return;
                }
                rg_set_int(dest, x % y);
                return;
            case RG_BIN_LT:
                rg_set_bool(dest, x < y);
                return;
            case RG_BIN_GT:
                rg_set_bool(dest, x > y);
                return;
            case RG_BIN_LE:
                rg_set_bool(dest, x <= y);
                return;
            case RG_BIN_GE:
                rg_set_bool(dest, x >= y);
                return;
            case RG_BIN_SHL:
                if (y < 0 || y >= 64) {
                    rg_fail("shift out of range");
                    return;
                }
                rg_set_int(dest, (int64_t) ((uint64_t) x << (uint64_t) y));
                return;
            case RG_BIN_SHR:
                if (y < 0 || y >= 64) {
                    rg_fail("shift out of range");
                    return;
                }
                rg_set_int(dest, x >> y);
                return;
            case RG_BIN_BIT_AND:
                rg_set_int(dest, x & y);
                return;
            case RG_BIN_BIT_XOR:
                rg_set_int(dest, x ^ y);
                return;
            case RG_BIN_BIT_OR:
                rg_set_int(dest, x | y);
                return;
            default:
                rg_fail("unknown operator");
                return;
        }
    }
    if (op == RG_BIN_SHL || op == RG_BIN_SHR || op == RG_BIN_BIT_AND || op == RG_BIN_BIT_XOR || op == RG_BIN_BIT_OR) {
        rg_fail("bitwise operators need Int");
        return;
    }
    double x = rg_f64(a);
    double y = rg_f64(b);
    switch (op) {
        case RG_BIN_ADD:
            rg_set_float(dest, x + y);
            return;
        case RG_BIN_SUB:
            rg_set_float(dest, x - y);
            return;
        case RG_BIN_MUL:
            rg_set_float(dest, x * y);
            return;
        case RG_BIN_DIV:
            if (y == 0.0) {
                rg_fail("division by zero");
                return;
            }
            rg_set_float(dest, x / y);
            return;
        case RG_BIN_MOD:
            if (y == 0.0) {
                rg_fail("modulo by zero");
                return;
            }
            rg_set_float(dest, fmod(x, y));
            return;
        case RG_BIN_LT:
            rg_set_bool(dest, x < y);
            return;
        case RG_BIN_GT:
            rg_set_bool(dest, x > y);
            return;
        case RG_BIN_LE:
            rg_set_bool(dest, x <= y);
            return;
        case RG_BIN_GE:
            rg_set_bool(dest, x >= y);
            return;
        default:
            rg_fail("unknown operator");
            return;
    }
}

void rg_unary(RGValue *dest, const RGValue *src, int32_t op) {
    if (dest == NULL || src == NULL) {
        rg_fail("unary '-' expects a number");
        return;
    }
    if (op == RG_UN_NEG) {
        if (src->kind == RG_FLOAT) {
            rg_set_float(dest, -rg_f64(src));
            return;
        }
        if (src->kind != RG_INT) {
            if (g_godot_eval != NULL && g_godot_eval(op, 1, src, NULL, dest)) {
                return;
            }
            rg_fail("unary '-' expects a number");
            return;
        }
        if (src->i == INT64_MIN) {
            rg_fail("integer overflow");
            return;
        }
        rg_set_int(dest, -src->i);
        return;
    }
    if (op == RG_UN_BIT_NOT) {
        if (src->kind != RG_INT) {
            rg_fail("bitwise not needs Int");
            return;
        }
        rg_set_int(dest, ~src->i);
        return;
    }
    rg_set_bool(dest, !rg_truthy(src));
}

void rg_array(RGValue *dest, RGValue *base, int32_t argc) {
    if (dest == NULL) {
        return;
    }
    if (argc < 0) {
        argc = 0;
    }
    RGArray *arr = rg_alloc_array(argc);
    for (int32_t i = 0; i < argc; i++) {
        rg_copy(&arr->items[i], base != NULL ? &base[i] : NULL);
    }
    rg_set_array(dest, arr);
}

void rg_range(RGValue *dest, const RGValue *start, const RGValue *end, int32_t inclusive) {
    if (dest == NULL) {
        return;
    }
    if (start == NULL || start->kind != RG_INT) {
        rg_fail("range start must be Int");
        return;
    }
    if (end == NULL || end->kind != RG_INT) {
        rg_fail("range end must be Int");
        return;
    }
    RGRange *r = (RGRange *) malloc(sizeof(RGRange));
    if (r == NULL) {
        rg_die("out of memory");
    }
    r->refs = 1;
    r->end = end->i;
    r->inclusive = inclusive ? 1 : 0;
    rg_drop(dest);
    dest->kind = RG_RANGE;
    dest->i = start->i;
    dest->p = (const char *) r;
}

void rg_index_get(RGValue *dest, const RGValue *obj, const RGValue *idx) {
    if (dest == NULL) {
        return;
    }
    if (obj != NULL && obj->kind == RG_MAP) {
        if (idx == NULL || idx->kind != RG_STRING) {
            rg_fail("map key must be String");
            return;
        }
        const char *key = idx->p != NULL ? idx->p : "";
        RGMap *m = rg_as_map(obj);
        int32_t i = rg_map_find(m, key);
        if (i < 0) {
            rg_key_missing(key);
            return;
        }
        rg_copy(dest, &m->entries[i].value);
        return;
    }
    if (obj != NULL && obj->kind == RG_ARRAY) {
        if (idx == NULL || idx->kind != RG_INT) {
            rg_fail("index must be Int");
            return;
        }
        if (idx->i < 0) {
            rg_index_oob(idx->i);
            return;
        }
        RGArray *arr = rg_as_array(obj);
        if (arr == NULL || idx->i >= arr->len) {
            rg_index_oob(idx->i);
            return;
        }
        rg_copy(dest, &arr->items[(int32_t) idx->i]);
        return;
    }
    if (obj != NULL && obj->kind == RG_STRING) {
        char *ch;
        if (idx == NULL || idx->kind != RG_INT) {
            rg_fail("index must be Int");
            return;
        }
        if (idx->i < 0) {
            rg_index_oob(idx->i);
            return;
        }
        ch = rg_utf16_index_char(obj->p != NULL ? obj->p : "", idx->i);
        if (ch == NULL) {
            rg_index_oob(idx->i);
            return;
        }
        rg_set_string_take(dest, ch);
        return;
    }
    rg_fail("cannot index value");
}

void rg_index_set(RGValue *obj, const RGValue *idx, const RGValue *value) {
    if (obj != NULL && obj->kind == RG_MAP) {
        RGMap *m = rg_as_map(obj);
        if (m == NULL) {
            rg_fail("cannot assign to value");
            return;
        }
        if (idx == NULL || idx->kind != RG_STRING) {
            rg_fail("map key must be String");
            return;
        }
        rg_map_put(m, idx->p != NULL ? idx->p : "", value);
        return;
    }
    if (obj == NULL || obj->kind != RG_ARRAY) {
        rg_fail("cannot assign to value");
        return;
    }
    RGArray *arr = rg_as_array(obj);
    if (arr == NULL) {
        rg_fail("cannot assign to value");
        return;
    }
    if (idx == NULL || idx->kind != RG_INT || idx->i < 0 || idx->i >= arr->len) {
        rg_index_oob(idx != NULL && idx->kind == RG_INT ? idx->i : -1);
        return;
    }
    rg_copy(&arr->items[(int32_t) idx->i], value);
}

void rg_iter_items(RGValue *dest, const RGValue *iter) {
    if (dest == NULL) {
        return;
    }
    if (iter != NULL && iter->kind == RG_ARRAY) {
        RGArray *src = rg_as_array(iter);
        int32_t n = src == NULL ? 0 : src->len;
        RGArray *arr = rg_alloc_array(n);
        for (int32_t i = 0; i < n; i++) {
            rg_copy(&arr->items[i], &src->items[i]);
        }
        rg_set_array(dest, arr);
        return;
    }
    if (iter != NULL && iter->kind == RG_MAP) {
        RGMap *m = rg_as_map(iter);
        int32_t n = m == NULL ? 0 : m->len;
        RGArray *arr = rg_alloc_array(n);
        for (int32_t i = 0; i < n; i++) {
            rg_set_string(&arr->items[i], m->entries[i].key);
        }
        rg_set_array(dest, arr);
        return;
    }
    if (iter != NULL && iter->kind == RG_STRING) {
        const char *s = iter->p != NULL ? iter->p : "";
        size_t n = 0;
        uint16_t *units = rg_utf16_units(s, &n);
        RGArray *arr;
        size_t i;
        if (n > RG_MAX_RANGE) {
            free(units);
            rg_fail("range too large");
            return;
        }
        arr = rg_alloc_array((int32_t) n);
        for (i = 0; i < n; i++) {
            rg_set_string_take(&arr->items[i], rg_utf16_from_units(&units[i], 1));
        }
        free(units);
        rg_set_array(dest, arr);
        return;
    }
    if (iter != NULL && iter->kind == RG_INT) {
        if (iter->i <= 0) {
            rg_set_array(dest, rg_alloc_array(0));
            return;
        }
        if (iter->i > RG_MAX_RANGE) {
            rg_fail("range too large");
            return;
        }
        int32_t n = (int32_t) iter->i;
        RGArray *arr = rg_alloc_array(n);
        for (int32_t i = 0; i < n; i++) {
            rg_set_int(&arr->items[i], i);
        }
        rg_set_array(dest, arr);
        return;
    }
    if (iter != NULL && iter->kind == RG_RANGE) {
        RGRange *r = rg_as_range(iter);
        if (r == NULL) {
            rg_fail("cannot iterate over value");
            return;
        }
        int32_t n = 0;
        if (r->inclusive) {
            for (int64_t x = iter->i; x <= r->end; x++) {
                n++;
                if (n > RG_MAX_RANGE) {
                    rg_fail("range too large");
                    return;
                }
                if (x == INT64_MAX) {
                    break;
                }
            }
        } else {
            for (int64_t x = iter->i; x < r->end; x++) {
                n++;
                if (n > RG_MAX_RANGE) {
                    rg_fail("range too large");
                    return;
                }
            }
        }
        RGArray *arr = rg_alloc_array(n);
        int32_t i = 0;
        if (r->inclusive) {
            for (int64_t x = iter->i; x <= r->end && i < n; x++) {
                rg_set_int(&arr->items[i++], x);
                if (x == INT64_MAX) {
                    break;
                }
            }
        } else {
            for (int64_t x = iter->i; x < r->end && i < n; x++) {
                rg_set_int(&arr->items[i++], x);
            }
        }
        rg_set_array(dest, arr);
        return;
    }
    rg_fail("cannot iterate over value");
}

void rg_map_key_at(RGValue *dest, const RGValue *map, int32_t index) {
    RGMap *m;
    if (dest == NULL) {
        return;
    }
    m = rg_as_map(map);
    if (m == NULL || index < 0 || index >= m->len || m->entries == NULL) {
        rg_set_void(dest);
        return;
    }
    rg_set_string(dest, m->entries[index].key != NULL ? m->entries[index].key : "");
}

void rg_len(RGValue *dest, const RGValue *src) {
    if (dest == NULL) {
        return;
    }
    if (src != NULL && src->kind == RG_ARRAY) {
        RGArray *arr = rg_as_array(src);
        rg_set_int(dest, arr == NULL ? 0 : arr->len);
        return;
    }
    if (src != NULL && src->kind == RG_STRING) {
        const char *s = src->p != NULL ? src->p : "";
        rg_set_int(dest, rg_utf16_len(s));
        return;
    }
    if (src != NULL && src->kind == RG_MAP) {
        RGMap *m = rg_as_map(src);
        rg_set_int(dest, m == NULL ? 0 : m->len);
        return;
    }
    rg_fail("len expects Array, String, or Map");
}

void rg_assert(RGValue *dest, RGValue *args, int32_t argc) {
    RGValue err;
    memset(&err, 0, sizeof(err));
    if (argc != 1) {
        rg_set_string(&err, "assert takes 1 argument");
        rg_throw(&err);
        if (dest != NULL) {
            rg_set_void(dest);
        }
        return;
    }
    if (!rg_truthy(&args[0])) {
        rg_set_string(&err, "assertion failed");
        rg_throw(&err);
        if (dest != NULL) {
            rg_set_void(dest);
        }
        return;
    }
    if (dest != NULL) {
        rg_set_void(dest);
    }
}

void rg_map(RGValue *dest, RGValue *base, int32_t argc) {
    if (dest == NULL) {
        return;
    }
    if (argc < 0 || argc % 2 != 0) {
        rg_fail("invalid map literal");
        return;
    }
    RGMap *m = rg_alloc_map(argc / 2);
    for (int32_t i = 0; i < argc; i += 2) {
        RGValue *key = base != NULL ? &base[i] : NULL;
        RGValue *val = base != NULL ? &base[i + 1] : NULL;
        if (key == NULL || key->kind != RG_STRING) {
            rg_fail("map key must be String");
            return;
        }
        rg_map_put(m, key->p != NULL ? key->p : "", val);
    }
    rg_set_map(dest, m);
}

void rg_method(RGValue *dest, RGValue *base, int32_t argc, int32_t op) {
    if (dest == NULL) {
        return;
    }
    if (base == NULL || argc < 1) {
        rg_fail("can only call a function");
        return;
    }
    RGValue *recv = &base[0];
    int32_t nargs = argc - 1;
    if (op == RG_M_LEN) {
        if (nargs != 0) {
            rg_fail("len takes 0 arguments");
            return;
        }
        rg_len(dest, recv);
        return;
    }
    if (recv->kind == RG_ARRAY) {
        RGArray *arr = rg_as_array(recv);
        if (op == RG_M_PUSH) {
            if (nargs != 1) {
                rg_fail("Array.push takes 1 argument");
                return;
            }
            if (arr == NULL) {
                rg_fail("cannot push on array");
                return;
            }
            arr = rg_array_reserve(arr, arr->len + 1);
            rg_copy(&arr->items[arr->len], &base[1]);
            arr->len++;
            rg_set_void(dest);
            return;
        }
        if (op == RG_M_POP) {
            if (nargs != 0) {
                rg_fail("Array.pop takes 0 arguments");
                return;
            }
            if (arr == NULL || arr->len <= 0) {
                rg_fail("pop from empty array");
                return;
            }
            arr->len--;
            rg_copy(dest, &arr->items[arr->len]);
            return;
        }
        rg_fail("Array has no method");
        return;
    }
    if (recv->kind == RG_MAP) {
        RGMap *m = rg_as_map(recv);
        if (m == NULL) {
            rg_fail("cannot call method on value");
            return;
        }
        if (op == RG_M_HAS) {
            if (nargs != 1) {
                rg_fail("Map.has takes 1 argument");
                return;
            }
            char buf[64];
            const char *key = rg_method_key(&base[1], buf, sizeof(buf));
            rg_set_bool(dest, rg_map_find(m, key) >= 0);
            return;
        }
        if (op == RG_M_KEYS) {
            if (nargs != 0) {
                rg_fail("Map.keys takes 0 arguments");
                return;
            }
            RGArray *arr = rg_alloc_array(m->len);
            for (int32_t i = 0; i < m->len; i++) {
                rg_set_string(&arr->items[i], m->entries[i].key);
            }
            rg_set_array(dest, arr);
            return;
        }
        if (op == RG_M_REMOVE) {
            if (nargs != 1) {
                rg_fail("Map.remove takes 1 argument");
                return;
            }
            char buf[64];
            const char *key = rg_method_key(&base[1], buf, sizeof(buf));
            int32_t i = rg_map_find(m, key);
            if (i < 0) {
                rg_key_missing(key);
                return;
            }
            rg_copy(dest, &m->entries[i].value);
            rg_drop(&m->entries[i].value);
            free(m->entries[i].key);
            for (int32_t j = i + 1; j < m->len; j++) {
                m->entries[j - 1] = m->entries[j];
            }
            m->len--;
            rg_map_reindex(m);
            return;
        }
        if (op == RG_M_INSERT) {
            if (nargs != 2) {
                rg_fail("Map.insert takes 2 arguments");
                return;
            }
            char buf[64];
            const char *key = rg_method_key(&base[1], buf, sizeof(buf));
            rg_map_put(m, key, &base[2]);
            rg_set_void(dest);
            return;
        }
        if (op == RG_M_VALUES) {
            if (nargs != 0) {
                rg_fail("Map.values takes 0 arguments");
                return;
            }
            RGArray *arr = rg_alloc_array(m->len);
            for (int32_t i = 0; i < m->len; i++) {
                rg_copy(&arr->items[i], &m->entries[i].value);
            }
            rg_set_array(dest, arr);
            return;
        }
        rg_fail("Map has no method");
        return;
    }
    if (recv->kind == RG_STRING) {
        rg_fail("String has no method");
        return;
    }
    if (recv->kind == RG_STRUCT) {
        const char *method = "";
        if (op == RG_M_LEN) {
            method = "len";
        } else if (op == RG_M_PUSH) {
            method = "push";
        } else if (op == RG_M_POP) {
            method = "pop";
        } else if (op == RG_M_HAS) {
            method = "has";
        } else if (op == RG_M_KEYS) {
            method = "keys";
        } else if (op == RG_M_REMOVE) {
            method = "remove";
        } else if (op == RG_M_INSERT) {
            method = "insert";
        } else if (op == RG_M_VALUES) {
            method = "values";
        }
        rg_call_method(dest, base, argc, method);
        return;
    }
    rg_fail("cannot call method on value");
    return;
}

static int32_t rg_struct_find(const RGStruct *s, const char *name) {
    if (s == NULL || name == NULL) {
        return -1;
    }
    for (int32_t i = 0; i < s->len; i++) {
        const char *f = s->fields != NULL && s->fields[i] != NULL ? s->fields[i] : "";
        if (strcmp(f, name) == 0) {
            return i;
        }
    }
    return -1;
}

void rg_struct(RGValue *dest, const char *name, RGValue *base, int32_t n, const char **fields, int32_t is_data) {
    if (dest == NULL) {
        return;
    }
    if (n < 0) {
        n = 0;
    }
    RGStruct *s = (RGStruct *) malloc(sizeof(RGStruct));
    if (s == NULL) {
        rg_die("out of memory");
    }
    s->refs = 1;
    s->name = rg_strdup(name != NULL ? name : "");
    s->len = n;
    s->is_data = is_data ? 1 : 0;
    s->fields = NULL;
    s->values = NULL;
    s->nsigs = 0;
    s->csigs = 0;
    s->sig_names = NULL;
    s->sigs = NULL;
    s->object_id = 0;
    if (n > 0) {
        s->fields = (char **) calloc((size_t) n, sizeof(char *));
        s->values = (RGValue *) calloc((size_t) n, sizeof(RGValue));
        if (s->fields == NULL || s->values == NULL) {
            rg_die("out of memory");
        }
        for (int32_t i = 0; i < n; i++) {
            s->fields[i] = rg_strdup(fields != NULL && fields[i] != NULL ? fields[i] : "");
            rg_copy(&s->values[i], base != NULL ? &base[i] : NULL);
        }
    }
    rg_drop(dest);
    dest->kind = RG_STRUCT;
    dest->i = 0;
    dest->p = (const char *) s;
}

void rg_set_object(RGValue *v, int64_t object_id) {
    if (v == NULL) {
        return;
    }
    rg_drop(v);
    v->kind = RG_OBJECT;
    v->i = object_id;
    v->p = NULL;
}

int64_t rg_object_id(const RGValue *v) {
    if (v == NULL || v->kind != RG_OBJECT) {
        return 0;
    }
    return v->i;
}

void *rg_object_ptr(const RGValue *v) {
    int64_t id = rg_object_id(v);
    if (id == 0 || g_slot_get == NULL) {
        return NULL;
    }
    return g_slot_get(id);
}

void rg_object_bind_slots(RGSlotGet get, RGSlotPut put, RGSlotDel del) {
    g_slot_get = get;
    g_slot_put = put;
    g_slot_del = del;
}

void rg_set_godot_signal(RGGodotSignalFn fn) {
    g_godot_signal = fn;
}

void rg_set_godot_call(RGGodotCallFn fn) {
    g_godot_call = fn;
}

void rg_set_godot_fn(RGGodotFnFn fn) {
    g_godot_fn = fn;
}

void rg_set_godot_value(RGGodotValueFn fn) {
    g_godot_value = fn;
}

void rg_set_godot_eval(RGGodotEvalFn fn) {
    g_godot_eval = fn;
}

void rg_set_print(RGPrintFn fn) {
    g_print_fn = fn;
}

static RGGodotSingletonFn g_godot_singleton;
static RGGodotStaticFn g_godot_static;

void rg_set_godot_singleton(RGGodotSingletonFn fn) {
    g_godot_singleton = fn;
}

void rg_godot_singleton(RGValue *dest, const char *name) {
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (g_godot_singleton != NULL && name != NULL && name[0] != '\0') {
        g_godot_singleton(dest, name);
    }
}

void rg_set_godot_static(RGGodotStaticFn fn) {
    g_godot_static = fn;
}

void rg_godot_static(RGValue *dest, const char *class_name, const char *method, RGValue *args, int32_t argc) {
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (g_godot_static == NULL || class_name == NULL || method == NULL) {
        return;
    }
    if (argc < 0) {
        argc = 0;
    }
    g_godot_static(class_name, method, args, argc, dest);
}

void rg_set_godot_prop(RGGodotPropFn fn) {
    g_godot_prop = fn;
}

typedef struct RGPropSlot {
    int64_t id;
    char *name;
    RGValue value;
    uint32_t epoch;
    int used;
} RGPropSlot;

static RGPropSlot *g_props;
static int g_prop_count;
static int g_prop_cap;
static uint32_t g_prop_epoch;

typedef struct RGLocalField {
    char *type;
    char *name;
} RGLocalField;

static RGLocalField *g_locals;
static int g_local_count;
static int g_local_cap;

static int rg_local_field(const char *type, const char *field) {
    int i;
    if (type == NULL || field == NULL) {
        return 0;
    }
    for (i = 0; i < g_local_count; i++) {
        if (strcmp(g_locals[i].type, type) == 0 && strcmp(g_locals[i].name, field) == 0) {
            return 1;
        }
    }
    return 0;
}

void rg_register_local(const char *type, const char *field) {
    RGLocalField *next;
    int cap;
    if (type == NULL || field == NULL || type[0] == 0 || field[0] == 0) {
        return;
    }
    if (rg_local_field(type, field)) {
        return;
    }
    if (g_local_count >= g_local_cap) {
        cap = g_local_cap < 8 ? 8 : g_local_cap * 2;
        next = (RGLocalField *) realloc(g_locals, (size_t) cap * sizeof(RGLocalField));
        if (next == NULL) {
            return;
        }
        g_locals = next;
        g_local_cap = cap;
    }
    g_locals[g_local_count].type = rg_strdup(type);
    g_locals[g_local_count].name = rg_strdup(field);
    if (g_locals[g_local_count].type == NULL || g_locals[g_local_count].name == NULL) {
        free(g_locals[g_local_count].type);
        free(g_locals[g_local_count].name);
        return;
    }
    g_local_count++;
}

static RGPropSlot *rg_prop_find(int64_t id, const char *name, int create) {
    int i;
    int free_i = -1;
    for (i = 0; i < g_prop_count; i++) {
        if (!g_props[i].used) {
            if (free_i < 0) {
                free_i = i;
            }
            continue;
        }
        if (g_props[i].id == id && g_props[i].name != NULL && strcmp(g_props[i].name, name) == 0) {
            return &g_props[i];
        }
    }
    if (!create || name == NULL) {
        return NULL;
    }
    if (free_i < 0) {
        if (g_prop_count >= g_prop_cap) {
            int cap = g_prop_cap < 32 ? 32 : g_prop_cap * 2;
            RGPropSlot *next = (RGPropSlot *) realloc(g_props, (size_t) cap * sizeof(RGPropSlot));
            if (next == NULL) {
                return NULL;
            }
            g_props = next;
            g_prop_cap = cap;
        }
        free_i = g_prop_count++;
    }
    g_props[free_i].used = 1;
    g_props[free_i].id = id;
    g_props[free_i].name = rg_strdup(name);
    g_props[free_i].epoch = 0;
    rg_clear(&g_props[free_i].value);
    return &g_props[free_i];
}

void rg_godot_props_begin(void) {
    g_prop_epoch++;
    if (g_prop_epoch == 0) {
        g_prop_epoch = 1;
    }
}

static void rg_prop_notify(int64_t id, const char *name, RGValue *value, int write) {
    if (g_godot_prop == NULL || g_prop_depth > 0 || value == NULL) {
        return;
    }
    g_prop_depth++;
    g_godot_prop(id, name, value, write);
    g_prop_depth--;
}

static void rg_prop_read(int64_t id, const char *name, RGValue *dest) {
    RGPropSlot *slot = rg_prop_find(id, name, 1);
    if (slot == NULL || g_godot_prop == NULL) {
        rg_set_void(dest);
        return;
    }
    if (slot->epoch != g_prop_epoch) {
        rg_prop_notify(id, name, &slot->value, 0);
        slot->epoch = g_prop_epoch;
    }
    rg_copy(dest, &slot->value);
}

static void rg_prop_write_value(int64_t id, const char *name, const RGValue *val) {
    RGPropSlot *slot = rg_prop_find(id, name, 1);
    if (slot == NULL) {
        return;
    }
    rg_copy(&slot->value, val);
    slot->epoch = g_prop_epoch;
    rg_prop_notify(id, name, &slot->value, 1);
}

static void rg_prop_write_struct(RGStruct *s) {
    int i;
    if (g_godot_prop == NULL || s == NULL || g_prop_depth > 0) {
        return;
    }
    for (i = 0; i < g_prop_count; i++) {
        if (!g_props[i].used || g_props[i].value.kind != RG_STRUCT) {
            continue;
        }
        if (rg_as_struct(&g_props[i].value) == s) {
            rg_prop_notify(g_props[i].id, g_props[i].name, &g_props[i].value, 1);
        }
    }
}

const char *rg_struct_name(const RGValue *v) {
    RGStruct *s = rg_as_struct(v);
    if (s == NULL || s->name == NULL) {
        return "";
    }
    return s->name;
}

int32_t rg_struct_has(const RGValue *v, const char *name) {
    RGStruct *s = rg_as_struct(v);
    if (s == NULL) {
        return 0;
    }
    return rg_struct_find(s, name != NULL ? name : "") >= 0;
}

void rg_godot_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    int64_t id = 0;
    const RGValue *rest = NULL;
    int32_t n = 0;
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (name == NULL) {
        name = "";
    }
    if (argc < 0) {
        argc = 0;
    }
    if (args != NULL && argc > 0) {
        if (args[0].kind == RG_OBJECT) {
            id = args[0].i;
        } else {
            RGStruct *s = rg_as_struct(&args[0]);
            if (s != NULL) {
                id = s->object_id;
            }
        }
        if (argc > 1) {
            rest = &args[1];
            n = argc - 1;
        }
    }
    if (g_godot_call != NULL && id != 0) {
        g_godot_call(id, name, rest, n, dest);
    }
}

void rg_godot_bind(RGValue *inst, int64_t object_id) {
    RGStruct *s = rg_as_struct(inst);
    int32_t i;
    if (s == NULL) {
        return;
    }
    s->object_id = object_id;
    for (i = 0; i < s->nsigs; i++) {
        if (s->sigs[i] != NULL) {
            s->sigs[i]->object_id = object_id;
        }
    }
}

void rg_object_slot_put(int64_t id, void *ptr) {
    if (g_slot_put != NULL) {
        g_slot_put(id, ptr);
    }
}

void rg_object_slot_del(int64_t id) {
    if (g_slot_del != NULL) {
        g_slot_del(id);
    }
}

static int g_member_raw;
static int g_field_raw;
static int g_accessor_depth;
static RGFn rg_lookup_method(const char *type, const char *method);

static RGFn rg_field_accessor(const char *type, const char *kind, const char *field) {
    char buf[256];
    int wrote;
    if (type == NULL || field == NULL || type[0] == 0 || field[0] == 0 || kind == NULL) {
        return NULL;
    }
    wrote = snprintf(buf, sizeof(buf), "rg_field_%s__%s", kind, field);
    if (wrote < 0 || (size_t) wrote >= sizeof(buf)) {
        return NULL;
    }
    return rg_lookup_method(type, buf);
}

static int rg_call_getter(RGValue *dest, const RGValue *obj, const char *type, const char *field) {
    RGFn fn;
    RGValue arg;
    memset(&arg, 0, sizeof(arg));
    if (g_member_raw || g_accessor_depth >= 8 || dest == NULL || obj == NULL) {
        return 0;
    }
    fn = rg_field_accessor(type, "get", field);
    if (fn == NULL) {
        return 0;
    }
    rg_copy(&arg, obj);
    g_accessor_depth++;
    fn(dest, &arg, 1);
    g_accessor_depth--;
    return 1;
}

static int rg_call_setter(const RGValue *obj, const char *type, const char *field, const RGValue *val) {
    RGFn fn;
    RGValue args[2];
    memset(args, 0, sizeof(args));
    RGValue ignored;
    memset(&ignored, 0, sizeof(ignored));
    if (g_field_raw || g_accessor_depth >= 8 || obj == NULL || val == NULL) {
        return 0;
    }
    fn = rg_field_accessor(type, "set", field);
    if (fn == NULL) {
        return 0;
    }
    rg_copy(&args[0], obj);
    rg_copy(&args[1], val);
    rg_set_void(&ignored);
    g_accessor_depth++;
    fn(&ignored, args, 2);
    g_accessor_depth--;
    return 1;
}

void rg_member(RGValue *dest, const RGValue *obj, const char *name) {
    if (dest == NULL) {
        return;
    }
    if (name == NULL) {
        name = "";
    }
    if (obj != NULL && (obj->kind == RG_ARRAY || obj->kind == RG_MAP || obj->kind == RG_STRING)
            && strcmp(name, "len") == 0) {
        rg_len(dest, obj);
        return;
    }
    if (obj != NULL && obj->kind == RG_ENUM_TYPE) {
        rg_make_enum(dest, obj->p, name, NULL, 0);
        return;
    }
    if (obj != NULL && obj->kind == RG_OBJECT) {
        rg_prop_read(obj->i, name, dest);
        return;
    }
    RGStruct *s = rg_as_struct(obj);
    if (s == NULL) {
        rg_fail("cannot read field on value");
        return;
    }
    if (s->object_id != 0 && !rg_local_field(s->name, name)) {
        RGSignal *live = rg_struct_signal(s, name);
        if (live != NULL) {
            rg_drop(dest);
            dest->kind = RG_SIGNAL;
            dest->i = 0;
            dest->p = (const char *) live;
            rg_retain_signal(live);
            return;
        }
        rg_prop_read(s->object_id, name, dest);
        return;
    }
    if (rg_call_getter(dest, obj, s->name, name)) {
        return;
    }
    int32_t i = rg_struct_find(s, name);
    if (i >= 0) {
        rg_copy(dest, &s->values[i]);
        return;
    }
    RGSignal *sig = rg_struct_signal(s, name);
    if (sig != NULL) {
        rg_drop(dest);
        dest->kind = RG_SIGNAL;
        dest->i = 0;
        dest->p = (const char *) sig;
        rg_retain_signal(sig);
        return;
    }
    {
        char msg[512];
        snprintf(msg, sizeof(msg), "struct %s has no field '%s'", s->name != NULL ? s->name : "", name);
        rg_fail(msg);
    }
}

void rg_field_set(RGValue *obj, const char *name, const RGValue *val) {
    RGStruct *s;
    if (name == NULL) {
        name = "";
    }
    if (obj != NULL && obj->kind == RG_OBJECT) {
        rg_prop_write_value(obj->i, name, val);
        return;
    }
    s = rg_as_struct(obj);
    if (s == NULL) {
        rg_fail("cannot assign field on value");
        return;
    }
    if (s->object_id != 0 && !rg_local_field(s->name, name)) {
        rg_prop_write_value(s->object_id, name, val);
        return;
    }
    if (rg_call_setter(obj, s->name, name, val)) {
        return;
    }
    int32_t i = rg_struct_find(s, name);
    if (i < 0) {
        {
            char msg[512];
            snprintf(msg, sizeof(msg), "struct %s has no field '%s'", s->name != NULL ? s->name : "", name);
            rg_fail(msg);
            return;
        }
    }
    if (s->is_data) {
        {
            char msg[512];
            snprintf(msg, sizeof(msg), "cannot assign to data field '%s'", name);
            rg_fail(msg);
            return;
        }
    }
    rg_copy(&s->values[i], val);
    rg_prop_write_struct(s);
}

void rg_member_raw(RGValue *dest, const RGValue *obj, const char *name) {
    int prev = g_member_raw;
    g_member_raw = 1;
    rg_member(dest, obj, name);
    g_member_raw = prev;
}

void rg_field_set_raw(RGValue *obj, const char *name, const RGValue *val) {
    int prev = g_field_raw;
    g_field_raw = 1;
    rg_field_set(obj, name, val);
    g_field_raw = prev;
}

static void rg_register_method_flag(const char *type, const char *method, void (*fn)(RGValue *, RGValue *, int32_t), int is_async) {
    if (fn == NULL) {
        return;
    }
    if (g_nmethods >= g_cmethods) {
        int32_t cap = g_cmethods < 8 ? 8 : g_cmethods * 2;
        RGMethodReg *next = (RGMethodReg *) realloc(g_methods, (size_t) cap * sizeof(RGMethodReg));
        if (next == NULL) {
            rg_die("out of memory");
        }
        g_methods = next;
        g_cmethods = cap;
    }
    g_methods[g_nmethods].type = type != NULL ? type : "";
    g_methods[g_nmethods].method = method != NULL ? method : "";
    g_methods[g_nmethods].fn = fn;
    g_methods[g_nmethods].is_async = is_async;
    g_nmethods++;
}

void rg_register_method(const char *type, const char *method, void (*fn)(RGValue *, RGValue *, int32_t)) {
    rg_register_method_flag(type, method, fn, 0);
}

void rg_register_async_method(const char *type, const char *method, void (*fn)(RGValue *, RGValue *, int32_t)) {
    rg_register_method_flag(type, method, fn, 1);
}

void rg_register_parent(const char *child, const char *parent) {
    if (child == NULL || child[0] == '\0' || parent == NULL || parent[0] == '\0') {
        return;
    }
    if (g_nparents >= g_cparents) {
        int32_t cap = g_cparents < 8 ? 8 : g_cparents * 2;
        RGParentReg *next = (RGParentReg *) realloc(g_parents, (size_t) cap * sizeof(RGParentReg));
        if (next == NULL) {
            rg_die("out of memory");
        }
        g_parents = next;
        g_cparents = cap;
    }
    g_parents[g_nparents].child = child;
    g_parents[g_nparents].parent = parent;
    g_nparents++;
}

static const char *rg_parent_of(const char *type) {
    if (type == NULL) {
        return NULL;
    }
    for (int32_t i = 0; i < g_nparents; i++) {
        const char *child = g_parents[i].child != NULL ? g_parents[i].child : "";
        if (strcmp(child, type) == 0) {
            return g_parents[i].parent;
        }
    }
    return NULL;
}

static RGMethodReg *rg_lookup_method_reg_on(const char *type, const char *method) {
    if (type == NULL) {
        type = "";
    }
    if (method == NULL) {
        method = "";
    }
    for (int32_t i = 0; i < g_nmethods; i++) {
        const char *t = g_methods[i].type != NULL ? g_methods[i].type : "";
        const char *m = g_methods[i].method != NULL ? g_methods[i].method : "";
        if (strcmp(t, type) == 0 && strcmp(m, method) == 0) {
            return &g_methods[i];
        }
    }
    return NULL;
}

static RGMethodReg *rg_lookup_method_reg(const char *type, const char *method) {
    int32_t n = 0;
    while (type != NULL && type[0] != '\0' && n < 64) {
        RGMethodReg *hit = rg_lookup_method_reg_on(type, method);
        if (hit != NULL) {
            return hit;
        }
        type = rg_parent_of(type);
        n++;
    }
    return NULL;
}

static RGFn rg_lookup_method_on(const char *type, const char *method) {
    RGMethodReg *hit = rg_lookup_method_reg_on(type, method);
    return hit != NULL ? hit->fn : NULL;
}

static RGFn rg_lookup_method(const char *type, const char *method) {
    RGMethodReg *hit = rg_lookup_method_reg(type, method);
    return hit != NULL ? hit->fn : NULL;
}

static void rg_invoke_method(RGValue *dest, RGValue *base, int32_t argc, RGMethodReg *hit) {
    if (hit == NULL || hit->fn == NULL) {
        rg_fail("cannot call method on value");
        return;
    }
    if (hit->is_async) {
        rg_spawn(dest, hit->fn, base, argc);
        return;
    }
    hit->fn(dest, base, argc);
}

static int32_t rg_engine_signal(RGValue *dest, RGValue *base, int32_t argc, const char *name) {
    RGStruct *s = rg_as_struct(&base[0]);
    int32_t name_at;
    int32_t id_at;
    const char *sig_name;
    int64_t id;
    if (s == NULL || s->name == NULL || strcmp(s->name, "Signal") != 0) {
        return 0;
    }
    name_at = rg_struct_find(s, "name");
    id_at = rg_struct_find(s, "object_id");
    if (name_at < 0 || id_at < 0 || s->values[id_at].kind != RG_INT || s->values[id_at].i == 0) {
        return 0;
    }
    if (g_godot_signal == NULL) {
        return 0;
    }
    sig_name = "";
    if (s->values[name_at].kind == RG_STRING && s->values[name_at].p != NULL) {
        sig_name = s->values[name_at].p;
    }
    id = s->values[id_at].i;
    if (strcmp(name, "connect") == 0) {
        if (argc != 2) {
            rg_fail("signal connect takes 1 argument");
            return 0;
        }
        if (rg_as_fn(&base[1]) == NULL) {
            rg_fail("signal connect expects a function");
            return 0;
        }
        g_godot_signal(id, sig_name, RG_GODOT_CONNECT, &base[1], 1);
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "connect_once") == 0) {
        if (argc != 2) {
            rg_fail("signal connect takes 1 argument");
            return 0;
        }
        if (rg_as_fn(&base[1]) == NULL) {
            rg_fail("signal connect expects a function");
            return 0;
        }
        g_godot_signal(id, sig_name, RG_GODOT_CONNECT_ONCE, &base[1], 1);
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "disconnect") == 0) {
        if (argc != 2) {
            rg_fail("signal disconnect takes 1 argument");
            return 0;
        }
        if (rg_as_fn(&base[1]) == NULL) {
            rg_fail("signal disconnect expects a function");
            return 0;
        }
        g_godot_signal(id, sig_name, RG_GODOT_DISCONNECT, &base[1], 1);
        rg_set_void(dest);
        return 1;
    }
    if (strcmp(name, "emit") == 0 || strcmp(name, "emit_deferred") == 0) {
        g_godot_signal(id, sig_name, RG_GODOT_EMIT, argc > 1 ? &base[1] : NULL, argc > 1 ? argc - 1 : 0);
        rg_set_void(dest);
        return 1;
    }
    {
        char msg[512];
        snprintf(msg, sizeof(msg), "signal has no method '%s'", name);
        rg_fail(msg);
        return 1;
    }
}

void rg_call_method(RGValue *dest, RGValue *base, int32_t argc, const char *name) {
    if (dest == NULL) {
        return;
    }
    if (base == NULL || argc < 1) {
        rg_fail("can only call a function");
        return;
    }
    if (name == NULL) {
        name = "";
    }
    RGValue *recv = &base[0];
    if (recv->kind == RG_FN) {
        if (g_godot_fn != NULL) {
            g_godot_fn(recv, name, argc > 1 ? &base[1] : NULL, argc > 1 ? argc - 1 : 0, dest);
            return;
        }
        rg_fail("cannot call method on value");
        return;
    }
    if (recv->kind == RG_OBJECT) {
        if (g_godot_call != NULL && recv->i != 0) {
            g_godot_call(recv->i, name, argc > 1 ? &base[1] : NULL, argc > 1 ? argc - 1 : 0, dest);
            return;
        }
        rg_fail("cannot call method on value");
        return;
    }
    if (recv->kind == RG_SIGNAL) {
        rg_signal_method(dest, base, argc, name);
        return;
    }
    if (recv->kind == RG_FUTURE) {
        if (strcmp(name, "cancel") != 0) {
            rg_fail("Future has no method");
            return;
        }
        if (argc != 1) {
            rg_fail("Future.cancel takes 0 arguments");
            return;
        }
        rg_future_cancel(rg_as_future(recv));
        rg_set_void(dest);
        return;
    }
    if (recv->kind == RG_STRUCT) {
        if (rg_engine_signal(dest, base, argc, name)) {
            return;
        }
        RGStruct *s = rg_as_struct(recv);
        const char *type = s != NULL && s->name != NULL ? s->name : "";
        if (g_godot_value != NULL && g_godot_value(type, recv, name, argc > 1 ? &base[1] : NULL, argc > 1 ? argc - 1 : 0, dest)) {
            return;
        }
        RGMethodReg *hit = rg_lookup_method_reg(type, name);
        if (hit == NULL) {
            if (g_godot_call != NULL && s->object_id != 0) {
                g_godot_call(s->object_id, name, argc > 1 ? &base[1] : NULL, argc > 1 ? argc - 1 : 0, dest);
                return;
            }
            {
                char msg[512];
                snprintf(msg, sizeof(msg), "struct %s has no method '%s'", type, name);
                rg_fail(msg);
                return;
            }
        }
        rg_invoke_method(dest, base, argc, hit);
        return;
    }
    if (recv->kind == RG_ARRAY || recv->kind == RG_MAP || recv->kind == RG_STRING) {
        int32_t op = 0;
        if (strcmp(name, "len") == 0) {
            op = RG_M_LEN;
        } else if (strcmp(name, "push") == 0) {
            op = RG_M_PUSH;
        } else if (strcmp(name, "pop") == 0) {
            op = RG_M_POP;
        } else if (strcmp(name, "has") == 0) {
            op = RG_M_HAS;
        } else if (strcmp(name, "keys") == 0) {
            op = RG_M_KEYS;
        } else if (strcmp(name, "remove") == 0) {
            op = RG_M_REMOVE;
        } else if (strcmp(name, "insert") == 0) {
            op = RG_M_INSERT;
        } else if (strcmp(name, "values") == 0) {
            op = RG_M_VALUES;
        }
        if (op != 0) {
            rg_method(dest, base, argc, op);
            return;
        }
    }
    if (recv->kind == RG_ENUM) {
        RGEnum *en = rg_as_enum(recv);
        const char *type = en != NULL && en->type != NULL ? en->type : "";
        RGMethodReg *hit = rg_lookup_method_reg(type, name);
        if (hit == NULL) {
            {
                char msg[512];
                snprintf(msg, sizeof(msg), "enum %s has no method '%s'", type, name);
                rg_fail(msg);
                return;
            }
        }
        rg_invoke_method(dest, base, argc, hit);
        return;
    }
    if (recv->kind == RG_ENUM_TYPE) {
        rg_make_enum(dest, recv->p, name, argc > 1 ? &base[1] : NULL, argc - 1);
        return;
    }
    rg_fail("cannot call method on value");
    return;
}

void rg_enum_type(RGValue *dest, const char *name) {
    if (dest == NULL) {
        return;
    }
    rg_drop(dest);
    dest->kind = RG_ENUM_TYPE;
    dest->i = 0;
    dest->p = name != NULL ? name : "";
}

void rg_register_enum(const char *type, const char *variant, int32_t arity, const char **fields) {
    if (g_nenums >= g_cenums) {
        int32_t cap = g_cenums < 8 ? 8 : g_cenums * 2;
        RGEnumReg *next = (RGEnumReg *) realloc(g_enums, (size_t) cap * sizeof(RGEnumReg));
        if (next == NULL) {
            rg_die("out of memory");
        }
        g_enums = next;
        g_cenums = cap;
    }
    g_enums[g_nenums].type = type != NULL ? type : "";
    g_enums[g_nenums].variant = variant != NULL ? variant : "";
    g_enums[g_nenums].arity = arity;
    g_enums[g_nenums].fields = fields;
    g_nenums++;
}

static RGEnumReg *rg_lookup_enum(const char *type, const char *variant) {
    if (type == NULL) {
        type = "";
    }
    if (variant == NULL) {
        variant = "";
    }
    for (int32_t i = 0; i < g_nenums; i++) {
        const char *t = g_enums[i].type != NULL ? g_enums[i].type : "";
        const char *v = g_enums[i].variant != NULL ? g_enums[i].variant : "";
        if (strcmp(t, type) == 0 && strcmp(v, variant) == 0) {
            return &g_enums[i];
        }
    }
    return NULL;
}

static void rg_make_enum(RGValue *dest, const char *type, const char *variant, RGValue *base, int32_t argc) {
    if (dest == NULL) {
        return;
    }
    if (type == NULL) {
        type = "";
    }
    if (variant == NULL) {
        variant = "";
    }
    if (argc < 0) {
        argc = 0;
    }
    RGEnumReg *reg = rg_lookup_enum(type, variant);
    if (reg != NULL && argc != reg->arity) {
        {
            char msg[512];
            snprintf(msg, sizeof(msg), "%s.%s takes %d argument(s)", type, variant, (int) reg->arity);
            rg_fail(msg);
            return;
        }
    }
    if (reg == NULL && (argc != 0 || g_nenums > 0)) {
        {
            char msg[512];
            snprintf(msg, sizeof(msg), "enum %s has no variant '%s'", type, variant);
            rg_fail(msg);
            return;
        }
    }
    RGEnum *en = (RGEnum *) malloc(sizeof(RGEnum));
    if (en == NULL) {
        rg_die("out of memory");
    }
    en->refs = 1;
    en->type = rg_strdup(type);
    en->variant = rg_strdup(variant);
    en->n = argc;
    en->payload = NULL;
    en->fields = NULL;
    if (argc > 0) {
        en->payload = (RGValue *) calloc((size_t) argc, sizeof(RGValue));
        if (en->payload == NULL) {
            rg_die("out of memory");
        }
        for (int32_t i = 0; i < argc; i++) {
            rg_copy(&en->payload[i], base != NULL ? &base[i] : NULL);
        }
    }
    if (reg != NULL && reg->fields != NULL && argc > 0) {
        en->fields = (char **) calloc((size_t) argc, sizeof(char *));
        if (en->fields == NULL) {
            rg_die("out of memory");
        }
        for (int32_t i = 0; i < argc; i++) {
            en->fields[i] = rg_strdup(reg->fields[i]);
        }
    }
    rg_drop(dest);
    dest->kind = RG_ENUM;
    dest->i = 0;
    dest->p = (const char *) en;
}

void rg_match_lit(RGValue *dest, const RGValue *value, const RGValue *pat) {
    if (dest == NULL) {
        return;
    }
    int32_t hit = 0;
    if (value != NULL && pat != NULL) {
        if (pat->kind == RG_INT) {
            hit = value->kind == RG_INT && value->i == pat->i;
        } else if (pat->kind == RG_FLOAT) {
            hit = rg_numeric(value) && rg_num_eq(rg_f64(value), rg_f64(pat));
        } else if (pat->kind == RG_STRING) {
            const char *vs = value->kind == RG_STRING && value->p != NULL ? value->p : NULL;
            const char *ps = pat->p != NULL ? pat->p : "";
            hit = vs != NULL && strcmp(vs, ps) == 0;
        } else if (pat->kind == RG_BOOL) {
            hit = value->kind == RG_BOOL && value->i == pat->i;
        }
    }
    rg_set_bool(dest, hit);
}

void rg_match_var(RGValue *dest, const RGValue *value, const char *name) {
    if (dest == NULL) {
        return;
    }
    RGEnum *en = rg_as_enum(value);
    if (en == NULL) {
        rg_fail("match pattern does not match value");
        return;
    }
    if (name == NULL) {
        name = "";
    }
    const char *variant = en->variant != NULL ? en->variant : "";
    rg_set_bool(dest, strcmp(variant, name) == 0);
}

void rg_payload(RGValue *dest, const RGValue *value, int32_t index, const char *field) {
    if (dest == NULL) {
        return;
    }
    RGEnum *en = rg_as_enum(value);
    int32_t n = en == NULL ? 0 : en->n;
    RGValue *payload = en == NULL ? NULL : en->payload;
    if (field != NULL && field[0] != '\0') {
        if (en == NULL) {
            rg_fail("undefined enum");
            return;
        }
        int32_t idx = -1;
        if (en->fields != NULL) {
            for (int32_t i = 0; i < n; i++) {
                const char *f = en->fields[i] != NULL ? en->fields[i] : "";
                if (strcmp(f, field) == 0) {
                    idx = i;
                    break;
                }
            }
        }
        if (idx < 0) {
            {
                char msg[512];
                snprintf(msg, sizeof(msg), "%s.%s has no field '%s'", en->type != NULL ? en->type : "",
                        en->variant != NULL ? en->variant : "", field);
                rg_fail(msg);
                return;
            }
        }
        rg_copy(dest, &payload[idx]);
        return;
    }
    if (index < 0) {
        if (n == 1 && payload != NULL) {
            rg_copy(dest, &payload[0]);
            return;
        }
        rg_array(dest, payload, n);
        return;
    }
    if (index >= n || payload == NULL) {
        return;
    }
    rg_copy(dest, &payload[index]);
}

void rg_fn_ref(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), int32_t arity, const char *name) {
    if (dest == NULL) {
        return;
    }
    RGFnVal *f = (RGFnVal *) malloc(sizeof(RGFnVal));
    if (f == NULL) {
        rg_die("out of memory");
    }
    f->refs = 1;
    f->fn = fn;
    f->arity = arity < 0 ? 0 : arity;
    f->ncaps = 0;
    f->caps = NULL;
    f->name = rg_strdup(name != NULL ? name : "");
    rg_drop(dest);
    dest->kind = RG_FN;
    dest->i = 0;
    dest->p = (const char *) f;
}

void rg_fn_host(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), int64_t id) {
    RGFnVal *f;
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (fn == NULL) {
        return;
    }
    f = (RGFnVal *) malloc(sizeof(RGFnVal));
    if (f == NULL) {
        rg_die("out of memory");
    }
    f->refs = 1;
    f->fn = fn;
    f->arity = -1;
    f->ncaps = 1;
    f->caps = (RGValue *) calloc(1, sizeof(RGValue));
    f->name = NULL;
    if (f->caps == NULL) {
        rg_die("out of memory");
    }
    f->caps[0].kind = RG_INT;
    f->caps[0].i = id;
    dest->kind = RG_FN;
    dest->i = 0;
    dest->p = (const char *) f;
}

int64_t rg_fn_host_id(const RGValue *v) {
    RGFnVal *f = rg_as_fn(v);
    if (f == NULL || f->arity >= 0 || f->ncaps < 1 || f->caps == NULL) {
        return -1;
    }
    return f->caps[0].i;
}

void rg_closure(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), int32_t arity, RGValue *caps, int32_t ncaps) {
    if (dest == NULL) {
        return;
    }
    if (ncaps < 0) {
        ncaps = 0;
    }
    RGFnVal *f = (RGFnVal *) malloc(sizeof(RGFnVal));
    if (f == NULL) {
        rg_die("out of memory");
    }
    f->refs = 1;
    f->fn = fn;
    f->arity = arity < 0 ? 0 : arity;
    f->ncaps = ncaps;
    f->caps = NULL;
    f->name = NULL;
    if (ncaps > 0) {
        f->caps = (RGValue *) calloc((size_t) ncaps, sizeof(RGValue));
        if (f->caps == NULL) {
            rg_die("out of memory");
        }
        for (int32_t i = 0; i < ncaps; i++) {
            rg_copy(&f->caps[i], caps != NULL ? &caps[i] : NULL);
        }
    }
    rg_drop(dest);
    dest->kind = RG_FN;
    dest->i = 0;
    dest->p = (const char *) f;
}

void rg_call_val(RGValue *dest, RGValue *base, int32_t argc) {
    if (dest == NULL) {
        return;
    }
    if (base == NULL || argc < 1) {
        rg_fail("can only call a function");
        return;
    }
    RGFnVal *f = rg_as_fn(&base[0]);
    if (f == NULL || f->fn == NULL) {
        rg_fail("can only call a function");
        return;
    }
    int32_t nargs = argc - 1;
    int32_t take = f->arity < 0 ? nargs : f->arity;
    if (f->arity >= 0 && nargs != f->arity) {
        {
            char msg[128];
            snprintf(msg, sizeof(msg), "<fn> takes %d argument(s)", (int) f->arity);
            rg_fail(msg);
            return;
        }
    }
    int32_t total = take + f->ncaps;
    RGValue *frame = NULL;
    if (total > 0) {
        frame = (RGValue *) calloc((size_t) total, sizeof(RGValue));
        if (frame == NULL) {
            rg_die("out of memory");
        }
        for (int32_t i = 0; i < take; i++) {
            rg_copy(&frame[i], &base[i + 1]);
        }
        for (int32_t i = 0; i < f->ncaps; i++) {
            rg_copy(&frame[take + i], f->caps != NULL ? &f->caps[i] : NULL);
        }
    }
    f->fn(dest, frame, total);
    if (frame != NULL) {
        rg_drop_n(frame, total);
        free(frame);
    }
}


static RGFuture *rg_as_future(const RGValue *v) {
    if (v == NULL || v->kind != RG_FUTURE || v->p == NULL) {
        return NULL;
    }
    return (RGFuture *) (void *) v->p;
}

static int64_t rg_now_ms(void) {
#if defined(_WIN32)
    return (int64_t) GetTickCount64();
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t) ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
#endif
}

static int64_t rg_unix_ms(void) {
#if defined(_WIN32)
    FILETIME ft;
    ULARGE_INTEGER ticks;
    GetSystemTimeAsFileTime(&ft);
    ticks.LowPart = ft.dwLowDateTime;
    ticks.HighPart = ft.dwHighDateTime;
    return (int64_t) (ticks.QuadPart / 10000ULL - 11644473600000ULL);
#else
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return (int64_t) ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
#endif
}

static void rg_sleep_ms(int64_t ms) {
    if (ms <= 0) {
        return;
    }
    if (ms > RG_MAX_SLEEP_MS) {
        ms = RG_MAX_SLEEP_MS;
    }
#if defined(_WIN32)
    Sleep((DWORD) ms);
#else
    {
        struct timespec ts;
        ts.tv_sec = (time_t) (ms / 1000);
        ts.tv_nsec = (long) (ms % 1000) * 1000000L;
        nanosleep(&ts, NULL);
    }
#endif
}

static void rg_check_joins(void);

static void rg_future_ready(RGFuture *fut, const RGValue *value) {
    if (fut == NULL || fut->state != RG_FUT_PENDING) {
        return;
    }
    fut->state = RG_FUT_READY;
    rg_copy(&fut->result, value);
    rg_check_joins();
}

static void rg_future_fail(RGFuture *fut, const RGValue *error) {
    if (fut == NULL || fut->state != RG_FUT_PENDING) {
        return;
    }
    fut->state = RG_FUT_FAILED;
    rg_copy(&fut->error, error);
    rg_check_joins();
}

static void rg_check_joins(void) {
    RGJoin *j;
    for (j = g_joins; j != NULL; j = j->next) {
        int32_t i;
        int32_t ready;
        if (j->done || j->out == NULL) {
            continue;
        }
        ready = 0;
        for (i = 0; i < j->n; i++) {
            RGFuture *in = j->ins != NULL ? j->ins[i] : NULL;
            if (in == NULL || in->state == RG_FUT_PENDING) {
                continue;
            }
            if (in->state == RG_FUT_FAILED) {
                j->done = 1;
                rg_future_fail(j->out, &in->error);
                break;
            }
            if (in->state == RG_FUT_READY) {
                ready++;
            }
        }
        if (j->done) {
            continue;
        }
        if (j->kind == 1) {
            for (i = 0; i < j->n; i++) {
                RGFuture *in = j->ins != NULL ? j->ins[i] : NULL;
                if (in != NULL && in->state == RG_FUT_READY) {
                    j->done = 1;
                    rg_future_ready(j->out, &in->result);
                    break;
                }
            }
        } else if (ready == j->n) {
            RGValue *items = NULL;
            RGValue arr;
            memset(&arr, 0, sizeof(arr));
            if (j->n > 0) {
                items = (RGValue *) malloc((size_t) j->n * sizeof(RGValue));
                if (items == NULL) {
                    rg_die("out of memory");
                }
                for (i = 0; i < j->n; i++) {
                    rg_copy(&items[i], &j->ins[i]->result);
                }
            }
            rg_array(&arr, items, j->n);
            j->done = 1;
            rg_future_ready(j->out, &arr);
            free(items);
        }
    }
}

static void rg_add_timer(RGFuture *fut, int64_t ms) {
    RGTimer *t = (RGTimer *) malloc(sizeof(RGTimer));
    if (t == NULL) {
        rg_die("out of memory");
    }
    if (ms < 0) {
        ms = 0;
    }
    t->deadline_ms = rg_now_ms() + ms;
    t->fut = fut;
    rg_retain_future(fut);
    t->next = g_timers;
    g_timers = t;
}

static void rg_future_cancel(RGFuture *fut) {
    RGTimer **slot;
    RGValue err;
    memset(&err, 0, sizeof(err));
    if (fut == NULL || fut->state != RG_FUT_PENDING) {
        return;
    }
    slot = &g_timers;
    while (*slot != NULL) {
        if ((*slot)->fut == fut) {
            RGTimer *dead = *slot;
            *slot = dead->next;
            rg_drop_future_ptr(dead->fut);
            free(dead);
        } else {
            slot = &(*slot)->next;
        }
    }
    {
        RGFrameJob **fs = &g_frames;
        while (*fs != NULL) {
            if ((*fs)->fut == fut) {
                RGFrameJob *dead = *fs;
                *fs = dead->next;
                rg_drop_future_ptr(dead->fut);
                free(dead);
            } else {
                fs = &(*fs)->next;
            }
        }
    }
    rg_set_string(&err, "cancelled");
    rg_future_fail(fut, &err);
}

static int32_t rg_fire_timers(int32_t may_wait) {
    int64_t now = rg_now_ms();
    int32_t fired = 0;
    RGTimer **slot = &g_timers;
    RGValue none;
    memset(&none, 0, sizeof(none));
    rg_set_void(&none);
    while (*slot != NULL) {
        if ((*slot)->deadline_ms <= now) {
            RGTimer *dead = *slot;
            *slot = dead->next;
            rg_future_ready(dead->fut, &none);
            rg_drop_future_ptr(dead->fut);
            free(dead);
            fired = 1;
        } else {
            slot = &(*slot)->next;
        }
    }
    if (fired || !may_wait || g_timers == NULL) {
        return fired;
    }
    /* GetTickCount64 and Sleep can disagree by a tick, so one sleep may
       return while the deadline is still ahead. Keep waiting. A pending
       timer is not a deadlock. */
    while (g_timers != NULL) {
        int64_t next = g_timers->deadline_ms;
        int64_t wait;
        RGTimer *t;
        for (t = g_timers; t != NULL; t = t->next) {
            if (t->deadline_ms < next) {
                next = t->deadline_ms;
            }
        }
        now = rg_now_ms();
        if (next <= now) {
            break;
        }
        wait = next - now;
        if (wait < 1) {
            wait = 1;
        }
        rg_sleep_ms(wait);
    }
    return rg_fire_timers(0);
}

static int32_t rg_fire_frames(void) {
    RGFrameJob *batch = g_frames;
    RGValue alive;
    memset(&alive, 0, sizeof(alive));
    if (batch == NULL) {
        return 0;
    }
    g_frames = NULL;
    while (batch != NULL) {
        RGFrameJob *next = batch->next;
        rg_clear(&alive);
        rg_set_bool(&alive, rg_ui_alive_id(batch->win_id));
        rg_future_ready(batch->fut, &alive);
        rg_drop(&alive);
        rg_drop_future_ptr(batch->fut);
        free(batch);
        batch = next;
    }
    return 1;
}

static void rg_enqueue(RGTask *t) {
    if (t == NULL) {
        return;
    }
    t->next = NULL;
    if (g_tasks_tail == NULL) {
        g_tasks_head = t;
        g_tasks_tail = t;
        return;
    }
    g_tasks_tail->next = t;
    g_tasks_tail = t;
}

static int32_t rg_pump_once(int32_t may_wait) {
    RGTask *t = g_tasks_head;
    RGValue out;
    memset(&out, 0, sizeof(out));
    if (t != NULL) {
        g_tasks_head = t->next;
        if (g_tasks_head == NULL) {
            g_tasks_tail = NULL;
        }
        rg_set_void(&out);
        if (t->fn != NULL) {
            t->fn(&out, t->args, t->argc);
        }
        if (t->fut != NULL && t->fut->state == RG_FUT_PENDING) {
            if (rg_has_throw()) {
                RGValue err;
                memset(&err, 0, sizeof(err));
                rg_catch(&err);
                rg_future_fail(t->fut, &err);
            } else {
                rg_future_ready(t->fut, &out);
            }
        }
        rg_drop_n(t->args, t->argc);
        rg_drop(&out);
        rg_drop_future_ptr(t->fut);
        free(t->args);
        free(t);
        return 1;
    }
    rg_check_joins();
    if (rg_fire_frames()) {
        return 1;
    }
    if (rg_fire_timers(may_wait)) {
        return 1;
    }
    return 0;
}

void rg_spawn(RGValue *dest, void (*fn)(RGValue *, RGValue *, int32_t), RGValue *args, int32_t argc) {
    RGFuture *fut;
    RGTask *t;
    int32_t i;
    if (dest == NULL || fn == NULL) {
        rg_fail("invalid spawn");
        return;
    }
    fut = (RGFuture *) malloc(sizeof(RGFuture));
    if (fut == NULL) {
        rg_die("out of memory");
    }
    fut->refs = 1;
    fut->state = RG_FUT_PENDING;
    rg_clear(&fut->result);
    rg_clear(&fut->error);
    rg_drop(dest);
    dest->kind = RG_FUTURE;
    dest->i = 0;
    dest->p = (const char *) fut;
    rg_retain_future(fut);
    t = (RGTask *) malloc(sizeof(RGTask));
    if (t == NULL) {
        rg_die("out of memory");
    }
    t->fn = fn;
    t->argc = argc < 0 ? 0 : argc;
    t->fut = fut;
    t->next = NULL;
    t->args = NULL;
    if (t->argc > 0) {
        t->args = (RGValue *) calloc((size_t) t->argc, sizeof(RGValue));
        if (t->args == NULL) {
            rg_die("out of memory");
        }
        for (i = 0; i < t->argc; i++) {
            rg_copy(&t->args[i], args != NULL ? &args[i] : NULL);
        }
    }
    rg_enqueue(t);
}

static void rg_deadlock(void) {
    int32_t tasks = 0;
    int32_t timers = 0;
    int32_t joins = 0;
    RGTask *t;
    RGTimer *tm;
    RGJoin *j;
    for (t = g_tasks_head; t != NULL; t = t->next) {
        tasks++;
    }
    for (tm = g_timers; tm != NULL; tm = tm->next) {
        timers++;
    }
    fprintf(stderr, "await deadlock: Future never settles (tasks=%d timers=%d)\n", (int) tasks, (int) timers);
    for (j = g_joins; j != NULL; j = j->next) {
        int32_t i;
        joins++;
        fprintf(stderr, "  join kind=%d done=%d n=%d out=%d\n", (int) j->kind, (int) j->done, (int) j->n,
                j->out != NULL ? (int) j->out->state : -1);
        for (i = 0; i < j->n; i++) {
            RGFuture *in = j->ins != NULL ? j->ins[i] : NULL;
            fprintf(stderr, "    in[%d]=%d\n", (int) i, in != NULL ? (int) in->state : -1);
        }
    }
    if (joins == 0) {
        fprintf(stderr, "  (no joins)\n");
    }
    rg_die("await deadlock: Future never settles");
}

void rg_await(RGValue *dest, const RGValue *src) {
    RGFuture *f = rg_as_future(src);
    if (f == NULL) {
        rg_fail("can only await a Future");
        return;
    }
    while (f->state == RG_FUT_PENDING) {
        if (!rg_pump_once(1)) {
            rg_deadlock();
        }
    }
    if (f->state == RG_FUT_FAILED) {
        rg_throw(&f->error);
        return;
    }
    rg_copy(dest, &f->result);
}

static int32_t rg_lookup_type_signal(const char *type, const char *name) {
    int32_t n = 0;
    if (name == NULL) {
        name = "";
    }
    while (type != NULL && type[0] != '\0' && n < 64) {
        for (int32_t i = 0; i < g_ntypesigs; i++) {
            const char *t = g_typesigs[i].type != NULL ? g_typesigs[i].type : "";
            const char *s = g_typesigs[i].name != NULL ? g_typesigs[i].name : "";
            if (strcmp(t, type) == 0 && strcmp(s, name) == 0) {
                return g_typesigs[i].arity;
            }
        }
        type = rg_parent_of(type);
        n++;
    }
    return -1;
}

void rg_register_type_signal(const char *type, const char *name, int32_t arity) {
    if (type == NULL || type[0] == '\0' || name == NULL || name[0] == '\0') {
        return;
    }
    if (g_ntypesigs >= g_ctypesigs) {
        int32_t cap = g_ctypesigs < 8 ? 8 : g_ctypesigs * 2;
        RGTypeSigReg *next = (RGTypeSigReg *) realloc(g_typesigs, (size_t) cap * sizeof(RGTypeSigReg));
        if (next == NULL) {
            rg_die("out of memory");
        }
        g_typesigs = next;
        g_ctypesigs = cap;
    }
    g_typesigs[g_ntypesigs].type = type;
    g_typesigs[g_ntypesigs].name = name;
    g_typesigs[g_ntypesigs].arity = arity < 0 ? 0 : arity;
    g_ntypesigs++;
}

static RGSignal *rg_new_signal(const char *name, int32_t arity) {
    RGSignal *sig = (RGSignal *) malloc(sizeof(RGSignal));
    if (sig == NULL) {
        rg_die("out of memory");
    }
    sig->refs = 1;
    sig->name = rg_strdup(name != NULL ? name : "");
    sig->arity = arity < 0 ? 0 : arity;
    sig->nlisten = 0;
    sig->clisten = 0;
    sig->listeners = NULL;
    sig->once = NULL;
    sig->object_id = 0;
    return sig;
}

void rg_signal(RGValue *dest, const char *name, int32_t arity) {
    RGSignal *sig = NULL;
    int32_t i;
    if (dest == NULL) {
        return;
    }
    if (name == NULL) {
        name = "";
    }
    for (i = 0; i < g_ngsigs; i++) {
        const char *n = g_gsigs[i] != NULL && g_gsigs[i]->name != NULL ? g_gsigs[i]->name : "";
        if (strcmp(n, name) == 0) {
            sig = g_gsigs[i];
            break;
        }
    }
    if (sig == NULL) {
        if (g_ngsigs >= g_cgsigs) {
            int32_t cap = g_cgsigs < 8 ? 8 : g_cgsigs * 2;
            RGSignal **next = (RGSignal **) realloc(g_gsigs, (size_t) cap * sizeof(RGSignal *));
            if (next == NULL) {
                rg_die("out of memory");
            }
            g_gsigs = next;
            g_cgsigs = cap;
        }
        sig = rg_new_signal(name, arity);
        g_gsigs[g_ngsigs++] = sig;
    }
    rg_drop(dest);
    dest->kind = RG_SIGNAL;
    dest->i = 0;
    dest->p = (const char *) sig;
    rg_retain_signal(sig);
}

static RGSignal *rg_struct_signal(RGStruct *s, const char *name) {
    int32_t i;
    int32_t arity;
    if (s == NULL || name == NULL) {
        return NULL;
    }
    for (i = 0; i < s->nsigs; i++) {
        const char *n = s->sig_names != NULL && s->sig_names[i] != NULL ? s->sig_names[i] : "";
        if (strcmp(n, name) == 0) {
            return s->sigs[i];
        }
    }
    arity = rg_lookup_type_signal(s->name, name);
    if (arity < 0) {
        return NULL;
    }
    if (s->nsigs >= s->csigs) {
        int32_t cap = s->csigs < 4 ? 4 : s->csigs * 2;
        char **names = (char **) realloc(s->sig_names, (size_t) cap * sizeof(char *));
        RGSignal **sigs = (RGSignal **) realloc(s->sigs, (size_t) cap * sizeof(RGSignal *));
        if (names == NULL || sigs == NULL) {
            rg_die("out of memory");
        }
        s->sig_names = names;
        s->sigs = sigs;
        s->csigs = cap;
    }
    s->sig_names[s->nsigs] = rg_strdup(name);
    s->sigs[s->nsigs] = rg_new_signal(name, arity);
    s->sigs[s->nsigs]->object_id = s->object_id;
    s->nsigs++;
    return s->sigs[s->nsigs - 1];
}

int32_t rg_fn_same(const RGValue *a, const RGValue *b) {
    RGFnVal *fa = rg_as_fn(a);
    RGFnVal *fb = rg_as_fn(b);
    if (fa == NULL || fb == NULL) {
        return 0;
    }
    if (fa->ncaps > 0 || fb->ncaps > 0) {
        return fa == fb;
    }
    return fa->fn == fb->fn && fa->arity == fb->arity;
}

uint32_t rg_fn_hash(const RGValue *v) {
    RGFnVal *f = rg_as_fn(v);
    uintptr_t bits;
    if (f == NULL) {
        return 0;
    }
    if (f->ncaps > 0) {
        bits = (uintptr_t) f;
    } else {
        bits = (uintptr_t) f->fn ^ (uintptr_t) (uint32_t) f->arity;
    }
    return (uint32_t) bits ^ (uint32_t) (bits >> 32);
}

static int32_t rg_same_fn(const RGValue *a, const RGValue *b) {
    return rg_fn_same(a, b);
}

static void rg_signal_emit_now(RGSignal *sig, RGValue *args, int32_t argc) {
    int32_t n;
    int32_t i;
    RGValue *copied;
    int32_t *once_copy;
    if (sig == NULL) {
        return;
    }
    if (g_emit_depth >= 64) {
        rg_fail("signal emit nested too deeply");
        return;
    }
    n = sig->nlisten;
    copied = NULL;
    once_copy = NULL;
    if (n > 0) {
        copied = (RGValue *) calloc((size_t) n, sizeof(RGValue));
        if (copied == NULL) {
            rg_die("out of memory");
        }
        for (i = 0; i < n; i++) {
            rg_copy(&copied[i], &sig->listeners[i]);
        }
        if (sig->once != NULL) {
            once_copy = (int32_t *) malloc((size_t) n * sizeof(int32_t));
            if (once_copy == NULL) {
                rg_die("out of memory");
            }
            memcpy(once_copy, sig->once, (size_t) n * sizeof(int32_t));
        }
    }
    g_emit_depth++;
    for (i = 0; i < n; i++) {
        RGValue *frame;
        RGValue out;
        memset(&out, 0, sizeof(out));
        int32_t j;
        frame = (RGValue *) calloc((size_t) (argc + 1), sizeof(RGValue));
        if (frame == NULL) {
            rg_die("out of memory");
        }
        rg_copy(&frame[0], &copied[i]);
        for (j = 0; j < argc; j++) {
            rg_copy(&frame[j + 1], args != NULL ? &args[j] : NULL);
        }
        rg_set_void(&out);
        rg_call_val(&out, frame, argc + 1);
        rg_drop_n(frame, argc + 1);
        rg_drop(&out);
        free(frame);
        if (once_copy != NULL && once_copy[i]) {
            rg_signal_listen_remove(sig, &copied[i]);
        }
        if (rg_has_throw()) {
            break;
        }
    }
    g_emit_depth--;
    rg_drop_n(copied, n);
    free(copied);
    free(once_copy);
}

static void rg_signal_listen_add(RGSignal *sig, const RGValue *fn, int32_t once_flag) {
    int32_t i;
    if (sig == NULL) {
        return;
    }
    for (i = 0; i < sig->nlisten; i++) {
        if (rg_same_fn(&sig->listeners[i], fn)) {
            if (once_flag && sig->once != NULL) {
                sig->once[i] = 1;
            }
            return;
        }
    }
    if (sig->nlisten >= sig->clisten) {
        int32_t cap = sig->clisten < 4 ? 4 : sig->clisten * 2;
        RGValue *next = (RGValue *) realloc(sig->listeners, (size_t) cap * sizeof(RGValue));
        if (next != NULL && cap > sig->clisten) {
            memset(next + sig->clisten, 0, (size_t) (cap - sig->clisten) * sizeof(RGValue));
        }
        int32_t *once_next;
        if (next == NULL) {
            rg_die("out of memory");
        }
        sig->listeners = next;
        if (sig->once != NULL || once_flag) {
            once_next = (int32_t *) realloc(sig->once, (size_t) cap * sizeof(int32_t));
            if (once_next == NULL) {
                rg_die("out of memory");
            }
            if (sig->once == NULL) {
                memset(once_next, 0, (size_t) cap * sizeof(int32_t));
            } else if (cap > sig->clisten) {
                memset(once_next + sig->clisten, 0, (size_t) (cap - sig->clisten) * sizeof(int32_t));
            }
            sig->once = once_next;
        }
        sig->clisten = cap;
    }
    if (once_flag && sig->once == NULL) {
        sig->once = (int32_t *) calloc((size_t) sig->clisten, sizeof(int32_t));
        if (sig->once == NULL) {
            rg_die("out of memory");
        }
    }
    if (sig->once != NULL) {
        sig->once[sig->nlisten] = once_flag ? 1 : 0;
    }
    rg_copy(&sig->listeners[sig->nlisten], fn);
    sig->nlisten++;
}

static void rg_signal_listen_remove(RGSignal *sig, const RGValue *fn) {
    int32_t i;
    if (sig == NULL) {
        return;
    }
    for (i = 0; i < sig->nlisten; i++) {
        if (rg_same_fn(&sig->listeners[i], fn)) {
            int32_t j;
            for (j = i + 1; j < sig->nlisten; j++) {
                sig->listeners[j - 1] = sig->listeners[j];
                if (sig->once != NULL) {
                    sig->once[j - 1] = sig->once[j];
                }
            }
            sig->nlisten--;
            return;
        }
    }
}

static void rg_signal_method(RGValue *dest, RGValue *base, int32_t argc, const char *name) {
    RGSignal *sig = rg_as_signal(&base[0]);
    int32_t nargs = argc - 1;
    if (sig == NULL) {
        rg_fail("can only call signal methods on a signal");
        return;
    }
    if (strcmp(name, "connect") == 0) {
        if (nargs != 1) {
            rg_fail("signal connect takes 1 argument");
            return;
        }
        if (rg_as_fn(&base[1]) == NULL) {
            rg_fail("signal connect expects a function");
            return;
        }
        if (rg_as_fn(&base[1])->arity >= 0 && rg_as_fn(&base[1])->arity != sig->arity) {
            rg_fail("signal connect expected different arity");
            return;
        }
        if (g_godot_signal != NULL && sig->object_id != 0) {
            g_godot_signal(sig->object_id, sig->name, RG_GODOT_CONNECT, &base[1], 1);
            rg_set_void(dest);
            return;
        }
        rg_signal_listen_add(sig, &base[1], 0);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "connect_once") == 0) {
        if (nargs != 1) {
            rg_fail("signal connect takes 1 argument");
            return;
        }
        if (rg_as_fn(&base[1]) == NULL) {
            rg_fail("signal connect expects a function");
            return;
        }
        if (rg_as_fn(&base[1])->arity >= 0 && rg_as_fn(&base[1])->arity != sig->arity) {
            rg_fail("signal connect expected different arity");
            return;
        }
        if (g_godot_signal != NULL && sig->object_id != 0) {
            g_godot_signal(sig->object_id, sig->name, RG_GODOT_CONNECT_ONCE, &base[1], 1);
            rg_set_void(dest);
            return;
        }
        rg_signal_listen_add(sig, &base[1], 1);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "disconnect") == 0) {
        if (nargs != 1) {
            rg_fail("signal disconnect takes 1 argument");
            return;
        }
        if (rg_as_fn(&base[1]) == NULL) {
            rg_fail("signal disconnect expects a function");
            return;
        }
        if (g_godot_signal != NULL && sig->object_id != 0) {
            g_godot_signal(sig->object_id, sig->name, RG_GODOT_DISCONNECT, &base[1], 1);
            rg_set_void(dest);
            return;
        }
        rg_signal_listen_remove(sig, &base[1]);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "emit") == 0 || strcmp(name, "emit_deferred") == 0) {
        if (nargs != sig->arity) {
            rg_fail("signal emit arity mismatch");
            return;
        }
        if (g_godot_signal != NULL && sig->object_id != 0) {
            g_godot_signal(sig->object_id, sig->name, RG_GODOT_EMIT,
                    nargs > 0 ? &base[1] : NULL, nargs);
            rg_set_void(dest);
            return;
        }
        if (strcmp(name, "emit_deferred") == 0) {
            RGDeferred *item = (RGDeferred *) malloc(sizeof(RGDeferred));
            int32_t i;
            if (item == NULL) {
                rg_die("out of memory");
            }
            item->sig = sig;
            item->argc = nargs;
            item->args = NULL;
            item->next = NULL;
            if (nargs > 0) {
                item->args = (RGValue *) malloc((size_t) nargs * sizeof(RGValue));
                if (item->args == NULL) {
                    rg_die("out of memory");
                }
                for (i = 0; i < nargs; i++) {
                    rg_copy(&item->args[i], &base[i + 1]);
                }
            }
            if (g_deferred_tail == NULL) {
                g_deferred_head = item;
                g_deferred_tail = item;
            } else {
                g_deferred_tail->next = item;
                g_deferred_tail = item;
            }
            rg_set_void(dest);
            return;
        }
        rg_signal_emit_now(sig, nargs > 0 ? &base[1] : NULL, nargs);
        rg_set_void(dest);
        return;
    }
    {
        char msg[512];
        snprintf(msg, sizeof(msg), "signal '%s' has no method '%s'", sig->name != NULL ? sig->name : "", name);
        rg_fail(msg);
    }
}

void rg_flush_deferred(void) {
    int32_t waves = 0;
    while (g_deferred_head != NULL) {
        RGDeferred *batch;
        RGDeferred *item;
        if (++waves > 64) {
            rg_fail("deferred emit nested too deeply");
            return;
        }
        batch = g_deferred_head;
        g_deferred_head = NULL;
        g_deferred_tail = NULL;
        item = batch;
        while (item != NULL) {
            RGDeferred *next = item->next;
            rg_signal_emit_now(item->sig, item->args, item->argc);
            free(item->args);
            free(item);
            item = next;
            if (rg_has_throw()) {
                while (item != NULL) {
                    next = item->next;
                    free(item->args);
                    free(item);
                    item = next;
                }
                return;
            }
        }
    }
}

static RGFuture *rg_new_future(void) {
    RGFuture *fut = (RGFuture *) malloc(sizeof(RGFuture));
    if (fut == NULL) {
        rg_die("out of memory");
    }
    fut->refs = 1;
    fut->state = RG_FUT_PENDING;
    rg_clear(&fut->result);
    rg_clear(&fut->error);
    return fut;
}

static void rg_put_future(RGValue *dest, RGFuture *fut) {
    if (dest == NULL) {
        return;
    }
    rg_drop(dest);
    dest->kind = RG_FUTURE;
    dest->i = 0;
    dest->p = (const char *) fut;
}

static void rg_drop_future_ptr(RGFuture *fut) {
    RGValue tmp;
    memset(&tmp, 0, sizeof(tmp));
    if (fut == NULL) {
        return;
    }
    rg_clear(&tmp);
    tmp.kind = RG_FUTURE;
    tmp.p = (const char *) fut;
    rg_drop(&tmp);
}

static void rg_host_future_join(RGValue *dest, RGValue *args, int32_t argc, int32_t race) {
    RGArray *arr;
    RGJoin *j;
    int32_t i;
    if (argc != 1) {
        rg_fail("Future join takes 1 argument");
        return;
    }
    arr = rg_as_array(args);
    if (arr == NULL) {
        rg_fail("Future join expects Array of Future");
        return;
    }
    for (i = 0; i < arr->len; i++) {
        if (rg_as_future(&arr->items[i]) == NULL) {
            rg_fail("Future join expects Array of Future");
            return;
        }
    }
    if (arr->len == 0) {
        RGFuture *out = rg_new_future();
        rg_put_future(dest, out);
        if (race) {
            RGValue err;
            memset(&err, 0, sizeof(err));
            rg_set_string(&err, "Future.race on empty Array");
            rg_future_fail(out, &err);
        } else {
            RGValue empty;
            memset(&empty, 0, sizeof(empty));
            rg_array(&empty, NULL, 0);
            rg_future_ready(out, &empty);
        }
        return;
    }
    j = (RGJoin *) malloc(sizeof(RGJoin));
    if (j == NULL) {
        rg_die("out of memory");
    }
    j->kind = race ? 1 : 0;
    j->done = 0;
    j->n = arr->len;
    j->out = rg_new_future();
    rg_retain_future(j->out);
    j->ins = (RGFuture **) malloc((size_t) j->n * sizeof(RGFuture *));
    if (j->ins == NULL) {
        rg_die("out of memory");
    }
    for (i = 0; i < j->n; i++) {
        j->ins[i] = rg_as_future(&arr->items[i]);
        rg_retain_future(j->ins[i]);
    }
    j->next = g_joins;
    g_joins = j;
    rg_put_future(dest, j->out);
    rg_check_joins();
}

#define RG_UI_MAX 16384

static RGWin *rg_ui_find(int64_t id) {
    RGWin *w;
    for (w = g_wins; w != NULL; w = w->next) {
        if (w->id == id && w->alive) {
            return w;
        }
    }
    return NULL;
}

static int32_t rg_ui_alive_id(int64_t id) {
    return rg_ui_find(id) != NULL;
}

static int64_t rg_ui_int(RGValue *args, int32_t i, int32_t argc) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_INT) {
        rg_fail("__ui expects Int");
        return 0;
    }
    return args[i].i;
}

static const char *rg_ui_str(RGValue *args, int32_t i, int32_t argc) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_STRING) {
        rg_fail("__ui expects String");
        return "";
    }
    return args[i].p != NULL ? args[i].p : "";
}

static int32_t rg_ui_bool(RGValue *args, int32_t i, int32_t argc) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_BOOL) {
        rg_fail("__ui expects Bool");
        return 0;
    }
    return args[i].i != 0;
}

#include "host_ui.c"

void rg_set_argv(int32_t argc, char **argv) {
    if (argc > 0 && argv != NULL) {
        g_argc = argc - 1;
        g_argv = argv + 1;
        return;
    }
    g_argc = 0;
    g_argv = NULL;
}

static void rg_rng_ensure(void) {
    if (!g_rng_seeded) {
        uint64_t seed = ((uint64_t) rg_now_ms()) * 1000000ULL + 0x123456789abcdef0ULL;
        g_rng_state = seed | 1ULL;
        g_rng_seeded = 1;
    }
}

static uint64_t rg_rng_next_u64(void) {
    rg_rng_ensure();
    g_rng_state = g_rng_state * 6364136223846793005ULL + 1ULL;
    return g_rng_state;
}

static uint32_t rg_rand32(void) {
    return (uint32_t) (rg_rng_next_u64() >> 32);
}

static int32_t rg_rand_int(int32_t n) {
    uint32_t bits;
    if (n <= 0) {
        return 0;
    }
    bits = (uint32_t) (rg_rng_next_u64() >> 33);
    return (int32_t) (bits % (uint32_t) n);
}

static double rg_rand_f64(void) {
    uint64_t bits = rg_rng_next_u64() >> 11;
    return (double) bits / 9007199254740992.0;
}

static int32_t rg_rand_bytes(unsigned char *out, size_t n) {
    if (out == NULL || n == 0) {
        return 0;
    }
#if defined(_WIN32)
    {
        HMODULE bcrypt = LoadLibraryW(L"bcrypt.dll");
        typedef LONG (WINAPI *GenFn)(void *, unsigned char *, unsigned long, unsigned long);
        GenFn gen;
        LONG st;
        if (bcrypt == NULL) {
            return 0;
        }
        gen = (GenFn) GetProcAddress(bcrypt, "BCryptGenRandom");
        if (gen == NULL) {
            FreeLibrary(bcrypt);
            return 0;
        }
        st = gen(NULL, out, (unsigned long) n, 2u);
        FreeLibrary(bcrypt);
        return st >= 0;
    }
#else
    {
        int fd = open("/dev/urandom", O_RDONLY);
        size_t got = 0;
        if (fd < 0) {
            return 0;
        }
        while (got < n) {
            ssize_t r = read(fd, out + got, n - got);
            if (r <= 0) {
                close(fd);
                return 0;
            }
            got += (size_t) r;
        }
        close(fd);
        return 1;
    }
#endif
}

static const char *rg_arg_str(RGValue *args, int32_t i, int32_t argc, const char *who) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_STRING) {
        char msg[256];
        snprintf(msg, sizeof(msg), "%s expects String", who != NULL ? who : "value");
        rg_fail(msg);
        return "";
    }
    return args[i].p != NULL ? args[i].p : "";
}

static int64_t rg_arg_int(RGValue *args, int32_t i, int32_t argc, const char *who) {
    if (args == NULL || i < 0 || i >= argc || args[i].kind != RG_INT) {
        char msg[256];
        snprintf(msg, sizeof(msg), "%s expects Int", who != NULL ? who : "value");
        rg_fail(msg);
        return 0;
    }
    return args[i].i;
}

static void rg_slash(char *s) {
    for (; s != NULL && *s != '\0'; s++) {
        if (*s == '\\') {
            *s = '/';
        }
    }
}

static int32_t rg_path_abs(const char *s) {
    if (s == NULL || s[0] == '\0') {
        return 0;
    }
    if (s[0] == '/') {
        return 1;
    }
    return ((s[0] >= 'A' && s[0] <= 'Z') || (s[0] >= 'a' && s[0] <= 'z')) && s[1] == ':';
}

static int rg_hex_digit(char c) {
    return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');
}

static char rg_hex_lower(char c) {
    return (c >= 'A' && c <= 'F') ? (char) (c + 32) : c;
}

static char *rg_uuid_hex32(const char *s) {
    char *hex;
    int32_t n = 0;
    hex = (char *) malloc(33);
    if (hex == NULL) {
        rg_die("out of memory");
    }
    for (; s != NULL && *s != '\0'; s++) {
        if (*s == '-') {
            continue;
        }
        if (!rg_hex_digit(*s) || n >= 32) {
            free(hex);
            return NULL;
        }
        hex[n++] = rg_hex_lower(*s);
    }
    if (n != 32) {
        free(hex);
        return NULL;
    }
    hex[32] = '\0';
    return hex;
}

static char *rg_uuid_dash(const char *hex) {
    char *out = (char *) malloc(37);
    if (out == NULL) {
        rg_die("out of memory");
    }
    memcpy(out, hex, 8);
    out[8] = '-';
    memcpy(out + 9, hex + 8, 4);
    out[13] = '-';
    memcpy(out + 14, hex + 12, 4);
    out[18] = '-';
    memcpy(out + 19, hex + 16, 4);
    out[23] = '-';
    memcpy(out + 24, hex + 20, 12);
    out[36] = '\0';
    return out;
}

static void rg_checks_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "eq") == 0 || strcmp(name, "neq") == 0) {
        int32_t same;
        if (argc != 2) {
            rg_fail("checks.eq takes 2 argument(s)");
            return;
        }
        if (!rg_numeric(&args[0]) || !rg_numeric(&args[1])) {
            rg_fail("checks.eq expects numbers");
            return;
        }
        same = rg_eq(&args[0], &args[1]);
        if (strcmp(name, "eq") == 0 ? !same : same) {
            rg_fail("assertion failed");
            return;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "eq_string") == 0) {
        const char *a;
        const char *b;
        if (argc != 2) {
            rg_fail("checks.eq_string takes 2 argument(s)");
            return;
        }
        a = rg_arg_str(args, 0, argc, "checks.eq_string");
        b = rg_arg_str(args, 1, argc, "checks.eq_string");
        if (strcmp(a, b) != 0) {
            rg_fail("assertion failed");
            return;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "that") == 0 || strcmp(name, "truthy") == 0) {
        if (argc != 1) {
            rg_fail("checks.that takes 1 argument(s)");
            return;
        }
        if (!rg_truthy(&args[0])) {
            rg_fail("assertion failed");
            return;
        }
        rg_set_void(dest);
        return;
    }
    rg_fail("unknown function checks");
    return;
}

static void rg_process_run(RGValue *dest, RGValue *args, int32_t argc, int with_opts);

static void rg_process_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "argc") == 0 || strcmp(name, "argv_len") == 0) {
        if (argc != 0) {
            rg_fail("process.argc takes 0 arguments");
            return;
        }
        rg_set_int(dest, g_argc);
        return;
    }
    if (strcmp(name, "argv") == 0) {
        int64_t i;
        if (argc != 1 || args == NULL || args[0].kind != RG_INT) {
            rg_fail("argv index must be Int");
            return;
        }
        i = args[0].i;
        if (i < 0 || i >= g_argc || g_argv == NULL) {
            rg_fail("argv index out of range");
            return;
        }
        rg_set_string(dest, g_argv[i] != NULL ? g_argv[i] : "");
        return;
    }
    if (strcmp(name, "has_env") == 0) {
        const char *key;
        if (argc != 1) {
            rg_fail("process.has_env takes 1 argument");
            return;
        }
        key = rg_arg_str(args, 0, argc, "process.has_env");
        rg_set_bool(dest, getenv(key) != NULL);
        return;
    }
    if (strcmp(name, "env") == 0) {
        const char *key;
        const char *val;
        if (argc != 1) {
            rg_fail("process.env takes 1 argument");
            return;
        }
        key = rg_arg_str(args, 0, argc, "process.env");
        val = getenv(key);
        if (val == NULL) {
            rg_set_void(dest);
            return;
        }
        rg_set_string(dest, val);
        return;
    }
    if (strcmp(name, "run") == 0) {
        rg_process_run(dest, args, argc, 0);
        return;
    }
    if (strcmp(name, "run_opts") == 0) {
        rg_process_run(dest, args, argc, 1);
        return;
    }
    rg_fail("unknown function process");
    return;
}

static void rg_math_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "pow") == 0) {
        int64_t base;
        int64_t exp;
        uint64_t r;
        uint64_t b;
        uint64_t e;
        if (argc != 2) {
            rg_fail("__math.pow takes 2 arguments");
            return;
        }
        base = rg_arg_int(args, 0, argc, "__math.pow");
        exp = rg_arg_int(args, 1, argc, "__math.pow");
        if (exp < 0) {
            rg_set_int(dest, 0);
            return;
        }
        r = 1;
        b = (uint64_t) base;
        e = (uint64_t) exp;
        while (e != 0) {
            if ((e & 1u) != 0) {
                r *= b;
            }
            e >>= 1;
            if (e != 0) {
                b *= b;
            }
        }
        rg_set_int(dest, (int64_t) r);
        return;
    }
    if (strcmp(name, "rand_int") == 0) {
        int64_t n;
        if (argc != 1) {
            rg_fail("__math.rand_int takes 1 argument");
            return;
        }
        n = rg_arg_int(args, 0, argc, "__math.rand_int");
        if (n <= 0) {
            rg_fail("__math.rand_int expects n > 0");
            return;
        }
        if (n > INT_MAX) {
            n = INT_MAX;
        }
        rg_set_int(dest, (int64_t) rg_rand_int((int32_t) n));
        return;
    }
    if (strcmp(name, "random") == 0) {
        if (argc != 0) {
            rg_fail("__math.random takes 0 arguments");
            return;
        }
        rg_set_float(dest, rg_rand_f64());
        return;
    }
    if (strcmp(name, "seed") == 0) {
        int64_t n;
        if (argc != 1) {
            rg_fail("__math.seed takes 1 argument");
            return;
        }
        n = rg_arg_int(args, 0, argc, "__math.seed");
        g_rng_state = (uint64_t) n;
        g_rng_seeded = 1;
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "to_float") == 0) {
        if (argc != 1) {
            rg_fail("__math.to_float takes 1 argument");
            return;
        }
        rg_set_float(dest, (double) rg_arg_int(args, 0, argc, "__math.to_float"));
        return;
    }
    if (strcmp(name, "sin") == 0 || strcmp(name, "cos") == 0 || strcmp(name, "sqrt") == 0
            || strcmp(name, "floor") == 0 || strcmp(name, "ceil") == 0 || strcmp(name, "to_int") == 0) {
        double n;
        if (argc != 1) {
            rg_fail("__math expects 1 argument");
            return;
        }
        if (!rg_numeric(&args[0])) {
            rg_fail("__math expects Float");
            return;
        }
        n = rg_f64(&args[0]);
        if (strcmp(name, "sin") == 0) {
            rg_set_float(dest, sin(n));
            return;
        }
        if (strcmp(name, "cos") == 0) {
            rg_set_float(dest, cos(n));
            return;
        }
        if (strcmp(name, "sqrt") == 0) {
            if (n < 0.0) {
                rg_fail("__math.sqrt expects n >= 0");
                return;
            }
            rg_set_float(dest, sqrt(n));
            return;
        }
        if (strcmp(name, "floor") == 0) {
            rg_set_float(dest, floor(n));
            return;
        }
        if (strcmp(name, "ceil") == 0) {
            rg_set_float(dest, ceil(n));
            return;
        }
        if (isnan(n)) {
            rg_set_int(dest, 0);
            return;
        }
        if (n >= 9223372036854775808.0) {
            rg_set_int(dest, INT64_MAX);
            return;
        }
        if (n <= -9223372036854775808.0) {
            rg_set_int(dest, INT64_MIN);
            return;
        }
        rg_set_int(dest, (int64_t) n);
        return;
    }
    if (strcmp(name, "atan2") == 0 || strcmp(name, "powf") == 0) {
        double a;
        double b;
        if (argc != 2) {
            rg_fail("__math expects 2 arguments");
            return;
        }
        if (!rg_numeric(&args[0]) || !rg_numeric(&args[1])) {
            rg_fail("__math expects Float");
            return;
        }
        a = rg_f64(&args[0]);
        b = rg_f64(&args[1]);
        if (strcmp(name, "atan2") == 0) {
            rg_set_float(dest, atan2(a, b));
            return;
        }
        rg_set_float(dest, pow(a, b));
        return;
    }
    rg_fail("unknown function __math");
    return;
}

static char *rg_str_replace(const char *s, const char *from, const char *to) {
    size_t nf;
    size_t nt;
    size_t cap;
    size_t len;
    const char *p;
    char *out;
    if (from == NULL || from[0] == '\0') {
        return rg_strdup(s);
    }
    nf = strlen(from);
    nt = strlen(to);
    cap = strlen(s) + 1;
    if (cap < 16) {
        cap = 16;
    }
    out = (char *) malloc(cap);
    if (out == NULL) {
        rg_die("out of memory");
    }
    len = 0;
    p = s;
    while (*p != '\0') {
        if (strncmp(p, from, nf) == 0) {
            if (len + nt + 1 > cap) {
                while (len + nt + 1 > cap) {
                    cap *= 2;
                }
                out = (char *) realloc(out, cap);
                if (out == NULL) {
                    rg_die("out of memory");
                }
            }
            memcpy(out + len, to, nt);
            len += nt;
            p += nf;
        } else {
            if (len + 2 > cap) {
                cap *= 2;
                out = (char *) realloc(out, cap);
                if (out == NULL) {
                    rg_die("out of memory");
                }
            }
            out[len++] = *p++;
        }
    }
    out[len] = '\0';
    return out;
}

static void rg_str_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "contains") == 0) {
        const char *s;
        const char *sub;
        if (argc != 2) {
            rg_fail("str.contains takes 2 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.contains");
        sub = rg_arg_str(args, 1, argc, "__str.contains");
        rg_set_bool(dest, strstr(s, sub) != NULL);
        return;
    }
    if (strcmp(name, "starts_with") == 0) {
        const char *s;
        const char *prefix;
        size_t n;
        if (argc != 2) {
            rg_fail("str.starts_with takes 2 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.starts_with");
        prefix = rg_arg_str(args, 1, argc, "__str.starts_with");
        n = strlen(prefix);
        rg_set_bool(dest, strlen(s) >= n && strncmp(s, prefix, n) == 0);
        return;
    }
    if (strcmp(name, "ends_with") == 0) {
        const char *s;
        const char *suffix;
        size_t ns;
        size_t np;
        if (argc != 2) {
            rg_fail("str.ends_with takes 2 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.ends_with");
        suffix = rg_arg_str(args, 1, argc, "__str.ends_with");
        ns = strlen(s);
        np = strlen(suffix);
        rg_set_bool(dest, ns >= np && strcmp(s + (ns - np), suffix) == 0);
        return;
    }
    if (strcmp(name, "length") == 0) {
        if (argc != 1) {
            rg_fail("str.length takes 1 argument");
            return;
        }
        rg_set_int(dest, rg_utf16_len(rg_arg_str(args, 0, argc, "__str.length")));
        return;
    }
    if (strcmp(name, "is_empty") == 0) {
        const char *s;
        if (argc != 1) {
            rg_fail("str.is_empty takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.is_empty");
        rg_set_bool(dest, s[0] == '\0');
        return;
    }
    if (strcmp(name, "repeat") == 0) {
        const char *s;
        int64_t n;
        size_t slen;
        size_t total;
        char *out;
        int64_t i;
        if (argc != 2) {
            rg_fail("str.repeat takes 2 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.repeat");
        n = rg_arg_int(args, 1, argc, "__str.repeat");
        if (n < 0) {
            n = 0;
        }
        slen = strlen(s);
        if (n > 0 && s[0] != '\0') {
            int64_t units = rg_utf16_len(s);
            if (units > 0 && units > (16 * 1024 * 1024) / n) {
                rg_fail("str.repeat result too large");
                return;
            }
        }
        if (n > 0 && slen > 0 && (int64_t) slen > RG_MAX_REPEAT_BYTES / n) {
            rg_fail("str.repeat result too large");
            return;
        }
        if (n > INT_MAX) {
            n = INT_MAX;
        }
        total = slen * (size_t) n;
        out = (char *) malloc(total + 1);
        if (out == NULL) {
            rg_die("out of memory");
        }
        for (i = 0; i < n; i++) {
            memcpy(out + (size_t) i * slen, s, slen);
        }
        out[total] = '\0';
        rg_set_string_take(dest, out);
        return;
    }
    if (strcmp(name, "upper") == 0 || strcmp(name, "lower") == 0) {
        const char *s;
        size_t n;
        char *out;
        size_t i;
        int32_t up;
        if (argc != 1) {
            rg_fail("str.upper takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.upper");
        n = strlen(s);
        out = rg_strndup(s, n);
        up = strcmp(name, "upper") == 0;
        for (i = 0; i < n; i++) {
            unsigned char c = (unsigned char) out[i];
            out[i] = (char) (up ? toupper(c) : tolower(c));
        }
        rg_set_string_take(dest, out);
        return;
    }
    if (strcmp(name, "trim") == 0) {
        const char *s;
        const char *end;
        if (argc != 1) {
            rg_fail("str.trim takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.trim");
        while (*s != '\0' && (unsigned char) *s <= ' ') {
            s++;
        }
        end = s + strlen(s);
        while (end > s && (unsigned char) end[-1] <= ' ') {
            end--;
        }
        rg_set_string_take(dest, rg_strndup(s, (size_t) (end - s)));
        return;
    }
    if (strcmp(name, "slice") == 0) {
        const char *s;
        int64_t start;
        int64_t end;
        if (argc != 3) {
            rg_fail("str.slice takes 3 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.slice");
        start = rg_arg_int(args, 1, argc, "__str.slice");
        end = rg_arg_int(args, 2, argc, "__str.slice");
        rg_set_string_take(dest, rg_utf16_slice(s, start, end));
        return;
    }
    if (strcmp(name, "split") == 0) {
        const char *s;
        const char *sep;
        size_t nsep;
        int32_t nparts;
        int32_t i;
        RGArray *arr;
        if (argc != 2) {
            rg_fail("str.split takes 2 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.split");
        sep = rg_arg_str(args, 1, argc, "__str.split");
        nsep = strlen(sep);
        if (nsep == 0) {
            size_t nunits = 0;
            uint16_t *units = rg_utf16_units(s, &nunits);
            if (nunits > (size_t) INT32_MAX) {
                free(units);
                rg_fail("str.split result too large");
                return;
            }
            nparts = (int32_t) nunits;
            arr = rg_alloc_array(nparts);
            for (i = 0; i < nparts; i++) {
                rg_set_string_take(&arr->items[i], rg_utf16_from_units(&units[i], 1));
            }
            free(units);
            rg_set_array(dest, arr);
            return;
        }
        nparts = 1;
        {
            const char *p = s;
            const char *hit;
            while ((hit = strstr(p, sep)) != NULL) {
                nparts++;
                p = hit + nsep;
            }
        }
        arr = rg_alloc_array(nparts);
        {
            const char *p = s;
            for (i = 0; i < nparts; i++) {
                const char *hit = i + 1 == nparts ? NULL : strstr(p, sep);
                if (hit == NULL) {
                    rg_set_string(&arr->items[i], p);
                    break;
                }
                rg_set_string_take(&arr->items[i], rg_strndup(p, (size_t) (hit - p)));
                p = hit + nsep;
            }
        }
        rg_set_array(dest, arr);
        return;
    }
    if (strcmp(name, "replace") == 0) {
        if (argc != 3) {
            rg_fail("str.replace takes 3 arguments");
            return;
        }
        rg_set_string_take(dest, rg_str_replace(
                rg_arg_str(args, 0, argc, "__str.replace"),
                rg_arg_str(args, 1, argc, "__str.replace"),
                rg_arg_str(args, 2, argc, "__str.replace")));
        return;
    }
    if (strcmp(name, "find") == 0) {
        const char *s;
        const char *sub;
        if (argc != 2) {
            rg_fail("str.find takes 2 arguments");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.find");
        sub = rg_arg_str(args, 1, argc, "__str.find");
        rg_set_int(dest, rg_utf16_find(s, sub));
        return;
    }
    if (strcmp(name, "cmp") == 0) {
        const char *a;
        const char *b;
        if (argc != 2) {
            rg_fail("str.cmp takes 2 arguments");
            return;
        }
        a = rg_arg_str(args, 0, argc, "__str.cmp");
        b = rg_arg_str(args, 1, argc, "__str.cmp");
        rg_set_int(dest, rg_utf16_cmp(a, b));
        return;
    }
    if (strcmp(name, "bytes") == 0) {
        const char *s;
        size_t n;
        size_t i;
        RGArray *arr;
        if (argc != 1) {
            rg_fail("str.bytes takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__str.bytes");
        n = strlen(s);
        arr = rg_alloc_array((int32_t) n);
        for (i = 0; i < n; i++) {
            rg_set_int(&arr->items[i], (unsigned char) s[i]);
        }
        rg_set_array(dest, arr);
        return;
    }
    if (strcmp(name, "utf8") == 0) {
        RGArray *arr;
        int32_t i;
        char *buf;
        if (argc != 1) {
            rg_fail("str.utf8 takes 1 argument");
            return;
        }
        arr = rg_as_array(args != NULL ? &args[0] : NULL);
        if (arr == NULL) {
            rg_fail("str.utf8 expects Array[Int]");
            return;
        }
        buf = (char *) malloc((size_t) arr->len + 1);
        if (buf == NULL) {
            rg_die("out of memory");
        }
        for (i = 0; i < arr->len; i++) {
            int64_t b;
            if (arr->items[i].kind != RG_INT) {
                free(buf);
                rg_fail("str.utf8 expects Array[Int]");
                return;
            }
            b = arr->items[i].i;
            if (b < 0 || b > 255) {
                RGValue err;
                free(buf);
                memset(&err, 0, sizeof(err));
                rg_set_string(&err, "str.utf8 byte out of range");
                rg_throw(&err);
                rg_drop(&err);
                return;
            }
            if (b == 0) {
                RGValue err;
                free(buf);
                memset(&err, 0, sizeof(err));
                rg_set_string(&err, "str.utf8 cannot contain NUL");
                rg_throw(&err);
                rg_drop(&err);
                return;
            }
            buf[i] = (char) b;
        }
        buf[arr->len] = '\0';
        if (!rg_utf8_valid((const unsigned char *) buf, (size_t) arr->len)) {
            RGValue err;
            free(buf);
            memset(&err, 0, sizeof(err));
            rg_set_string(&err, "str.utf8 invalid UTF-8");
            rg_throw(&err);
            rg_drop(&err);
            return;
        }
        rg_set_string_take(dest, buf);
        return;
    }
    rg_fail("unknown function __str");
    return;
}

static void rg_uuid_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    static const char *digits = "0123456789abcdef";
    if (strcmp(name, "v4") == 0) {
        char hex[33];
        int32_t i;
        if (argc != 0) {
            rg_fail("__uuid.v4 takes 0 arguments");
            return;
        }
        {
            unsigned char raw[16];
            int32_t have = rg_rand_bytes(raw, sizeof(raw));
            for (i = 0; i < 32; i++) {
                int n;
                if (have) {
                    unsigned char b = raw[i / 2];
                    n = (i % 2) == 0 ? (int) (b >> 4) : (int) (b & 15u);
                } else {
                    n = (int) (rg_rand32() & 15u);
                }
                if (i == 12) {
                    n = 4;
                } else if (i == 16) {
                    n = (n & 3) | 8;
                }
                hex[i] = digits[n];
            }
        }
        hex[32] = '\0';
        rg_set_string_take(dest, rg_uuid_dash(hex));
        return;
    }
    if (strcmp(name, "parse") == 0 || strcmp(name, "valid") == 0) {
        const char *s;
        char *hex;
        if (argc != 1) {
            rg_fail("__uuid expects 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__uuid");
        hex = rg_uuid_hex32(s);
        if (hex == NULL) {
            if (strcmp(name, "valid") == 0) {
                rg_set_bool(dest, 0);
                return;
            }
            {
                RGValue err;
                memset(&err, 0, sizeof(err));
                rg_set_string(&err, "invalid UUID");
                rg_throw(&err);
                rg_set_void(dest);
                return;
            }
        }
        if (strcmp(name, "valid") == 0) {
            free(hex);
            rg_set_bool(dest, 1);
            return;
        }
        rg_set_string_take(dest, rg_uuid_dash(hex));
        free(hex);
        return;
    }
    rg_fail("unknown function __uuid");
    return;
}

static void rg_path_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "join") == 0) {
        char *a;
        char *b;
        size_t na;
        size_t nb;
        int32_t slash;
        char *out;
        if (argc != 2) {
            rg_fail("__path.join takes 2 arguments");
            return;
        }
        a = rg_strdup(rg_arg_str(args, 0, argc, "__path.join"));
        b = rg_strdup(rg_arg_str(args, 1, argc, "__path.join"));
        rg_slash(a);
        rg_slash(b);
        if (rg_path_abs(b) || a[0] == '\0') {
            free(a);
            rg_set_string_take(dest, b);
            return;
        }
        if (b[0] == '\0') {
            free(b);
            rg_set_string_take(dest, a);
            return;
        }
        na = strlen(a);
        nb = strlen(b);
        slash = a[na - 1] != '/';
        out = (char *) malloc(na + (size_t) slash + nb + 1);
        if (out == NULL) {
            rg_die("out of memory");
        }
        memcpy(out, a, na);
        if (slash) {
            out[na] = '/';
        }
        memcpy(out + na + (size_t) slash, b, nb + 1);
        free(a);
        free(b);
        rg_set_string_take(dest, out);
        return;
    }
    if (strcmp(name, "parent") == 0) {
        char *p;
        size_t n;
        char *slash;
        if (argc != 1) {
            rg_fail("__path.parent takes 1 argument");
            return;
        }
        p = rg_strdup(rg_arg_str(args, 0, argc, "__path.parent"));
        rg_slash(p);
        n = strlen(p);
        while (n > 1 && p[n - 1] == '/') {
            p[--n] = '\0';
        }
        slash = strrchr(p, '/');
        if (slash == NULL) {
            free(p);
            rg_set_string(dest, "");
            return;
        }
        if (slash == p) {
            if (slash[1] == '\0') {
                free(p);
                rg_set_string(dest, "");
                return;
            }
            p[1] = '\0';
            rg_set_string_take(dest, p);
            return;
        }
        *slash = '\0';
        rg_set_string_take(dest, p);
        return;
    }
    if (strcmp(name, "stem") == 0) {
        char *p;
        char *leaf;
        char *dot;
        size_t n;
        if (argc != 1) {
            rg_fail("__path.stem takes 1 argument");
            return;
        }
        p = rg_strdup(rg_arg_str(args, 0, argc, "__path.stem"));
        rg_slash(p);
        n = strlen(p);
        while (n > 1 && p[n - 1] == '/') {
            p[--n] = '\0';
        }
        leaf = strrchr(p, '/');
        leaf = leaf == NULL ? p : leaf + 1;
        dot = strrchr(leaf, '.');
        if (dot != NULL && dot != leaf) {
            *dot = '\0';
        }
        rg_set_string(dest, leaf);
        free(p);
        return;
    }
    rg_fail("unknown function __path");
    return;
}

#include "host_http.h"
#include "host_rest.c"
#include "host_os.c"
#include "host_derive.c"
#define RG_AUDIO_RUNTIME 1
#include "host_audio.c"
#define MINIZ_NO_STDIO
#define MINIZ_NO_ARCHIVE_APIS
#define MINIZ_NO_TIME
#include "vendor/miniz/miniz.h"
#include "vendor/miniz/miniz.c"
#include "vendor/tomlc99/toml.h"
#include "host_extra.c"
#include "vendor/tomlc99/toml.c"
#undef malloc
#undef free
#undef calloc
#undef strdup
#include "host_http.c"

typedef struct RGViewSlot {
    const void *key;
    RGValue *pages;
    int32_t n;
    int32_t cap;
    RGValue sheet;
    int has_sheet;
} RGViewSlot;

static RGViewSlot *g_view_nav;
static int32_t g_view_nav_n;
static RGViewSlot *g_view_tabs;
static int32_t g_view_tabs_n;
static RGValue g_view_tab_focus;
static int g_view_tab_focus_set;
static int g_view_redrawing;

static RGViewSlot *rg_view_slot(RGViewSlot **slots, int32_t *count, const void *key, int create) {
    int32_t i;
    for (i = 0; i < *count; i++) {
        if ((*slots)[i].key == key) {
            return &(*slots)[i];
        }
    }
    if (!create) {
        return NULL;
    }
    RGViewSlot *next = (RGViewSlot *) realloc(*slots, (size_t) (*count + 1) * sizeof(RGViewSlot));
    if (next == NULL) {
        rg_die("out of memory");
    }
    *slots = next;
    RGViewSlot *slot = &(*slots)[*count];
    memset(slot, 0, sizeof(RGViewSlot));
    slot->key = key;
    *count += 1;
    return slot;
}

static void rg_view_push_page(RGViewSlot *slot, const RGValue *page) {
    if (slot->n >= slot->cap) {
        int32_t cap = slot->cap < 4 ? 4 : slot->cap * 2;
        RGValue *next = (RGValue *) realloc(slot->pages, (size_t) cap * sizeof(RGValue));
        if (next == NULL) {
            rg_die("out of memory");
        }
        slot->pages = next;
        slot->cap = cap;
    }
    memset(&slot->pages[slot->n], 0, sizeof(RGValue));
    rg_copy(&slot->pages[slot->n], page);
    slot->n += 1;
}

static void rg_view_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (name == NULL) {
        name = "";
    }
    if (strcmp(name, "call_body") == 0 && argc == 1 && args != NULL) {
        rg_call_method(dest, args, 1, "body");
        return;
    }
    if ((strcmp(name, "write_int") == 0 || strcmp(name, "write_string") == 0 || strcmp(name, "write_bool") == 0)
            && argc == 3 && args != NULL && args[1].kind == RG_STRING && args[1].p != NULL) {
        rg_field_set(&args[0], args[1].p, &args[2]);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "watch") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGSignal *sig;
        if (s == NULL) {
            rg_fail("observable state must be a class");
            return;
        }
        sig = rg_struct_signal(s, "changed");
        if (sig == NULL) {
            rg_fail("observable state has no signal 'changed'");
            return;
        }
        if (g_view_redraw.kind == RG_FN) {
            rg_signal_listen_add(sig, &g_view_redraw, 0);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "set_redraw") == 0 && argc == 1 && args != NULL) {
        rg_drop(&g_view_redraw);
        rg_copy(&g_view_redraw, &args[0]);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "nav_push") == 0 && argc == 2 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot;
        if (s == NULL) {
            rg_fail("navigation stack must be a class");
            return;
        }
        slot = rg_view_slot(&g_view_nav, &g_view_nav_n, s, 1);
        rg_view_push_page(slot, &args[1]);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "nav_pop") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_nav, &g_view_nav_n, s, 0);
        if (slot != NULL && slot->n > 0) {
            slot->n -= 1;
            rg_drop(&slot->pages[slot->n]);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "nav_len") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_nav, &g_view_nav_n, s, 0);
        dest->kind = RG_INT;
        dest->i = slot == NULL ? 0 : slot->n;
        return;
    }
    if (strcmp(name, "nav_body") == 0 && argc == 2 && args != NULL && args[1].kind == RG_INT) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_nav, &g_view_nav_n, s, 0);
        if (slot == NULL || args[1].i < 0 || args[1].i >= slot->n) {
            rg_fail("navigation page is missing");
            return;
        }
        rg_call_method(dest, &slot->pages[args[1].i], 1, "body");
        return;
    }
    if (strcmp(name, "nav_sheet") == 0 && argc == 2 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot;
        if (s == NULL) {
            rg_fail("navigation stack must be a class");
            return;
        }
        slot = rg_view_slot(&g_view_nav, &g_view_nav_n, s, 1);
        if (slot->has_sheet) {
            rg_drop(&slot->sheet);
        }
        memset(&slot->sheet, 0, sizeof(RGValue));
        rg_copy(&slot->sheet, &args[1]);
        slot->has_sheet = 1;
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "nav_dismiss") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_nav, &g_view_nav_n, s, 0);
        if (slot != NULL && slot->has_sheet) {
            rg_drop(&slot->sheet);
            slot->has_sheet = 0;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "nav_has_sheet") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_nav, &g_view_nav_n, s, 0);
        dest->kind = RG_BOOL;
        dest->i = slot != NULL && slot->has_sheet ? 1 : 0;
        return;
    }
    if (strcmp(name, "nav_sheet_body") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_nav, &g_view_nav_n, s, 0);
        if (slot == NULL || !slot->has_sheet) {
            rg_fail("navigation sheet is missing");
            return;
        }
        rg_call_method(dest, &slot->sheet, 1, "body");
        return;
    }
    if (strcmp(name, "tab_add") == 0 && argc == 2 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot;
        if (s == NULL) {
            rg_fail("tab view must be a class");
            return;
        }
        slot = rg_view_slot(&g_view_tabs, &g_view_tabs_n, s, 1);
        rg_view_push_page(slot, &args[1]);
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "tab_len") == 0 && argc == 1 && args != NULL) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_tabs, &g_view_tabs_n, s, 0);
        dest->kind = RG_INT;
        dest->i = slot == NULL ? 0 : slot->n;
        return;
    }
    if (strcmp(name, "redraw_begin") == 0 && argc == 0) {
        dest->kind = RG_BOOL;
        if (g_view_redrawing) {
            dest->i = 0;
        } else {
            g_view_redrawing = 1;
            dest->i = 1;
        }
        return;
    }
    if (strcmp(name, "redraw_end") == 0 && argc == 0) {
        g_view_redrawing = 0;
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "invalidate") == 0 && argc == 0) {
        if (g_view_redraw.kind == RG_FN) {
            RGValue frame;
            memset(&frame, 0, sizeof(RGValue));
            rg_copy(&frame, &g_view_redraw);
            rg_call_val(dest, &frame, 1);
            rg_drop(&frame);
            return;
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "tab_bind") == 0 && argc == 1 && args != NULL) {
        if (g_view_tab_focus_set) {
            rg_drop(&g_view_tab_focus);
        }
        memset(&g_view_tab_focus, 0, sizeof(RGValue));
        rg_copy(&g_view_tab_focus, &args[0]);
        g_view_tab_focus_set = 1;
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "tab_pick") == 0 && argc == 1 && args != NULL && args[0].kind == RG_INT) {
        if (g_view_tab_focus_set) {
            RGValue picked;
            memset(&picked, 0, sizeof(RGValue));
            picked.kind = RG_INT;
            picked.i = args[0].i;
            rg_field_set(&g_view_tab_focus, "tab_selected", &picked);
            rg_drop(&picked);
        }
        rg_set_void(dest);
        return;
    }
    if (strcmp(name, "tab_body") == 0 && argc == 2 && args != NULL && args[1].kind == RG_INT) {
        RGStruct *s = rg_as_struct(&args[0]);
        RGViewSlot *slot = s == NULL ? NULL : rg_view_slot(&g_view_tabs, &g_view_tabs_n, s, 0);
        if (slot == NULL || args[1].i < 0 || args[1].i >= slot->n) {
            rg_fail("tab page is missing");
            return;
        }
        rg_call_method(dest, &slot->pages[args[1].i], 1, "body");
        return;
    }
    rg_fail("unknown function __view");
}

void rg_host_call(RGValue *dest, const char *module, const char *name, RGValue *args, int32_t argc) {
    if (dest == NULL) {
        return;
    }
    if (module == NULL) {
        module = "";
    }
    if (name == NULL) {
        name = "";
    }
    if (strcmp(module, "Future") == 0) {
        if (strcmp(name, "all") == 0) {
            rg_host_future_join(dest, args, argc, 0);
            return;
        }
        if (strcmp(name, "race") == 0) {
            rg_host_future_join(dest, args, argc, 1);
            return;
        }
        rg_fail("unknown function Future");
        return;
    }
    if (strcmp(module, "__time") == 0) {
        if (strcmp(name, "now") == 0) {
            if (argc != 0) {
                rg_fail("__time.now takes 0 arguments");
                return;
            }
            rg_set_int(dest, rg_unix_ms());
            return;
        }
        if (strcmp(name, "sleep") == 0 || strcmp(name, "delay") == 0) {
            int64_t ms;
            if (argc != 1 || args == NULL || args[0].kind != RG_INT) {
                rg_fail("__time expects Int");
                return;
            }
            ms = args[0].i;
            if (ms < 0) {
                ms = 0;
            }
            if (ms > RG_MAX_SLEEP_MS) {
                rg_fail("time duration too large");
                return;
            }
            if (strcmp(name, "delay") == 0) {
                RGFuture *fut = rg_new_future();
                rg_put_future(dest, fut);
                rg_add_timer(fut, ms);
                return;
            }
            rg_sleep_ms(ms);
            rg_set_void(dest);
            return;
        }
        rg_fail("unknown function __time");
        return;
    }
    if (strcmp(module, "__ui") == 0) {
        rg_ui_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__view") == 0) {
        rg_view_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__audio") == 0) {
        rg_audio_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "checks") == 0) {
        rg_checks_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "") == 0) {
        if (strcmp(name, "__fmt") == 0) {
            rg_fmt(dest, args, argc);
            return;
        }
        if (strcmp(name, "__assert") == 0) {
            rg_assert_src(dest, args, argc);
            return;
        }
        if (strcmp(name, "__debug") == 0) {
            rg_debug_derived(dest, args, argc);
            return;
        }
        if (strcmp(name, "__clone") == 0) {
            rg_clone_derived(dest, args, argc);
            return;
        }
        if (strcmp(name, "__eq") == 0) {
            rg_eq_derived(dest, args, argc);
            return;
        }
    }
    if (strcmp(module, "process") == 0 || strcmp(module, "") == 0) {
        if (strcmp(module, "process") == 0
                || strcmp(name, "argv") == 0 || strcmp(name, "argv_len") == 0) {
            rg_process_call(dest, name, args, argc);
            return;
        }
    }
    if (strcmp(module, "__math") == 0) {
        rg_math_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__str") == 0) {
        rg_str_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__uuid") == 0) {
        rg_uuid_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__path") == 0) {
        rg_path_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__io") == 0) {
        rg_io_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__json") == 0) {
        rg_json_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__compress") == 0) {
        rg_compress_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__toml") == 0) {
        rg_toml_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__yaml") == 0) {
        rg_yaml_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__log") == 0) {
        rg_log_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__http") == 0) {
        rg_http_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__regex") == 0) {
        rg_regex_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__os") == 0) {
        rg_os_call(dest, name, args, argc);
        return;
    }
    if (strcmp(module, "__sys") == 0) {
        rg_sys_call(dest, name, args, argc);
        return;
    }
    {
        char msg[512];
        snprintf(msg, sizeof(msg), "unknown function %s.%s", module, name);
        rg_fail(msg);
    }
}

static FILE *rg_out(void) {
    return g_write_fp != NULL ? g_write_fp : stdout;
}

static void rg_write(const RGValue *v, RGSeen *seen) {
    if (v == NULL) {
        return;
    }
    switch (v->kind) {
        case RG_BOOL:
            fputs(v->i ? "true" : "false", rg_out());
            break;
        case RG_INT:
            fprintf(rg_out(), "%lld", (long long) v->i);
            break;
        case RG_FLOAT: {
            double x;
            memcpy(&x, &v->i, sizeof(x));
            if (x == (double) (long long) x) {
                fprintf(rg_out(), "%lld", (long long) x);
            } else {
                fprintf(rg_out(), "%g", x);
            }
            break;
        }
        case RG_STRING:
            fputs(v->p != NULL ? v->p : "", rg_out());
            break;
        case RG_RANGE: {
            RGRange *r = rg_as_range(v);
            fprintf(rg_out(), "%lld%s%lld", (long long) v->i, r != NULL && r->inclusive ? "..=" : "..",
                    r != NULL ? (long long) r->end : 0LL);
            break;
        }
        case RG_ARRAY: {
            RGArray *arr = rg_as_array(v);
            if (arr != NULL && !rg_seen_add(seen, arr)) {
                fputs("[...]", rg_out());
                break;
            }
            fputc('[', rg_out());
            int32_t n = arr == NULL ? 0 : arr->len;
            for (int32_t i = 0; i < n; i++) {
                if (i > 0) {
                    fputs(", ", rg_out());
                }
                rg_write(&arr->items[i], seen);
            }
            fputc(']', rg_out());
            rg_seen_remove(seen, arr);
            break;
        }
        case RG_MAP: {
            RGMap *m = rg_as_map(v);
            if (m != NULL && !rg_seen_add(seen, m)) {
                fputs("{...}", rg_out());
                break;
            }
            fputc('{', rg_out());
            int32_t n = m == NULL ? 0 : m->len;
            for (int32_t i = 0; i < n; i++) {
                if (i > 0) {
                    fputs(", ", rg_out());
                }
                fputc('"', rg_out());
                fputs(m->entries[i].key != NULL ? m->entries[i].key : "", rg_out());
                fputs("\": ", rg_out());
                rg_write(&m->entries[i].value, seen);
            }
            fputc('}', rg_out());
            rg_seen_remove(seen, m);
            break;
        }
        case RG_STRUCT: {
            RGStruct *s = rg_as_struct(v);
            if (s != NULL && !rg_seen_add(seen, s)) {
                fputs(s->name != NULL ? s->name : "", rg_out());
                fputs(" { ... }", rg_out());
                break;
            }
            fputs(s != NULL && s->name != NULL ? s->name : "", rg_out());
            fputs(" { ", rg_out());
            int32_t n = s == NULL ? 0 : s->len;
            for (int32_t i = 0; i < n; i++) {
                if (i > 0) {
                    fputs(", ", rg_out());
                }
                fputs(s->fields != NULL && s->fields[i] != NULL ? s->fields[i] : "", rg_out());
                fputs(": ", rg_out());
                rg_write(&s->values[i], seen);
            }
            fputs(" }", rg_out());
            rg_seen_remove(seen, s);
            break;
        }
        case RG_ENUM_TYPE:
            fputs("enum ", rg_out());
            fputs(v->p != NULL ? v->p : "", rg_out());
            break;
        case RG_ENUM: {
            RGEnum *en = rg_as_enum(v);
            fputs(en != NULL && en->type != NULL ? en->type : "", rg_out());
            fputc('.', rg_out());
            fputs(en != NULL && en->variant != NULL ? en->variant : "", rg_out());
            if (en != NULL && en->n > 0 && en->payload != NULL) {
                fputc('(', rg_out());
                for (int32_t i = 0; i < en->n; i++) {
                    if (i > 0) {
                        fputs(", ", rg_out());
                    }
                    rg_write(&en->payload[i], seen);
                }
                fputc(')', rg_out());
            }
            break;
        }
        case RG_FN: {
            RGFnVal *f = rg_as_fn(v);
            if (f != NULL && f->ncaps == 0 && f->name != NULL && f->name[0] != '\0') {
                fputs(f->name, rg_out());
            } else {
                fputs("<fn>", rg_out());
            }
            break;
        }
        case RG_FUTURE:
            fputs("<Future>", rg_out());
            break;
        case RG_SIGNAL: {
            RGSignal *sig = rg_as_signal(v);
            fputs(sig != NULL && sig->name != NULL ? sig->name : "<signal>", rg_out());
            break;
        }
        default:
            break;
    }
}

void rg_print(RGValue *base, int32_t argc) {
    FILE *cap = NULL;
    if (g_print_fn != NULL) {
        cap = tmpfile();
        if (cap != NULL) {
            g_write_fp = cap;
        }
    }
    for (int32_t i = 0; i < argc; i++) {
        char *shown;
        if (i > 0) {
            fputc(' ', rg_out());
        }
        shown = rg_display_text(base != NULL ? &base[i] : NULL);
        if (rg_has_throw()) {
            free(shown);
            break;
        }
        fputs(shown != NULL ? shown : "", rg_out());
        free(shown);
    }
    if (cap != NULL) {
        long n;
        char *buf;
        fflush(cap);
        n = ftell(cap);
        if (n < 0) {
            n = 0;
        }
        buf = (char *) malloc((size_t) n + 1);
        rewind(cap);
        if (buf != NULL) {
            size_t got = fread(buf, 1, (size_t) n, cap);
            buf[got] = 0;
            g_print_fn(buf);
            free(buf);
        }
        g_write_fp = NULL;
        fclose(cap);
        return;
    }
    fputc('\n', stdout);
    fflush(stdout);
}

void rg_test_ok(const char *name) {
    fprintf(stdout, "ok %s\n", name != NULL ? name : "");
    fflush(stdout);
}

void rg_test_fail(const char *name, const RGValue *err) {
    fprintf(stdout, "FAIL %s: ", name != NULL ? name : "");
    if (err != NULL && err->kind == RG_STRING && err->p != NULL) {
        fputs(err->p, stdout);
    } else if (err != NULL) {
        RGSeen seen;
        memset(&seen, 0, sizeof(seen));
        rg_write((RGValue *) err, &seen);
        free(seen.items);
    } else {
        fputs("runtime error", stdout);
    }
    fputc('\n', stdout);
    fflush(stdout);
}

void rg_test_summary(int32_t passed, int32_t total) {
    fprintf(stdout, "%d/%d tests passed\n", (int) passed, (int) total);
    fflush(stdout);
}

int64_t rg_to_exit(const RGValue *v) {
    if (v != NULL && v->kind == RG_INT) {
        return v->i;
    }
    return 0;
}

#if defined(RG_NO_FFI)
void rg_ffi_set_script(const char *path) {
    (void) path;
}

void rg_ffi_type(const char *name, const char **fields, const char **types, int32_t n) {
    (void) name;
    (void) fields;
    (void) types;
    (void) n;
}

void rg_ffi_invoke(RGValue *dest, RGValue *args, int32_t argc, const char *lang, const char *lib,
        const char *symbol, const char *params, const char *ret) {
    (void) args;
    (void) argc;
    (void) lang;
    (void) lib;
    (void) symbol;
    (void) params;
    (void) ret;
    if (dest != NULL) {
        rg_set_void(dest);
    }
    rg_fail("extern FFI is not available in this build");
}
#else
#include "ffi.c"
#endif
