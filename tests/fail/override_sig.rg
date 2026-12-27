# expect: does not match override of 'Animal'
class Animal {
    fn speak(self): String {
        return "a";
    }
}

class Dog extends Animal {
    fn speak(self): Int {
        return 1;
    }
}

fn main(): Int {
    return 0;
}
