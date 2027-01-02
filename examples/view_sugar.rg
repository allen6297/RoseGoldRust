import view;
from view import Node;
from view import Text;

struct SugarView {
    @State count: Int = 0;
    @State volume: Int = 20;

    fn body(self): Node {
        return view.vstack(8) {
            Text { text: f"Count {count}" }.font(20);
            view.hstack(8) {
                view.button("Add") fn () {
                    count = count + 1;
                };
                view.button("Reset") fn () {
                    count = 0;
                };
            };
            view.bind_slider(view.slider(volume, 0, 100, fn (value: Int) {
            }), $volume);
            Text { text: f"Volume {volume}" };
        }.padding(12);
    }
}

fn main(): Int {
    try view.run("Sugar", SugarView {});
    return 0;
}
