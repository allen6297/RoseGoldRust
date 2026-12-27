import str;

fn show(s: String) {
    print(len(s));
    print(s.len());
    print(str.length(s));
    var i = 0;
    while (i < len(s)) {
        print(s[i]);
        i += 1;
    }
    for ch in s {
        print(ch);
    }
}

fn main(): Int {
    show("é");
    show("😀");
    print(str.slice("éx", 0, 1));
    print(str.slice("😀", 0, 2));
    print(str.slice("😀", 0, 1) == "😀");
    print(str.find("aé😀", "😀"));
    print(str.find("aé😀", "é"));
    print(str.find("hello", "z"));
    return 0;
}
