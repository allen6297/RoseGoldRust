# expect: cannot pass Int to 'request'
import http;

fn main(): Int {
    print(try http.request(1, "http://127.0.0.1/"));
    return 0;
}
