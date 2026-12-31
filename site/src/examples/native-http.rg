import http;

fn main(): Int {
    var body = try http.get("https://example.com");
    print(body);
    return 0;
}
