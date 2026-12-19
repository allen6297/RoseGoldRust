// A named config value. TerraLite records it when a mod imports this crate.
// import ConfigAPI;
// var glow = ConfigAPI.define("glow", "on");
class Config {
    var name: String = "";
    var value: String = "";
}

fn define(name: String, value: String): Config {
    return Config { name: name, value: value };
}
