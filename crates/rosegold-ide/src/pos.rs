/// Source positions. Internal IDE offsets are Unicode scalar indexes.
/// The editor protocol converts those to UTF-16 code units.

pub fn char_len(text: &str) -> usize {
    text.chars().count()
}

pub fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// Convert a UTF-16 code-unit offset into a Unicode scalar index.
pub fn scalar_index(text: &str, utf16_offset: usize) -> usize {
    if text.is_empty() || utf16_offset == 0 {
        return 0;
    }
    let mut seen = 0usize;
    for (i, c) in text.chars().enumerate() {
        if seen >= utf16_offset {
            return i;
        }
        seen += c.len_utf16();
        if seen > utf16_offset {
            return i;
        }
    }
    char_len(text)
}

/// Convert a Unicode scalar index into a UTF-16 code-unit offset.
pub fn utf16_index(text: &str, scalar_offset: usize) -> usize {
    text.chars()
        .take(scalar_offset.min(char_len(text)))
        .map(char::len_utf16)
        .sum()
}

pub fn line_col(text: &str, offset: usize) -> (u32, u32) {
    let mut line = 1u32;
    let mut col = 1u32;
    if text.is_empty() || offset == 0 {
        return (1, 1);
    }
    let n = offset.min(char_len(text));
    for (i, c) in text.chars().enumerate() {
        if i >= n {
            break;
        }
        if c == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

pub fn offset(text: &str, line: u32, col: u32) -> usize {
    if text.is_empty() {
        return 0;
    }
    let chars: Vec<char> = text.chars().collect();
    let line_index = line.saturating_sub(1) as usize;
    let mut i = 0usize;
    let mut current = 0usize;
    while i < chars.len() && current < line_index {
        if chars[i] == '\n' {
            current += 1;
        }
        i += 1;
    }
    let mut line_end = i;
    while line_end < chars.len() && chars[line_end] != '\n' {
        line_end += 1;
    }
    if line_end > i && chars[line_end - 1] == '\r' {
        line_end -= 1;
    }
    let col_off = col.saturating_sub(1) as usize;
    (i + col_off).min(line_end)
}

pub fn clamp_offset(source: &str, offset: usize) -> usize {
    offset.min(char_len(source))
}

fn line_scalar_len(text: &str, line: u32) -> usize {
    let start = offset(text, line, 1);
    let end = offset(text, line, u32::MAX);
    end.saturating_sub(start)
}

fn line_text(text: &str, line: u32) -> String {
    let start = offset(text, line, 1);
    text.chars()
        .skip(start)
        .take(line_scalar_len(text, line))
        .collect()
}

/// Convert a 1-based Unicode scalar column into a 1-based UTF-16 column.
pub fn utf16_col(text: &str, line: u32, scalar_col: u32) -> u32 {
    let line_text = line_text(text, line);
    let line_len = char_len(&line_text);
    let wanted = scalar_col.saturating_sub(1) as usize;
    if wanted <= line_len {
        utf16_index(&line_text, wanted) as u32 + 1
    } else {
        utf16_len(&line_text) as u32 + 1 + (wanted - line_len) as u32
    }
}

/// Convert a 1-based UTF-16 column into a 1-based Unicode scalar column.
pub fn scalar_col(text: &str, line: u32, utf16_col: u32) -> u32 {
    let line_text = line_text(text, line);
    let line_utf16 = utf16_len(&line_text);
    let wanted = utf16_col.saturating_sub(1) as usize;
    if wanted <= line_utf16 {
        scalar_index(&line_text, wanted) as u32 + 1
    } else {
        char_len(&line_text) as u32 + 1 + (wanted - line_utf16) as u32
    }
}

pub fn is_ws(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\u{000b}'
            | '\u{000c}'
            | '\r'
            | '\u{001c}'
            | '\u{001d}'
            | '\u{001e}'
            | '\u{001f}'
    ) || ('\u{2000}'..='\u{200a}').contains(&c)
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{3000}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_offsets_count_surrogate_pairs() {
        let text = "a😀b";
        assert_eq!(char_len(text), 3);
        assert_eq!(utf16_len(text), 4);
        assert_eq!(scalar_index(text, 0), 0);
        assert_eq!(scalar_index(text, 1), 1);
        assert_eq!(scalar_index(text, 2), 1);
        assert_eq!(scalar_index(text, 3), 2);
        assert_eq!(utf16_index(text, 0), 0);
        assert_eq!(utf16_index(text, 1), 1);
        assert_eq!(utf16_index(text, 2), 3);
        assert_eq!(utf16_index(text, 3), 4);
        assert_eq!(utf16_col(text, 1, 3), 4);
        assert_eq!(scalar_col(text, 1, 4), 3);
        assert_eq!(utf16_col("fn", 1, 4), 4);
        assert_eq!(scalar_col("fn", 1, 4), 4);
    }
}
