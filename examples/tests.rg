import calc;

// This is a test file for the calc module.
// It tests the add function.

@test
fn add() {
    assert(calc.add(2, 3) == 5);
}

fn main(): Int {
    return 0;
}
