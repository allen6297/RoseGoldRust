import std;
import math;
import str;
import json;
import regex;
import collections;
from vec import Vec2;

fn main(): Int {
    checks.eq(math.abs(-7), 7);
    checks.eq(math.min(3, 8), 3);
    checks.that(str.contains("cobblestone", "stone"));
    checks.eq_string(str.upper("Hi"), "HI");
    var p = Vec2 { x: 3.0, y: 4.0 };
    checks.eq(p.length(), 5.0);
    checks.that(json.valid("{\"ok\":true}"));
    var parsed = try json.parse("{\"n\":1}");
    checks.eq_string(json.stringify(parsed), "{\"n\":1}");
    checks.that(regex.is_match("a+", "aaa"));
    checks.eq(regex.find("ll", "hello"), 2);
    checks.eq(collections.sum([1, 2, 3]), 6);
    checks.that(collections.contains(["a", "b"], "b"));
    var id = std.v4();
    checks.that(std.valid(id.value));
    checks.that(std.nil().is_nil());
    checks.that(std.valid("not-a-uuid") == false);
    return 0;
}
