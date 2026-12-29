# expect: requires 'try'
import http;

fn main(): Int {
    print(http.get("http://127.0.0.1/"));
    return 0;
}
