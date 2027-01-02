import ui;
import ui.web;

fn main(): Int {
    print(ui.supports("web_storage"));
    print(ui.supports("web_routing"));
    print(ui.supports("dom_escape"));
    if (ui.supports("web_storage")) {
        try web.storage_set("demo", "ok");
        print(try web.storage_get("demo"));
    }
    return 0;
}
