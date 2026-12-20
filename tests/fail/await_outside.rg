# expect: 'await' is only allowed in async functions
fn main(): Int {
    await 1;
    return 0;
}
