class Vec2 {
    var x: Float = 0.0;
    var y: Float = 0.0;

    fn length(self): Float {
        return __math.sqrt(x * x + y * y);
    }

    fn add(self, other: Vec2): Vec2 {
        return Vec2 { x: x + other.x, y: y + other.y };
    }

    fn sub(self, other: Vec2): Vec2 {
        return Vec2 { x: x - other.x, y: y - other.y };
    }

    fn scale(self, n: Float): Vec2 {
        return Vec2 { x: x * n, y: y * n };
    }

    fn dot(self, other: Vec2): Float {
        return x * other.x + y * other.y;
    }

    fn dist(self, other: Vec2): Float {
        return sub(other).length();
    }

    fn negate(self): Vec2 {
        return Vec2 { x: -x, y: -y };
    }

    fn normalized(self): Vec2 {
        var n = length();
        if (n == 0.0) {
            return Vec2 { x: 0.0, y: 0.0 };
        }
        return Vec2 { x: x / n, y: y / n };
    }
}

class Vec3 {
    var x: Float = 0.0;
    var y: Float = 0.0;
    var z: Float = 0.0;

    fn length(self): Float {
        return __math.sqrt(x * x + y * y + z * z);
    }

    fn add(self, other: Vec3): Vec3 {
        return Vec3 { x: x + other.x, y: y + other.y, z: z + other.z };
    }

    fn sub(self, other: Vec3): Vec3 {
        return Vec3 { x: x - other.x, y: y - other.y, z: z - other.z };
    }

    fn scale(self, n: Float): Vec3 {
        return Vec3 { x: x * n, y: y * n, z: z * n };
    }

    fn dot(self, other: Vec3): Float {
        return x * other.x + y * other.y + z * other.z;
    }

    fn dist(self, other: Vec3): Float {
        return sub(other).length();
    }

    fn negate(self): Vec3 {
        return Vec3 { x: -x, y: -y, z: -z };
    }

    fn normalized(self): Vec3 {
        var n = length();
        if (n == 0.0) {
            return Vec3 { x: 0.0, y: 0.0, z: 0.0 };
        }
        return Vec3 { x: x / n, y: y / n, z: z / n };
    }
}
