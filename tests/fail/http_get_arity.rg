# expect: http.get expected 1 args
import http;

fn main(): Int {
    print(try http.get());
    return 0;
}
