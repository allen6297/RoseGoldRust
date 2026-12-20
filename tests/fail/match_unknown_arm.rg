# expect: enum Flag has no variant 'Maybe'
enum Flag {
    Off,
    On
}
fn main(): Int {
    match Flag.On {
        Off {
            return 0;
        }
        On {
            return 1;
        }
        Maybe {
            return 2;
        }
    }
}
