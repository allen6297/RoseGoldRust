import std;
import math;
import str;
import parsing.json;
import regex;
import collections;
import helpers;
import io;
import html;
import path;
import time;
import ui;
import ConfigAPI;
import SettingsAPI;
import ModAPI;
from vec import Vec2;
from vec import Vec3;
from ui import Color;
from ui import Button;
from ui import Label;

fn test_std() {
    checks.eq(math.abs(-7), 7);
    var id = std.v4();
    checks.that(std.valid(id.value));
    checks.eq(str.length(id.to_string()), 36);
    checks.eq_string(str.char_at(id.hex(), 12), "4");
    checks.that(std.nil().is_nil());
    checks.that(std.nil().equals(std.nil()));
    checks.that(std.valid("not-a-uuid") == false);
    checks.that(std.valid("550e8400e29b41d4a716446655440000"));
    var parsed = try std.parse("550e8400e29b41d4a716446655440000");
    checks.eq_string(parsed.to_string(), "550e8400-e29b-41d4-a716-446655440000");
    checks.eq_string(parsed.hex(), "550e8400e29b41d4a716446655440000");
    checks.eq_string(parsed.id().value, parsed.value);
    var caught = "";
    do {
        var bad = try std.parse("nope");
        checks.eq_string(bad.value, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "invalid UUID");
}

fn test_math() {
    checks.eq(math.abs(-7), 7);
    checks.eq(math.abs(0), 0);
    checks.eq(math.abs(math.int_min()), math.int_min());
    checks.eq(math.sign(-3), -1);
    checks.eq(math.sign(0), 0);
    checks.eq(math.sign(9), 1);
    checks.eq(math.min(3, 8), 3);
    checks.eq(math.max(-3, -8), -3);
    checks.eq(math.clamp(5, 1, 10), 5);
    checks.eq(math.clamp(0, 1, 10), 1);
    checks.eq(math.clamp(50, 1, 10), 10);
    checks.eq(math.clamp(5, 10, 1), 5);
    checks.that(math.even(-4));
    checks.that(math.odd(-5));
    checks.eq(math.gcd(12, 18), 6);
    checks.eq(math.gcd(-12, 18), 6);
    checks.eq(math.gcd(0, 5), 5);
    checks.eq(math.gcd(0, 0), 0);
    checks.eq(math.gcd(math.int_min(), 2), 2);
    checks.eq(math.gcd(math.int_min(), -1), 1);
    checks.eq(math.gcd(-5, 2), 1);
    checks.eq(math.pow(2, 10), 1024);
    checks.eq(math.pow(2, -1), 0);
    checks.eq(math.pow(2, 0), 1);
    var r = math.rand_int(5);
    checks.that(r >= 0 && r < 5);
    checks.eq(math.rand_int(1), 0);
    checks.eq(math.sin(0.0), 0.0);
    checks.eq(math.cos(0.0), 1.0);
    checks.eq(math.tan(0.0), 0.0);
    checks.eq(math.atan2(0.0, 1.0), 0.0);
    checks.eq(math.sqrt(9.0), 3.0);
    checks.eq(math.hypot(3.0, 4.0), 5.0);
    checks.eq(math.powf(2.0, 3.0), 8.0);
    checks.eq(math.to_int(3.9), 3);
    checks.eq(math.to_int(-3.9), -3);
    checks.eq(math.to_float(4), 4.0);
    checks.eq(math.floor(-1.2), -2.0);
    checks.eq(math.ceil(-1.2), -1.0);
    checks.eq(math.round(1.4), 1.0);
    checks.eq(math.round(1.5), 2.0);
    checks.eq(math.round(-1.5), -2.0);
    checks.eq(math.fabs(-2.5), 2.5);
    checks.eq(math.minf(1.5, 2.5), 1.5);
    checks.eq(math.maxf(1.5, 2.5), 2.5);
    checks.eq(math.clampf(0.5, 1.0, 2.0), 1.0);
    checks.eq(math.clampf(0.0, 2.0, 1.0), 1.0);
    checks.that(math.pi() > 3.14 && math.pi() < 3.15);
    checks.that(math.tau() > 6.28 && math.tau() < 6.29);
    checks.eq(math.deg(math.rad(90.0)), 90.0);
    var f = math.random();
    checks.that(f >= 0.0 && f < 1.0);
    checks.eq(math.lerp(0.0, 10.0, 0.5), 5.0);
    checks.eq(math.move_toward(0.0, 10.0, 3.0), 3.0);
    checks.eq(math.move_toward(0.0, 10.0, -3.0), 3.0);
    checks.eq(math.move_toward(9.0, 10.0, 3.0), 10.0);
}

fn test_str() {
    checks.that(str.contains("cobblestone", "stone"));
    checks.that(str.starts_with("file.rg", "file"));
    checks.that(str.ends_with("file.rg", ".rg"));
    checks.eq(str.length("hi"), 2);
    checks.that(str.is_empty(""));
    checks.that(str.is_blank("  \t"));
    checks.eq_string(str.repeat("ab", 3), "ababab");
    checks.eq_string(str.repeat("ab", 0), "");
    checks.eq_string(str.repeat("ab", -2), "");
    checks.eq_string(str.upper("Hi"), "HI");
    checks.eq_string(str.lower("Hi"), "hi");
    checks.eq_string(str.trim("  hi  "), "hi");
    checks.eq_string(str.trim_start("  hi  "), "hi  ");
    checks.eq_string(str.trim_end("  hi  "), "  hi");
    checks.eq_string(str.slice("hello", 1, 4), "ell");
    checks.eq_string(str.slice("hello", -2, 99), "hello");
    var parts = str.split("a,b,", ",");
    checks.eq(len(parts), 3);
    checks.eq_string(parts[2], "");
    var empty_parts = str.split("", ",");
    checks.eq(len(empty_parts), 1);
    checks.eq_string(empty_parts[0], "");
    var ls = str.lines("a\r\nb\n");
    checks.eq(len(ls), 2);
    checks.eq_string(ls[0], "a");
    checks.eq_string(ls[1], "b");
    checks.eq_string(str.replace("aaa", "a", "b"), "bbb");
    checks.eq_string(str.replace("aaa", "", "x"), "aaa");
    checks.eq(str.find("hello", "ll"), 2);
    checks.eq(str.find("hello", ""), 0);
    checks.eq(str.find("hello", "z"), -1);
    checks.eq(str.last_find("hello", "l"), 3);
    checks.eq(str.last_find("hello", "z"), -1);
    checks.eq(str.count("hello", "l"), 2);
    checks.eq(str.count("hello", ""), 0);
    checks.eq_string(str.char_at("hi", 1), "i");
    checks.eq_string(str.char_at("hi", 4), "");
    checks.eq_string(str.capitalize("hi"), "Hi");
    checks.eq_string(str.strip_prefix("file.rg", "file"), ".rg");
    checks.eq_string(str.strip_prefix("file.rg", "no"), "file.rg");
    checks.eq_string(str.strip_suffix("file.rg", ".rg"), "file");
    checks.eq_string(str.pad_left("7", 3, "0"), "007");
    checks.eq_string(str.pad_right("7", 3, " "), "7  ");
    checks.eq_string(str.pad_left("abcd", 2, "0"), "abcd");
}

fn test_collections() {
    checks.eq(collections.sum([1, 2, 3]), 6);
    checks.eq(collections.sum([]), 0);
    checks.eq(collections.product([2, 3, 4]), 24);
    checks.eq(collections.product([]), 1);
    checks.that(collections.contains(["a", "b"], "b"));
    checks.that(collections.contains([], "b") == false);
    checks.eq(collections.index_of(["a", "b"], "b"), 1);
    checks.eq(collections.index_of(["a", "b"], "z"), -1);
    checks.eq(collections.count([1, 2, 1], 1), 2);
    var empty: Array[Int] = [];
    checks.that(collections.is_empty(empty));
    checks.eq(collections.first([4, 5], 0), 4);
    checks.eq(collections.first(empty, 9), 9);
    checks.eq(collections.last([4, 5], 0), 5);
    checks.eq(collections.last(empty, 9), 9);
    checks.eq(collections.min([], 9), 9);
    checks.eq(collections.max([3, 1, 8], 0), 8);
    checks.eq_string(collections.join(["a", "b"], "-"), "a-b");
    checks.eq_string(collections.join([], ","), "");
    checks.that(collections.reversed([1, 2, 3]) == [3, 2, 1]);
    checks.that(collections.reversed(empty) == empty);
    checks.that(collections.concat([1], [2, 3]) == [1, 2, 3]);
    checks.that(collections.unique([1, 2, 1, 3, 2]) == [1, 2, 3]);
    checks.that(collections.take([1, 2, 3, 4], 2) == [1, 2]);
    checks.that(collections.take([1, 2], 9) == [1, 2]);
    checks.that(collections.take([1, 2], -1) == empty);
    checks.that(collections.drop([1, 2, 3], 1) == [2, 3]);
    checks.that(collections.slice([1, 2, 3, 4], 1, 3) == [2, 3]);
    checks.that(collections.slice([1, 2, 3], -2, 99) == [1, 2, 3]);
    var rows: Array[Array[Int]] = [[1, 2], [3]];
    checks.that(collections.flatten(rows) == [1, 2, 3]);
    checks.that(collections.any([false, true]));
    checks.that(collections.any([false, false]) == false);
    checks.that(collections.all([true, true]));
    var empty_bools: Array[Bool] = [];
    checks.that(collections.all(empty_bools));
}

fn test_helpers() {
    checks.eq_string(helpers.id("ns", "stone"), "ns:stone");
    checks.eq_string(helpers.id("", "stone"), "stone");
    checks.eq_string(helpers.id("ns:already", "x"), "ns:already");
    checks.eq_string(helpers.namespace_of("ns:stone"), "ns");
    checks.eq_string(helpers.namespace_of("stone"), "");
    checks.eq_string(helpers.name_of("ns:stone"), "stone");
    checks.eq_string(helpers.name_of("stone"), "stone");
    checks.that(helpers.same_id("stone", "ns:stone"));
    checks.that(helpers.same_id("a:stone", "b:stone") == false);
    checks.eq(helpers.floor_block(-1.2), -2);
    checks.eq(helpers.chunk_of(-1.0), -1);
    checks.eq(helpers.chunk_of(16.0), 1);
}

fn test_json() {
    checks.that(json.valid("{\"ok\":true}"));
    checks.that(json.valid("{") == false);
    checks.that(json.valid("null") == false);
    var parsed = try json.parse("{\"n\":1}");
    checks.eq_string(json.stringify(parsed), "{\"n\":1}");
    checks.eq(parsed["n"], 1);
    var arr = try json.parse("[1,2,3]");
    checks.eq(arr[1], 2);
    checks.eq_string(json.stringify([1, 2]), "[1,2]");
    checks.eq_string(json.stringify("hi"), "\"hi\"");
    var caught = "";
    do {
        var bad = try json.parse("{");
        checks.eq_string(json.stringify(bad), "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "invalid JSON");
}

fn test_regex() {
    checks.that(regex.valid("a+"));
    checks.that(regex.valid("[") == false);
    checks.that(regex.is_match("a+", "aaa"));
    checks.that(regex.is_match("a+", "bbb") == false);
    checks.eq(regex.find("ll", "hello"), 2);
    checks.eq(regex.find("z", "hello"), -1);
    checks.eq_string(regex.find_match("l+", "hello"), "ll");
    checks.eq_string(regex.find_match("z", "hello"), "");
    var caps = regex.captures("(h)(e)", "hello");
    checks.eq(len(caps), 3);
    checks.eq_string(caps[0], "he");
    checks.eq_string(caps[1], "h");
    var found = regex.findall("l", "hello");
    checks.eq(len(found), 2);
    checks.eq_string(regex.replace("l", "hello", "L"), "heLLo");
    var bits = regex.split(",", "a,b,c");
    checks.eq(len(bits), 3);
    checks.eq_string(bits[1], "b");
}

fn test_path() {
    var joined = path.join("dir", "file.txt");
    checks.that(str.ends_with(joined, "file.txt"));
    checks.eq_string(path.stem(joined), "file");
    checks.eq_string(path.filename(joined), "file.txt");
    checks.eq_string(path.extension(joined), "txt");
    checks.eq_string(path.stem(".hidden"), ".hidden");
    checks.eq_string(path.extension(".hidden"), "");
    checks.eq_string(path.stem("archive.tar.gz"), "archive.tar");
    checks.eq_string(path.extension("archive.tar.gz"), "gz");
    checks.eq_string(path.filename("file.txt"), "file.txt");
    checks.eq_string(path.parent("file.txt"), "");
    var nested = path.join(path.join("a", "b"), "c");
    checks.eq_string(path.filename(nested), "c");
    checks.that(str.length(path.parent(nested)) > 0);
}

fn test_io() {
    var file = "stdlib_pass_io.txt";
    if (io.exists(file)) {
        io.remove(file);
    }
    checks.that(io.exists(file) == false);
    checks.that(io.remove(file) == false);
    try io.write_text(file, "hi\nthere");
    checks.that(io.exists(file));
    checks.eq_string(try io.read_text(file), "hi\nthere");
    var lines = try io.read_lines(file);
    checks.eq(len(lines), 2);
    checks.eq_string(lines[1], "there");
    try io.write_lines(file, ["a", "b"]);
    try io.append_text(file, "\nc");
    checks.eq_string(try io.read_text(file), "a\nb\nc");
    checks.that(io.remove(file));
    checks.that(io.exists(file) == false);
    try io.write_text(file, "");
    var empty_lines = try io.read_lines(file);
    checks.eq(len(empty_lines), 0);
    io.remove(file);
    var caught = "";
    do {
        var text = try io.read_text("stdlib_pass_missing.txt");
        checks.eq_string(text, "");
    } catch err {
        caught = err;
    }
    checks.that(str.contains(caught, "cannot read"));
}

fn test_time() {
    var t0 = time.now();
    checks.that(t0 > 0);
    time.sleep(0);
    checks.that(time.now() >= t0);
}

fn test_vec() {
    var p = Vec2 { x: 3.0, y: 4.0 };
    checks.eq(p.length(), 5.0);
    var q = p.add(Vec2 { x: 1.0, y: 2.0 });
    checks.eq(q.x, 4.0);
    checks.eq(q.y, 6.0);
    var d = p.sub(Vec2 { x: 1.0, y: 1.0 });
    checks.eq(d.x, 2.0);
    checks.eq(d.y, 3.0);
    checks.eq(p.scale(2.0).y, 8.0);
    checks.eq(p.dot(Vec2 { x: 1.0, y: 0.0 }), 3.0);
    checks.eq(p.dist(Vec2 { x: 0.0, y: 0.0 }), 5.0);
    checks.eq(p.negate().x, -3.0);
    checks.eq(p.normalized().length(), 1.0);
    var zero = Vec2 { x: 0.0, y: 0.0 };
    checks.eq(zero.normalized().x, 0.0);
    var v = Vec3 { x: 1.0, y: 2.0, z: 2.0 };
    checks.eq(v.length(), 3.0);
    var w = v.add(Vec3 { x: 1.0, y: 1.0, z: 1.0 });
    checks.eq(w.z, 3.0);
    checks.eq(v.sub(Vec3 { x: 1.0, y: 0.0, z: 0.0 }).x, 0.0);
    checks.eq(v.scale(2.0).z, 4.0);
    checks.eq(v.dot(Vec3 { x: 1.0, y: 0.0, z: 0.0 }), 1.0);
    checks.eq(v.negate().y, -2.0);
    checks.eq(v.normalized().length(), 1.0);
}

fn test_html() {
    checks.eq_string(html.escape("a&b"), "a&amp;b");
    var doc = html.page("Hi", html.rule("body", "margin: 0;"), html.tag("p", {}, html.text("ok")));
    checks.that(str.contains(doc, "<title>Hi</title>"));
}

fn test_ui() {
    checks.eq(Color.Red.value(), 16711680);
    checks.eq(ui.rgb(1, 2, 3).value(), 66051);
    checks.eq(ui.argb(255, 1, 2, 3).value(), 66051);
    checks.that(ui.argb(255, 1, 2, 3).value() == ui.rgb(1, 2, 3).value());
    var theme = ui.default_theme();
    var btn = theme.button("OK");
    checks.eq_string(btn.text, "OK");
    var lab = Label { text: "Hi" };
    checks.that(lab.min_width() > 0);
    var w = try ui.open_hidden("stdlib-hidden", 160, 100);
    checks.that(w.alive());
    w.add(lab);
    w.add(Button { text: "Go" });
    w.click_at(8, 8);
    w.close();
    checks.eq_string(ui.kind(), "desktop");
}

fn test_terralite() {
    var cfg = ConfigAPI.define("glow", "on");
    checks.eq_string(cfg.name, "glow");
    checks.eq_string(cfg.value, "on");
    var game = SettingsAPI.createCategory("game", "how it feels");
    checks.eq_string(game.name, "game");
    var demo = ModAPI.createMod("demo", "1.0");
    checks.eq_string(demo.name, "demo");
    var reg = ModAPI.createRegister(demo);
    checks.eq_string(reg.owner, "demo");
    checks.eq_string(reg.ITEM.kind, "ITEM");
}

fn main(): Int {
    test_std();
    test_math();
    test_str();
    test_collections();
    test_helpers();
    test_json();
    test_regex();
    test_path();
    test_io();
    test_time();
    test_html();
    test_vec();
    test_ui();
    test_terralite();
    return 0;
}
