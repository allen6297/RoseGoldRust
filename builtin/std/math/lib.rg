fn int_min(): Int {
    return -9223372036854775807 - 1;
}

fn abs(n: Int): Int {
    if (n == int_min()) {
        return n;
    }
    if (n < 0) {
        return -n;
    }
    return n;
}

fn sign(n: Int): Int {
    if (n > 0) {
        return 1;
    }
    if (n < 0) {
        return -1;
    }
    return 0;
}

fn min(a: Int, b: Int): Int {
    if (a < b) {
        return a;
    }
    return b;
}

fn max(a: Int, b: Int): Int {
    if (a > b) {
        return a;
    }
    return b;
}

fn clamp(v: Int, lo: Int, hi: Int): Int {
    var low = lo;
    var high = hi;
    if (low > high) {
        var t = low;
        low = high;
        high = t;
    }
    if (v < low) {
        return low;
    }
    if (v > high) {
        return high;
    }
    return v;
}

fn even(n: Int): Bool {
    return n % 2 == 0;
}

fn odd(n: Int): Bool {
    return n % 2 != 0;
}

fn gcd(a: Int, b: Int): Int {
    var x = a;
    var y = b;
    while (y != 0) {
        if (y == 1 || y == -1) {
            return 1;
        }
        var t = y;
        y = x % y;
        x = t;
    }
    if (x < 0) {
        if (x == int_min()) {
            return x;
        }
        return -x;
    }
    return x;
}

fn pow(a: Int, b: Int): Int {
    return __math.pow(a, b);
}

fn rand_int(n: Int): Int {
    return __math.rand_int(n);
}

fn seed(n: Int) {
    __math.seed(n);
}

fn sin(n: Float): Float {
    return __math.sin(n);
}

fn cos(n: Float): Float {
    return __math.cos(n);
}

fn tan(n: Float): Float {
    return sin(n) / cos(n);
}

fn atan2(y: Float, x: Float): Float {
    return __math.atan2(y, x);
}

fn sqrt(n: Float): Float {
    return __math.sqrt(n);
}

fn hypot(a: Float, b: Float): Float {
    return sqrt(a * a + b * b);
}

fn powf(a: Float, b: Float): Float {
    return __math.powf(a, b);
}

fn to_int(n: Float): Int {
    return __math.to_int(n);
}

fn to_float(n: Int): Float {
    return __math.to_float(n);
}

fn floor(n: Float): Float {
    return __math.floor(n);
}

fn ceil(n: Float): Float {
    return __math.ceil(n);
}

fn round(n: Float): Float {
    if (n >= 0.0) {
        return floor(n + 0.5);
    }
    return ceil(n - 0.5);
}

fn fabs(n: Float): Float {
    if (n < 0.0) {
        return -n;
    }
    return n;
}

fn minf(a: Float, b: Float): Float {
    if (a < b) {
        return a;
    }
    return b;
}

fn maxf(a: Float, b: Float): Float {
    if (a > b) {
        return a;
    }
    return b;
}

fn clampf(v: Float, lo: Float, hi: Float): Float {
    var low = lo;
    var high = hi;
    if (low > high) {
        var t = low;
        low = high;
        high = t;
    }
    if (v < low) {
        return low;
    }
    if (v > high) {
        return high;
    }
    return v;
}

fn pi(): Float {
    return 3.141592653589793;
}

fn tau(): Float {
    return 6.283185307179586;
}

fn rad(degrees: Float): Float {
    return degrees * pi() / 180.0;
}

fn deg(radians: Float): Float {
    return radians * 180.0 / pi();
}

fn random(): Float {
    return __math.random();
}

fn lerp(a: Float, b: Float, t: Float): Float {
    return a + (b - a) * t;
}

fn move_toward(current: Float, target: Float, delta: Float): Float {
    var step = delta;
    if (step < 0) {
        step = -step;
    }
    var d = target - current;
    if (d < 0) {
        d = -d;
    }
    if (d <= step) {
        return target;
    }
    if (target > current) {
        return current + step;
    }
    return current - step;
}
