# expect: duplicate match arm 'Red'
enum Shade {
    Red,
    Green
}

fn main(): Int {
    match Shade.Red {
        Red {
            print("a");
        }
        Red {
            print("b");
        }
        Green {
            print("c");
        }
    }
    return 0;
}
