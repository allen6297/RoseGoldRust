fn math_add(): Int {
    return 1;
}

mod math {
    pub fn add(a: Int, b: Int): Int {
        return a + b;
    }
}

fn main(): Int {
    print(math_add());
    print(math.add(2, 3));
    return 0;
}
