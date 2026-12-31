import html;

fn main(): Int {
    var body = html.tag("p", {}, html.text("RoseGold wrote this HTML in the playground."));
    var doc = html.page("Playground", html.rule("body", "font-family: sans-serif;"), body);
    try html.write("from_playground.html", doc);
    print("wrote from_playground.html");
    return 0;
}
