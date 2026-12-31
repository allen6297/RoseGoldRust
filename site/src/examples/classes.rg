abstract class Animal {
    var hp: Int = 1;

    abstract fn speak(self): String;

    fn hit(self): Int {
        return hp;
    }
}

class Dog extends Animal {
    fn speak(self): String {
        return "woof";
    }
}

final class Cat extends Animal {
    fn speak(self): String {
        return "meow";
    }
}

fn main(): Int {
    var d = Dog {};
    print(d.speak());
    print(d.hit());
    print(Cat {}.speak());
    return 0;
}
