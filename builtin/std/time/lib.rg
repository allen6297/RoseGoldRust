/// Clock, sleep, UTC dates, ISO timestamps, and a `strftime` subset.
/// Dates use UTC everywhere. Local time zones are not applied. `weekday` is `0` for Sunday through `6` for Saturday.
/// Throws: none
/// Platform: native hosts and the browser
/// Example: `time.iso(0)` is `1970-01-01T00:00:00.000Z`.
import str;

/// UTC date and time parts.
/// Throws: none
/// Platform: native hosts and the browser
data Date {
    /// Year.
    /// Throws: none
    /// Platform: native hosts and the browser
    year: Int;
    /// Month `1 .. 12`.
    /// Throws: none
    /// Platform: native hosts and the browser
    month: Int;
    /// Day of month.
    /// Throws: none
    /// Platform: native hosts and the browser
    day: Int;
    /// Hour `0 .. 23`.
    /// Throws: none
    /// Platform: native hosts and the browser
    hour: Int;
    /// Minute `0 .. 59`.
    /// Throws: none
    /// Platform: native hosts and the browser
    minute: Int;
    /// Second `0 .. 59`.
    /// Throws: none
    /// Platform: native hosts and the browser
    second: Int;
    /// Millisecond `0 .. 999`.
    /// Throws: none
    /// Platform: native hosts and the browser
    millisecond: Int;
    /// `0` for Sunday through `6` for Saturday.
    /// Throws: none
    /// Platform: native hosts and the browser
    weekday: Int;
}

/// Milliseconds since the Unix epoch.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn now(): Int {
    return __time.now();
}

/// Block the current thread.
/// Parameters:
/// - `ms`: milliseconds. Negative is treated as `0`.
/// Returns: nothing
/// Throws: none
/// Platform: native hosts and the browser
fn sleep(ms: Int) {
    __time.sleep(ms);
}

/// Awaitable timer.
/// Parameters:
/// - `ms`: milliseconds.
/// Returns: nothing after the delay.
/// Throws: none
/// Platform: native hosts and the browser
async fn delay(ms: Int) {
    await __time.delay(ms);
}

/// Internal helper: floor division.
/// Parameters:
/// - `a`: dividend.
/// - `b`: divisor.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn div_floor(a: Int, b: Int): Int {
    var q = a / b;
    var r = a % b;
    if (r != 0 && r < 0 != b < 0) {
        q -= 1;
    }
    return q;
}

/// Internal helper: floor modulus.
/// Parameters:
/// - `a`: dividend.
/// - `b`: divisor.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn mod_floor(a: Int, b: Int): Int {
    var r = a % b;
    if (r != 0 && r < 0 != b < 0) {
        r += b;
    }
    return r;
}

/// Gregorian leap-year test.
/// Parameters:
/// - `year`: year.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn leap_year(year: Int): Bool {
    if (year % 4 != 0) {
        return false;
    }
    if (year % 100 != 0) {
        return true;
    }
    return year % 400 == 0;
}

/// Internal helper: days in a month.
/// Parameters:
/// - `year`: year.
/// - `month`: month.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn days_in_month(year: Int, month: Int): Int {
    if (month == 2) {
        if (leap_year(year)) {
            return 29;
        }
        return 28;
    }
    if (month == 4 || month == 6 || month == 9 || month == 11) {
        return 30;
    }
    return 31;
}

/// Internal helper: weekday name.
/// Parameters:
/// - `weekday`: `0 .. 6`.
/// - `long_name`: full name when true.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn weekday_name(weekday: Int, long_name: Bool): String {
    if (weekday == 0) {
        if (long_name) {
            return "Sunday";
        }
        return "Sun";
    }
    if (weekday == 1) {
        if (long_name) {
            return "Monday";
        }
        return "Mon";
    }
    if (weekday == 2) {
        if (long_name) {
            return "Tuesday";
        }
        return "Tue";
    }
    if (weekday == 3) {
        if (long_name) {
            return "Wednesday";
        }
        return "Wed";
    }
    if (weekday == 4) {
        if (long_name) {
            return "Thursday";
        }
        return "Thu";
    }
    if (weekday == 5) {
        if (long_name) {
            return "Friday";
        }
        return "Fri";
    }
    if (long_name) {
        return "Saturday";
    }
    return "Sat";
}

/// Internal helper: month name.
/// Parameters:
/// - `month`: `1 .. 12`.
/// - `long_name`: full name when true.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn month_name(month: Int, long_name: Bool): String {
    if (month == 1) {
        if (long_name) {
            return "January";
        }
        return "Jan";
    }
    if (month == 2) {
        if (long_name) {
            return "February";
        }
        return "Feb";
    }
    if (month == 3) {
        if (long_name) {
            return "March";
        }
        return "Mar";
    }
    if (month == 4) {
        if (long_name) {
            return "April";
        }
        return "Apr";
    }
    if (month == 5) {
        if (long_name) {
            return "May";
        }
        return "May";
    }
    if (month == 6) {
        if (long_name) {
            return "June";
        }
        return "Jun";
    }
    if (month == 7) {
        if (long_name) {
            return "July";
        }
        return "Jul";
    }
    if (month == 8) {
        if (long_name) {
            return "August";
        }
        return "Aug";
    }
    if (month == 9) {
        if (long_name) {
            return "September";
        }
        return "Sep";
    }
    if (month == 10) {
        if (long_name) {
            return "October";
        }
        return "Oct";
    }
    if (month == 11) {
        if (long_name) {
            return "November";
        }
        return "Nov";
    }
    if (long_name) {
        return "December";
    }
    return "Dec";
}

/// Internal helper: pad to 2 digits.
/// Parameters:
/// - `n`: value.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn pad2(n: Int): String {
    if (n < 10) {
        return "0" + n;
    }
    return "" + n;
}

/// Internal helper: pad to 3 digits.
/// Parameters:
/// - `n`: value.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn pad3(n: Int): String {
    if (n < 10) {
        return "00" + n;
    }
    if (n < 100) {
        return "0" + n;
    }
    return "" + n;
}

/// Internal helper: pad a year to 4 digits, keeping a leading minus.
/// Parameters:
/// - `n`: year.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn pad4(n: Int): String {
    var sign = "";
    var v = n;
    if (v < 0) {
        sign = "-";
        v = -v;
    }
    var digits = "" + v;
    while (str.length(digits) < 4) {
        digits = "0" + digits;
    }
    return sign + digits;
}

/// Internal helper: civil date from days since epoch.
/// Parameters:
/// - `days`: day count.
/// Returns: Date with clock fields zero.
/// Throws: none
/// Platform: native hosts and the browser
fn civil_from_days(days: Int): Date {
    var z = days + 719468;
    var era = 0;
    if (z >= 0) {
        era = z / 146097;
    } else {
        era = (z - 146096) / 146097;
    }
    var doe = z - era * 146097;
    var yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    var y = yoe + era * 400;
    var doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    var mp = (5 * doy + 2) / 153;
    var d = doy - (153 * mp + 2) / 5 + 1;
    var m = mp + 3;
    if (mp >= 10) {
        m = mp - 9;
    }
    if (m <= 2) {
        y += 1;
    }
    return Date { year: y, month: m, day: d, hour: 0, minute: 0, second: 0, millisecond: 0, weekday: 0 };
}

/// Internal helper: days since epoch from a civil date.
/// Parameters:
/// - `year`: year.
/// - `month`: month.
/// - `day`: day.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn days_from_civil(year: Int, month: Int, day: Int): Int {
    var y = year;
    if (month <= 2) {
        y -= 1;
    }
    var era = 0;
    if (y >= 0) {
        era = y / 400;
    } else {
        era = (y - 399) / 400;
    }
    var yoe = y - era * 400;
    var mp = month + 9;
    if (month > 2) {
        mp = month - 3;
    }
    var doy = (153 * mp + 2) / 5 + day - 1;
    var doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + doe - 719468;
}

/// UTC date parts for epoch milliseconds.
/// Parameters:
/// - `ms`: epoch milliseconds.
/// Returns: Date
/// Throws: none
/// Platform: native hosts and the browser
fn parts(ms: Int): Date {
    var days = div_floor(ms, 86400000);
    var tod = ms - days * 86400000;
    var date = civil_from_days(days);
    var hour = tod / 3600000;
    var minute = tod / 60000 % 60;
    var second = tod / 1000 % 60;
    var millisecond = tod % 1000;
    var weekday = mod_floor(days + 4, 7);
    return Date { year: date.year, month: date.month, day: date.day, hour: hour, minute: minute, second: second, millisecond: millisecond, weekday: weekday };
}

/// Epoch milliseconds from date parts. Omitted clock fields default to `0`.
/// Parameters:
/// - `year`: year.
/// - `month`: month.
/// - `day`: day.
/// - `hour`: hour, default `0`.
/// - `minute`: minute, default `0`.
/// - `second`: second, default `0`.
/// - `millisecond`: millisecond, default `0`.
/// Returns: Int
/// Throws: `time.from_parts invalid date`
/// Platform: native hosts and the browser
fn from_parts(year: Int, month: Int, day: Int, hour: Int = 0, minute: Int = 0, second: Int = 0, millisecond: Int = 0) throws: Int {
    if (month < 1 || month > 12) {
        throw "time.from_parts invalid date";
    }
    if (day < 1 || day > days_in_month(year, month)) {
        throw "time.from_parts invalid date";
    }
    if (hour < 0 || hour > 23 || minute < 0 || minute > 59 || second < 0 || second > 59) {
        throw "time.from_parts invalid date";
    }
    if (millisecond < 0 || millisecond > 999) {
        throw "time.from_parts invalid date";
    }
    var days = days_from_civil(year, month, day);
    return days * 86400000 + hour * 3600000 + minute * 60000 + second * 1000 + millisecond;
}

/// RFC 3339 UTC timestamp with milliseconds and a trailing `Z`.
/// Parameters:
/// - `ms`: epoch milliseconds.
/// Returns: String
/// Throws: none
/// Platform: native hosts and the browser
fn iso(ms: Int): String {
    var d = parts(ms);
    return pad4(d.year) + "-" + pad2(d.month) + "-" + pad2(d.day) + "T" + pad2(d.hour) + ":" + pad2(d.minute) + ":" + pad2(d.second) + "." + pad3(d.millisecond) + "Z";
}

/// Internal helper: decimal digit at an index.
/// Parameters:
/// - `s`: text.
/// - `i`: index.
/// Returns: Int
/// Throws: `time.parse_iso invalid date`
/// Platform: native hosts and the browser
fn digit_at(s: String, i: Int) throws: Int {
    if (i < 0 || i >= str.length(s)) {
        throw "time.parse_iso invalid date";
    }
    var at = str.find("0123456789", s[i]);
    if (at < 0) {
        throw "time.parse_iso invalid date";
    }
    return at;
}

/// Internal helper: parse `n` digits.
/// Parameters:
/// - `s`: text.
/// - `start`: start index.
/// - `n`: digit count.
/// Returns: Int
/// Throws: `time.parse_iso invalid date`
/// Platform: native hosts and the browser
fn parse_int_span(s: String, start: Int, n: Int) throws: Int {
    var v = 0;
    var i = 0;
    while (i < n) {
        v = v * 10 + try digit_at(s, start + i);
        i += 1;
    }
    return v;
}

/// Parse ISO 8601 / RFC 3339 into epoch milliseconds.
/// Parameters:
/// - `s`: timestamp. A date, optional time, optional fraction, and `Z` or a numeric offset. A missing zone is UTC.
/// Returns: Int
/// Throws: `time.parse_iso invalid date`
/// Platform: native hosts and the browser
fn parse_iso(s: String) throws: Int {
    var n = str.length(s);
    if (n < 10) {
        throw "time.parse_iso invalid date";
    }
    var sign = 1;
    var i = 0;
    if (s[0] == "-") {
        sign = -1;
        i = 1;
    }
    if (i + 10 > n) {
        throw "time.parse_iso invalid date";
    }
    var year = sign * try parse_int_span(s, i, 4);
    i += 4;
    if (s[i] != "-") {
        throw "time.parse_iso invalid date";
    }
    i += 1;
    var month = try parse_int_span(s, i, 2);
    i += 2;
    if (s[i] != "-") {
        throw "time.parse_iso invalid date";
    }
    i += 1;
    var day = try parse_int_span(s, i, 2);
    i += 2;
    var hour = 0;
    var minute = 0;
    var second = 0;
    var millisecond = 0;
    var offset_min = 0;
    if (i == n) {
        var date_only = 0;
        do {
            date_only = try from_parts(year, month, day, 0, 0, 0, 0);
        } catch err {
            throw "time.parse_iso invalid date";
        }
        return date_only;
    }
    if (s[i] != "T" && s[i] != "t" && s[i] != " ") {
        throw "time.parse_iso invalid date";
    }
    i += 1;
    if (i + 5 > n) {
        throw "time.parse_iso invalid date";
    }
    hour = try parse_int_span(s, i, 2);
    i += 2;
    if (s[i] != ":") {
        throw "time.parse_iso invalid date";
    }
    i += 1;
    minute = try parse_int_span(s, i, 2);
    i += 2;
    if (i < n && s[i] == ":") {
        i += 1;
        if (i + 2 > n) {
            throw "time.parse_iso invalid date";
        }
        second = try parse_int_span(s, i, 2);
        i += 2;
    }
    if (i < n && s[i] == ".") {
        i += 1;
        var digits = 0;
        var frac = 0;
        while (i < n && str.find("0123456789", s[i]) >= 0) {
            if (digits < 3) {
                frac = frac * 10 + try digit_at(s, i);
            }
            digits += 1;
            i += 1;
        }
        if (digits == 0) {
            throw "time.parse_iso invalid date";
        }
        if (digits == 1) {
            millisecond = frac * 100;
        } elif (digits == 2) {
            millisecond = frac * 10;
        } else {
            millisecond = frac;
        }
    }
    if (i < n) {
        var tz = s[i];
        if (tz == "Z" || tz == "z") {
            i += 1;
        } elif (tz == "+" || tz == "-") {
            var tz_sign = 1;
            if (tz == "-") {
                tz_sign = -1;
            }
            i += 1;
            if (i + 2 > n) {
                throw "time.parse_iso invalid date";
            }
            var off_h = try parse_int_span(s, i, 2);
            i += 2;
            var off_m = 0;
            if (i < n && s[i] == ":") {
                i += 1;
            }
            if (i + 2 <= n && str.find("0123456789", s[i]) >= 0) {
                off_m = try parse_int_span(s, i, 2);
                i += 2;
            }
            if (off_h > 23 || off_m > 59) {
                throw "time.parse_iso invalid date";
            }
            offset_min = tz_sign * (off_h * 60 + off_m);
        } else {
            throw "time.parse_iso invalid date";
        }
    }
    if (i != n) {
        throw "time.parse_iso invalid date";
    }
    var ms = 0;
    do {
        ms = try from_parts(year, month, day, hour, minute, second, millisecond);
    } catch err {
        throw "time.parse_iso invalid date";
    }
    return ms - offset_min * 60000;
}

/// True when `parse_iso` would succeed.
/// Parameters:
/// - `s`: timestamp.
/// Returns: Bool
/// Throws: none
/// Platform: native hosts and the browser
fn valid_iso(s: String): Bool {
    var ok = true;
    do {
        var ms = try parse_iso(s);
        if (ms != ms) {
            ok = false;
        }
    } catch err {
        ok = false;
    }
    return ok;
}

/// Internal helper: day of year for a Date.
/// Parameters:
/// - `d`: date.
/// Returns: Int
/// Throws: none
/// Platform: native hosts and the browser
fn day_of_year(d: Date): Int {
    var n = d.day;
    var m = 1;
    while (m < d.month) {
        n += days_in_month(d.year, m);
        m += 1;
    }
    return n;
}

/// Format UTC parts with a `strftime` subset: `%Y %m %d %H %M %S %f %a %A %b %B %j %w %u %F %T %z %Z %%`.
/// Parameters:
/// - `ms`: epoch milliseconds.
/// - `pattern`: format string.
/// Returns: String
/// Throws: `time.format invalid pattern` or `time.format unknown directive`
/// Platform: native hosts and the browser
fn format(ms: Int, pattern: String) throws: String {
    var d = parts(ms);
    var out = "";
    var i = 0;
    var n = str.length(pattern);
    while (i < n) {
        var ch = pattern[i];
        if (ch != "%") {
            out = out + ch;
            i += 1;
        } else {
            if (i + 1 >= n) {
                throw "time.format invalid pattern";
            }
            var spec = pattern[i + 1];
            if (spec == "%") {
                out = out + "%";
            } elif (spec == "Y") {
                out = out + pad4(d.year);
            } elif (spec == "m") {
                out = out + pad2(d.month);
            } elif (spec == "d") {
                out = out + pad2(d.day);
            } elif (spec == "H") {
                out = out + pad2(d.hour);
            } elif (spec == "M") {
                out = out + pad2(d.minute);
            } elif (spec == "S") {
                out = out + pad2(d.second);
            } elif (spec == "f") {
                out = out + pad3(d.millisecond);
            } elif (spec == "a") {
                out = out + weekday_name(d.weekday, false);
            } elif (spec == "A") {
                out = out + weekday_name(d.weekday, true);
            } elif (spec == "b") {
                out = out + month_name(d.month, false);
            } elif (spec == "B") {
                out = out + month_name(d.month, true);
            } elif (spec == "j") {
                out = out + pad3(day_of_year(d));
            } elif (spec == "w") {
                out = out + d.weekday;
            } elif (spec == "u") {
                var iso_day = d.weekday;
                if (iso_day == 0) {
                    iso_day = 7;
                }
                out = out + iso_day;
            } elif (spec == "F") {
                out = out + pad4(d.year) + "-" + pad2(d.month) + "-" + pad2(d.day);
            } elif (spec == "T") {
                out = out + pad2(d.hour) + ":" + pad2(d.minute) + ":" + pad2(d.second);
            } elif (spec == "z") {
                out = out + "+0000";
            } elif (spec == "Z") {
                out = out + "UTC";
            } else {
                throw "time.format unknown directive";
            }
            i += 2;
        }
    }
    return out;
}
