# expect: match of Flag is missing variant 'On'
enum Flag {
    Off,
    On
}
fn main(): Int {
    match Flag.On {
        Off {
            return 0;
        }
    }
    return 1;
}
