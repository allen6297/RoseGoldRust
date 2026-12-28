import html;
import io;
import str;

fn main(): Int {
    checks.eq_string(html.escape("<Rose & Gold>"), "&lt;Rose &amp; Gold&gt;");
    checks.eq_string(html.text("a < b"), "a &lt; b");
    checks.eq_string(html.attr("title", "A \"quote\""), "title=\"A &quot;quote&quot;\"");
    var attrs = {"class": "hero", "id": "top"};
    var heading = html.tag("h1", attrs, html.text("Hello"));
    checks.that(str.contains(heading, "<h1"));
    checks.that(str.contains(heading, "Hello"));
    checks.that(str.contains(heading, "</h1>"));
    var css = html.rule("body", "margin: 2rem; color: #222;");
    css = css + html.rule("h1", "color: #b76e79;");
    var doc = html.page("RoseGold", css, heading);
    checks.that(str.contains(doc, "<!DOCTYPE html>"));
    checks.that(str.contains(doc, "<title>RoseGold</title>"));
    checks.that(str.contains(doc, "color: #b76e79;"));
    checks.that(str.contains(doc, "Hello"));
    const path = "._rg_html_scratch.html";
    io.remove(path);
    try html.write(path, doc);
    checks.that(io.exists(path));
    checks.eq_string(try io.read_text(path), doc);
    checks.that(io.remove(path));
    return 0;
}
