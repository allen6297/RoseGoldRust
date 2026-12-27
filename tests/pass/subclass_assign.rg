import checks;

class Animal {
    var n: String = "";

    fn speak(self): String {
        return n;
    }
}

class Dog extends Animal {

    fn speak(self): String {
        return "woof";
    }
}

fn take(a: Animal): String {
    return a.speak();
}

fn main(): Int {
    var d = Dog { n: "rex" };
    var a: Animal = d;
    checks.eq_string(a.speak(), "woof");
    checks.eq_string(take(d), "woof");
    var picked = if true { d } else { a };
    checks.eq_string(picked.speak(), "woof");
    return 0;
}
