use rosegold_syntax::Diagnostic;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum Kind {
    String,
    Bool,
    Null,
    Number,
    Object,
    Array,
}

#[derive(Clone, Debug)]
pub struct Value {
    pub kind: Kind,
    pub s: String,
    pub b: bool,
    pub table: HashMap<String, Value>,
    pub order: Vec<String>,
    pub items: Vec<Value>,
    pub line: u32,
    pub col: u32,
}

impl Value {
    pub fn string(s: String, line: u32, col: u32) -> Self {
        Self {
            kind: Kind::String,
            s,
            b: false,
            table: HashMap::new(),
            order: Vec::new(),
            items: Vec::new(),
            line,
            col,
        }
    }

    fn bool(b: bool, line: u32, col: u32) -> Self {
        Self {
            kind: Kind::Bool,
            s: String::new(),
            b,
            table: HashMap::new(),
            order: Vec::new(),
            items: Vec::new(),
            line,
            col,
        }
    }

    fn null(line: u32, col: u32) -> Self {
        Self {
            kind: Kind::Null,
            s: String::new(),
            b: false,
            table: HashMap::new(),
            order: Vec::new(),
            items: Vec::new(),
            line,
            col,
        }
    }

    fn number(s: String, line: u32, col: u32) -> Self {
        Self {
            kind: Kind::Number,
            s,
            b: false,
            table: HashMap::new(),
            order: Vec::new(),
            items: Vec::new(),
            line,
            col,
        }
    }

    pub fn object(line: u32, col: u32) -> Self {
        Self {
            kind: Kind::Object,
            s: String::new(),
            b: false,
            table: HashMap::new(),
            order: Vec::new(),
            items: Vec::new(),
            line,
            col,
        }
    }

    fn array(line: u32, col: u32) -> Self {
        Self {
            kind: Kind::Array,
            s: String::new(),
            b: false,
            table: HashMap::new(),
            order: Vec::new(),
            items: Vec::new(),
            line,
            col,
        }
    }

    pub fn is_object(&self) -> bool {
        matches!(self.kind, Kind::Object)
    }

    pub fn is_string(&self) -> bool {
        matches!(self.kind, Kind::String)
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.table.get(key)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.table.get_mut(key)
    }

    pub fn keys(&self) -> &[String] {
        &self.order
    }

    pub fn insert(&mut self, key: String, value: Value) {
        if !self.order.iter().any(|k| k == &key) {
            self.order.push(key.clone());
        }
        self.table.insert(key, value);
    }
}

pub fn parse(source: &str, file: &str) -> Result<Value, Diagnostic> {
    let mut parser = Parser {
        src: source,
        file,
        i: 0,
        line: 1,
        col: 1,
    };
    parser.skip();
    if parser.done() {
        return parser.fail(1, 1, "project file is empty");
    }
    let value = parser.value()?;
    parser.skip();
    if !parser.done() {
        return parser.fail(parser.line, parser.col, "unexpected trailing JSON");
    }
    Ok(value)
}

pub fn stringify(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value, 0);
    out.push('\n');
    out
}

fn write_value(out: &mut String, value: &Value, indent: usize) {
    match value.kind {
        Kind::String => write_string(out, &value.s),
        Kind::Bool => out.push_str(if value.b { "true" } else { "false" }),
        Kind::Null => out.push_str("null"),
        Kind::Number => out.push_str(&value.s),
        Kind::Array => {
            out.push('[');
            if !value.items.is_empty() {
                out.push('\n');
                for (i, item) in value.items.iter().enumerate() {
                    push_indent(out, indent + 1);
                    write_value(out, item, indent + 1);
                    if i + 1 != value.items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                push_indent(out, indent);
            }
            out.push(']');
        }
        Kind::Object => {
            out.push('{');
            if !value.order.is_empty() {
                out.push('\n');
                for (i, key) in value.order.iter().enumerate() {
                    push_indent(out, indent + 1);
                    write_string(out, key);
                    out.push_str(": ");
                    if let Some(child) = value.table.get(key) {
                        write_value(out, child, indent + 1);
                    }
                    if i + 1 != value.order.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                push_indent(out, indent);
            }
            out.push('}');
        }
    }
}

fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn push_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}

struct Parser<'a> {
    src: &'a str,
    file: &'a str,
    i: usize,
    line: u32,
    col: u32,
}

impl<'a> Parser<'a> {
    fn value(&mut self) -> Result<Value, Diagnostic> {
        let line = self.line;
        let col = self.col;
        match self.peek() {
            Some('{') => self.object(line, col),
            Some('[') => self.array(line, col),
            Some('"') => Ok(Value::string(self.string()?, line, col)),
            Some('t') => self.word("true", Value::bool(true, line, col)),
            Some('f') => self.word("false", Value::bool(false, line, col)),
            Some('n') => self.word("null", Value::null(line, col)),
            Some(c) if c == '-' || c.is_ascii_digit() => self.number(line, col),
            _ => self.fail(line, col, "expected a JSON value"),
        }
    }

    fn object(&mut self, line: u32, col: u32) -> Result<Value, Diagnostic> {
        self.bump();
        self.skip();
        let mut obj = Value::object(line, col);
        if self.peek() == Some('}') {
            self.bump();
            return Ok(obj);
        }
        loop {
            let key_line = self.line;
            let key_col = self.col;
            if self.peek() != Some('"') {
                return self.fail(key_line, key_col, "expected a string key");
            }
            let key = self.string()?;
            self.skip();
            if self.peek() != Some(':') {
                return self.fail(self.line, self.col, "expected ':' after key");
            }
            self.bump();
            self.skip();
            let child = self.value()?;
            if obj.table.contains_key(&key) {
                return self.fail(key_line, key_col, &format!("duplicate key '{key}'"));
            }
            obj.insert(key, child);
            self.skip();
            if self.peek() == Some(',') {
                self.bump();
                self.skip();
                continue;
            }
            if self.peek() == Some('}') {
                self.bump();
                return Ok(obj);
            }
            return self.fail(self.line, self.col, "expected ',' or '}'");
        }
    }

    fn array(&mut self, line: u32, col: u32) -> Result<Value, Diagnostic> {
        self.bump();
        self.skip();
        let mut arr = Value::array(line, col);
        if self.peek() == Some(']') {
            self.bump();
            return Ok(arr);
        }
        loop {
            arr.items.push(self.value()?);
            self.skip();
            if self.peek() == Some(',') {
                self.bump();
                self.skip();
                continue;
            }
            if self.peek() == Some(']') {
                self.bump();
                return Ok(arr);
            }
            return self.fail(self.line, self.col, "expected ',' or ']'");
        }
    }

    fn string(&mut self) -> Result<String, Diagnostic> {
        let line = self.line;
        let col = self.col;
        self.bump();
        let mut out = String::new();
        loop {
            let Some(c) = self.bump() else {
                return self.fail(line, col, "unterminated string");
            };
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let Some(esc) = self.bump() else {
                        return self.fail(self.line, self.col, "unterminated string escape");
                    };
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        '/' => out.push('/'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'u' => out.push(self.unicode()?),
                        _ => {
                            return self.fail(self.line, self.col, "invalid string escape");
                        }
                    }
                }
                c if (c as u32) < 0x20 => {
                    return self.fail(self.line, self.col, "unescaped control character in string");
                }
                c => out.push(c),
            }
        }
    }

    fn unicode(&mut self) -> Result<char, Diagnostic> {
        let line = self.line;
        let col = self.col;
        let mut hex = String::new();
        for _ in 0..4 {
            let Some(c) = self.bump() else {
                return self.fail(line, col, "expected four hex digits");
            };
            if !c.is_ascii_hexdigit() {
                return self.fail(line, col, "expected four hex digits");
            }
            hex.push(c);
        }
        let code = u32::from_str_radix(&hex, 16).unwrap_or(0);
        char::from_u32(code).ok_or_else(|| self.error(line, col, "invalid unicode escape"))
    }

    fn word(&mut self, word: &str, value: Value) -> Result<Value, Diagnostic> {
        let line = self.line;
        let col = self.col;
        for expected in word.chars() {
            if self.bump() != Some(expected) {
                return self.fail(line, col, &format!("expected {word}"));
            }
        }
        Ok(value)
    }

    fn number(&mut self, line: u32, col: u32) -> Result<Value, Diagnostic> {
        let start = self.i;
        if self.peek() == Some('-') {
            self.bump();
        }
        if self.peek() == Some('0') {
            self.bump();
        } else if self.peek().is_some_and(|c| c.is_ascii_digit()) {
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.bump();
            }
        } else {
            return self.fail(line, col, "expected a number");
        }
        if self.peek() == Some('.') {
            self.bump();
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return self.fail(line, col, "expected a digit after '.'");
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.bump();
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            self.bump();
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.bump();
            }
            if !self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return self.fail(line, col, "expected a digit in an exponent");
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                self.bump();
            }
        }
        Ok(Value::number(self.src[start..self.i].to_string(), line, col))
    }

    fn skip(&mut self) {
        while let Some(c) = self.peek() {
            if c == ' ' || c == '\t' || c == '\r' || c == '\n' {
                self.bump();
            } else {
                break;
            }
        }
    }

    fn peek(&self) -> Option<char> {
        self.src[self.i..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.i += c.len_utf8();
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn done(&self) -> bool {
        self.i >= self.src.len()
    }

    fn fail<T>(&self, line: u32, col: u32, message: &str) -> Result<T, Diagnostic> {
        Err(self.error(line, col, message))
    }

    fn error(&self, line: u32, col: u32, message: &str) -> Diagnostic {
        Diagnostic::new(
            self.file.to_string(),
            line,
            col,
            "error",
            message,
            "error",
        )
    }
}
