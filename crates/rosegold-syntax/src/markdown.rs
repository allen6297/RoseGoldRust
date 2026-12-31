//! RoseGold programs embedded in Markdown.
//!
//! Fenced blocks tagged `rg` or `rosegold` are the program. Other lines stay
//! in place as blank lines so 1-based line and column numbers match the `.md`
//! file.

use std::sync::Mutex;

/// One fenced RoseGold block. Lines are 1-based and inclusive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MdBlock {
    /// 0-based index among RoseGold blocks in the file.
    pub index: usize,
    /// Fence tag, `rg` or `rosegold`.
    pub tag: String,
    /// Opening fence line.
    pub start_line: u32,
    /// Closing fence line, or the last line when the fence is unclosed.
    pub end_line: u32,
    /// First content line. Greater than `code_end_line` when the block is empty.
    pub code_start_line: u32,
    /// Last content line.
    pub code_end_line: u32,
}

static ONLY_BLOCK: Mutex<Option<usize>> = Mutex::new(None);

/// Restrict later [`analysis_source`] calls to one 0-based block.
///
/// This is process-wide because `rg run` parses on the interpreter thread.
pub fn set_only_block(index: Option<usize>) {
    if let Ok(mut slot) = ONLY_BLOCK.lock() {
        *slot = index;
    }
}

pub fn only_block() -> Option<usize> {
    ONLY_BLOCK.lock().ok().and_then(|slot| *slot)
}

pub fn is_markdown_path(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let name = path.rsplit('/').next().unwrap_or(path.as_str());
    name.to_ascii_lowercase().ends_with(".md")
}

/// RoseGold blocks in document order.
pub fn blocks(source: &str) -> Vec<MdBlock> {
    let lines = split_lines(source);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let Some(open) = fence_open(lines[i]) else {
            i += 1;
            continue;
        };
        let start = i;
        let mut j = i + 1;
        let mut closed = false;
        while j < lines.len() {
            if fence_close(lines[j], open.ch, open.len) {
                closed = true;
                break;
            }
            j += 1;
        }
        let end = if closed { j } else { lines.len().saturating_sub(1) };
        if let Some(tag) = rosegold_tag(&open.info) {
            let code_start = start + 2;
            let code_end = if closed { end } else { end + 1 };
            out.push(MdBlock {
                index: out.len(),
                tag,
                start_line: (start + 1) as u32,
                end_line: (end + 1) as u32,
                code_start_line: code_start as u32,
                code_end_line: code_end as u32,
            });
        }
        i = if closed { j + 1 } else { lines.len() };
    }
    out
}

/// Source the compiler should see. Non-Markdown paths are returned unchanged.
///
/// When `path` is Markdown and `source` still contains RoseGold fences, prose
/// and fence lines become empty lines. A second call on the result is a no-op,
/// because the fences are already gone.
pub fn analysis_source(path: &str, source: &str) -> String {
    if !is_markdown_path(path) {
        return source.to_string();
    }
    let found = blocks(source);
    if found.is_empty() {
        return source.to_string();
    }
    extract(source, &found, only_block())
}

/// `Ok` when `path` is not Markdown, or when the selected block exists.
pub fn require_program(path: &str, source: &str) -> Result<(), String> {
    if !is_markdown_path(path) {
        return Ok(());
    }
    let found = blocks(source);
    if found.is_empty() {
        return Err(format!("{path}: no ```rg or ```rosegold blocks"));
    }
    if let Some(index) = only_block() {
        if index >= found.len() {
            return Err(format!(
                "{path}: block {index} is out of range ({} block{})",
                found.len(),
                if found.len() == 1 { "" } else { "s" }
            ));
        }
    }
    Ok(())
}

/// Format each RoseGold block and leave the surrounding Markdown unchanged.
pub fn format_markdown(source: &str, path: &str, opts: &crate::Options) -> crate::FormatResult {
    let found = blocks(source);
    if found.is_empty() {
        return crate::FormatResult {
            ok: false,
            out: String::new(),
            message: format!("{path}: no ```rg or ```rosegold blocks"),
            exit_code: 1,
        };
    }
    let lines = split_lines(source);
    let mut owned: Vec<String> = lines.iter().map(|line| (*line).to_string()).collect();
    for block in found.iter().rev() {
        let start = block.code_start_line.saturating_sub(1) as usize;
        let end = (block.code_end_line as usize).min(owned.len());
        if start >= end {
            continue;
        }
        let body = owned[start..end].join("\n");
        let formatted = crate::format_source(&body, path, opts);
        if !formatted.ok {
            return formatted;
        }
        let mut replacement: Vec<String> = formatted
            .out
            .trim_end_matches('\n')
            .split('\n')
            .map(|line| line.to_string())
            .collect();
        if formatted.out.is_empty() {
            replacement.clear();
        }
        owned.splice(start..end, replacement);
    }
    let mut out = owned.join("\n");
    if source.ends_with('\n') && !out.ends_with('\n') {
        out.push('\n');
    }
    crate::FormatResult {
        ok: true,
        out,
        message: String::new(),
        exit_code: 0,
    }
}

pub fn blocks_json(source: &str) -> String {
    let found = blocks(source);
    let mut out = String::from("[");
    for (i, block) in found.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "{{\"index\":{},\"tag\":\"{}\",\"start_line\":{},\"end_line\":{},\"code_start_line\":{},\"code_end_line\":{}}}",
            block.index,
            block.tag,
            block.start_line,
            block.end_line,
            block.code_start_line,
            block.code_end_line
        ));
    }
    out.push(']');
    out
}

fn extract(source: &str, found: &[MdBlock], only: Option<usize>) -> String {
    let lines = split_lines(source);
    let mut keep = vec![false; lines.len()];
    for block in found {
        if only.is_some_and(|index| index != block.index) {
            continue;
        }
        let start = block.code_start_line.saturating_sub(1) as usize;
        let end = block.code_end_line as usize;
        for line in start..end.min(lines.len()) {
            if line < keep.len() {
                keep[line] = true;
            }
        }
    }
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if keep[i] {
            out.push_str(line);
        }
    }
    if source.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn split_lines(source: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = source.split('\n').collect();
    if source.ends_with('\n') {
        lines.pop();
    }
    for line in &mut lines {
        if let Some(stripped) = line.strip_suffix('\r') {
            *line = stripped;
        }
    }
    lines
}

struct Fence {
    ch: char,
    len: usize,
    info: String,
}

fn fence_open(line: &str) -> Option<Fence> {
    let trimmed = trim_indent(line)?;
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = trimmed.chars().take_while(|c| *c == ch).count();
    if len < 3 {
        return None;
    }
    let info = trimmed[len..].trim().to_string();
    if ch == '`' && info.contains('`') {
        return None;
    }
    Some(Fence { ch, len, info })
}

fn fence_close(line: &str, ch: char, open_len: usize) -> bool {
    let Some(trimmed) = trim_indent(line) else {
        return false;
    };
    let len = trimmed.chars().take_while(|c| *c == ch).count();
    if len < open_len {
        return false;
    }
    trimmed[len..].chars().all(|c| c == ' ' || c == '\t')
}

fn trim_indent(line: &str) -> Option<&str> {
    let mut spaces = 0usize;
    for (i, c) in line.char_indices() {
        if c == ' ' {
            spaces += 1;
            if spaces > 3 {
                return None;
            }
        } else {
            return Some(&line[i..]);
        }
    }
    Some("")
}

fn rosegold_tag(info: &str) -> Option<String> {
    let tag = info.split_whitespace().next().unwrap_or("");
    let lower = tag.to_ascii_lowercase();
    if lower == "rg" || lower == "rosegold" {
        Some(lower)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn extracts_rg_blocks_and_keeps_lines() {
        let _guard = TEST_LOCK.lock().unwrap();
        set_only_block(None);
        let src = "# Title\n\n```rg\nfn main(): Int {\n    return 0;\n}\n```\n\ntext\n";
        let found = blocks(src);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].index, 0);
        assert_eq!(found[0].tag, "rg");
        assert_eq!(found[0].start_line, 3);
        assert_eq!(found[0].end_line, 7);
        assert_eq!(found[0].code_start_line, 4);
        assert_eq!(found[0].code_end_line, 6);
        let program = analysis_source("notes.md", src);
        let lines: Vec<&str> = program.lines().collect();
        assert_eq!(lines[0], "");
        assert_eq!(lines[2], "");
        assert_eq!(lines[3], "fn main(): Int {");
        assert_eq!(lines[5], "}");
        assert_eq!(analysis_source("notes.md", &program), program);
    }

    #[test]
    fn ignores_other_languages_and_keeps_rosegold_alias() {
        let _guard = TEST_LOCK.lock().unwrap();
        set_only_block(None);
        let src = "```python\nprint(1)\n```\n```rosegold\nfn helper() {}\n```\n";
        let found = blocks(src);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].tag, "rosegold");
        assert_eq!(found[0].start_line, 4);
        let program = analysis_source("a.md", src);
        assert!(!program.contains("print(1)"));
        assert!(program.contains("fn helper() {}"));
    }

    #[test]
    fn only_block_blanks_the_others() {
        let _guard = TEST_LOCK.lock().unwrap();
        let src = "```rg\nfn a() {}\n```\n```rg\nfn b() {}\n```\n";
        set_only_block(Some(1));
        let program = analysis_source("a.md", src);
        set_only_block(None);
        assert!(!program.contains("fn a()"));
        assert!(program.contains("fn b()"));
        let lines: Vec<&str> = program.lines().collect();
        assert_eq!(lines[4], "fn b() {}");
    }

    #[test]
    fn json_lists_blocks() {
        let _guard = TEST_LOCK.lock().unwrap();
        let src = "intro\n```rg\nx\n```\n";
        let json = blocks_json(src);
        assert!(json.contains("\"index\":0"));
        assert!(json.contains("\"start_line\":2"));
        assert!(json.contains("\"end_line\":4"));
        assert!(json.contains("\"tag\":\"rg\""));
    }
}
