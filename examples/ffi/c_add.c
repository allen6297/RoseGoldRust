#if defined(_WIN32)
#define RG_EXPORT __declspec(dllexport)
#else
#define RG_EXPORT
#endif

RG_EXPORT long long c_add(long long a, long long b) {
    return a + b + 2;
}

RG_EXPORT double c_half(double n) {
    return n / 2.0;
}

typedef struct {
    long long x;
    long long y;
} RgPoint;

RG_EXPORT void move_point(RgPoint *p, long long dx, long long dy) {
    p->x += dx;
    p->y += dy;
}

static long long box_slot;

RG_EXPORT long long *box_int(long long n) {
    box_slot = n;
    return &box_slot;
}

RG_EXPORT long long unbox_int(long long *p) {
    return *p;
}

typedef long long (*RgBin)(long long, long long);
typedef long long (*Rg3)(long long, long long, long long);
typedef long long (*Rg4)(long long, long long, long long, long long);

RG_EXPORT long long apply2(RgBin fn, long long a, long long b) {
    return fn(a, b);
}

RG_EXPORT long long apply3(Rg3 fn, long long a, long long b, long long c) {
    return fn(a, b, c);
}

RG_EXPORT long long apply4(Rg4 fn, long long a) {
    return fn(a, a + 1, a + 2, a + 3);
}

typedef struct {
    long long on;
    long long n;
} RgFlag;

RG_EXPORT void flip_flag(RgFlag *f) {
    f->on = f->on ? 0 : 1;
    f->n += 1;
}

typedef struct {
    RgPoint p;
    long long z;
} RgPoint3;

RG_EXPORT void lift(RgPoint3 *p, long long dz) {
    p->p.y += dz;
    p->z += 1;
}

RG_EXPORT void bump_all(RgPoint *ps, long long n) {
    long long i;
    for (i = 0; i < n; i++) {
        ps[i].x += 1;
    }
}

RG_EXPORT RgPoint make_point(long long x, long long y) {
    RgPoint p;
    p.x = x;
    p.y = y;
    return p;
}

static long long c_bin(long long a, long long b) {
    return a + b;
}

RG_EXPORT RgBin bin_add(void) {
    return c_bin;
}

RG_EXPORT long long sum5(long long a, long long b, long long c, long long d, long long e) {
    return a + b + c + d + e;
}

RG_EXPORT long long when(long long on, long long n) {
    return on ? n : 0;
}

typedef struct {
    long long id;
    long long on;
} RgButton;

RG_EXPORT void press(RgButton *b) {
    b->id += 1;
    b->on = 1;
}
