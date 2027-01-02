import ui;
import view;
from ui import Window;
from view import Node;
from view import Text;
from view import NavigationStack;

class TodoStore {
    var items: Array[String] = ["Inbox"];
    var seen: String = "";
    var left: Bool = false;
    signal changed();

    fn mark(self, title: String) {
        seen = title;
        changed.emit();
    }
}

struct TodoDetailView {
    title: String;
    store: TodoStore;

    fn body(self): Node {
        return Text { kind: "text", text: title }.onAppear(fn () {
            store.mark(title);
        }).onDisappear(fn () {
            store.left = true;
            store.mark("");
        });
    }
}

struct TodoListView {
    store: TodoStore;
    nav: NavigationStack;

    fn body(self): Node {
        view.observe(store);
        view.observe(nav);
        var col = view.vstack(8);
        col.add(view.button("Inbox", fn () {
            nav.push_titled("Inbox", TodoDetailView { title: "Inbox", store: store });
        }).id("Inbox"));
        col.add(view.button("Compose", fn () {
            nav.sheet(TodoDetailView { title: "Sheet", store: store });
        }));
        return nav.root(col.padding(8));
    }
}

fn click_until(win: Window, done: fn(): Bool) {
    var y = 8;
    while (y < 400 && !done()) {
        var x = 16;
        while (x < 220 && !done()) {
            win.click_at(x, y);
            x = x + 24;
        }
        y = y + 4;
    }
}

fn main(): Int {
    var store = TodoStore {};
    var nav = NavigationStack {};
    var root = TodoListView { store: store, nav: nav };
    var win = try view.mount_hidden("view-todos", root);
    checks.that(win.alive());
    click_until(win, fn (): Bool {
        return store.seen == "Inbox";
    });
    checks.that(store.seen == "Inbox");
    var tree = Node {};
    tree = view.refresh(win, root, tree, true);
    checks.that(len(tree.children) > 0);
    click_until(win, fn (): Bool {
        return store.left;
    });
    checks.that(store.left);
    checks.that(__view.nav_len(nav) == 0);
    tree = view.refresh(win, root, tree, true);
    nav.sheet(TodoDetailView { title: "Sheet", store: store });
    tree = view.refresh(win, root, tree, true);
    checks.that(store.seen == "Sheet");
    nav.dismiss();
    tree = view.refresh(win, root, tree, true);
    win.close();
    return 0;
}
