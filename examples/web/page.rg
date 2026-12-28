import html;

fn main(): Int {
    var css = html.rule("body", "font-family: Georgia, serif; margin: 2rem; background: #fff8f4; color: #3b2a2a;");
    css = css + html.rule("h1", "color: #b76e79;");
    css = css + html.rule("p", "max-width: 36rem; line-height: 1.5;");
    var body = html.tag("h1", {"class": "title"}, html.text("RoseGold"));
    body = body + html.tag("p", {}, html.text("This page was built in RoseGold with std.html."));
    var doc = html.page("RoseGold page", css, body);
    try html.write("page.html", doc);
    print(doc);
    return 0;
}
