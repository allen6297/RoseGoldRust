/// 2D and 3D float vectors.
/// `from` imports take one name per statement: `from vec import Vec2;` then `from vec import Vec3;`.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `Vec2 { x: 3.0, y: 4.0 }.length()` is `5.0`.

/// 2D vector.
/// Throws: none
/// Platform: native hosts and the browser
class Vec2 {
    /// X component.
    /// Throws: none
    /// Platform: native hosts and the browser
    var x: Float = 0.0;
    /// Y component.
    /// Throws: none
    /// Platform: native hosts and the browser
    var y: Float = 0.0;

    /// Euclidean length.
    /// Parameters:
    /// - `self`: vector.
    /// Returns: Float
    /// Throws: none
    /// Platform: native hosts and the browser
    fn length(self): Float {
        return __math.sqrt(x * x + y * y);
    }

    /// Component-wise add.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: addend.
    /// Returns: Vec2
    /// Throws: none
    /// Platform: native hosts and the browser
    fn add(self, other: Vec2): Vec2 {
        return Vec2 { x: x + other.x, y: y + other.y };
    }

    /// Component-wise subtract.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: subtrahend.
    /// Returns: Vec2
    /// Throws: none
    /// Platform: native hosts and the browser
    fn sub(self, other: Vec2): Vec2 {
        return Vec2 { x: x - other.x, y: y - other.y };
    }

    /// Scale both components.
    /// Parameters:
    /// - `self`: vector.
    /// - `n`: factor.
    /// Returns: Vec2
    /// Throws: none
    /// Platform: native hosts and the browser
    fn scale(self, n: Float): Vec2 {
        return Vec2 { x: x * n, y: y * n };
    }

    /// Dot product.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: other vector.
    /// Returns: Float
    /// Throws: none
    /// Platform: native hosts and the browser
    fn dot(self, other: Vec2): Float {
        return x * other.x + y * other.y;
    }

    /// Distance to `other`.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: other vector.
    /// Returns: Float
    /// Throws: none
    /// Platform: native hosts and the browser
    fn dist(self, other: Vec2): Float {
        return sub(other).length();
    }

    /// Negate both components.
    /// Parameters:
    /// - `self`: vector.
    /// Returns: Vec2
    /// Throws: none
    /// Platform: native hosts and the browser
    fn negate(self): Vec2 {
        return Vec2 { x: -x, y: -y };
    }

    /// Unit vector. A zero vector returns the zero vector.
    /// Parameters:
    /// - `self`: vector.
    /// Returns: Vec2
    /// Throws: none
    /// Platform: native hosts and the browser
    fn normalized(self): Vec2 {
        /// `Vec2` field `n`.
        /// Platform: same as this crate.
        var n = length();
        if (n == 0.0) {
            return Vec2 { x: 0.0, y: 0.0 };
        }
        return Vec2 { x: x / n, y: y / n };
    }
}

/// 3D vector.
/// Throws: none
/// Platform: native hosts and the browser
class Vec3 {
    /// X component.
    /// Throws: none
    /// Platform: native hosts and the browser
    var x: Float = 0.0;
    /// Y component.
    /// Throws: none
    /// Platform: native hosts and the browser
    var y: Float = 0.0;
    /// Z component.
    /// Throws: none
    /// Platform: native hosts and the browser
    var z: Float = 0.0;

    /// Euclidean length.
    /// Parameters:
    /// - `self`: vector.
    /// Returns: Float
    /// Throws: none
    /// Platform: native hosts and the browser
    fn length(self): Float {
        return __math.sqrt(x * x + y * y + z * z);
    }

    /// Component-wise add.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: addend.
    /// Returns: Vec3
    /// Throws: none
    /// Platform: native hosts and the browser
    fn add(self, other: Vec3): Vec3 {
        return Vec3 { x: x + other.x, y: y + other.y, z: z + other.z };
    }

    /// Component-wise subtract.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: subtrahend.
    /// Returns: Vec3
    /// Throws: none
    /// Platform: native hosts and the browser
    fn sub(self, other: Vec3): Vec3 {
        return Vec3 { x: x - other.x, y: y - other.y, z: z - other.z };
    }

    /// Scale all components.
    /// Parameters:
    /// - `self`: vector.
    /// - `n`: factor.
    /// Returns: Vec3
    /// Throws: none
    /// Platform: native hosts and the browser
    fn scale(self, n: Float): Vec3 {
        return Vec3 { x: x * n, y: y * n, z: z * n };
    }

    /// Dot product.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: other vector.
    /// Returns: Float
    /// Throws: none
    /// Platform: native hosts and the browser
    fn dot(self, other: Vec3): Float {
        return x * other.x + y * other.y + z * other.z;
    }

    /// Distance to `other`.
    /// Parameters:
    /// - `self`: vector.
    /// - `other`: other vector.
    /// Returns: Float
    /// Throws: none
    /// Platform: native hosts and the browser
    fn dist(self, other: Vec3): Float {
        return sub(other).length();
    }

    /// Negate all components.
    /// Parameters:
    /// - `self`: vector.
    /// Returns: Vec3
    /// Throws: none
    /// Platform: native hosts and the browser
    fn negate(self): Vec3 {
        return Vec3 { x: -x, y: -y, z: -z };
    }

    /// Unit vector. A zero vector returns the zero vector.
    /// Parameters:
    /// - `self`: vector.
    /// Returns: Vec3
    /// Throws: none
    /// Platform: native hosts and the browser
    fn normalized(self): Vec3 {
        /// `Vec3` field `n`.
        /// Platform: same as this crate.
        var n = length();
        if (n == 0.0) {
            return Vec3 { x: 0.0, y: 0.0, z: 0.0 };
        }
        return Vec3 { x: x / n, y: y / n, z: z / n };
    }
}
