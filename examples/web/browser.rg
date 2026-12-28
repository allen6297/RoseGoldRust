import html;
import math;

fn main(): Int {
    print("running in the browser");
    print(math.abs(-7));
    var body = html.tag("p", {}, html.text("RoseGold wrote this HTML while the program ran."));
    var doc = html.page("Browser run", html.rule("body", "font-family: sans-serif;"), body);
    try html.write("from_browser.html", doc);
    return 0;
}
