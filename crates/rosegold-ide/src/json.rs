//! Small JSON reader/writer for the LSP adapter.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) => Some(*n as i64),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(items) => Some(items),
            _ => None,
        }
    }

    pub fn stringify(&self) -> String {
        let mut out = String::new();
        write_json(self, &mut out);
        out
    }
}

pub fn parse(src: &str) -> Result<Json, String> {
    let mut p = Parser { s: src, i: 0 };
    let value = p.value()?;
    p.skip();
    if p.i != p.s.len() {
        return Err("trailing json".into());
    }
    Ok(value)
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> Parser<'a> {
    fn skip(&mut self) {
        while let Some(c) = self.s[self.i..].chars().next() {
            if c == ' ' || c == '\t' || c == '\n' || c == '\r' {
                self.i += c.len_utf8();
            } else {
                break;
            }
        }
    }

    fn peek(&mut self) -> char {
        self.skip();
        self.s[self.i..].chars().next().unwrap_or('\0')
    }

    fn bump(&mut self) -> char {
        let c = self.s[self.i..].chars().next().unwrap_or('\0');
        if c != '\0' {
            self.i += c.len_utf8();
        }
        c
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek() {
            '{' => self.object(),
            '[' => self.array(),
            '"' => Ok(Json::Str(self.string()?)),
            't' => self.lit("true", Json::Bool(true)),
            'f' => self.lit("false", Json::Bool(false)),
            'n' => self.lit("null", Json::Null),
            '-' | '0'..='9' => self.number(),
            _ => Err("expected json value".into()),
        }
    }

    fn lit(&mut self, word: &str, value: Json) -> Result<Json, String> {
        self.skip();
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(value)
        } else {
            Err(format!("expected {word}"))
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.skip();
        self.bump();
        let mut map = BTreeMap::new();
        if self.peek() == '}' {
            self.bump();
            return Ok(Json::Obj(map));
        }
        loop {
            let key = self.string()?;
            if self.peek() != ':' {
                return Err("expected ':'".into());
            }
            self.bump();
            map.insert(key, self.value()?);
            match self.peek() {
                ',' => {
                    self.bump();
                }
                '}' => {
                    self.bump();
                    return Ok(Json::Obj(map));
                }
                _ => return Err("expected ',' or '}'".into()),
            }
        }
    }

    fn array(&mut self) -> Result<Json, String> {
        self.skip();
        self.bump();
        let mut items = Vec::new();
        if self.peek() == ']' {
            self.bump();
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            match self.peek() {
                ',' => {
                    self.bump();
                }
                ']' => {
                    self.bump();
                    return Ok(Json::Arr(items));
                }
                _ => return Err("expected ',' or ']'".into()),
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.skip();
        if self.bump() != '"' {
            return Err("expected string".into());
        }
        let mut out = String::new();
        loop {
            let c = self.bump();
            if c == '\0' {
                return Err("unterminated string".into());
            }
            if c == '"' {
                return Ok(out);
            }
            if c == '\\' {
                let e = self.bump();
                match e {
                    '"' | '\\' | '/' => out.push(e),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let hex = self.s.get(self.i..self.i + 4).ok_or("bad unicode")?;
                        let n = u32::from_str_radix(hex, 16).map_err(|_| "bad unicode")?;
                        self.i += 4;
                        out.push(char::from_u32(n).unwrap_or('\u{FFFD}'));
                    }
                    _ => return Err("bad escape".into()),
                }
                continue;
            }
            out.push(c);
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        self.skip();
        let start = self.i;
        if self.peek() == '-' {
            self.bump();
        }
        while matches!(self.s[self.i..].chars().next(), Some('0'..='9')) {
            self.bump();
        }
        if self.s[self.i..].starts_with('.') {
            self.bump();
            while matches!(self.s[self.i..].chars().next(), Some('0'..='9')) {
                self.bump();
            }
        }
        if matches!(self.s[self.i..].chars().next(), Some('e' | 'E')) {
            self.bump();
            if matches!(self.s[self.i..].chars().next(), Some('+' | '-')) {
                self.bump();
            }
            while matches!(self.s[self.i..].chars().next(), Some('0'..='9')) {
                self.bump();
            }
        }
        let n: f64 = self.s[start..self.i]
            .parse()
            .map_err(|_| "bad number".to_string())?;
        Ok(Json::Num(n))
    }
}

fn write_json(value: &Json, out: &mut String) {
    match value {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Num(n) => {
            if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                out.push_str(&(*n as i64).to_string());
            } else {
                out.push_str(&n.to_string());
            }
        }
        Json::Str(s) => {
            out.push('"');
            for c in s.chars() {
                match c {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
        }
        Json::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Json::Obj(map) => {
            out.push('{');
            for (i, (k, v)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(&Json::Str(k.clone()), out);
                out.push(':');
                write_json(v, out);
            }
            out.push('}');
        }
    }
}

pub fn jstr(s: impl Into<String>) -> Json {
    Json::Str(s.into())
}

pub fn jnum(n: i64) -> Json {
    Json::Num(n as f64)
}

pub fn jobj(pairs: Vec<(&str, Json)>) -> Json {
    let mut map = BTreeMap::new();
    for (k, v) in pairs {
        map.insert(k.to_string(), v);
    }
    Json::Obj(map)
}
