import process;

fn main(): Int {
    var result = try process.run("echo", ["hi"]);
    print(result["stdout"]);
    return 0;
}
