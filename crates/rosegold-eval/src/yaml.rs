use crate::value::{MapData, Value};

const MAX_DEPTH: i32 = 64;

pub fn parse(src: &str) -> Result<Value, String> {
    let mut p = Parser::new(src);
    p.skip_blank();
    if p.starts_with("---") {
        p.skip_line();
        p.skip_blank();
    }
    if p.eof() {
        return Err("invalid YAML".to_string());
    }
    let v = p.parse_node(0, 0)?;
    p.skip_blank();
    if !p.eof() {
        if p.starts_with("---") || p.starts_with("...") {
            return Err("YAML multiple documents are not supported".to_string());
        }
        return Err("invalid YAML".to_string());
    }
    Ok(v)
}

pub fn stringify(v: &Value) -> Result<String, String> {
    let mut out = String::new();
    stringify_into(v, &mut out, 0, true)?;
    if !out.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

struct Parser {
    lines: Vec<String>,
    i: usize,
}

impl Parser {
    fn new(src: &str) -> Self {
        let text = src.strip_prefix('\u{feff}').unwrap_or(src);
        let mut lines: Vec<String> = text
            .split('\n')
            .map(|l| l.trim_end_matches('\r').to_string())
            .collect();
        if lines.last().map(|s| s.is_empty()).unwrap_or(false) {
            lines.pop();
        }
        Self { lines, i: 0 }
    }

    fn eof(&self) -> bool {
        self.i >= self.lines.len()
    }

    fn peek(&self) -> &str {
        self.lines.get(self.i).map(|s| s.as_str()).unwrap_or("")
    }

    fn starts_with(&self, s: &str) -> bool {
        self.peek().trim_start().starts_with(s)
    }

    fn skip_line(&mut self) {
        if !self.eof() {
            self.i += 1;
        }
    }

    fn skip_blank(&mut self) {
        while !self.eof() {
            let line = self.peek();
            let trimmed = strip_comment(line);
            if trimmed.trim().is_empty() {
                self.i += 1;
                continue;
            }
            break;
        }
    }

    fn parse_node(&mut self, indent: i32, depth: i32) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err("YAML nesting too deep".to_string());
        }
        self.skip_blank();
        if self.eof() {
            return Err("invalid YAML".to_string());
        }
        let line = self.peek().to_string();
        reject_unsupported(&line)?;
        let ind = indent_of(&line)?;
        if ind < indent {
            return Err("invalid YAML".to_string());
        }
        let content = strip_comment(&line[ind as usize..]).trim_end().to_string();
        if content.starts_with('[') || content.starts_with('{') {
            self.i += 1;
            return parse_flow(&content, depth);
        }
        if content == "|"
            || content == ">"
            || content.starts_with("| ")
            || content.starts_with("> ")
        {
            return self.parse_block_scalar(ind, &content);
        }
        if content.starts_with("- ") || content == "-" {
            return self.parse_seq(ind, depth);
        }
        if looks_like_map_line(&content) {
            return self.parse_map(ind, depth);
        }
        self.i += 1;
        parse_scalar(&content)
    }

    fn parse_seq(&mut self, indent: i32, depth: i32) -> Result<Value, String> {
        let mut items = Vec::new();
        while !self.eof() {
            self.skip_blank();
            if self.eof() {
                break;
            }
            let line = self.peek().to_string();
            reject_unsupported(&line)?;
            let ind = indent_of(&line)?;
            if ind < indent {
                break;
            }
            if ind > indent {
                return Err("invalid YAML".to_string());
            }
            let content = strip_comment(&line[ind as usize..]).trim_end().to_string();
            if !(content.starts_with("- ") || content == "-") {
                break;
            }
            self.i += 1;
            let rest = if content == "-" {
                String::new()
            } else {
                content[2..].trim_start().to_string()
            };
            if rest.is_empty() {
                self.skip_blank();
                if self.eof() {
                    items.push(Value::String(String::new()));
                } else {
                    let next_ind = indent_of(self.peek())?;
                    if next_ind > indent {
                        items.push(self.parse_node(indent + 1, depth + 1)?);
                    } else {
                        items.push(Value::String(String::new()));
                    }
                }
            } else if rest.starts_with('[') || rest.starts_with('{') {
                items.push(parse_flow(&rest, depth + 1)?);
            } else if rest == "|" || rest == ">" {
                items.push(self.parse_block_scalar(indent + 2, &rest)?);
            } else if looks_like_map_line(&rest) {
                items.push(self.parse_inline_map_item(indent, &rest, depth + 1)?);
            } else {
                items.push(parse_scalar(&rest)?);
            }
        }
        Ok(Value::array(items))
    }

    fn parse_inline_map_item(
        &mut self,
        seq_indent: i32,
        first: &str,
        depth: i32,
    ) -> Result<Value, String> {
        let mut data = MapData {
            order: Vec::new(),
            fields: std::collections::HashMap::new(),
        };
        put_map_line(&mut data, first, self, seq_indent + 2, depth)?;
        while !self.eof() {
            self.skip_blank();
            if self.eof() {
                break;
            }
            let line = self.peek().to_string();
            let ind = indent_of(&line)?;
            if ind <= seq_indent {
                break;
            }
            let content = strip_comment(&line[ind as usize..]).trim_end().to_string();
            if content.starts_with("- ") || content == "-" {
                break;
            }
            if !looks_like_map_line(&content) {
                return Err("invalid YAML".to_string());
            }
            self.i += 1;
            put_map_line(&mut data, &content, self, ind, depth)?;
        }
        Ok(Value::map(data))
    }

    fn parse_map(&mut self, indent: i32, depth: i32) -> Result<Value, String> {
        let mut data = MapData {
            order: Vec::new(),
            fields: std::collections::HashMap::new(),
        };
        while !self.eof() {
            self.skip_blank();
            if self.eof() {
                break;
            }
            let line = self.peek().to_string();
            reject_unsupported(&line)?;
            let ind = indent_of(&line)?;
            if ind < indent {
                break;
            }
            if ind > indent {
                return Err("invalid YAML".to_string());
            }
            let content = strip_comment(&line[ind as usize..]).trim_end().to_string();
            if content.starts_with("- ") || content == "-" {
                break;
            }
            if !looks_like_map_line(&content) {
                return Err("invalid YAML".to_string());
            }
            self.i += 1;
            put_map_line(&mut data, &content, self, indent, depth)?;
        }
        Ok(Value::map(data))
    }

    fn parse_block_scalar(&mut self, indent: i32, header: &str) -> Result<Value, String> {
        let folded = header.starts_with('>');
        let mut lines = Vec::new();
        let mut min_indent: Option<i32> = None;
        while !self.eof() {
            let line = self.peek();
            if line.trim().is_empty() {
                lines.push(String::new());
                self.i += 1;
                continue;
            }
            let ind = indent_of(line)?;
            if ind <= indent {
                break;
            }
            min_indent = Some(min_indent.map(|m| m.min(ind)).unwrap_or(ind));
            lines.push(line.to_string());
            self.i += 1;
        }
        let cut = min_indent.unwrap_or(indent + 1);
        let mut body: Vec<String> = lines
            .into_iter()
            .map(|l| {
                if l.is_empty() {
                    l
                } else if (l.len() as i32) >= cut {
                    l[cut as usize..].to_string()
                } else {
                    l.trim_start().to_string()
                }
            })
            .collect();
        while body.last().map(|s| s.is_empty()).unwrap_or(false) {
            body.pop();
        }
        let text = if folded {
            fold_lines(&body)
        } else {
            let mut s = body.join("\n");
            if !s.is_empty() {
                s.push('\n');
            }
            s
        };
        Ok(Value::String(text))
    }
}

fn put_map_line(
    data: &mut MapData,
    content: &str,
    p: &mut Parser,
    indent: i32,
    depth: i32,
) -> Result<(), String> {
    let (key, rest) = split_map(content)?;
    if data.fields.contains_key(&key) {
        return Err("invalid YAML".to_string());
    }
    let value = if rest.is_empty() {
        p.skip_blank();
        if p.eof() {
            Value::String(String::new())
        } else {
            let next_ind = indent_of(p.peek())?;
            if next_ind > indent {
                p.parse_node(indent + 1, depth + 1)?
            } else {
                Value::String(String::new())
            }
        }
    } else if rest.starts_with('[') || rest.starts_with('{') {
        parse_flow(&rest, depth + 1)?
    } else if rest == "|" || rest == ">" {
        p.parse_block_scalar(indent, &rest)?
    } else {
        parse_scalar(&rest)?
    };
    data.order.push(key.clone());
    data.fields.insert(key, value);
    Ok(())
}

fn indent_of(line: &str) -> Result<i32, String> {
    let mut n = 0i32;
    for c in line.chars() {
        if c == ' ' {
            n += 1;
        } else if c == '\t' {
            return Err("YAML tabs in indentation are not supported".to_string());
        } else {
            break;
        }
    }
    Ok(n)
}

fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quote = 0u8;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if quote == 0 {
            if c == b'\'' || c == b'"' {
                quote = c;
            } else if c == b'#' && (i == 0 || bytes[i - 1] == b' ' || bytes[i - 1] == b'\t') {
                return &line[..i];
            }
        } else if c == quote {
            if quote == b'"' && i > 0 && bytes[i - 1] == b'\\' {
                i += 1;
                continue;
            }
            quote = 0;
        }
        i += 1;
    }
    line
}

fn unquoted_indicator(content: &str) -> bool {
    let bytes = content.as_bytes();
    let mut quote = 0u8;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if quote == 0 {
            if c == b'\'' || c == b'"' {
                quote = c;
            } else if c == b'&' || c == b'*' || c == b'!' {
                if i == 0 {
                    return true;
                }
                let prev = bytes[i - 1];
                if prev == b' '
                    || prev == b'\t'
                    || prev == b':'
                    || prev == b'-'
                    || prev == b'['
                    || prev == b'{'
                    || prev == b','
                {
                    return true;
                }
            }
        } else if c == quote {
            if quote == b'"' && i > 0 && bytes[i - 1] == b'\\' {
                i += 1;
                continue;
            }
            quote = 0;
        }
        i += 1;
    }
    false
}

fn reject_unsupported(line: &str) -> Result<(), String> {
    let content = strip_comment(line).trim();
    if unquoted_indicator(content) {
        return Err("YAML anchors, aliases, and tags are not supported".to_string());
    }
    Ok(())
}

fn looks_like_map_line(content: &str) -> bool {
    split_map(content).is_ok()
}

fn split_map(content: &str) -> Result<(String, String), String> {
    let mut quote = 0u8;
    let bytes = content.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if quote == 0 {
            if c == b'\'' || c == b'"' {
                quote = c;
            } else if c == b':' && (i + 1 == bytes.len() || bytes[i + 1] == b' ') {
                let key = parse_key(content[..i].trim())?;
                let rest = content[i + 1..].trim().to_string();
                return Ok((key, rest));
            }
        } else if c == quote {
            quote = 0;
        }
        i += 1;
    }
    Err("invalid YAML".to_string())
}

fn parse_key(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Err("invalid YAML".to_string());
    }
    match parse_scalar(raw)? {
        Value::String(s) => Ok(s),
        Value::Int(n) => Ok(n.to_string()),
        Value::Float(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(if b { "true".into() } else { "false".into() }),
        _ => Err("invalid YAML".to_string()),
    }
}

fn parse_scalar(raw: &str) -> Result<Value, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(Value::String(String::new()));
    }
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        return Ok(Value::String(unquote(s)?));
    }
    if s == "true" || s == "True" || s == "TRUE" {
        return Ok(Value::Bool(true));
    }
    if s == "false" || s == "False" || s == "FALSE" {
        return Ok(Value::Bool(false));
    }
    if s == "null" || s == "Null" || s == "NULL" || s == "~" {
        return Ok(Value::Void);
    }
    if let Some(n) = parse_int(s) {
        return Ok(Value::Int(n));
    }
    if let Some(n) = parse_float(s) {
        return Ok(Value::Float(n));
    }
    Ok(Value::String(s.to_string()))
}

fn parse_int(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let t = s.strip_prefix('+').unwrap_or(s);
    if t.starts_with("0x") || t.starts_with("0X") {
        return i64::from_str_radix(&t[2..], 16).ok();
    }
    t.parse::<i64>().ok()
}

fn parse_float(s: &str) -> Option<f64> {
    if !(s.contains('.') || s.contains('e') || s.contains('E')) {
        return None;
    }
    s.parse::<f64>().ok().filter(|n| n.is_finite())
}

fn unquote(s: &str) -> Result<String, String> {
    let quote = s.as_bytes()[0];
    let inner = &s[1..s.len() - 1];
    if quote == b'\'' {
        return Ok(inner.replace("''", "'"));
    }
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(e) = chars.next() else {
            return Err("invalid YAML".to_string());
        };
        match e {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '"' => out.push('"'),
            '\\' => out.push('\\'),
            '/' => out.push('/'),
            '0' => out.push('\0'),
            _ => return Err("invalid YAML".to_string()),
        }
    }
    Ok(out)
}

fn parse_flow(src: &str, depth: i32) -> Result<Value, String> {
    let mut p = Flow {
        chars: src.chars().collect(),
        i: 0,
    };
    let v = p.parse_value(depth)?;
    p.skip();
    if p.i != p.chars.len() {
        return Err("invalid YAML".to_string());
    }
    Ok(v)
}

struct Flow {
    chars: Vec<char>,
    i: usize,
}

impl Flow {
    fn parse_value(&mut self, depth: i32) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err("YAML nesting too deep".to_string());
        }
        self.skip();
        let c = self.peek();
        if c == '[' {
            return self.parse_seq(depth);
        }
        if c == '{' {
            return self.parse_map(depth);
        }
        if c == '"' || c == '\'' {
            return Ok(Value::String(self.parse_quoted()?));
        }
        let tok = self.parse_plain(&[',', ']', '}', '\0']);
        parse_scalar(&tok)
    }

    fn parse_seq(&mut self, depth: i32) -> Result<Value, String> {
        self.getc()?;
        let mut items = Vec::new();
        self.skip();
        if self.peek() == ']' {
            self.getc()?;
            return Ok(Value::array(items));
        }
        loop {
            items.push(self.parse_value(depth + 1)?);
            self.skip();
            let c = self.getc()?;
            if c == ']' {
                return Ok(Value::array(items));
            }
            if c != ',' {
                return Err("invalid YAML".to_string());
            }
            self.skip();
            if self.peek() == ']' {
                self.getc()?;
                return Ok(Value::array(items));
            }
        }
    }

    fn parse_map(&mut self, depth: i32) -> Result<Value, String> {
        self.getc()?;
        let mut data = MapData {
            order: Vec::new(),
            fields: std::collections::HashMap::new(),
        };
        self.skip();
        if self.peek() == '}' {
            self.getc()?;
            return Ok(Value::map(data));
        }
        loop {
            self.skip();
            let key = if self.peek() == '"' || self.peek() == '\'' {
                self.parse_quoted()?
            } else {
                let tok = self.parse_plain(&[':', ',', '}', '\0']);
                parse_key(&tok)?
            };
            self.skip();
            if self.getc()? != ':' {
                return Err("invalid YAML".to_string());
            }
            let val = self.parse_value(depth + 1)?;
            if !data.fields.contains_key(&key) {
                data.order.push(key.clone());
            }
            data.fields.insert(key, val);
            self.skip();
            let c = self.getc()?;
            if c == '}' {
                return Ok(Value::map(data));
            }
            if c != ',' {
                return Err("invalid YAML".to_string());
            }
            self.skip();
            if self.peek() == '}' {
                self.getc()?;
                return Ok(Value::map(data));
            }
        }
    }

    fn parse_quoted(&mut self) -> Result<String, String> {
        let q = self.getc()?;
        let mut raw = String::new();
        raw.push(q);
        loop {
            let c = self.getc()?;
            raw.push(c);
            if c == q {
                if q == '\'' && self.peek() == '\'' {
                    raw.push(self.getc()?);
                    continue;
                }
                break;
            }
            if q == '"' && c == '\\' {
                raw.push(self.getc()?);
            }
        }
        unquote(&raw)
    }

    fn parse_plain(&mut self, stop: &[char]) -> String {
        let mut out = String::new();
        while self.i < self.chars.len() {
            let c = self.chars[self.i];
            if stop.contains(&c) {
                break;
            }
            out.push(c);
            self.i += 1;
        }
        out.trim().to_string()
    }

    fn skip(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }

    fn peek(&self) -> char {
        self.chars.get(self.i).copied().unwrap_or('\0')
    }

    fn getc(&mut self) -> Result<char, String> {
        if self.i >= self.chars.len() {
            return Err("invalid YAML".to_string());
        }
        let c = self.chars[self.i];
        self.i += 1;
        Ok(c)
    }
}

fn fold_lines(lines: &[String]) -> String {
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            if line.is_empty() || lines[i - 1].is_empty() {
                out.push('\n');
            } else {
                out.push(' ');
            }
        }
        out.push_str(line);
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

fn stringify_into(v: &Value, out: &mut String, indent: usize, top: bool) -> Result<(), String> {
    match v {
        Value::Void => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Float(n) => {
            if !n.is_finite() {
                return Err("cannot stringify non-finite Float".to_string());
            }
            out.push_str(&crate::value::json_float(*n));
        }
        Value::String(s) => out.push_str(&yaml_quote(s)),
        Value::Array(items) => {
            let items = items.borrow();
            if items.is_empty() {
                out.push_str("[]");
                return Ok(());
            }
            if !top {
                out.push('\n');
            }
            for (n, item) in items.iter().enumerate() {
                if n > 0 || !top {
                    if n > 0 {
                        out.push('\n');
                    }
                }
                pad(out, indent);
                out.push_str("- ");
                stringify_nested(item, out, indent + 2)?;
            }
        }
        Value::Map(dict) => {
            let dict = dict.borrow();
            if dict.order.is_empty() {
                out.push_str("{}");
                return Ok(());
            }
            if !top {
                out.push('\n');
            }
            for (n, key) in dict.order.iter().enumerate() {
                let Some(val) = dict.fields.get(key) else {
                    continue;
                };
                if n > 0 || !top {
                    if n > 0 {
                        out.push('\n');
                    }
                }
                pad(out, indent);
                out.push_str(&yaml_quote(key));
                out.push(':');
                match val {
                    Value::Array(_) | Value::Map(_) => {
                        stringify_into(val, out, indent + 2, false)?;
                    }
                    _ => {
                        out.push(' ');
                        stringify_into(val, out, indent, true)?;
                    }
                }
            }
        }
        Value::Struct(rec) => {
            let rec = rec.borrow();
            let data = MapData {
                order: rec.order.clone(),
                fields: rec.fields.clone(),
            };
            stringify_into(&Value::map(data), out, indent, top)?;
        }
        _ => return Err("cannot stringify value as YAML".to_string()),
    }
    Ok(())
}

fn stringify_nested(v: &Value, out: &mut String, indent: usize) -> Result<(), String> {
    match v {
        Value::Array(_) | Value::Map(_) | Value::Struct(_) => stringify_into(v, out, indent, false),
        _ => stringify_into(v, out, indent, true),
    }
}

fn pad(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push(' ');
    }
}

fn yaml_quote(s: &str) -> String {
    if s.is_empty()
        || s.contains(':')
        || s.contains('#')
        || s.contains('\n')
        || s.starts_with(' ')
        || s.ends_with(' ')
        || s == "true"
        || s == "false"
        || s == "null"
        || s == "~"
        || parse_int(s).is_some()
        || parse_float(s).is_some()
        || s.starts_with('[')
        || s.starts_with('{')
        || s.starts_with('-')
        || s.starts_with('\'')
        || s.starts_with('"')
        || s.starts_with('&')
        || s.starts_with('*')
        || s.starts_with('!')
    {
        let mut out = String::from("\"");
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                '\r' => out.push_str("\\r"),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    } else {
        s.to_string()
    }
}
