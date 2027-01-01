/* Compression, TOML, YAML, and process.run for the LLVM/native runtime. */

#include "rg_mobile.h"

#define RG_COMPRESS_MAX (64L * 1024L * 1024L)

static int rg_compress_bytes(const RGValue *v, unsigned char **out, size_t *n, const char *who) {
    RGArray *arr;
    int32_t i;
    unsigned char *buf;
    arr = rg_as_array(v);
    if (arr == NULL) {
        rg_fail(who);
        return 0;
    }
    buf = (unsigned char *) malloc(arr->len > 0 ? (size_t) arr->len : 1);
    if (buf == NULL) {
        rg_die("out of memory");
    }
    for (i = 0; i < arr->len; i++) {
        if (arr->items[i].kind != RG_INT) {
            free(buf);
            rg_fail(who);
            return 0;
        }
        if (arr->items[i].i < 0 || arr->items[i].i > 255) {
            free(buf);
            rg_throw_str("compress byte out of range");
            return 0;
        }
        buf[i] = (unsigned char) arr->items[i].i;
    }
    *out = buf;
    *n = (size_t) arr->len;
    return 1;
}

static void *rg_tinfl_heap(const unsigned char *src, size_t n, size_t *out_n, int flags) {
    void *out = tinfl_decompress_mem_to_heap(src, n, out_n, flags);
    if (out != NULL) {
        return out;
    }
    {
        tinfl_decompressor decomp;
        unsigned char dummy = 0;
        size_t in_n = n;
        size_t produced = 1;
        tinfl_status st;
        tinfl_init(&decomp);
        st = tinfl_decompress(&decomp, src, &in_n, &dummy, &dummy, &produced,
                flags | TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF);
        if (st == TINFL_STATUS_DONE && produced == 0) {
            *out_n = 0;
            out = malloc(1);
            return out;
        }
    }
    *out_n = 0;
    return NULL;
}

static void rg_bytes_to_array(RGValue *dest, const unsigned char *buf, size_t n) {
    RGArray *arr = rg_alloc_array(0);
    size_t i;
    for (i = 0; i < n; i++) {
        RGValue row;
        memset(&row, 0, sizeof(row));
        rg_set_int(&row, (int64_t) buf[i]);
        arr = rg_array_push(arr, &row);
        rg_drop(&row);
    }
    rg_set_array(dest, arr);
}

static int rg_gzip_header_len(const unsigned char *in, size_t n) {
    size_t i;
    unsigned flags;
    if (n < 18 || in[0] != 0x1f || in[1] != 0x8b || in[2] != 8) {
        return -1;
    }
    flags = in[3];
    i = 10;
    if ((flags & 4) != 0) {
        size_t xlen;
        if (i + 2 > n) {
            return -1;
        }
        xlen = (size_t) in[i] | ((size_t) in[i + 1] << 8);
        i += 2 + xlen;
    }
    if ((flags & 8) != 0) {
        while (i < n && in[i] != 0) {
            i++;
        }
        i++;
    }
    if ((flags & 16) != 0) {
        while (i < n && in[i] != 0) {
            i++;
        }
        i++;
    }
    if ((flags & 2) != 0) {
        i += 2;
    }
    if (i + 8 > n) {
        return -1;
    }
    return (int) i;
}

static int rg_compress_encode(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    unsigned char *src = NULL;
    size_t n = 0;
    unsigned char *raw = NULL;
    size_t raw_n = 0;
    int flags = 128;
    char who[64];
    snprintf(who, sizeof(who), "__compress.%s expects Array[Int]", name);
    if (!rg_compress_bytes(&args[0], &src, &n, who)) {
        rg_set_void(dest);
        return 0;
    }
    if (strcmp(name, "zlib") == 0) {
        flags |= TDEFL_WRITE_ZLIB_HEADER;
    }
    raw = (unsigned char *) tdefl_compress_mem_to_heap(src, n, &raw_n, flags);
    if (raw == NULL) {
        free(src);
        rg_throw_str(strcmp(name, "gzip") == 0 ? "gzip compress failed"
                : strcmp(name, "zlib") == 0 ? "zlib compress failed"
                                            : "deflate compress failed");
        rg_set_void(dest);
        return 0;
    }
    if (strcmp(name, "gzip") == 0) {
        unsigned char *gz;
        size_t gz_n = 10 + raw_n + 8;
        mz_ulong crc;
        uint32_t size = (uint32_t) n;
        gz = (unsigned char *) malloc(gz_n);
        if (gz == NULL) {
            rg_die("out of memory");
        }
        gz[0] = 0x1f;
        gz[1] = 0x8b;
        gz[2] = 8;
        gz[3] = 0;
        gz[4] = 0;
        gz[5] = 0;
        gz[6] = 0;
        gz[7] = 0;
        gz[8] = 0;
        gz[9] = 255;
        memcpy(gz + 10, raw, raw_n);
        crc = mz_crc32(0, src, n);
        gz[10 + raw_n] = (unsigned char) (crc);
        gz[11 + raw_n] = (unsigned char) (crc >> 8);
        gz[12 + raw_n] = (unsigned char) (crc >> 16);
        gz[13 + raw_n] = (unsigned char) (crc >> 24);
        gz[14 + raw_n] = (unsigned char) (size);
        gz[15 + raw_n] = (unsigned char) (size >> 8);
        gz[16 + raw_n] = (unsigned char) (size >> 16);
        gz[17 + raw_n] = (unsigned char) (size >> 24);
        mz_free(raw);
        rg_bytes_to_array(dest, gz, gz_n);
        free(gz);
    } else {
        rg_bytes_to_array(dest, raw, raw_n);
        mz_free(raw);
    }
    free(src);
    (void) argc;
    return 1;
}

static int rg_compress_decode(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    unsigned char *src = NULL;
    size_t n = 0;
    const unsigned char *payload;
    size_t payload_n;
    int flags = 0;
    void *out;
    size_t out_n = 0;
    char who[64];
    snprintf(who, sizeof(who), "__compress.%s expects Array[Int]", name);
    if (!rg_compress_bytes(&args[0], &src, &n, who)) {
        rg_set_void(dest);
        return 0;
    }
    payload = src;
    payload_n = n;
    if (strcmp(name, "gunzip") == 0) {
        int hdr = rg_gzip_header_len(src, n);
        uint32_t crc;
        uint32_t size;
        mz_ulong got;
        if (hdr < 0) {
            free(src);
            rg_throw_str("invalid gzip");
            rg_set_void(dest);
            return 0;
        }
        payload = src + hdr;
        payload_n = n - (size_t) hdr - 8;
        out = rg_tinfl_heap(payload, payload_n, &out_n, 0);
        if (out == NULL || out_n > (size_t) RG_COMPRESS_MAX) {
            free(src);
            mz_free(out);
            rg_throw_str(out_n > (size_t) RG_COMPRESS_MAX ? "decompressed data too large" : "invalid gzip");
            rg_set_void(dest);
            return 0;
        }
        crc = (uint32_t) src[n - 8] | ((uint32_t) src[n - 7] << 8) | ((uint32_t) src[n - 6] << 16)
                | ((uint32_t) src[n - 5] << 24);
        size = (uint32_t) src[n - 4] | ((uint32_t) src[n - 3] << 8) | ((uint32_t) src[n - 2] << 16)
                | ((uint32_t) src[n - 1] << 24);
        got = mz_crc32(0, (const unsigned char *) out, out_n);
        if (got != crc || (uint32_t) out_n != size) {
            free(src);
            mz_free(out);
            rg_throw_str("invalid gzip");
            rg_set_void(dest);
            return 0;
        }
    } else {
        if (strcmp(name, "unzlib") == 0) {
            flags = TINFL_FLAG_PARSE_ZLIB_HEADER;
        }
        out = rg_tinfl_heap(payload, payload_n, &out_n, flags);
        if (out == NULL || out_n > (size_t) RG_COMPRESS_MAX) {
            free(src);
            mz_free(out);
            rg_throw_str(out_n > (size_t) RG_COMPRESS_MAX
                    ? "decompressed data too large"
                    : (strcmp(name, "unzlib") == 0 ? "invalid zlib" : "invalid deflate"));
            rg_set_void(dest);
            return 0;
        }
    }
    rg_bytes_to_array(dest, (const unsigned char *) out, out_n);
    mz_free(out);
    free(src);
    (void) argc;
    return 1;
}

static void rg_compress_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (argc != 1) {
        char msg[80];
        snprintf(msg, sizeof(msg), "__compress.%s takes 1 argument", name);
        rg_fail(msg);
        return;
    }
    if (strcmp(name, "gzip") == 0 || strcmp(name, "deflate") == 0 || strcmp(name, "zlib") == 0) {
        rg_compress_encode(dest, name, args, argc);
        return;
    }
    if (strcmp(name, "gunzip") == 0 || strcmp(name, "inflate") == 0 || strcmp(name, "unzlib") == 0) {
        rg_compress_decode(dest, name, args, argc);
        return;
    }
    rg_fail("unknown function __compress");
}

static int rg_toml_from_array(const toml_array_t *arr, RGValue *dest, int depth);
static int rg_toml_from_table(const toml_table_t *tab, RGValue *dest, int depth);

static void rg_toml_timestamp(const toml_timestamp_t *ts, char *buf, size_t n) {
    buf[0] = 0;
    if (ts == NULL) {
        return;
    }
    if (ts->year != NULL && ts->hour != NULL && ts->z != NULL) {
        snprintf(buf, n, "%04d-%02d-%02dT%02d:%02d:%02d%s", *ts->year, *ts->month, *ts->day,
                *ts->hour, *ts->minute, *ts->second, ts->z);
    } else if (ts->year != NULL && ts->hour != NULL) {
        snprintf(buf, n, "%04d-%02d-%02dT%02d:%02d:%02d", *ts->year, *ts->month, *ts->day, *ts->hour,
                *ts->minute, *ts->second);
    } else if (ts->year != NULL) {
        snprintf(buf, n, "%04d-%02d-%02d", *ts->year, *ts->month, *ts->day);
    } else if (ts->hour != NULL) {
        snprintf(buf, n, "%02d:%02d:%02d", *ts->hour, *ts->minute, *ts->second);
    }
}

static int rg_toml_from_table(const toml_table_t *tab, RGValue *dest, int depth) {
    RGMap *m;
    int i;
    int n;
    if (depth > 64) {
        return 0;
    }
    m = rg_alloc_map(0);
    n = toml_table_nkval(tab) + toml_table_narr(tab) + toml_table_ntab(tab);
    for (i = 0; i < n; i++) {
        const char *key = toml_key_in(tab, i);
        RGValue val;
        toml_datum_t d;
        if (key == NULL) {
            break;
        }
        memset(&val, 0, sizeof(val));
        rg_set_void(&val);
        if (toml_table_in(tab, key) != NULL) {
            if (!rg_toml_from_table(toml_table_in(tab, key), &val, depth + 1)) {
                return 0;
            }
        } else if (toml_array_in(tab, key) != NULL) {
            if (!rg_toml_from_array(toml_array_in(tab, key), &val, depth + 1)) {
                return 0;
            }
        } else if ((d = toml_string_in(tab, key)).ok) {
            rg_set_string(&val, d.u.s);
            free(d.u.s);
        } else if ((d = toml_bool_in(tab, key)).ok) {
            rg_set_bool(&val, d.u.b);
        } else if ((d = toml_int_in(tab, key)).ok) {
            rg_set_int(&val, d.u.i);
        } else if ((d = toml_double_in(tab, key)).ok) {
            rg_set_float(&val, d.u.d);
        } else if ((d = toml_timestamp_in(tab, key)).ok) {
            char buf[64];
            rg_toml_timestamp(d.u.ts, buf, sizeof(buf));
            rg_set_string(&val, buf);
            free(d.u.ts);
        } else {
            return 0;
        }
        rg_map_put(m, key, &val);
        rg_drop(&val);
    }
    rg_set_map(dest, m);
    return 1;
}

static int rg_toml_from_array(const toml_array_t *arr, RGValue *dest, int depth) {
    RGArray *out;
    int i;
    int n;
    if (depth > 64) {
        return 0;
    }
    out = rg_alloc_array(0);
    n = toml_array_nelem(arr);
    for (i = 0; i < n; i++) {
        RGValue val;
        toml_datum_t d;
        memset(&val, 0, sizeof(val));
        rg_set_void(&val);
        if (toml_table_at(arr, i) != NULL) {
            if (!rg_toml_from_table(toml_table_at(arr, i), &val, depth + 1)) {
                return 0;
            }
        } else if (toml_array_at(arr, i) != NULL) {
            if (!rg_toml_from_array(toml_array_at(arr, i), &val, depth + 1)) {
                return 0;
            }
        } else if ((d = toml_string_at(arr, i)).ok) {
            rg_set_string(&val, d.u.s);
            free(d.u.s);
        } else if ((d = toml_bool_at(arr, i)).ok) {
            rg_set_bool(&val, d.u.b);
        } else if ((d = toml_int_at(arr, i)).ok) {
            rg_set_int(&val, d.u.i);
        } else if ((d = toml_double_at(arr, i)).ok) {
            rg_set_float(&val, d.u.d);
        } else if ((d = toml_timestamp_at(arr, i)).ok) {
            char buf[64];
            rg_toml_timestamp(d.u.ts, buf, sizeof(buf));
            rg_set_string(&val, buf);
            free(d.u.ts);
        } else {
            return 0;
        }
        out = rg_array_push(out, &val);
        rg_drop(&val);
    }
    rg_set_array(dest, out);
    return 1;
}

static int rg_toml_parse_wrap(const char *src, RGValue *dest) {
    char *copy;
    char errbuf[200];
    toml_table_t *tab;
    size_t n;
    if (src == NULL) {
        src = "";
    }
    n = strlen(src);
    copy = (char *) malloc(n + 1);
    if (copy == NULL) {
        rg_die("out of memory");
    }
    memcpy(copy, src, n + 1);
    tab = toml_parse(copy, errbuf, (int) sizeof(errbuf));
    free(copy);
    if (tab == NULL) {
        return 0;
    }
    if (!rg_toml_from_table(tab, dest, 0)) {
        toml_free(tab);
        return 0;
    }
    toml_free(tab);
    return 1;
}

static void rg_toml_escape(RGBuf *b, const char *s) {
    const unsigned char *p = (const unsigned char *) (s != NULL ? s : "");
    rg_buf_ch(b, '"');
    while (*p != 0) {
        unsigned char c = *p++;
        if (c == '"' || c == '\\') {
            rg_buf_ch(b, '\\');
            rg_buf_ch(b, (char) c);
        } else if (c == '\n') {
            rg_buf_str(b, "\\n");
        } else if (c == '\t') {
            rg_buf_str(b, "\\t");
        } else if (c == '\r') {
            rg_buf_str(b, "\\r");
        } else {
            rg_buf_ch(b, (char) c);
        }
    }
    rg_buf_ch(b, '"');
}

static const char *rg_toml_stringify_value(const RGValue *v, RGBuf *b, int depth);
static const char *rg_buf_cstr(RGBuf *b);

static int rg_toml_is_table(const RGValue *v) {
    return v != NULL && (v->kind == RG_MAP || v->kind == RG_STRUCT);
}

static int rg_toml_bare_key(const char *key) {
    const unsigned char *p;
    if (key == NULL || key[0] == 0) {
        return 0;
    }
    for (p = (const unsigned char *) key; *p != 0; p++) {
        if (!((*p >= 'A' && *p <= 'Z') || (*p >= 'a' && *p <= 'z') || (*p >= '0' && *p <= '9')
                    || *p == '_' || *p == '-')) {
            return 0;
        }
    }
    return 1;
}

static void rg_toml_write_key(RGBuf *b, const char *key) {
    if (rg_toml_bare_key(key)) {
        rg_buf_str(b, key);
    } else {
        rg_toml_escape(b, key);
    }
}

static void rg_toml_append_path(RGBuf *b, const char *prefix, const char *key) {
    if (prefix != NULL && prefix[0] != 0) {
        rg_buf_str(b, prefix);
        rg_buf_ch(b, '.');
    }
    rg_toml_write_key(b, key);
}

static const char *rg_toml_stringify_table(const RGValue *v, RGBuf *b, int depth, const char *prefix) {
    RGMap *m = rg_as_map(v);
    RGStruct *st = rg_as_struct(v);
    int32_t i;
    int32_t n;
    if (depth > 64) {
        return "TOML nesting too deep";
    }
    n = m != NULL ? m->len : (st != NULL ? st->len : 0);
    for (i = 0; i < n; i++) {
        const char *key = m != NULL ? m->entries[i].key : st->fields[i];
        const RGValue *val = m != NULL ? &m->entries[i].value : &st->values[i];
        RGArray *arr;
        int32_t j;
        int all_tables = 1;
        if (rg_toml_is_table(val)) {
            RGBuf next = {0};
            const char *path;
            rg_toml_append_path(&next, prefix, key);
            path = rg_buf_cstr(&next);
            rg_buf_ch(b, '[');
            rg_buf_str(b, path);
            rg_buf_str(b, "]\n");
            {
                const char *err = rg_toml_stringify_table(val, b, depth + 1, path);
                free(next.s);
                if (err != NULL) {
                    return err;
                }
            }
            continue;
        }
        arr = rg_as_array(val);
        if (arr != NULL && arr->len > 0) {
            for (j = 0; j < arr->len; j++) {
                if (!rg_toml_is_table(&arr->items[j])) {
                    all_tables = 0;
                    break;
                }
            }
            if (all_tables) {
                RGBuf next = {0};
                const char *path;
                rg_toml_append_path(&next, prefix, key);
                path = rg_buf_cstr(&next);
                for (j = 0; j < arr->len; j++) {
                    const char *err;
                    rg_buf_str(b, "[[");
                    rg_buf_str(b, path);
                    rg_buf_str(b, "]]\n");
                    err = rg_toml_stringify_table(&arr->items[j], b, depth + 1, path);
                    if (err != NULL) {
                        free(next.s);
                        return err;
                    }
                }
                free(next.s);
                continue;
            }
        }
        rg_toml_write_key(b, key);
        rg_buf_str(b, " = ");
        {
            const char *err = rg_toml_stringify_value(val, b, depth + 1);
            if (err != NULL) {
                return err;
            }
        }
        rg_buf_ch(b, '\n');
    }
    return NULL;
}

static const char *rg_toml_stringify_value(const RGValue *v, RGBuf *b, int depth) {
    if (v == NULL) {
        return "cannot stringify value as TOML";
    }
    if (v->kind == RG_BOOL) {
        rg_buf_str(b, v->i ? "true" : "false");
        return NULL;
    }
    if (v->kind == RG_INT) {
        char tmp[32];
        snprintf(tmp, sizeof(tmp), "%lld", (long long) v->i);
        rg_buf_str(b, tmp);
        return NULL;
    }
    if (v->kind == RG_FLOAT) {
        char tmp[64];
        double x;
        memcpy(&x, &v->i, sizeof(x));
        snprintf(tmp, sizeof(tmp), "%.17g", x);
        rg_buf_str(b, tmp);
        return NULL;
    }
    if (v->kind == RG_STRING) {
        rg_toml_escape(b, v->p);
        return NULL;
    }
    if (v->kind == RG_ARRAY) {
        RGArray *arr = rg_as_array(v);
        int32_t i;
        rg_buf_ch(b, '[');
        for (i = 0; arr != NULL && i < arr->len; i++) {
            const char *err;
            if (i > 0) {
                rg_buf_str(b, ", ");
            }
            err = rg_toml_stringify_value(&arr->items[i], b, depth + 1);
            if (err != NULL) {
                return err;
            }
        }
        rg_buf_ch(b, ']');
        return NULL;
    }
    if (rg_toml_is_table(v)) {
        RGMap *m = rg_as_map(v);
        RGStruct *st = rg_as_struct(v);
        int32_t i;
        int32_t n = m != NULL ? m->len : st->len;
        rg_buf_str(b, "{ ");
        for (i = 0; i < n; i++) {
            const char *key = m != NULL ? m->entries[i].key : st->fields[i];
            const RGValue *val = m != NULL ? &m->entries[i].value : &st->values[i];
            const char *err;
            if (i > 0) {
                rg_buf_str(b, ", ");
            }
            rg_toml_write_key(b, key);
            rg_buf_str(b, " = ");
            err = rg_toml_stringify_value(val, b, depth + 1);
            if (err != NULL) {
                return err;
            }
        }
        rg_buf_str(b, " }");
        return NULL;
    }
    return "cannot stringify value as TOML";
}

static void rg_toml_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "parse") == 0) {
        const char *s;
        if (argc != 1) {
            rg_fail("__toml.parse takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__toml.parse");
        if (!rg_toml_parse_wrap(s, dest)) {
            rg_throw_str("invalid TOML");
            rg_set_void(dest);
        }
        return;
    }
    if (strcmp(name, "valid") == 0) {
        RGValue tmp;
        const char *s;
        if (argc != 1) {
            rg_fail("__toml.valid takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__toml.valid");
        memset(&tmp, 0, sizeof(tmp));
        rg_set_void(&tmp);
        rg_set_bool(dest, rg_toml_parse_wrap(s, &tmp));
        rg_drop(&tmp);
        return;
    }
    if (strcmp(name, "stringify") == 0) {
        RGBuf b = {0};
        const char *err;
        if (argc != 1) {
            rg_fail("__toml.stringify takes 1 argument");
            return;
        }
        if (!rg_toml_is_table(&args[0])) {
            rg_throw_str("toml.stringify expects a Map");
            rg_set_void(dest);
            return;
        }
        err = rg_toml_stringify_table(&args[0], &b, 0, "");
        if (err != NULL) {
            free(b.s);
            rg_throw_str(err);
            rg_set_void(dest);
            return;
        }
        rg_set_string_take(dest, rg_buf_take(&b));
        return;
    }
    rg_fail("unknown function __toml");
}

static const char *g_yaml_err;

static void yaml_fail(const char *msg) {
    if (g_yaml_err == NULL) {
        g_yaml_err = msg;
    }
}

static int yaml_indent_of(const char *line) {
    int n = 0;
    while (line[n] == ' ') {
        n++;
    }
    if (line[n] == '\t') {
        yaml_fail("YAML tabs in indentation are not supported");
        return -1;
    }
    return n;
}

static void yaml_strip_comment(char *line) {
    int i = 0;
    char quote = 0;
    while (line[i] != 0) {
        char c = line[i];
        if (quote == 0) {
            if (c == '\'' || c == '"') {
                quote = c;
            } else if (c == '#' && (i == 0 || line[i - 1] == ' ' || line[i - 1] == '\t')) {
                line[i] = 0;
                while (i > 0 && (line[i - 1] == ' ' || line[i - 1] == '\t')) {
                    line[--i] = 0;
                }
                return;
            }
        } else if (c == quote) {
            quote = 0;
        }
        i++;
    }
    i = (int) strlen(line);
    while (i > 0 && (line[i - 1] == ' ' || line[i - 1] == '\t' || line[i - 1] == '\r')) {
        line[--i] = 0;
    }
}

static int yaml_unsupported(const char *line) {
    const char *p = line;
    char quote = 0;
    int i = 0;
    while (*p == ' ' || *p == '\t') {
        p++;
    }
    while (p[i] != 0) {
        char c = p[i];
        if (quote == 0) {
            if (c == '\'' || c == '"') {
                quote = c;
            } else if (c == '#' && (i == 0 || p[i - 1] == ' ' || p[i - 1] == '\t')) {
                break;
            } else if (c == '&' || c == '*' || c == '!') {
                char prev = i == 0 ? 0 : p[i - 1];
                if (i == 0 || prev == ' ' || prev == '\t' || prev == ':' || prev == '-' || prev == '['
                        || prev == '{' || prev == ',') {
                    yaml_fail("YAML anchors, aliases, and tags are not supported");
                    return 1;
                }
            }
        } else if (c == quote) {
            if (quote == '"' && i > 0 && p[i - 1] == '\\') {
                i++;
                continue;
            }
            quote = 0;
        }
        i++;
    }
    return 0;
}

static int yaml_unquote(const char *s, char **out) {
    size_t n = strlen(s);
    char q;
    size_t i;
    RGBuf b = {0};
    if (n < 2) {
        return 0;
    }
    q = s[0];
    if ((q != '"' && q != '\'') || s[n - 1] != q) {
        return 0;
    }
    for (i = 1; i + 1 < n; i++) {
        if (q == '\'' ) {
            if (s[i] == '\'' && i + 2 < n && s[i + 1] == '\'') {
                rg_buf_ch(&b, '\'');
                i++;
            } else {
                rg_buf_ch(&b, s[i]);
            }
        } else if (s[i] == '\\' && i + 2 < n) {
            char e = s[++i];
            if (e == 'n') {
                rg_buf_ch(&b, '\n');
            } else if (e == 't') {
                rg_buf_ch(&b, '\t');
            } else if (e == 'r') {
                rg_buf_ch(&b, '\r');
            } else if (e == '"' || e == '\\' || e == '/') {
                rg_buf_ch(&b, e);
            } else {
                free(b.s);
                yaml_fail("invalid YAML");
                return 0;
            }
        } else {
            rg_buf_ch(&b, s[i]);
        }
    }
    *out = rg_buf_take(&b);
    return 1;
}

static int yaml_parse_scalar(const char *raw, RGValue *dest) {
    char *tmp;
    char *end;
    const char *s = raw;
    while (*s == ' ') {
        s++;
    }
    if (*s == 0) {
        rg_set_string(dest, "");
        return 1;
    }
    if ((*s == '"' || *s == '\'') && yaml_unquote(s, &tmp)) {
        rg_set_string_take(dest, tmp);
        return 1;
    }
    if (strcmp(s, "true") == 0 || strcmp(s, "True") == 0 || strcmp(s, "TRUE") == 0) {
        rg_set_bool(dest, 1);
        return 1;
    }
    if (strcmp(s, "false") == 0 || strcmp(s, "False") == 0 || strcmp(s, "FALSE") == 0) {
        rg_set_bool(dest, 0);
        return 1;
    }
    if (strcmp(s, "null") == 0 || strcmp(s, "Null") == 0 || strcmp(s, "NULL") == 0 || strcmp(s, "~") == 0) {
        rg_set_void(dest);
        return 1;
    }
    {
        long long n = strtoll(s, &end, 10);
        if (end != s && *end == 0) {
            rg_set_int(dest, (int64_t) n);
            return 1;
        }
    }
    if (strchr(s, '.') || strchr(s, 'e') || strchr(s, 'E')) {
        double d = strtod(s, &end);
        if (end != s && *end == 0) {
            rg_set_float(dest, d);
            return 1;
        }
    }
    rg_set_string(dest, s);
    return 1;
}

typedef struct YamlDoc {
    char **lines;
    int n;
    int i;
} YamlDoc;

static int yaml_skip_blank(YamlDoc *d) {
    while (d->i < d->n) {
        char *line = d->lines[d->i];
        yaml_strip_comment(line);
        if (line[0] == 0 || strspn(line, " ") == strlen(line)) {
            d->i++;
            continue;
        }
        break;
    }
    return d->i < d->n;
}

static int yaml_parse_node(YamlDoc *d, int indent, int depth, RGValue *dest);
static int yaml_parse_map(YamlDoc *d, int indent, int depth, RGValue *dest);
static int yaml_parse_seq(YamlDoc *d, int indent, int depth, RGValue *dest);

static int yaml_split_map(const char *content, char **key, char **rest) {
    int i = 0;
    char quote = 0;
    while (content[i] != 0) {
        char c = content[i];
        if (quote == 0) {
            if (c == '\'' || c == '"') {
                quote = c;
            } else if (c == ':' && (content[i + 1] == 0 || content[i + 1] == ' ')) {
                char *k = (char *) malloc((size_t) i + 1);
                RGValue kv;
                if (k == NULL) {
                    rg_die("out of memory");
                }
                memcpy(k, content, (size_t) i);
                k[i] = 0;
                while (i > 0 && k[strlen(k) - 1] == ' ') {
                    k[strlen(k) - 1] = 0;
                }
                memset(&kv, 0, sizeof(kv));
                yaml_parse_scalar(k, &kv);
                free(k);
                if (kv.kind == RG_STRING) {
                    *key = rg_strdup(kv.p != NULL ? kv.p : "");
                } else if (kv.kind == RG_INT) {
                    char buf[32];
                    snprintf(buf, sizeof(buf), "%lld", (long long) kv.i);
                    *key = rg_strdup(buf);
                } else {
                    rg_drop(&kv);
                    return 0;
                }
                rg_drop(&kv);
                *rest = rg_strdup(content[i + 1] == ' ' ? content + i + 2 : content + i + 1);
                return 1;
            }
        } else if (c == quote) {
            quote = 0;
        }
        i++;
    }
    return 0;
}

static int yaml_parse_flow(const char *src, int depth, RGValue *dest);

static int yaml_parse_node(YamlDoc *d, int indent, int depth, RGValue *dest) {
    int ind;
    char *content;
    if (depth > 64) {
        yaml_fail("YAML nesting too deep");
        return 0;
    }
    if (!yaml_skip_blank(d)) {
        yaml_fail("invalid YAML");
        return 0;
    }
    if (yaml_unsupported(d->lines[d->i])) {
        return 0;
    }
    ind = yaml_indent_of(d->lines[d->i]);
    if (ind < 0 || ind < indent) {
        yaml_fail("invalid YAML");
        return 0;
    }
    content = d->lines[d->i] + ind;
    if (content[0] == '[' || content[0] == '{') {
        d->i++;
        return yaml_parse_flow(content, depth, dest);
    }
    if (strcmp(content, "|") == 0 || strcmp(content, ">") == 0) {
        int folded = content[0] == '>';
        RGBuf b = {0};
        int first = 1;
        d->i++;
        while (d->i < d->n) {
            int nind;
            if (d->lines[d->i][0] == 0) {
                if (!first) {
                    rg_buf_ch(&b, '\n');
                }
                first = 0;
                d->i++;
                continue;
            }
            nind = yaml_indent_of(d->lines[d->i]);
            if (nind <= ind) {
                break;
            }
            if (!first) {
                rg_buf_ch(&b, folded ? ' ' : '\n');
            }
            first = 0;
            rg_buf_str(&b, d->lines[d->i] + nind);
            d->i++;
        }
        if (!folded) {
            rg_buf_ch(&b, '\n');
        }
        rg_set_string_take(dest, rg_buf_take(&b));
        return 1;
    }
    if (content[0] == '-' && (content[1] == 0 || content[1] == ' ')) {
        return yaml_parse_seq(d, ind, depth, dest);
    }
    {
        char *key = NULL;
        char *rest = NULL;
        if (yaml_split_map(content, &key, &rest)) {
            free(key);
            free(rest);
            return yaml_parse_map(d, ind, depth, dest);
        }
    }
    d->i++;
    return yaml_parse_scalar(content, dest);
}

static int yaml_parse_seq(YamlDoc *d, int indent, int depth, RGValue *dest) {
    RGArray *arr = rg_alloc_array(0);
    while (yaml_skip_blank(d)) {
        int ind = yaml_indent_of(d->lines[d->i]);
        char *content;
        RGValue item;
        if (ind < indent) {
            break;
        }
        if (ind > indent) {
            yaml_fail("invalid YAML");
            return 0;
        }
        content = d->lines[d->i] + ind;
        if (!(content[0] == '-' && (content[1] == 0 || content[1] == ' '))) {
            break;
        }
        d->i++;
        memset(&item, 0, sizeof(item));
        rg_set_void(&item);
        if (content[1] == 0) {
            if (yaml_skip_blank(d) && yaml_indent_of(d->lines[d->i]) > indent) {
                if (!yaml_parse_node(d, indent + 1, depth + 1, &item)) {
                    return 0;
                }
            } else {
                rg_set_string(&item, "");
            }
        } else {
            char *rest = content + 2;
            while (*rest == ' ') {
                rest++;
            }
            if (rest[0] == '[' || rest[0] == '{') {
                if (!yaml_parse_flow(rest, depth + 1, &item)) {
                    return 0;
                }
            } else {
                char *key = NULL;
                char *val = NULL;
                if (yaml_split_map(rest, &key, &val)) {
                    RGMap *m = rg_alloc_map(0);
                    RGValue mv;
                    memset(&mv, 0, sizeof(mv));
                    if (val[0] == 0) {
                        if (yaml_skip_blank(d) && yaml_indent_of(d->lines[d->i]) > indent) {
                            yaml_parse_node(d, indent + 1, depth + 1, &mv);
                        } else {
                            rg_set_string(&mv, "");
                        }
                    } else {
                        yaml_parse_scalar(val, &mv);
                    }
                    rg_map_put(m, key, &mv);
                    rg_drop(&mv);
                    while (yaml_skip_blank(d)) {
                        int nind = yaml_indent_of(d->lines[d->i]);
                        char *ncontent;
                        char *nk = NULL;
                        char *nv = NULL;
                        if (nind <= indent) {
                            break;
                        }
                        ncontent = d->lines[d->i] + nind;
                        if (!yaml_split_map(ncontent, &nk, &nv)) {
                            break;
                        }
                        d->i++;
                        memset(&mv, 0, sizeof(mv));
                        yaml_parse_scalar(nv, &mv);
                        rg_map_put(m, nk, &mv);
                        rg_drop(&mv);
                        free(nk);
                        free(nv);
                    }
                    rg_set_map(&item, m);
                    free(key);
                    free(val);
                } else {
                    yaml_parse_scalar(rest, &item);
                }
            }
        }
        arr = rg_array_push(arr, &item);
        rg_drop(&item);
    }
    rg_set_array(dest, arr);
    return 1;
}

static int yaml_parse_map(YamlDoc *d, int indent, int depth, RGValue *dest) {
    RGMap *m = rg_alloc_map(0);
    while (yaml_skip_blank(d)) {
        int ind = yaml_indent_of(d->lines[d->i]);
        char *content;
        char *key = NULL;
        char *rest = NULL;
        RGValue val;
        if (ind < indent) {
            break;
        }
        if (ind > indent) {
            yaml_fail("invalid YAML");
            return 0;
        }
        content = d->lines[d->i] + ind;
        if (content[0] == '-' && (content[1] == 0 || content[1] == ' ')) {
            break;
        }
        if (!yaml_split_map(content, &key, &rest)) {
            yaml_fail("invalid YAML");
            return 0;
        }
        d->i++;
        memset(&val, 0, sizeof(val));
        rg_set_void(&val);
        if (rest[0] == 0) {
            if (yaml_skip_blank(d) && yaml_indent_of(d->lines[d->i]) > indent) {
                if (!yaml_parse_node(d, indent + 1, depth + 1, &val)) {
                    free(key);
                    free(rest);
                    return 0;
                }
            } else {
                rg_set_string(&val, "");
            }
        } else if (rest[0] == '[' || rest[0] == '{') {
            if (!yaml_parse_flow(rest, depth + 1, &val)) {
                free(key);
                free(rest);
                return 0;
            }
        } else if (strcmp(rest, "|") == 0 || strcmp(rest, ">") == 0) {
            int folded = rest[0] == '>';
            RGBuf b = {0};
            int first = 1;
            while (d->i < d->n) {
                int nind;
                if (d->lines[d->i][0] == 0) {
                    if (!first) {
                        rg_buf_ch(&b, '\n');
                    }
                    first = 0;
                    d->i++;
                    continue;
                }
                nind = yaml_indent_of(d->lines[d->i]);
                if (nind <= indent) {
                    break;
                }
                if (!first) {
                    rg_buf_ch(&b, folded ? ' ' : '\n');
                }
                first = 0;
                rg_buf_str(&b, d->lines[d->i] + nind);
                d->i++;
            }
            if (!folded) {
                rg_buf_ch(&b, '\n');
            }
            rg_set_string_take(&val, rg_buf_take(&b));
        } else {
            yaml_parse_scalar(rest, &val);
        }
        rg_map_put(m, key, &val);
        rg_drop(&val);
        free(key);
        free(rest);
    }
    rg_set_map(dest, m);
    return 1;
}

static int yaml_parse_flow(const char *src, int depth, RGValue *dest) {
    /* reuse a tiny recursive descent over the remainder of the line */
    const char *p = src;
    while (*p == ' ') {
        p++;
    }
    if (*p == '[') {
        RGArray *arr = rg_alloc_array(0);
        p++;
        while (*p == ' ') {
            p++;
        }
        if (*p == ']') {
            rg_set_array(dest, arr);
            return 1;
        }
        while (*p != 0) {
            RGValue item;
            const char *start;
            char buf[1024];
            size_t n = 0;
            memset(&item, 0, sizeof(item));
            while (*p == ' ') {
                p++;
            }
            if (*p == '[' || *p == '{') {
                yaml_fail("invalid YAML");
                return 0;
            }
            start = p;
            if (*p == '"' || *p == '\'') {
                char q = *p++;
                buf[n++] = q;
                while (*p != 0 && n + 1 < sizeof(buf)) {
                    buf[n++] = *p;
                    if (*p == q) {
                        p++;
                        break;
                    }
                    p++;
                }
                buf[n] = 0;
                yaml_parse_scalar(buf, &item);
            } else {
                while (*p != 0 && *p != ',' && *p != ']') {
                    p++;
                }
                n = (size_t) (p - start);
                if (n >= sizeof(buf)) {
                    n = sizeof(buf) - 1;
                }
                memcpy(buf, start, n);
                buf[n] = 0;
                yaml_parse_scalar(buf, &item);
            }
            arr = rg_array_push(arr, &item);
            rg_drop(&item);
            while (*p == ' ') {
                p++;
            }
            if (*p == ']') {
                rg_set_array(dest, arr);
                return 1;
            }
            if (*p != ',') {
                yaml_fail("invalid YAML");
                return 0;
            }
            p++;
        }
        yaml_fail("invalid YAML");
        return 0;
    }
    if (*p == '{') {
        RGMap *m = rg_alloc_map(0);
        p++;
        while (*p == ' ') {
            p++;
        }
        if (*p == '}') {
            rg_set_map(dest, m);
            return 1;
        }
        while (*p != 0) {
            char key[256];
            char val[1024];
            size_t n = 0;
            RGValue kv;
            RGValue vv;
            while (*p == ' ') {
                p++;
            }
            while (*p != 0 && *p != ':' && n + 1 < sizeof(key)) {
                key[n++] = *p++;
            }
            key[n] = 0;
            while (n > 0 && key[n - 1] == ' ') {
                key[--n] = 0;
            }
            if (*p != ':') {
                yaml_fail("invalid YAML");
                return 0;
            }
            p++;
            while (*p == ' ') {
                p++;
            }
            n = 0;
            while (*p != 0 && *p != ',' && *p != '}' && n + 1 < sizeof(val)) {
                val[n++] = *p++;
            }
            val[n] = 0;
            memset(&kv, 0, sizeof(kv));
            memset(&vv, 0, sizeof(vv));
            yaml_parse_scalar(key, &kv);
            yaml_parse_scalar(val, &vv);
            rg_map_put(m, kv.kind == RG_STRING && kv.p != NULL ? kv.p : key, &vv);
            rg_drop(&kv);
            rg_drop(&vv);
            while (*p == ' ') {
                p++;
            }
            if (*p == '}') {
                rg_set_map(dest, m);
                return 1;
            }
            if (*p != ',') {
                yaml_fail("invalid YAML");
                return 0;
            }
            p++;
        }
        yaml_fail("invalid YAML");
        return 0;
    }
    return yaml_parse_scalar(src, dest);
    (void) depth;
}

static int rg_yaml_parse_wrap(const char *src, RGValue *dest) {
    YamlDoc doc;
    char *copy;
    char *p;
    int cap = 16;
    g_yaml_err = NULL;
    doc.n = 0;
    doc.i = 0;
    doc.lines = (char **) malloc((size_t) cap * sizeof(char *));
    if (doc.lines == NULL) {
        rg_die("out of memory");
    }
    copy = rg_strdup(src != NULL ? src : "");
    p = copy;
    if ((unsigned char) p[0] == 0xef && (unsigned char) p[1] == 0xbb && (unsigned char) p[2] == 0xbf) {
        p += 3;
    }
    while (1) {
        char *nl = strchr(p, '\n');
        if (doc.n >= cap) {
            cap *= 2;
            doc.lines = (char **) realloc(doc.lines, (size_t) cap * sizeof(char *));
            if (doc.lines == NULL) {
                rg_die("out of memory");
            }
        }
        if (nl != NULL) {
            *nl = 0;
        }
        doc.lines[doc.n++] = p;
        if (nl == NULL) {
            break;
        }
        p = nl + 1;
        if (*p == 0) {
            break;
        }
    }
    yaml_skip_blank(&doc);
    if (doc.i < doc.n && strncmp(doc.lines[doc.i], "---", 3) == 0) {
        doc.i++;
    }
    if (!yaml_skip_blank(&doc)) {
        free(doc.lines);
        free(copy);
        yaml_fail("invalid YAML");
        return 0;
    }
    if (!yaml_parse_node(&doc, 0, 0, dest)) {
        free(doc.lines);
        free(copy);
        return 0;
    }
    yaml_skip_blank(&doc);
    if (doc.i < doc.n) {
        yaml_fail("invalid YAML");
        free(doc.lines);
        free(copy);
        return 0;
    }
    free(doc.lines);
    free(copy);
    return 1;
}

static int yaml_looks_number(const char *s) {
    char *end;
    const char *t;
    if (s == NULL || s[0] == 0) {
        return 0;
    }
    t = s[0] == '+' ? s + 1 : s;
    if (t[0] == '0' && (t[1] == 'x' || t[1] == 'X')) {
        if (t[2] == 0) {
            return 0;
        }
        strtoll(t + 2, &end, 16);
        return end != t + 2 && *end == 0;
    }
    strtoll(t, &end, 10);
    if (end != t && *end == 0) {
        return 1;
    }
    if (strchr(s, '.') || strchr(s, 'e') || strchr(s, 'E')) {
        double x = strtod(s, &end);
        return end != s && *end == 0 && isfinite(x);
    }
    return 0;
}

static void yaml_quote_into(RGBuf *b, const char *s) {
    int need = 0;
    const char *p;
    size_t n;
    if (s == NULL || s[0] == 0) {
        need = 1;
    } else {
        n = strlen(s);
        if (strchr(s, ':') || strchr(s, '#') || strchr(s, '\n') || s[0] == ' ' || s[n - 1] == ' '
                || s[0] == '-' || s[0] == '[' || s[0] == '{' || s[0] == '\'' || s[0] == '"'
                || s[0] == '&' || s[0] == '*' || s[0] == '!' || strcmp(s, "true") == 0
                || strcmp(s, "false") == 0 || strcmp(s, "null") == 0 || strcmp(s, "~") == 0
                || yaml_looks_number(s)) {
            need = 1;
        }
    }
    if (!need) {
        rg_buf_str(b, s);
        return;
    }
    rg_buf_ch(b, '"');
    for (p = s != NULL ? s : ""; *p != 0; p++) {
        if (*p == '"' || *p == '\\') {
            rg_buf_ch(b, '\\');
            rg_buf_ch(b, *p);
        } else if (*p == '\n') {
            rg_buf_str(b, "\\n");
        } else if (*p == '\t') {
            rg_buf_str(b, "\\t");
        } else if (*p == '\r') {
            rg_buf_str(b, "\\r");
        } else {
            rg_buf_ch(b, *p);
        }
    }
    rg_buf_ch(b, '"');
}

static const char *rg_yaml_stringify_value(const RGValue *v, RGBuf *b, int indent, int top);

static void yaml_pad(RGBuf *b, int indent) {
    int i;
    for (i = 0; i < indent; i++) {
        rg_buf_ch(b, ' ');
    }
}

static const char *rg_yaml_stringify_value(const RGValue *v, RGBuf *b, int indent, int top) {
    if (v == NULL || v->kind == RG_VOID) {
        rg_buf_str(b, "null");
        return NULL;
    }
    if (v->kind == RG_BOOL) {
        rg_buf_str(b, v->i ? "true" : "false");
        return NULL;
    }
    if (v->kind == RG_INT) {
        char tmp[32];
        snprintf(tmp, sizeof(tmp), "%lld", (long long) v->i);
        rg_buf_str(b, tmp);
        return NULL;
    }
    if (v->kind == RG_FLOAT) {
        char tmp[64];
        double x;
        memcpy(&x, &v->i, sizeof(x));
        snprintf(tmp, sizeof(tmp), "%.17g", x);
        rg_buf_str(b, tmp);
        return NULL;
    }
    if (v->kind == RG_STRING) {
        yaml_quote_into(b, v->p);
        return NULL;
    }
    if (v->kind == RG_ARRAY) {
        RGArray *arr = rg_as_array(v);
        int32_t i;
        if (arr == NULL || arr->len == 0) {
            rg_buf_str(b, "[]");
            return NULL;
        }
        if (!top) {
            rg_buf_ch(b, '\n');
        }
        for (i = 0; i < arr->len; i++) {
            if (i > 0) {
                rg_buf_ch(b, '\n');
            }
            yaml_pad(b, indent);
            rg_buf_str(b, "- ");
            rg_yaml_stringify_value(&arr->items[i], b, indent + 2,
                    arr->items[i].kind != RG_ARRAY && arr->items[i].kind != RG_MAP);
        }
        return NULL;
    }
    if (v->kind == RG_MAP) {
        RGMap *m = rg_as_map(v);
        int32_t i;
        if (m == NULL || m->len == 0) {
            rg_buf_str(b, "{}");
            return NULL;
        }
        if (!top) {
            rg_buf_ch(b, '\n');
        }
        for (i = 0; i < m->len; i++) {
            const RGValue *val = &m->entries[i].value;
            if (i > 0) {
                rg_buf_ch(b, '\n');
            }
            yaml_pad(b, indent);
            yaml_quote_into(b, m->entries[i].key);
            rg_buf_ch(b, ':');
            if (val->kind == RG_ARRAY || val->kind == RG_MAP) {
                rg_yaml_stringify_value(val, b, indent + 2, 0);
            } else {
                rg_buf_ch(b, ' ');
                rg_yaml_stringify_value(val, b, indent, 1);
            }
        }
        return NULL;
    }
    return "cannot stringify value as YAML";
}

static void rg_yaml_call(RGValue *dest, const char *name, RGValue *args, int32_t argc) {
    if (strcmp(name, "parse") == 0) {
        const char *s;
        if (argc != 1) {
            rg_fail("__yaml.parse takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__yaml.parse");
        if (!rg_yaml_parse_wrap(s, dest)) {
            rg_throw_str(g_yaml_err != NULL ? g_yaml_err : "invalid YAML");
            rg_set_void(dest);
        }
        return;
    }
    if (strcmp(name, "valid") == 0) {
        RGValue tmp;
        const char *s;
        if (argc != 1) {
            rg_fail("__yaml.valid takes 1 argument");
            return;
        }
        s = rg_arg_str(args, 0, argc, "__yaml.valid");
        memset(&tmp, 0, sizeof(tmp));
        rg_set_void(&tmp);
        rg_set_bool(dest, rg_yaml_parse_wrap(s, &tmp));
        rg_drop(&tmp);
        return;
    }
    if (strcmp(name, "stringify") == 0) {
        RGBuf b = {0};
        const char *err;
        if (argc != 1) {
            rg_fail("__yaml.stringify takes 1 argument");
            return;
        }
        err = rg_yaml_stringify_value(&args[0], &b, 0, 1);
        if (err != NULL) {
            free(b.s);
            rg_throw_str(err);
            rg_set_void(dest);
            return;
        }
        rg_buf_ch(&b, '\n');
        rg_set_string_take(dest, rg_buf_take(&b));
        return;
    }
    rg_fail("unknown function __yaml");
}

#if !defined(_WIN32)
#include <sys/wait.h>
#include <poll.h>
#endif

static int rg_string_array(const RGValue *v, char ***out, int *n) {
    RGArray *arr = rg_as_array(v);
    int i;
    char **items;
    if (arr == NULL) {
        rg_fail("process.run expects Array[String]");
        return 0;
    }
    items = (char **) malloc((size_t) (arr->len + 1) * sizeof(char *));
    if (items == NULL) {
        rg_die("out of memory");
    }
    for (i = 0; i < arr->len; i++) {
        if (arr->items[i].kind != RG_STRING) {
            free(items);
            rg_fail("process.run expects Array[String]");
            return 0;
        }
        items[i] = (char *) (arr->items[i].p != NULL ? arr->items[i].p : "");
    }
    items[arr->len] = NULL;
    *out = items;
    *n = arr->len;
    return 1;
}

static const char *rg_buf_cstr(RGBuf *b) {
    if (b->s == NULL) {
        return "";
    }
    rg_buf_take(b);
    return b->s;
}

#if defined(_WIN32)
static void rg_win_append_quoted(RGBuf *cmd, const char *arg) {
    const char *p;
    int need_quote = 0;
    if (arg == NULL) {
        arg = "";
    }
    if (arg[0] == 0) {
        need_quote = 1;
    }
    for (p = arg; *p != 0; p++) {
        if (*p == ' ' || *p == '\t' || *p == '"') {
            need_quote = 1;
            break;
        }
    }
    if (!need_quote) {
        rg_buf_str(cmd, arg);
        return;
    }
    rg_buf_ch(cmd, '"');
    p = arg;
    while (*p != 0) {
        int slashes = 0;
        while (*p == '\\') {
            slashes++;
            p++;
        }
        if (*p == 0) {
            while (slashes-- > 0) {
                rg_buf_ch(cmd, '\\');
                rg_buf_ch(cmd, '\\');
            }
            break;
        }
        if (*p == '"') {
            int n = slashes * 2 + 1;
            while (n-- > 0) {
                rg_buf_ch(cmd, '\\');
            }
            rg_buf_ch(cmd, '"');
            p++;
        } else {
            while (slashes-- > 0) {
                rg_buf_ch(cmd, '\\');
            }
            rg_buf_ch(cmd, *p++);
        }
    }
    rg_buf_ch(cmd, '"');
}

static int rg_win_env_key_eq(const char *entry, const char *key) {
    size_t i = 0;
    if (entry == NULL || key == NULL) {
        return 0;
    }
    while (key[i] != 0) {
        char a = entry[i];
        char b = key[i];
        if (a >= 'A' && a <= 'Z') {
            a = (char) (a - 'A' + 'a');
        }
        if (b >= 'A' && b <= 'Z') {
            b = (char) (b - 'A' + 'a');
        }
        if (a != b) {
            return 0;
        }
        i++;
    }
    return entry[i] == '=';
}

static char *rg_win_env_block(RGMap *overlay) {
    LPCH raw;
    const char *p;
    RGBuf b = {0};
    int i;
    if (overlay == NULL) {
        return NULL;
    }
    raw = GetEnvironmentStringsA();
    p = raw != NULL ? raw : "";
    while (*p != 0) {
        int skip = 0;
        for (i = 0; i < overlay->len; i++) {
            if (rg_win_env_key_eq(p, overlay->entries[i].key)) {
                skip = 1;
                break;
            }
        }
        if (!skip) {
            rg_buf_str(&b, p);
            rg_buf_ch(&b, 0);
        }
        p += strlen(p) + 1;
    }
    if (raw != NULL) {
        FreeEnvironmentStringsA(raw);
    }
    for (i = 0; i < overlay->len; i++) {
        const char *val = "";
        if (overlay->entries[i].value.kind == RG_STRING && overlay->entries[i].value.p != NULL) {
            val = overlay->entries[i].value.p;
        }
        rg_buf_str(&b, overlay->entries[i].key != NULL ? overlay->entries[i].key : "");
        rg_buf_ch(&b, '=');
        rg_buf_str(&b, val);
        rg_buf_ch(&b, 0);
    }
    rg_buf_ch(&b, 0);
    return rg_buf_take(&b);
}

static int rg_win_program_is_path(const char *program) {
    const char *p;
    if (program == NULL) {
        return 0;
    }
    for (p = program; *p != 0; p++) {
        if (*p == '\\' || *p == '/' || *p == ':') {
            return 1;
        }
    }
    return 0;
}

static int rg_win_ends_with_ci(const char *s, const char *suf) {
    size_t n;
    size_t m;
    size_t i;
    if (s == NULL || suf == NULL) {
        return 0;
    }
    n = strlen(s);
    m = strlen(suf);
    if (n < m) {
        return 0;
    }
    for (i = 0; i < m; i++) {
        char a = s[n - m + i];
        char b = suf[i];
        if (a >= 'A' && a <= 'Z') {
            a = (char) (a - 'A' + 'a');
        }
        if (b >= 'A' && b <= 'Z') {
            b = (char) (b - 'A' + 'a');
        }
        if (a != b) {
            return 0;
        }
    }
    return 1;
}

static int rg_win_is_batch(const char *path) {
    char tmp[MAX_PATH];
    size_t n;
    if (path == NULL) {
        return 0;
    }
    n = strlen(path);
    if (n >= MAX_PATH) {
        n = MAX_PATH - 1;
    }
    memcpy(tmp, path, n);
    tmp[n] = 0;
    while (n > 0 && (tmp[n - 1] == ' ' || tmp[n - 1] == '.')) {
        tmp[--n] = 0;
    }
    return rg_win_ends_with_ci(tmp, ".bat") || rg_win_ends_with_ci(tmp, ".cmd");
}

static int rg_win_bad_batch_script(const char *path) {
    size_t n;
    const char *p;
    if (path == NULL) {
        return 1;
    }
    n = strlen(path);
    if (n > 0 && path[n - 1] == '\\') {
        return 1;
    }
    for (p = path; *p != 0; p++) {
        if (*p == '"' || *p == '^' || *p == '%') {
            return 1;
        }
    }
    return 0;
}

static int rg_win_has_newline(const char *s) {
    const char *p;
    if (s == NULL) {
        return 0;
    }
    for (p = s; *p != 0; p++) {
        if (*p == '\r' || *p == '\n') {
            return 1;
        }
    }
    return 0;
}

static char *rg_win_dup(const char *s) {
    size_t n;
    char *out;
    if (s == NULL) {
        s = "";
    }
    n = strlen(s);
    out = (char *) malloc(n + 1);
    if (out == NULL) {
        rg_die("out of memory");
    }
    memcpy(out, s, n + 1);
    return out;
}

static char *rg_win_resolve_program(const char *program) {
    char buf[MAX_PATH];
    DWORD n;
    if (program == NULL) {
        program = "";
    }
    if (rg_win_program_is_path(program)) {
        n = GetFullPathNameA(program, MAX_PATH, buf, NULL);
        if (n > 0 && n < MAX_PATH) {
            return rg_win_dup(buf);
        }
        return rg_win_dup(program);
    }
    n = SearchPathA(NULL, program, NULL, MAX_PATH, buf, NULL);
    if (n == 0 || n >= MAX_PATH) {
        n = SearchPathA(NULL, program, ".exe", MAX_PATH, buf, NULL);
    }
    if (n == 0 || n >= MAX_PATH) {
        return rg_win_dup(program);
    }
    return rg_win_dup(buf);
}

static void rg_win_cmd_exe(char *out, DWORD cap) {
    UINT n = GetSystemDirectoryA(out, cap);
    if (n == 0 || n + 8 >= cap) {
        strncpy(out, "cmd.exe", cap);
        out[cap - 1] = 0;
        return;
    }
    memcpy(out + n, "\\cmd.exe", 9);
}

static int rg_win_bat_needs_quote(const char *arg) {
    const unsigned char *p;
    size_t n;
    if (arg == NULL || arg[0] == 0) {
        return 1;
    }
    n = strlen(arg);
    if (arg[n - 1] == '\\') {
        return 1;
    }
    for (p = (const unsigned char *) arg; *p != 0; p++) {
        if (*p < 0x80) {
            if ((*p >= 'A' && *p <= 'Z') || (*p >= 'a' && *p <= 'z') || (*p >= '0' && *p <= '9')) {
                continue;
            }
            if (strchr("#$*+-./:?@\\_", (char) *p) != NULL) {
                continue;
            }
            return 1;
        }
    }
    return 0;
}

static void rg_win_append_bat_quoted(RGBuf *cmd, const char *arg) {
    const char *p;
    int quote;
    int backslashes = 0;
    if (arg == NULL) {
        arg = "";
    }
    quote = rg_win_bat_needs_quote(arg);
    if (quote) {
        rg_buf_ch(cmd, '"');
    }
    for (p = arg; *p != 0; p++) {
        if (*p == '\\') {
            backslashes++;
        } else {
            if (*p == '"') {
                while (backslashes-- > 0) {
                    rg_buf_ch(cmd, '\\');
                }
                rg_buf_ch(cmd, '"');
            } else if (*p == '%') {
                rg_buf_str(cmd, "%%cd:~,");
            }
            backslashes = 0;
        }
        rg_buf_ch(cmd, *p);
    }
    if (quote) {
        while (backslashes-- > 0) {
            rg_buf_ch(cmd, '\\');
        }
        rg_buf_ch(cmd, '"');
    }
}
#endif

static void rg_run_result(RGValue *dest, int code, const char *out, const char *err) {
    RGMap *m = rg_alloc_map(0);
    RGValue v;
    memset(&v, 0, sizeof(v));
    rg_set_int(&v, code);
    rg_map_put(m, "code", &v);
    rg_set_string(&v, out != NULL ? out : "");
    rg_map_put(m, "stdout", &v);
    rg_set_string(&v, err != NULL ? err : "");
    rg_map_put(m, "stderr", &v);
    rg_drop(&v);
    rg_set_map(dest, m);
}

static void rg_process_run(RGValue *dest, RGValue *args, int32_t argc, int with_opts) {
    const char *program;
    char **argv_items = NULL;
    int nargs = 0;
    const char *cwd = NULL;
    const char *stdin_text = NULL;
    RGMap *env = NULL;
    if ((with_opts && argc != 3) || (!with_opts && argc != 2)) {
        rg_fail(with_opts ? "process.run_opts takes 3 arguments" : "process.run takes 2 arguments");
        return;
    }
    program = rg_arg_str(args, 0, argc, with_opts ? "process.run_opts" : "process.run");
#if RG_MOBILE
    (void) program;
    (void) with_opts;
    rg_throw_str("process.run is not available on " RG_MOBILE_OS);
    rg_set_void(dest);
    return;
#endif
    if (!rg_string_array(&args[1], &argv_items, &nargs)) {
        rg_set_void(dest);
        return;
    }
    if (with_opts) {
        RGMap *opts = rg_as_map(&args[2]);
        int i;
        if (opts == NULL) {
            free(argv_items);
            rg_fail("process.run_opts expects Map");
            return;
        }
        for (i = 0; i < opts->len; i++) {
            if (strcmp(opts->entries[i].key, "cwd") == 0 && opts->entries[i].value.kind == RG_STRING) {
                cwd = opts->entries[i].value.p;
            } else if (strcmp(opts->entries[i].key, "stdin") == 0
                    && opts->entries[i].value.kind == RG_STRING) {
                stdin_text = opts->entries[i].value.p;
            } else if (strcmp(opts->entries[i].key, "env") == 0) {
                env = rg_as_map(&opts->entries[i].value);
            }
        }
    }
#if defined(_WIN32)
    {
        SECURITY_ATTRIBUTES sa;
        HANDLE in_r = NULL, in_w = NULL, out_r = NULL, out_w = NULL, err_r = NULL, err_w = NULL;
        STARTUPINFOA si;
        PROCESS_INFORMATION pi;
        RGBuf cmd = {0};
        RGBuf outb = {0};
        RGBuf errb = {0};
        DWORD code = 1;
        char buf[4096];
        DWORD nread;
        int i;
        sa.nLength = sizeof(sa);
        sa.lpSecurityDescriptor = NULL;
        sa.bInheritHandle = TRUE;
        if (!CreatePipe(&in_r, &in_w, &sa, 0) || !CreatePipe(&out_r, &out_w, &sa, 0)
                || !CreatePipe(&err_r, &err_w, &sa, 0)) {
            free(argv_items);
            rg_throw_str("cannot run process");
            rg_set_void(dest);
            return;
        }
        SetHandleInformation(in_w, HANDLE_FLAG_INHERIT, 0);
        SetHandleInformation(out_r, HANDLE_FLAG_INHERIT, 0);
        SetHandleInformation(err_r, HANDLE_FLAG_INHERIT, 0);
        {
            char *resolved = rg_win_resolve_program(program);
            int batch = rg_win_is_batch(resolved) || rg_win_is_batch(program);
            char cmd_exe[MAX_PATH];
            if (batch) {
                for (i = 0; i < nargs; i++) {
                    if (rg_win_has_newline(argv_items[i])) {
                        CloseHandle(in_r);
                        CloseHandle(in_w);
                        CloseHandle(out_r);
                        CloseHandle(out_w);
                        CloseHandle(err_r);
                        CloseHandle(err_w);
                        free(resolved);
                        free(argv_items);
                        rg_throw_str("process.run cannot pass newlines to a batch file");
                        rg_set_void(dest);
                        return;
                    }
                }
                if (rg_win_bad_batch_script(resolved)) {
                    CloseHandle(in_r);
                    CloseHandle(in_w);
                    CloseHandle(out_r);
                    CloseHandle(out_w);
                    CloseHandle(err_r);
                    CloseHandle(err_w);
                    free(resolved);
                    free(argv_items);
                    rg_throw_str("process.run cannot run a batch file whose path contains \", ^, or %");
                    rg_set_void(dest);
                    return;
                }
                rg_win_cmd_exe(cmd_exe, MAX_PATH);
                rg_win_append_quoted(&cmd, cmd_exe);
                rg_buf_str(&cmd, " /e:ON /v:OFF /d /c \"");
                rg_buf_ch(&cmd, '"');
                rg_buf_str(&cmd, resolved);
                rg_buf_ch(&cmd, '"');
                for (i = 0; i < nargs; i++) {
                    rg_buf_ch(&cmd, ' ');
                    rg_win_append_bat_quoted(&cmd, argv_items[i]);
                }
                rg_buf_ch(&cmd, '"');
            } else {
                rg_win_append_quoted(&cmd, resolved);
                for (i = 0; i < nargs; i++) {
                    rg_buf_ch(&cmd, ' ');
                    rg_win_append_quoted(&cmd, argv_items[i]);
                }
            }
            rg_buf_cstr(&cmd);
            memset(&si, 0, sizeof(si));
            si.cb = sizeof(si);
            si.dwFlags = STARTF_USESTDHANDLES;
            si.hStdInput = in_r;
            si.hStdOutput = out_w;
            si.hStdError = err_w;
            memset(&pi, 0, sizeof(pi));
            {
                char *env_block = rg_win_env_block(env);
                const char *app = batch ? cmd_exe : resolved;
                if (!CreateProcessA(app, cmd.s, NULL, NULL, TRUE, 0, env_block,
                            (cwd != NULL && cwd[0] != 0) ? cwd : NULL, &si, &pi)) {
                    CloseHandle(in_r);
                    CloseHandle(in_w);
                    CloseHandle(out_r);
                    CloseHandle(out_w);
                    CloseHandle(err_r);
                    CloseHandle(err_w);
                    free(env_block);
                    free(resolved);
                    free(cmd.s);
                    free(argv_items);
                    rg_throw_str("cannot run process");
                    rg_set_void(dest);
                    return;
                }
                free(env_block);
            }
            free(resolved);
        }
        CloseHandle(in_r);
        CloseHandle(out_w);
        CloseHandle(err_w);
        if (stdin_text != NULL) {
            DWORD wrote;
            WriteFile(in_w, stdin_text, (DWORD) strlen(stdin_text), &wrote, NULL);
        }
        CloseHandle(in_w);
        while (ReadFile(out_r, buf, sizeof(buf), &nread, NULL) && nread > 0) {
            rg_buf_add(&outb, buf, nread);
        }
        while (ReadFile(err_r, buf, sizeof(buf), &nread, NULL) && nread > 0) {
            rg_buf_add(&errb, buf, nread);
        }
        WaitForSingleObject(pi.hProcess, INFINITE);
        GetExitCodeProcess(pi.hProcess, &code);
        CloseHandle(pi.hProcess);
        CloseHandle(pi.hThread);
        CloseHandle(out_r);
        CloseHandle(err_r);
        rg_run_result(dest, (int) code, rg_buf_cstr(&outb), rg_buf_cstr(&errb));
        free(outb.s);
        free(errb.s);
        free(cmd.s);
        free(argv_items);
    }
#else
    {
        int in_pipe[2];
        int out_pipe[2];
        int err_pipe[2];
        pid_t pid;
        RGBuf outb = {0};
        RGBuf errb = {0};
        int status = 0;
        char **child_argv;
        int i;
        if (pipe(in_pipe) != 0 || pipe(out_pipe) != 0 || pipe(err_pipe) != 0) {
            free(argv_items);
            rg_throw_str("cannot run process");
            rg_set_void(dest);
            return;
        }
        child_argv = (char **) malloc((size_t) (nargs + 2) * sizeof(char *));
        if (child_argv == NULL) {
            rg_die("out of memory");
        }
        child_argv[0] = (char *) program;
        for (i = 0; i < nargs; i++) {
            child_argv[i + 1] = argv_items[i];
        }
        child_argv[nargs + 1] = NULL;
        pid = fork();
        if (pid < 0) {
            free(child_argv);
            free(argv_items);
            rg_throw_str("cannot run process");
            rg_set_void(dest);
            return;
        }
        if (pid == 0) {
            dup2(in_pipe[0], 0);
            dup2(out_pipe[1], 1);
            dup2(err_pipe[1], 2);
            close(in_pipe[0]);
            close(in_pipe[1]);
            close(out_pipe[0]);
            close(out_pipe[1]);
            close(err_pipe[0]);
            close(err_pipe[1]);
            if (cwd != NULL && cwd[0] != 0) {
                if (chdir(cwd) != 0) {
                    _exit(127);
                }
            }
            if (env != NULL) {
                for (i = 0; i < env->len; i++) {
                    if (env->entries[i].value.kind == RG_STRING) {
                        setenv(env->entries[i].key,
                                env->entries[i].value.p != NULL ? env->entries[i].value.p : "", 1);
                    }
                }
            }
            execvp(program, child_argv);
            _exit(127);
        }
        close(in_pipe[0]);
        close(out_pipe[1]);
        close(err_pipe[1]);
        if (stdin_text != NULL) {
            ssize_t ignored = write(in_pipe[1], stdin_text, strlen(stdin_text));
            (void) ignored;
        }
        close(in_pipe[1]);
        {
            struct pollfd fds[2];
            int open_n = 2;
            fds[0].fd = out_pipe[0];
            fds[0].events = POLLIN;
            fds[1].fd = err_pipe[0];
            fds[1].events = POLLIN;
            while (open_n > 0) {
                char buf[4096];
                int k;
                if (poll(fds, 2, -1) < 0) {
                    break;
                }
                for (k = 0; k < 2; k++) {
                    if (fds[k].fd < 0) {
                        continue;
                    }
                    if ((fds[k].revents & (POLLIN | POLLHUP)) != 0) {
                        ssize_t nread = read(fds[k].fd, buf, sizeof(buf));
                        if (nread > 0) {
                            rg_buf_add(k == 0 ? &outb : &errb, buf, (size_t) nread);
                        } else {
                            close(fds[k].fd);
                            fds[k].fd = -1;
                            open_n--;
                        }
                    }
                }
            }
        }
        waitpid(pid, &status, 0);
        rg_run_result(dest, WIFEXITED(status) ? WEXITSTATUS(status) : 1, rg_buf_cstr(&outb),
                rg_buf_cstr(&errb));
        free(outb.s);
        free(errb.s);
        free(child_argv);
        free(argv_items);
    }
#endif
}
