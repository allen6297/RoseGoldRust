/// Integer and float math helpers, including a seedable generator.
/// Integer helpers use checked `Int`. `clamp` / `clampf` swap the bounds when `lo > hi`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `math.abs(-7)` is `7`.

/// Smallest `Int` (`-9223372036854775808`).
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn int_min(): Int {
    return -9223372036854775807 - 1;
}

/// Absolute value of `n`.
/// Parameters:
/// - `n`: integer.
/// Returns: `|n|`. `abs(int_min())` returns `int_min()` because the positive magnitude does not fit in `Int`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `math.abs(-7)` is `7`.
fn abs(n: Int): Int {
    if (n == int_min()) {
        return n;
    }
    if (n < 0) {
        return -n;
    }
    return n;
}

/// Sign of `n`.
/// Parameters:
/// - `n`: integer.
/// Returns: `-1`, `0`, or `1`.
/// Throws: none
/// Platform: native hosts and the browser
fn sign(n: Int): Int {
    if (n > 0) {
        return 1;
    }
    if (n < 0) {
        return -1;
    }
    return 0;
}

/// Smaller of two integers.
/// Parameters:
/// - `a`: first integer.
/// - `b`: second integer.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn min(a: Int, b: Int): Int {
    if (a < b) {
        return a;
    }
    return b;
}

/// Larger of two integers.
/// Parameters:
/// - `a`: first integer.
/// - `b`: second integer.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn max(a: Int, b: Int): Int {
    if (a > b) {
        return a;
    }
    return b;
}

/// Clamp `v` into the inclusive range `lo` .. `hi`.
/// Parameters:
/// - `v`: value.
/// - `lo`: one bound.
/// - `hi`: the other bound. Swapped with `lo` when `lo > hi`.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `math.clamp(5, 10, 1)` is `5`.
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

/// True when `n` is even. Works for negatives.
/// Parameters:
/// - `n`: integer.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn even(n: Int): Bool {
    return n % 2 == 0;
}

/// True when `n` is odd. Works for negatives.
/// Parameters:
/// - `n`: integer.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn odd(n: Int): Bool {
    return n % 2 != 0;
}

/// Non-negative greatest common divisor.
/// Parameters:
/// - `a`: first integer.
/// - `b`: second integer.
/// Returns: gcd. `gcd(0, 0)` is `0`. `gcd(int_min(), 0)` returns `int_min()`.
/// Throws: none
/// Platform: native hosts and the browser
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

/// Integer power.
/// Parameters:
/// - `a`: base.
/// - `b`: exponent.
/// Returns: `a` raised to `b`. Negative `b` returns `0`.
/// Throws: none
/// Platform: native hosts and the browser
fn pow(a: Int, b: Int): Int {
    return __math.pow(a, b);
}

/// Uniform integer in `0 .. n`.
/// Parameters:
/// - `n`: exclusive upper bound. Must be `> 0`.
/// Returns: Int
/// Throws: runtime error when `n` is not positive
/// Platform: native hosts and the browser
fn rand_int(n: Int): Int {
    return __math.rand_int(n);
}

/// Set the generator used by `random` and `rand_int`.
/// The same seed repeats the same sequence on the interpreter, bytecode VM, LLVM runtime, and browser.
/// Parameters:
/// - `n`: seed.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `math.seed(1);` then `math.random()`.
fn seed(n: Int) {
    __math.seed(n);
}

/// Sine of `n` radians.
/// Parameters:
/// - `n`: angle in radians.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn sin(n: Float): Float {
    return __math.sin(n);
}

/// Cosine of `n` radians.
/// Parameters:
/// - `n`: angle in radians.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn cos(n: Float): Float {
    return __math.cos(n);
}

/// Tangent of `n` radians.
/// Parameters:
/// - `n`: angle in radians.
/// Returns: Float
/// Throws: division by zero when `cos(n)` is `0`
/// Platform: native hosts and the browser
fn tan(n: Float): Float {
    return sin(n) / cos(n);
}

/// Angle of the point `(x, y)` in radians.
/// Parameters:
/// - `y`: y coordinate.
/// - `x`: x coordinate.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn atan2(y: Float, x: Float): Float {
    return __math.atan2(y, x);
}

/// Square root.
/// Parameters:
/// - `n`: value. Must be `>= 0`.
/// Returns: Float
/// Throws: runtime error when `n` is negative
/// Platform: native hosts and the browser
fn sqrt(n: Float): Float {
    return __math.sqrt(n);
}

/// Euclidean length `sqrt(a*a + b*b)`.
/// Parameters:
/// - `a`: first component.
/// - `b`: second component.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `math.hypot(3.0, 4.0)` is `5.0`.
fn hypot(a: Float, b: Float): Float {
    return sqrt(a * a + b * b);
}

/// Float power.
/// Parameters:
/// - `a`: base.
/// - `b`: exponent.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn powf(a: Float, b: Float): Float {
    return __math.powf(a, b);
}

/// Truncate a float toward zero.
/// Parameters:
/// - `n`: float.
/// Returns: Int. `NaN` becomes `0`. Values outside the `Int` range saturate.
/// Throws: none
/// Platform: native hosts and the browser
fn to_int(n: Float): Int {
    return __math.to_int(n);
}

/// Convert an integer to float.
/// Parameters:
/// - `n`: integer.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn to_float(n: Int): Float {
    return __math.to_float(n);
}

/// Largest integer float `<= n`.
/// Parameters:
/// - `n`: float.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn floor(n: Float): Float {
    return __math.floor(n);
}

/// Smallest integer float `>= n`.
/// Parameters:
/// - `n`: float.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn ceil(n: Float): Float {
    return __math.ceil(n);
}

/// Round half away from zero.
/// Parameters:
/// - `n`: float.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn round(n: Float): Float {
    if (n >= 0.0) {
        return floor(n + 0.5);
    }
    return ceil(n - 0.5);
}

/// Absolute value of a float.
/// Parameters:
/// - `n`: float.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn fabs(n: Float): Float {
    if (n < 0.0) {
        return -n;
    }
    return n;
}

/// Smaller of two floats.
/// Parameters:
/// - `a`: first float.
/// - `b`: second float.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn minf(a: Float, b: Float): Float {
    if (a < b) {
        return a;
    }
    return b;
}

/// Larger of two floats.
/// Parameters:
/// - `a`: first float.
/// - `b`: second float.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn maxf(a: Float, b: Float): Float {
    if (a > b) {
        return a;
    }
    return b;
}

/// Clamp float `v` into the inclusive range `lo` .. `hi`.
/// Parameters:
/// - `v`: value.
/// - `lo`: one bound.
/// - `hi`: the other bound. Swapped with `lo` when `lo > hi`.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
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

/// Pi, `3.141592653589793`.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn pi(): Float {
    return 3.141592653589793;
}

/// Tau, `2π`.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn tau(): Float {
    return 6.283185307179586;
}

/// Convert degrees to radians.
/// Parameters:
/// - `degrees`: angle in degrees.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn rad(degrees: Float): Float {
    return degrees * pi() / 180.0;
}

/// Convert radians to degrees.
/// Parameters:
/// - `radians`: angle in radians.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn deg(radians: Float): Float {
    return radians * 180.0 / pi();
}

/// Random float in `[0, 1)`.
/// Without `seed`, the generator starts from the clock. After `math.seed(n)`, `random` and `rand_int` share a 64-bit LCG.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn random(): Float {
    return __math.random();
}

/// Linear interpolation `a + (b - a) * t`.
/// Parameters:
/// - `a`: start.
/// - `b`: end.
/// - `t`: blend factor.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
fn lerp(a: Float, b: Float, t: Float): Float {
    return a + (b - a) * t;
}

/// Step `current` toward `target` by `|delta|`.
/// Parameters:
/// - `current`: start.
/// - `target`: destination.
/// - `delta`: maximum step. Sign is ignored.
/// Returns: Float
/// Throws: none
/// Platform: native hosts and the browser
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
