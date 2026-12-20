# expect: can only await Future, got Int
async fn main(): Int {
    await 1;
    return 0;
}
