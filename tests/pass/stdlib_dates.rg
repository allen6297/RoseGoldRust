import time;
from time import Date;

fn main(): Int {
    var epoch = time.parts(0);
    checks.eq(epoch.year, 1970);
    checks.eq(epoch.month, 1);
    checks.eq(epoch.day, 1);
    checks.eq(epoch.hour, 0);
    checks.eq(epoch.minute, 0);
    checks.eq(epoch.second, 0);
    checks.eq(epoch.millisecond, 0);
    checks.eq(epoch.weekday, 4);
    checks.eq_string(time.iso(0), "1970-01-01T00:00:00.000Z");
    checks.eq(try time.from_parts(1970, 1, 1), 0);
    checks.eq(try time.parse_iso("1970-01-01T00:00:00.000Z"), 0);
    checks.eq(try time.parse_iso("1970-01-01T00:00:00Z"), 0);
    checks.eq(try time.parse_iso("1970-01-01"), 0);
    checks.eq(try time.parse_iso("1970-01-01T01:00:00+01:00"), 0);
    checks.eq(try time.parse_iso("1969-12-31T19:00:00-05:00"), 0);

    var known = time.parts(1700000000000);
    checks.eq(known.year, 2023);
    checks.eq(known.month, 11);
    checks.eq(known.day, 14);
    checks.eq(known.hour, 22);
    checks.eq(known.minute, 13);
    checks.eq(known.second, 20);
    checks.eq(known.weekday, 2);
    checks.eq_string(time.iso(1700000000000), "2023-11-14T22:13:20.000Z");
    checks.eq(try time.parse_iso("2023-11-14T22:13:20.000Z"), 1700000000000);
    checks.eq(try time.from_parts(2023, 11, 14, 22, 13, 20, 0), 1700000000000);

    var leap = time.parts(try time.from_parts(2024, 2, 29, 12, 0, 0, 7));
    checks.eq(leap.year, 2024);
    checks.eq(leap.month, 2);
    checks.eq(leap.day, 29);
    checks.eq(leap.hour, 12);
    checks.eq(leap.millisecond, 7);
    checks.that(time.leap_year(2024));
    checks.that(time.leap_year(2000));
    checks.that(!time.leap_year(1900));
    checks.that(!time.leap_year(2023));

    var before = time.parts(-1);
    checks.eq(before.year, 1969);
    checks.eq(before.month, 12);
    checks.eq(before.day, 31);
    checks.eq(before.hour, 23);
    checks.eq(before.minute, 59);
    checks.eq(before.second, 59);
    checks.eq(before.millisecond, 999);
    checks.eq(before.weekday, 3);

    checks.eq_string(try time.format(0, "%Y-%m-%d %H:%M:%S.%f %a %A %z %Z"), "1970-01-01 00:00:00.000 Thu Thursday +0000 UTC");
    checks.eq_string(try time.format(1700000000000, "%F %T %%"), "2023-11-14 22:13:20 %");
    checks.eq_string(try time.format(0, "%j %w %u %b %B"), "001 4 4 Jan January");
    checks.that(time.valid_iso("2023-11-14T22:13:20Z"));
    checks.that(!time.valid_iso("not-a-date"));

    var caught = "";
    do {
        var bad = try time.parse_iso("2023-13-01");
        checks.eq(bad, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "time.parse_iso invalid date");
    caught = "";
    do {
        var bad_parts = try time.from_parts(2023, 2, 29);
        checks.eq(bad_parts, 0);
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "time.from_parts invalid date");
    caught = "";
    do {
        var bad_fmt = try time.format(0, "%Q");
        checks.eq_string(bad_fmt, "");
    } catch err {
        caught = err;
    }
    checks.eq_string(caught, "time.format unknown directive");

    var now_parts: Date = time.parts(time.now());
    checks.that(now_parts.year >= 2020);
    return 0;
}
