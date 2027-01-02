import ui;
import ui.windows;
import ui.macos;
import ui.linux;
import ui.web;

fn thrown(message: String, fallback: String): String {
    if (message == "") {
        return fallback;
    }
    return message;
}

fn main(): Int {
    if (ui.platform() != "windows") {
        checks.that(!ui.supports("taskbar"));
        checks.that(!ui.supports("jump_list"));
        checks.that(!ui.supports("toast_action"));
        var taskbar = "";
        do {
            try windows.taskbar_progress(10);
        } catch err {
            taskbar = err;
        }
        checks.eq_string(thrown(taskbar, "missing"), "taskbar is not available");
        var jump = "";
        do {
            try windows.jump_list("Open");
        } catch err {
            jump = err;
        }
        checks.eq_string(thrown(jump, "missing"), "jump lists are not available");
    }
    if (ui.platform() != "macos") {
        checks.that(!ui.supports("menu_bar"));
        checks.that(!ui.supports("dock"));
        checks.that(!ui.supports("vibrancy"));
        var dock = "";
        do {
            try macos.dock_badge("1");
        } catch err {
            dock = err;
        }
        checks.eq_string(thrown(dock, "missing"), "dock is not available");
        var menu = "";
        do {
            try macos.menu_bar("RoseGold");
        } catch err {
            menu = err;
        }
        checks.eq_string(thrown(menu, "missing"), "menu bar is not available");
    }
    if (ui.platform() != "linux" || !ui.supports("tray")) {
        var tray = "";
        do {
            try linux.tray("RoseGold");
        } catch err {
            tray = err;
        }
        if (!ui.supports("tray")) {
            checks.eq_string(thrown(tray, "missing"), "tray is not available");
        }
    }
    if (ui.platform() != "windows" || !ui.supports("tray")) {
        var win_tray = "";
        do {
            try windows.tray("RoseGold");
        } catch err {
            win_tray = err;
        }
        if (!ui.supports("tray")) {
            checks.eq_string(thrown(win_tray, "missing"), "tray is not available");
        }
    }
    if (ui.platform() != "web") {
        checks.that(!ui.supports("web_storage"));
        checks.that(!ui.supports("web_routing"));
        checks.that(!ui.supports("dom_escape"));
        var stored = "";
        do {
            stored = try web.storage_get("k");
        } catch err {
            stored = err;
        }
        checks.eq_string(thrown(stored, "missing"), "web storage is not available");
        var route = "";
        do {
            route = try web.path();
        } catch err {
            route = err;
        }
        checks.eq_string(thrown(route, "missing"), "web routing is not available");
        var dom = "";
        do {
            try web.dom_create("div", "note");
        } catch err {
            dom = err;
        }
        checks.eq_string(thrown(dom, "missing"), "DOM escape is not available");
    }
    if (ui.platform() == "windows" && ui.supports("tray")) {
        try windows.tray("RoseGold");
        try windows.tray_menu("Open\nQuit");
        try windows.tray_clear();
    }
    if (ui.platform() == "macos" && ui.supports("dock")) {
        try macos.dock_badge("1");
        try macos.dock_badge("");
    }
    if (ui.platform() == "linux" && ui.supports("tray")) {
        try linux.tray("RoseGold");
        try linux.tray_clear();
    }
    return 0;
}
