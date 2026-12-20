# expect: cannot construct abstract class 'Animal'
abstract class Animal {
}
fn main(): Int {
    var a = Animal {};
    return 0;
}
