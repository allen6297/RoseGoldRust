import io;

fn main(): Int {
    do {
        print(1 / 0);
        print("miss-div");
    } catch err {
        print("caught-div");
    }
    do {
        var xs = [1, 2, 3];
        print(xs[3]);
        print("miss-oob");
    } catch err {
        print("caught-oob");
    }
    do {
        var n = 9223372036854775807;
        print(n + 1);
        print("miss-ovf");
    } catch err {
        print("caught-ovf");
    }
    do {
        var m = { "a": 1 };
        print(m["missing"]);
        print("miss-key");
    } catch err {
        print("caught-key");
    }
    do {
        var text = try io.read_text("../Cargo.toml");
        print(text);
        print("miss-sandbox");
    } catch err {
        print("caught-sandbox");
    }
    return 0;
}
