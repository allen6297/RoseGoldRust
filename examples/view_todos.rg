import view;
from view import Node;
from view import Text;
from view import NavigationStack;
from view import TabView;

class TodoStore {
    var items: Array[String] = ["Inbox", "Drafts"];
    var seen: String = "";
    signal changed();

    fn add_item(self, title: String) {
        items.push(title);
        changed.emit();
    }

    fn mark(self, title: String) {
        seen = title;
        changed.emit();
    }
}

struct TodoDetailView {
    title: String;
    store: TodoStore;

    fn body(self): Node {
        var col = view.vstack(8);
        col.add(Text { kind: "text", text: title }.font(20));
        col.add(Text { kind: "text", text: "Detail" });
        return col.padding(12).onAppear(fn () {
            store.mark(title);
        }).onDisappear(fn () {
            store.mark("");
        });
    }
}

struct EditorView {
    store: TodoStore;

    fn body(self): Node {
        var col = view.vstack(8);
        col.add(Text { kind: "text", text: "New todo" }.font(20));
        col.add(view.button("Save", fn () {
            store.add_item("New todo");
        }));
        return col.padding(12);
    }
}

struct TodoListView {
    store: TodoStore;
    nav: NavigationStack;

    fn body(self): Node {
        view.observe(store);
        view.observe(nav);
        var col = view.vstack(8);
        col.add(Text { kind: "text", text: "Todos" }.font(20));
        col.add(view.foreach(store.items, fn (item: String): Node {
            return view.button(item, fn () {
                nav.push_titled(item, TodoDetailView { title: item, store: store });
            }).id(item);
        }));
        col.add(view.button("Add sample", fn () {
            store.add_item("New todo");
        }));
        col.add(view.button("Compose", fn () {
            nav.sheet(EditorView { store: store });
        }));
        return nav.root(col.padding(12));
    }
}

struct HomeTab {

    fn body(self): Node {
        return Text { kind: "text", text: "Home" };
    }
}

struct SettingsTab {

    fn body(self): Node {
        return Text { kind: "text", text: "Settings tab" };
    }
}

struct TodoApp {
    store: TodoStore;
    nav: NavigationStack;
    tabs: TabView;

    fn body(self): Node {
        if (view.tab_count(tabs) == 0) {
            tabs.add_tab("Todos", TodoListView { store: store, nav: nav });
            tabs.add_tab("Home", HomeTab {});
            tabs.add_tab("Settings", SettingsTab {});
        }
        return tabs;
    }
}

fn main(): Int {
    var store = TodoStore {};
    var nav = NavigationStack {};
    var tabs = view.tabs();
    try view.run("Todos", TodoApp { store: store, nav: nav, tabs: tabs });
    return 0;
}
