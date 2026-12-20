enum Shade {
    Red,
    Green,
    Blue
}

fn main(): Int {
    var n = 2;
    if (n > 3) {
        checks.that(false);
    } elif (n == 2) {
        checks.that(true);
    } else {
        checks.that(false);
    }
    var i = 0;
    while (i < 3) {
        i += 1;
    }
    checks.eq(i, 3);
    var sum = 0;
    for x in 1..4 {
        sum += x;
    }
    checks.eq(sum, 6);
    match Shade.Green {
        Red {
            checks.that(false);
        }
        Green {
            checks.that(true);
        }
        Blue {
            checks.that(false);
        }
    }
    match n {
        2 {
            checks.eq(n, 2);
        }
        _ {
            checks.that(false);
        }
    }
    return 0;
}
