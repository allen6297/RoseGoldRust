# expect: takes 1 argument
enum Flag {
    Off,
    Go(Int)
}
fn main(): Int {
    var f = Flag.Go();
    return 0;
}
