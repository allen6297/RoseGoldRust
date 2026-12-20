# expect: unused Future
async fn later(): Int {
    return 1;
}
async fn main(): Int {
    later();
    return 0;
}
