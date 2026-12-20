# expect: cycle in class inheritance
class A extends B {
}
class B extends A {
}
fn main(): Int {
    return 0;
}
