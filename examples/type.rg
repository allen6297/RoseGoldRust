from ui import Color;

mod test {
    abstract private class animal {

        fn makenoise(self) {
            pass;
        }
    }

    /#
    this is a bird
    ---
    #/
    //TODO: better import for abstract methods
    private class bird extends animal {

        fn makenoise(self) {
            print("caw");
        }
    }
}

enum te {
    one,
    three,
    two
}

fn main() {
    var a: te = te.one;
    a = te.two;
    var b: Color = Color.Green;
    match a {
        one {
            print("one");
        }
        two {
            print("two");
        }
        _ {
            pass;
        }
    }
}
