fn identity[T](x: T): T {
    return x;
}

struct Box[T] {
    value: T;

    fn get(self): T {
        return value;
    }
}

fn main(): Int {
    print(identity(3));
    print(identity[String]("hi"));
    var b = Box { value: 9 };
    print(b.get());
    var c = Box[String] { value: "ok" };
    print(c.value);
    return 0;
}
