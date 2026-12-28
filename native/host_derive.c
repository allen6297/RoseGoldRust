/* Derive, format, and display helpers for the LLVM/C runtime.
   Included from runtime.c after host_rest.c so RGBuf is available. */

typedef struct RGPtrStack {
    const void **items;
    int32_t n;
    int32_t cap;
} RGPtrStack;

typedef struct RGCloneEnt {
    const void *src;
    RGValue copy;
} RGCloneEnt;

typedef struct RGEqPair {
    uintptr_t a;
    uintptr_t b;
} RGEqPair;

static RGPtrStack g_debug_stack;
static RGCloneEnt *g_clone_map;
static int32_t g_clone_n;
static int32_t g_clone_cap;
static int32_t g_clone_depth;
static RGEqPair *g_eq_seen;
static int32_t g_eq_n;
static int32_t g_eq_cap;
static int32_t g_eq_depth;

static const char *rg_value_type_name(const RGValue *v) {
    if (v == NULL) {
        return "";
    }
    if (v->kind == RG_STRUCT) {
        RGStruct *s = rg_as_struct(v);
        return s != NULL && s->name != NULL ? s->name : "";
    }
    if (v->kind == RG_ENUM) {
        RGEnum *en = rg_as_enum(v);
        return en != NULL && en->type != NULL ? en->type : "";
    }
    if (v->kind == RG_ENUM_TYPE) {
        return v->p != NULL ? v->p : "";
    }
    return "";
}

static RGFn rg_value_method(const RGValue *v, const char *method) {
    const char *ty = rg_value_type_name(v);
    if (ty[0] == '\0') {
        return NULL;
    }
    return rg_lookup_method(ty, method);
}

static int32_t rg_ptr_stack_has(const RGPtrStack *st, const void *p) {
    int32_t i;
    if (st == NULL || p == NULL) {
        return 0;
    }
    for (i = 0; i < st->n; i++) {
        if (st->items[i] == p) {
            return 1;
        }
    }
    return 0;
}

static void rg_ptr_stack_push(RGPtrStack *st, const void *p) {
    if (st == NULL) {
        return;
    }
    if (st->n >= st->cap) {
        int32_t cap = st->cap < 8 ? 8 : st->cap * 2;
        const void **next = (const void **) realloc(st->items, (size_t) cap * sizeof(const void *));
        if (next == NULL) {
            rg_die("out of memory");
        }
        st->items = next;
        st->cap = cap;
    }
    st->items[st->n++] = p;
}

static void rg_ptr_stack_pop(RGPtrStack *st) {
    if (st != NULL && st->n > 0) {
        st->n--;
    }
}

static const void *rg_debug_ptr(const RGValue *v) {
    if (v == NULL) {
        return NULL;
    }
    if (v->kind == RG_STRUCT || v->kind == RG_ARRAY || v->kind == RG_MAP) {
        return v->p;
    }
    return NULL;
}

static void rg_quote_debug(RGBuf *b, const char *text) {
    const unsigned char *p;
    rg_buf_ch(b, '"');
    if (text == NULL) {
        rg_buf_ch(b, '"');
        return;
    }
    for (p = (const unsigned char *) text; *p != '\0'; p++) {
        if (*p == '\\') {
            rg_buf_str(b, "\\\\");
        } else if (*p == '"') {
            rg_buf_str(b, "\\\"");
        } else if (*p == '\n') {
            rg_buf_str(b, "\\n");
        } else if (*p == '\r') {
            rg_buf_str(b, "\\r");
        } else if (*p == '\t') {
            rg_buf_str(b, "\\t");
        } else {
            rg_buf_ch(b, (char) *p);
        }
    }
    rg_buf_ch(b, '"');
}

static void rg_plain_text(RGBuf *b, const RGValue *v, RGSeen *seen);

static void rg_plain_text(RGBuf *b, const RGValue *v, RGSeen *seen) {
    char num[64];
    if (v == NULL) {
        return;
    }
    switch (v->kind) {
        case RG_BOOL:
            rg_buf_str(b, v->i ? "true" : "false");
            break;
        case RG_INT:
            snprintf(num, sizeof(num), "%lld", (long long) v->i);
            rg_buf_str(b, num);
            break;
        case RG_FLOAT: {
            double x;
            memcpy(&x, &v->i, sizeof(x));
            if (x == (double) (long long) x) {
                snprintf(num, sizeof(num), "%lld", (long long) x);
            } else {
                snprintf(num, sizeof(num), "%g", x);
            }
            rg_buf_str(b, num);
            break;
        }
        case RG_STRING:
            rg_buf_str(b, v->p != NULL ? v->p : "");
            break;
        case RG_RANGE: {
            RGRange *r = rg_as_range(v);
            snprintf(num, sizeof(num), "%lld%s%lld", (long long) v->i,
                    r != NULL && r->inclusive ? "..=" : "..",
                    r != NULL ? (long long) r->end : 0LL);
            rg_buf_str(b, num);
            break;
        }
        case RG_ARRAY: {
            RGArray *arr = rg_as_array(v);
            int32_t i;
            if (arr != NULL && !rg_seen_add(seen, arr)) {
                rg_buf_str(b, "[...]");
                break;
            }
            rg_buf_ch(b, '[');
            for (i = 0; arr != NULL && i < arr->len; i++) {
                if (i > 0) {
                    rg_buf_str(b, ", ");
                }
                rg_plain_text(b, &arr->items[i], seen);
            }
            rg_buf_ch(b, ']');
            rg_seen_remove(seen, arr);
            break;
        }
        case RG_MAP: {
            RGMap *m = rg_as_map(v);
            int32_t i;
            if (m != NULL && !rg_seen_add(seen, m)) {
                rg_buf_str(b, "{...}");
                break;
            }
            rg_buf_ch(b, '{');
            for (i = 0; m != NULL && i < m->len; i++) {
                if (i > 0) {
                    rg_buf_str(b, ", ");
                }
                rg_buf_ch(b, '"');
                rg_buf_str(b, m->entries[i].key != NULL ? m->entries[i].key : "");
                rg_buf_str(b, "\": ");
                rg_plain_text(b, &m->entries[i].value, seen);
            }
            rg_buf_ch(b, '}');
            rg_seen_remove(seen, m);
            break;
        }
        case RG_STRUCT: {
            RGStruct *s = rg_as_struct(v);
            int32_t i;
            if (s != NULL && !rg_seen_add(seen, s)) {
                rg_buf_str(b, s->name != NULL ? s->name : "");
                rg_buf_str(b, " { ... }");
                break;
            }
            rg_buf_str(b, s != NULL && s->name != NULL ? s->name : "");
            rg_buf_str(b, " { ");
            for (i = 0; s != NULL && i < s->len; i++) {
                if (i > 0) {
                    rg_buf_str(b, ", ");
                }
                rg_buf_str(b, s->fields != NULL && s->fields[i] != NULL ? s->fields[i] : "");
                rg_buf_str(b, ": ");
                rg_plain_text(b, &s->values[i], seen);
            }
            rg_buf_str(b, " }");
            rg_seen_remove(seen, s);
            break;
        }
        case RG_ENUM_TYPE:
            rg_buf_str(b, "enum ");
            rg_buf_str(b, v->p != NULL ? v->p : "");
            break;
        case RG_ENUM: {
            RGEnum *en = rg_as_enum(v);
            int32_t i;
            rg_buf_str(b, en != NULL && en->type != NULL ? en->type : "");
            rg_buf_ch(b, '.');
            rg_buf_str(b, en != NULL && en->variant != NULL ? en->variant : "");
            if (en != NULL && en->n > 0 && en->payload != NULL) {
                rg_buf_ch(b, '(');
                for (i = 0; i < en->n; i++) {
                    if (i > 0) {
                        rg_buf_str(b, ", ");
                    }
                    rg_plain_text(b, &en->payload[i], seen);
                }
                rg_buf_ch(b, ')');
            }
            break;
        }
        case RG_FN: {
            RGFnVal *f = rg_as_fn(v);
            if (f != NULL && f->ncaps == 0 && f->name != NULL && f->name[0] != '\0') {
                rg_buf_str(b, f->name);
            } else {
                rg_buf_str(b, "<fn>");
            }
            break;
        }
        case RG_FUTURE:
            rg_buf_str(b, "<Future>");
            break;
        case RG_SIGNAL: {
            RGSignal *sig = rg_as_signal(v);
            rg_buf_str(b, sig != NULL && sig->name != NULL ? sig->name : "<signal>");
            break;
        }
        default:
            break;
    }
}

static char *rg_plain_owned(const RGValue *v) {
    RGBuf b;
    memset(&b, 0, sizeof(b));
    RGSeen seen;
    memset(&seen, 0, sizeof(seen));
    rg_plain_text(&b, v, &seen);
    free(seen.items);
    return rg_buf_take(&b);
}

static int32_t rg_debug_text(RGBuf *b, const RGValue *v);
static int32_t rg_debug_plain(RGBuf *b, const RGValue *v);
static int32_t rg_format_enum_debug(RGBuf *b, const char *ty, const char *variant, RGEnum *en);

static int32_t rg_call_debug_method(RGBuf *b, const RGValue *v, RGFn fn) {
    RGValue arg;
    memset(&arg, 0, sizeof(arg));
    RGValue out;
    memset(&out, 0, sizeof(out));
    rg_copy(&arg, v);
    rg_set_void(&out);
    fn(&out, &arg, 1);
    if (rg_has_throw()) {
        rg_drop(&arg);
        rg_drop(&out);
        return 0;
    }
    if (out.kind == RG_STRING) {
        rg_buf_str(b, out.p != NULL ? out.p : "");
    } else {
        char *plain = rg_plain_owned(&out);
        rg_buf_str(b, plain);
        free(plain);
    }
    rg_drop(&arg);
    rg_drop(&out);
    return 1;
}

static int32_t rg_debug_text(RGBuf *b, const RGValue *v) {
    const void *ptr = rg_debug_ptr(v);
    RGFn fn;
    if (ptr != NULL && rg_ptr_stack_has(&g_debug_stack, ptr)) {
        if (v->kind == RG_STRUCT) {
            RGStruct *s = rg_as_struct(v);
            rg_buf_str(b, s != NULL && s->name != NULL ? s->name : "");
            rg_buf_str(b, " { ... }");
        } else if (v->kind == RG_ARRAY) {
            rg_buf_str(b, "[...]");
        } else if (v->kind == RG_MAP) {
            rg_buf_str(b, "{...}");
        } else {
            rg_buf_str(b, "...");
        }
        return 1;
    }
    fn = rg_value_method(v, "debug");
    if (fn != NULL) {
        return rg_call_debug_method(b, v, fn);
    }
    return rg_debug_plain(b, v);
}

static int32_t rg_format_enum_debug(RGBuf *b, const char *ty, const char *variant, RGEnum *en) {
    int32_t i;
    rg_buf_str(b, ty != NULL ? ty : "");
    rg_buf_ch(b, '.');
    rg_buf_str(b, variant != NULL ? variant : "");
    if (en == NULL || en->n <= 0 || en->payload == NULL) {
        return 1;
    }
    rg_buf_ch(b, '(');
    for (i = 0; i < en->n; i++) {
        const char *field = "";
        if (i > 0) {
            rg_buf_str(b, ", ");
        }
        if (en->fields != NULL && en->fields[i] != NULL) {
            field = en->fields[i];
        }
        if (field[0] != '\0') {
            rg_buf_str(b, field);
            rg_buf_str(b, ": ");
        }
        if (!rg_debug_text(b, &en->payload[i])) {
            return 0;
        }
    }
    rg_buf_ch(b, ')');
    return 1;
}

static int32_t rg_debug_plain(RGBuf *b, const RGValue *v) {
    const void *ptr;
    if (v == NULL) {
        return 1;
    }
    if (v->kind == RG_STRING) {
        rg_quote_debug(b, v->p);
        return 1;
    }
    ptr = rg_debug_ptr(v);
    if (v->kind == RG_ARRAY) {
        RGArray *arr = rg_as_array(v);
        int32_t i;
        if (ptr != NULL && rg_ptr_stack_has(&g_debug_stack, ptr)) {
            rg_buf_str(b, "[...]");
            return 1;
        }
        rg_ptr_stack_push(&g_debug_stack, ptr);
        rg_buf_ch(b, '[');
        for (i = 0; arr != NULL && i < arr->len; i++) {
            if (i > 0) {
                rg_buf_str(b, ", ");
            }
            if (!rg_debug_text(b, &arr->items[i])) {
                rg_ptr_stack_pop(&g_debug_stack);
                return 0;
            }
        }
        rg_buf_ch(b, ']');
        rg_ptr_stack_pop(&g_debug_stack);
        return 1;
    }
    if (v->kind == RG_STRUCT) {
        RGStruct *s = rg_as_struct(v);
        int32_t i;
        int32_t wrote = 0;
        if (ptr != NULL && rg_ptr_stack_has(&g_debug_stack, ptr)) {
            rg_buf_str(b, s != NULL && s->name != NULL ? s->name : "");
            rg_buf_str(b, " { ... }");
            return 1;
        }
        rg_ptr_stack_push(&g_debug_stack, ptr);
        rg_buf_str(b, s != NULL && s->name != NULL ? s->name : "");
        rg_buf_str(b, " {");
        for (i = 0; s != NULL && i < s->len; i++) {
            if (wrote) {
                rg_buf_str(b, ", ");
            } else {
                rg_buf_ch(b, ' ');
            }
            rg_buf_str(b, s->fields != NULL && s->fields[i] != NULL ? s->fields[i] : "");
            rg_buf_str(b, ": ");
            if (!rg_debug_text(b, &s->values[i])) {
                rg_ptr_stack_pop(&g_debug_stack);
                return 0;
            }
            wrote = 1;
        }
        if (wrote) {
            rg_buf_str(b, " }");
        } else {
            rg_buf_ch(b, '}');
        }
        rg_ptr_stack_pop(&g_debug_stack);
        return 1;
    }
    if (v->kind == RG_ENUM) {
        RGEnum *en = rg_as_enum(v);
        return rg_format_enum_debug(b,
                en != NULL ? en->type : "",
                en != NULL ? en->variant : "",
                en);
    }
    if (v->kind == RG_MAP) {
        RGMap *m = rg_as_map(v);
        int32_t i;
        if (ptr != NULL && rg_ptr_stack_has(&g_debug_stack, ptr)) {
            rg_buf_str(b, "{...}");
            return 1;
        }
        rg_ptr_stack_push(&g_debug_stack, ptr);
        rg_buf_ch(b, '{');
        for (i = 0; m != NULL && i < m->len; i++) {
            if (i > 0) {
                rg_buf_str(b, ", ");
            }
            rg_buf_ch(b, '"');
            rg_buf_str(b, m->entries[i].key != NULL ? m->entries[i].key : "");
            rg_buf_str(b, "\": ");
            if (!rg_debug_text(b, &m->entries[i].value)) {
                rg_ptr_stack_pop(&g_debug_stack);
                return 0;
            }
        }
        rg_buf_ch(b, '}');
        rg_ptr_stack_pop(&g_debug_stack);
        return 1;
    }
    {
        char *plain = rg_plain_owned(v);
        rg_buf_str(b, plain);
        free(plain);
    }
    return 1;
}

static char *rg_display_text(const RGValue *v) {
    RGFn fn = rg_value_method(v, "debug");
    RGBuf b;
    memset(&b, 0, sizeof(b));
    if (fn != NULL) {
        if (!rg_call_debug_method(&b, v, fn)) {
            free(b.s);
            return rg_strdup("");
        }
        return rg_buf_take(&b);
    }
    return rg_plain_owned(v);
}

static int32_t rg_eq_marked(uintptr_t a, uintptr_t b) {
    uintptr_t lo = a <= b ? a : b;
    uintptr_t hi = a <= b ? b : a;
    int32_t i;
    for (i = 0; i < g_eq_n; i++) {
        if (g_eq_seen[i].a == lo && g_eq_seen[i].b == hi) {
            return 1;
        }
    }
    if (g_eq_n >= g_eq_cap) {
        int32_t cap = g_eq_cap < 8 ? 8 : g_eq_cap * 2;
        RGEqPair *next = (RGEqPair *) realloc(g_eq_seen, (size_t) cap * sizeof(RGEqPair));
        if (next == NULL) {
            rg_die("out of memory");
        }
        g_eq_seen = next;
        g_eq_cap = cap;
    }
    g_eq_seen[g_eq_n].a = lo;
    g_eq_seen[g_eq_n].b = hi;
    g_eq_n++;
    return 0;
}

static int32_t rg_eq_value(const RGValue *left, const RGValue *right);
static int32_t rg_eq_plain_derived(const RGValue *left, const RGValue *right);

static int32_t rg_call_eq_method(const RGValue *left, const RGValue *right, RGFn fn) {
    RGValue args[2];
    memset(args, 0, sizeof(args));
    RGValue out;
    memset(&out, 0, sizeof(out));
    rg_copy(&args[0], left);
    rg_copy(&args[1], right);
    rg_set_void(&out);
    fn(&out, args, 2);
    if (rg_has_throw()) {
        return 0;
    }
    if (out.kind != RG_BOOL) {
        rg_throw_str("eq must return Bool");
        return 0;
    }
    return out.i ? 1 : 0;
}

static int32_t rg_eq_op(const RGValue *a, const RGValue *b) {
    RGFn fn = rg_value_method(a, "eq");
    if (fn != NULL) {
        return rg_call_eq_method(a, b, fn);
    }
    fn = rg_value_method(b, "eq");
    if (fn != NULL) {
        return rg_call_eq_method(b, a, fn);
    }
    return rg_eq(a, b);
}

static int32_t rg_eq_value(const RGValue *left, const RGValue *right) {
    const void *pa = rg_debug_ptr(left);
    const void *pb = rg_debug_ptr(right);
    RGFn fn;
    if (pa != NULL && pb != NULL && pa == pb) {
        return 1;
    }
    if (pa != NULL && pb != NULL) {
        int32_t i;
        uintptr_t lo = (uintptr_t) pa <= (uintptr_t) pb ? (uintptr_t) pa : (uintptr_t) pb;
        uintptr_t hi = (uintptr_t) pa <= (uintptr_t) pb ? (uintptr_t) pb : (uintptr_t) pa;
        for (i = 0; i < g_eq_n; i++) {
            if (g_eq_seen[i].a == lo && g_eq_seen[i].b == hi) {
                return 1;
            }
        }
    }
    fn = rg_value_method(left, "eq");
    if (fn != NULL) {
        return rg_call_eq_method(left, right, fn);
    }
    return rg_eq_plain_derived(left, right);
}

static int32_t rg_eq_plain_derived(const RGValue *left, const RGValue *right) {
    if (left == NULL || right == NULL) {
        return left == right;
    }
    if (left->kind == RG_ARRAY && right->kind == RG_ARRAY) {
        RGArray *a = rg_as_array(left);
        RGArray *b = rg_as_array(right);
        int32_t i;
        if (a == b) {
            return 1;
        }
        if (a == NULL || b == NULL || a->len != b->len) {
            return 0;
        }
        if (rg_eq_marked((uintptr_t) a, (uintptr_t) b)) {
            return 1;
        }
        for (i = 0; i < a->len; i++) {
            if (!rg_eq_value(&a->items[i], &b->items[i])) {
                return 0;
            }
        }
        return 1;
    }
    if (left->kind == RG_MAP && right->kind == RG_MAP) {
        RGMap *a = rg_as_map(left);
        RGMap *b = rg_as_map(right);
        int32_t i;
        if (a == b) {
            return 1;
        }
        if (a == NULL || b == NULL || a->len != b->len) {
            return 0;
        }
        if (rg_eq_marked((uintptr_t) a, (uintptr_t) b)) {
            return 1;
        }
        for (i = 0; i < a->len; i++) {
            const char *key = a->entries[i].key != NULL ? a->entries[i].key : "";
            int32_t j = rg_map_find(b, key);
            if (j < 0 || !rg_eq_value(&a->entries[i].value, &b->entries[j].value)) {
                return 0;
            }
        }
        return 1;
    }
    if (left->kind == RG_STRUCT && right->kind == RG_STRUCT) {
        RGStruct *a = rg_as_struct(left);
        RGStruct *b = rg_as_struct(right);
        int32_t i;
        const char *na;
        const char *nb;
        if (a == b) {
            return 1;
        }
        if (a == NULL || b == NULL) {
            return 0;
        }
        na = a->name != NULL ? a->name : "";
        nb = b->name != NULL ? b->name : "";
        if (strcmp(na, nb) != 0 || a->len != b->len) {
            return 0;
        }
        if (rg_eq_marked((uintptr_t) a, (uintptr_t) b)) {
            return 1;
        }
        for (i = 0; i < a->len; i++) {
            const char *key = a->fields != NULL && a->fields[i] != NULL ? a->fields[i] : "";
            int32_t j = rg_struct_find(b, key);
            if (j < 0 || !rg_eq_value(&a->values[i], &b->values[j])) {
                return 0;
            }
        }
        return 1;
    }
    if (left->kind == RG_ENUM && right->kind == RG_ENUM) {
        RGEnum *a = rg_as_enum(left);
        RGEnum *b = rg_as_enum(right);
        int32_t i;
        const char *ta;
        const char *tb;
        const char *va;
        const char *vb;
        if (a == b) {
            return 1;
        }
        if (a == NULL || b == NULL || a->n != b->n) {
            return 0;
        }
        ta = a->type != NULL ? a->type : "";
        tb = b->type != NULL ? b->type : "";
        va = a->variant != NULL ? a->variant : "";
        vb = b->variant != NULL ? b->variant : "";
        if (strcmp(ta, tb) != 0 || strcmp(va, vb) != 0) {
            return 0;
        }
        for (i = 0; i < a->n; i++) {
            if (!rg_eq_value(&a->payload[i], &b->payload[i])) {
                return 0;
            }
        }
        return 1;
    }
    return rg_eq(left, right);
}

static int32_t rg_clone_lookup(const void *src, RGValue *out) {
    int32_t i;
    if (src == NULL) {
        return 0;
    }
    for (i = 0; i < g_clone_n; i++) {
        if (g_clone_map[i].src == src) {
            rg_copy(out, &g_clone_map[i].copy);
            return 1;
        }
    }
    return 0;
}

static void rg_clone_store(const void *src, const RGValue *copy) {
    if (src == NULL) {
        return;
    }
    if (g_clone_n >= g_clone_cap) {
        int32_t cap = g_clone_cap < 8 ? 8 : g_clone_cap * 2;
        RGCloneEnt *next = (RGCloneEnt *) realloc(g_clone_map, (size_t) cap * sizeof(RGCloneEnt));
        if (next == NULL) {
            rg_die("out of memory");
        }
        g_clone_map = next;
        g_clone_cap = cap;
    }
    g_clone_map[g_clone_n].src = src;
    rg_copy(&g_clone_map[g_clone_n].copy, copy);
    g_clone_n++;
}

static void rg_clone_clear(void) {
    g_clone_n = 0;
}

static int32_t rg_clone_field(RGValue *dest, const RGValue *value);
static int32_t rg_copy_struct_fields(RGValue *dest, RGStruct *src, RGValue *args, int32_t argc, int32_t field_at);
static int32_t rg_copy_enum_payload(RGValue *dest, RGEnum *src);

static RGSignal *rg_clone_signal(RGSignal *src) {
    RGSignal *sig;
    int32_t i;
    if (src == NULL) {
        return NULL;
    }
    sig = rg_new_signal(src->name, src->arity);
    sig->object_id = 0;
    if (src->nlisten > 0 && src->listeners != NULL) {
        sig->listeners = (RGValue *) calloc((size_t) src->nlisten, sizeof(RGValue));
        sig->once = (int32_t *) malloc((size_t) src->nlisten * sizeof(int32_t));
        if (sig->listeners == NULL || sig->once == NULL) {
            rg_die("out of memory");
        }
        sig->nlisten = src->nlisten;
        sig->clisten = src->nlisten;
        for (i = 0; i < src->nlisten; i++) {
            rg_copy(&sig->listeners[i], &src->listeners[i]);
            sig->once[i] = src->once != NULL ? src->once[i] : 0;
        }
    }
    return sig;
}

static int32_t rg_copy_struct_fields(RGValue *dest, RGStruct *src, RGValue *args, int32_t argc, int32_t field_at) {
    RGStruct *made;
    int32_t n = 0;
    int32_t i;
    RGValue boxed;
    memset(&boxed, 0, sizeof(boxed));
    if (src == NULL) {
        rg_throw_str("clone needs a struct, data, class, or enum");
        return 0;
    }
    if (rg_clone_lookup(src, dest)) {
        return 1;
    }
    if (field_at >= 0) {
        n = argc - field_at;
        if (n < 0) {
            n = 0;
        }
    } else {
        n = src->len;
    }
    made = (RGStruct *) malloc(sizeof(RGStruct));
    if (made == NULL) {
        rg_die("out of memory");
    }
    made->refs = 1;
    made->name = rg_strdup(src->name != NULL ? src->name : "");
    made->len = 0;
    made->is_data = src->is_data;
    made->fields = NULL;
    made->values = NULL;
    made->nsigs = 0;
    made->csigs = 0;
    made->sig_names = NULL;
    made->sigs = NULL;
    made->object_id = 0;
    if (n > 0) {
        made->fields = (char **) calloc((size_t) n, sizeof(char *));
        made->values = (RGValue *) calloc((size_t) n, sizeof(RGValue));
        if (made->fields == NULL || made->values == NULL) {
            rg_die("out of memory");
        }
    }
    boxed.kind = RG_STRUCT;
    boxed.i = 0;
    boxed.p = (const char *) made;
    rg_clone_store(src, &boxed);
    for (i = 0; i < n; i++) {
        const char *field;
        int32_t at;
        RGValue copied;
        memset(&copied, 0, sizeof(copied));
        if (field_at >= 0) {
            if (args[field_at + i].kind != RG_STRING) {
                rg_throw_str("derive field name must be a string");
                return 0;
            }
            field = args[field_at + i].p != NULL ? args[field_at + i].p : "";
        } else {
            field = src->fields != NULL && src->fields[i] != NULL ? src->fields[i] : "";
        }
        at = rg_struct_find(src, field);
        if (at < 0) {
            continue;
        }
        made->fields[made->len] = rg_strdup(field);
        rg_set_void(&copied);
        if (!rg_clone_field(&copied, &src->values[at])) {
            return 0;
        }
        rg_copy(&made->values[made->len], &copied);
        made->len++;
    }
    if (src->nsigs > 0) {
        made->csigs = src->nsigs;
        made->sig_names = (char **) calloc((size_t) src->nsigs, sizeof(char *));
        made->sigs = (RGSignal **) calloc((size_t) src->nsigs, sizeof(RGSignal *));
        if (made->sig_names == NULL || made->sigs == NULL) {
            rg_die("out of memory");
        }
        for (i = 0; i < src->nsigs; i++) {
            made->sig_names[i] = rg_strdup(src->sig_names != NULL && src->sig_names[i] != NULL ? src->sig_names[i] : "");
            made->sigs[i] = rg_clone_signal(src->sigs != NULL ? src->sigs[i] : NULL);
        }
        made->nsigs = src->nsigs;
    }
    rg_copy(dest, &boxed);
    return 1;
}

static int32_t rg_copy_enum_payload(RGValue *dest, RGEnum *src) {
    RGEnum *made;
    int32_t i;
    if (src == NULL) {
        rg_throw_str("clone needs a struct, data, class, or enum");
        return 0;
    }
    made = (RGEnum *) malloc(sizeof(RGEnum));
    if (made == NULL) {
        rg_die("out of memory");
    }
    made->refs = 1;
    made->type = rg_strdup(src->type != NULL ? src->type : "");
    made->variant = rg_strdup(src->variant != NULL ? src->variant : "");
    made->n = src->n;
    made->payload = NULL;
    made->fields = NULL;
    if (src->n > 0) {
        made->payload = (RGValue *) calloc((size_t) src->n, sizeof(RGValue));
        if (made->payload == NULL) {
            rg_die("out of memory");
        }
        if (src->fields != NULL) {
            made->fields = (char **) calloc((size_t) src->n, sizeof(char *));
            if (made->fields == NULL) {
                rg_die("out of memory");
            }
        }
        for (i = 0; i < src->n; i++) {
            RGValue copied;
            memset(&copied, 0, sizeof(copied));
            rg_set_void(&copied);
            if (!rg_clone_field(&copied, &src->payload[i])) {
                return 0;
            }
            rg_copy(&made->payload[i], &copied);
            if (made->fields != NULL) {
                made->fields[i] = rg_strdup(src->fields[i] != NULL ? src->fields[i] : "");
            }
        }
    }
    rg_drop(dest);
    dest->kind = RG_ENUM;
    dest->i = 0;
    dest->p = (const char *) made;
    return 1;
}

static int32_t rg_clone_field(RGValue *dest, const RGValue *value) {
    const void *ptr = rg_debug_ptr(value);
    RGFn fn;
    if (ptr != NULL && rg_clone_lookup(ptr, dest)) {
        return 1;
    }
    fn = rg_value_method(value, "clone");
    if (fn != NULL) {
        RGValue arg;
        memset(&arg, 0, sizeof(arg));
        rg_copy(&arg, value);
        fn(dest, &arg, 1);
        return !rg_has_throw();
    }
    if (value != NULL && value->kind == RG_ARRAY) {
        RGArray *src = rg_as_array(value);
        RGArray *made = rg_alloc_array(src != NULL ? src->len : 0);
        int32_t i;
        RGValue boxed;
        memset(&boxed, 0, sizeof(boxed));
        rg_set_array(&boxed, made);
        if (src != NULL) {
            rg_clone_store(src, &boxed);
            for (i = 0; i < src->len; i++) {
                if (!rg_clone_field(&made->items[i], &src->items[i])) {
                    return 0;
                }
            }
        }
        rg_copy(dest, &boxed);
        return 1;
    }
    if (value != NULL && value->kind == RG_MAP) {
        RGMap *src = rg_as_map(value);
        RGMap *made = rg_alloc_map(src != NULL ? src->len : 0);
        int32_t i;
        RGValue boxed;
        memset(&boxed, 0, sizeof(boxed));
        rg_set_map(&boxed, made);
        if (src != NULL) {
            rg_clone_store(src, &boxed);
            for (i = 0; i < src->len; i++) {
                RGValue copied;
                memset(&copied, 0, sizeof(copied));
                rg_set_void(&copied);
                if (!rg_clone_field(&copied, &src->entries[i].value)) {
                    return 0;
                }
                rg_map_put(made, src->entries[i].key != NULL ? src->entries[i].key : "", &copied);
            }
        }
        rg_copy(dest, &boxed);
        return 1;
    }
    if (value != NULL && value->kind == RG_ENUM) {
        return rg_copy_enum_payload(dest, rg_as_enum(value));
    }
    if (value != NULL && value->kind == RG_STRUCT) {
        return rg_copy_struct_fields(dest, rg_as_struct(value), NULL, 0, -1);
    }
    rg_copy(dest, value);
    return 1;
}

void rg_fmt(RGValue *dest, RGValue *args, int32_t argc) {
    const char *fmt;
    const char *p;
    RGBuf out;
    char **shown;
    int32_t nshown;
    int32_t i;
    int32_t used = 0;
    if (dest != NULL) {
        rg_set_void(dest);
    }
    if (argc < 1 || args == NULL) {
        rg_throw_str("print! needs a format string");
        return;
    }
    if (args[0].kind != RG_STRING) {
        rg_throw_str("print! format string must be a literal");
        return;
    }
    fmt = args[0].p != NULL ? args[0].p : "";
    nshown = argc - 1;
    shown = NULL;
    if (nshown > 0) {
        shown = (char **) calloc((size_t) nshown, sizeof(char *));
        if (shown == NULL) {
            rg_die("out of memory");
        }
        for (i = 0; i < nshown; i++) {
            shown[i] = rg_display_text(&args[i + 1]);
            if (rg_has_throw()) {
                int32_t j;
                for (j = 0; j <= i; j++) {
                    free(shown[j]);
                }
                free(shown);
                return;
            }
        }
    }
    memset(&out, 0, sizeof(out));
    p = fmt;
    while (*p != '\0') {
        if (p[0] == '{' && p[1] == '{') {
            rg_buf_ch(&out, '{');
            p += 2;
            continue;
        }
        if (p[0] == '}' && p[1] == '}') {
            rg_buf_ch(&out, '}');
            p += 2;
            continue;
        }
        if (p[0] == '{' && p[1] == '}') {
            if (used >= nshown) {
                rg_throw_str("print! format is missing a value");
                goto fmt_done;
            }
            rg_buf_str(&out, shown[used]);
            used++;
            p += 2;
            continue;
        }
        rg_buf_ch(&out, *p);
        p++;
    }
    if (used != nshown) {
        rg_throw_str("print! format has too many values");
        goto fmt_done;
    }
    rg_buf_ch(&out, '\n');
    {
        char *text = rg_buf_take(&out);
        fputs(text, stdout);
        fflush(stdout);
        free(text);
        out.s = NULL;
    }
fmt_done:
    free(out.s);
    for (i = 0; i < nshown; i++) {
        free(shown[i]);
    }
    free(shown);
}

void rg_assert_src(RGValue *dest, RGValue *args, int32_t argc) {
    if (dest != NULL) {
        rg_set_void(dest);
    }
    if (argc != 2 || args == NULL) {
        rg_throw_str("assert! takes a condition");
        return;
    }
    if (!rg_truthy(&args[0])) {
        RGBuf b;
        memset(&b, 0, sizeof(b));
        rg_buf_str(&b, "assertion failed: ");
        if (args[1].kind == RG_STRING) {
            rg_buf_str(&b, args[1].p != NULL ? args[1].p : "");
        }
        {
            /* rg_set_string stores the pointer; keep the buffer alive for catch/print. */
            rg_throw_str(rg_buf_take(&b));
        }
    }
}

void rg_debug_derived(RGValue *dest, RGValue *args, int32_t argc) {
    const char *ty;
    RGBuf b;
    memset(&b, 0, sizeof(b));
    int32_t i;
    int32_t wrote = 0;
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (argc < 2 || args == NULL) {
        rg_throw_str("debug needs a value and a type name");
        return;
    }
    if (args[1].kind != RG_STRING) {
        rg_throw_str("debug type name must be a string");
        return;
    }
    ty = args[1].p != NULL ? args[1].p : "";
    memset(&b, 0, sizeof(b));
    if (args[0].kind == RG_STRUCT) {
        RGStruct *s = rg_as_struct(&args[0]);
        const void *ptr = s;
        if (ptr != NULL && rg_ptr_stack_has(&g_debug_stack, ptr)) {
            rg_buf_str(&b, ty);
            rg_buf_str(&b, " { ... }");
        } else {
            rg_ptr_stack_push(&g_debug_stack, ptr);
            rg_buf_str(&b, ty);
            rg_buf_str(&b, " {");
            for (i = 2; i < argc; i++) {
                const char *field;
                int32_t at;
                if (args[i].kind != RG_STRING) {
                    rg_ptr_stack_pop(&g_debug_stack);
                    free(b.s);
                    rg_throw_str("debug field name must be a string");
                    return;
                }
                field = args[i].p != NULL ? args[i].p : "";
                at = s != NULL ? rg_struct_find(s, field) : -1;
                if (at < 0) {
                    continue;
                }
                if (wrote) {
                    rg_buf_str(&b, ", ");
                } else {
                    rg_buf_ch(&b, ' ');
                }
                rg_buf_str(&b, field);
                rg_buf_str(&b, ": ");
                if (!rg_debug_text(&b, &s->values[at])) {
                    rg_ptr_stack_pop(&g_debug_stack);
                    free(b.s);
                    return;
                }
                wrote = 1;
            }
            if (wrote) {
                rg_buf_str(&b, " }");
            } else {
                rg_buf_ch(&b, '}');
            }
            rg_ptr_stack_pop(&g_debug_stack);
        }
    } else if (args[0].kind == RG_ENUM) {
        RGEnum *en = rg_as_enum(&args[0]);
        if (!rg_format_enum_debug(&b, ty, en != NULL ? en->variant : "", en)) {
            free(b.s);
            return;
        }
    } else {
        rg_throw_str("debug needs a struct, data, class, or enum");
        return;
    }
    rg_set_string_take(dest, rg_buf_take(&b));
}

void rg_clone_derived(RGValue *dest, RGValue *args, int32_t argc) {
    int32_t i;
    if (dest == NULL) {
        return;
    }
    rg_set_void(dest);
    if (argc < 2 || args == NULL) {
        rg_throw_str("clone needs a value and a type name");
        return;
    }
    if (args[1].kind != RG_STRING) {
        rg_throw_str("clone type name must be a string");
        return;
    }
    for (i = 2; i < argc; i++) {
        if (args[i].kind != RG_STRING) {
            rg_throw_str("derive field name must be a string");
            return;
        }
    }
    g_clone_depth++;
    if (args[0].kind == RG_STRUCT) {
        rg_copy_struct_fields(dest, rg_as_struct(&args[0]), args, argc, 2);
    } else if (args[0].kind == RG_ENUM) {
        rg_copy_enum_payload(dest, rg_as_enum(&args[0]));
    } else {
        rg_throw_str("clone needs a struct, data, class, or enum");
    }
    g_clone_depth--;
    if (g_clone_depth == 0) {
        rg_clone_clear();
    }
}

void rg_eq_derived(RGValue *dest, RGValue *args, int32_t argc) {
    int32_t same = 0;
    int32_t i;
    if (dest == NULL) {
        return;
    }
    rg_set_bool(dest, 0);
    if (argc < 3 || args == NULL) {
        rg_throw_str("eq needs two values and a type name");
        return;
    }
    if (args[2].kind != RG_STRING) {
        rg_throw_str("eq type name must be a string");
        return;
    }
    for (i = 3; i < argc; i++) {
        if (args[i].kind != RG_STRING) {
            rg_throw_str("derive field name must be a string");
            return;
        }
    }
    g_eq_depth++;
    if (args[0].kind == RG_STRUCT && args[1].kind == RG_STRUCT) {
        RGStruct *a = rg_as_struct(&args[0]);
        RGStruct *b = rg_as_struct(&args[1]);
        const char *na = a != NULL && a->name != NULL ? a->name : "";
        const char *nb = b != NULL && b->name != NULL ? b->name : "";
        same = 1;
        if (a == NULL || b == NULL || strcmp(na, nb) != 0) {
            same = 0;
        } else if (a == b || rg_eq_marked((uintptr_t) a, (uintptr_t) b)) {
            same = 1;
        } else {
            for (i = 3; i < argc; i++) {
                const char *field = args[i].p != NULL ? args[i].p : "";
                int32_t ia = rg_struct_find(a, field);
                int32_t ib = rg_struct_find(b, field);
                if (ia < 0 || ib < 0 || !rg_eq_value(&a->values[ia], &b->values[ib])) {
                    same = 0;
                    break;
                }
            }
        }
    } else if (args[0].kind == RG_ENUM && args[1].kind == RG_ENUM) {
        RGEnum *a = rg_as_enum(&args[0]);
        RGEnum *b = rg_as_enum(&args[1]);
        const char *ta = a != NULL && a->type != NULL ? a->type : "";
        const char *tb = b != NULL && b->type != NULL ? b->type : "";
        const char *va = a != NULL && a->variant != NULL ? a->variant : "";
        const char *vb = b != NULL && b->variant != NULL ? b->variant : "";
        same = 1;
        if (a == NULL || b == NULL || strcmp(ta, tb) != 0 || strcmp(va, vb) != 0 || a->n != b->n) {
            same = 0;
        } else {
            for (i = 0; i < a->n; i++) {
                if (!rg_eq_value(&a->payload[i], &b->payload[i])) {
                    same = 0;
                    break;
                }
            }
        }
    }
    g_eq_depth--;
    if (g_eq_depth == 0) {
        g_eq_n = 0;
    }
    if (!rg_has_throw()) {
        rg_set_bool(dest, same);
    }
}
