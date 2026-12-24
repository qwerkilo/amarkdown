//! Ticket 11 audit: all zh-CN interface copy lives in `src/strings.rs`; no hardcoded Chinese
//! or literal UI text remains scattered in the other Rust sources or the Kotlin shell.

use std::path::{Path, PathBuf};

fn is_cjk(c: char) -> bool {
    matches!(
        c as u32,
        0x2E80..=0x2FFF // radicals / CJK symbols and punctuation (incl. 「」)
            | 0x3000..=0x303F
            | 0x3040..=0x30FF
            | 0x3400..=0x9FFF
            | 0xF900..=0xFAFF
            | 0xFF00..=0xFFEF
    )
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

struct Scanned {
    /// Source with comments replaced by whitespace/newlines; string literals replaced by `"`.
    code: String,
    /// String literals outside comments with their starting line number.
    literals: Vec<(usize, String)>,
}

fn scan_rust(source: &str) -> Scanned {
    let chars: Vec<char> = source.chars().collect();
    let mut code = String::with_capacity(chars.len());
    let mut literals = Vec::new();
    let mut line = 1usize;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let mut depth = 1usize;
            i += 2;
            while i < chars.len() && depth > 0 {
                if chars[i] == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && i + 1 < chars.len() && chars[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    if chars[i] == '\n' {
                        line += 1;
                        code.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        // Raw string: r"..." / r#"..."# (optionally byte string br#"..."#).
        let raw_prefix = if c == 'r' && (i == 0 || !is_ident(chars[i - 1])) {
            Some(i + 1)
        } else if c == 'b'
            && i + 1 < chars.len()
            && chars[i + 1] == 'r'
            && (i == 0 || !is_ident(chars[i - 1]))
        {
            Some(i + 2)
        } else {
            None
        };
        if let Some(mut j) = raw_prefix {
            let mut hashes = 0usize;
            while j < chars.len() && chars[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < chars.len() && chars[j] == '"' {
                j += 1;
                let start_line = line;
                let mut content = String::new();
                while j < chars.len() {
                    if chars[j] == '"' {
                        let mut k = j + 1;
                        let mut seen = 0usize;
                        while k < chars.len() && seen < hashes && chars[k] == '#' {
                            seen += 1;
                            k += 1;
                        }
                        if seen == hashes {
                            j = k;
                            break;
                        }
                    }
                    if chars[j] == '\n' {
                        line += 1;
                    }
                    content.push(chars[j]);
                    j += 1;
                }
                literals.push((start_line, content));
                code.push('"');
                i = j;
                continue;
            }
        }
        if c == '"' {
            i += 1;
            let start_line = line;
            let mut content = String::new();
            let mut closed = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch == '\\' && i + 1 < chars.len() {
                    content.push(ch);
                    content.push(chars[i + 1]);
                    if chars[i + 1] == '\n' {
                        line += 1;
                    }
                    i += 2;
                    continue;
                }
                if ch == '"' {
                    closed = true;
                    i += 1;
                    break;
                }
                if ch == '\n' {
                    line += 1;
                }
                content.push(ch);
                i += 1;
            }
            if closed {
                literals.push((start_line, content));
            }
            code.push('"');
            continue;
        }
        if c == '\'' {
            // Skip simple char literals such as '/' or '\n'; keep lifetimes as tokens.
            let mut j = i + 1;
            if j < chars.len() && chars[j] == '\\' {
                j += 2;
                if j < chars.len() && chars[j] == '\'' {
                    j += 1;
                }
            } else if j + 1 < chars.len() && chars[j + 1] == '\'' {
                j += 2;
            }
            if j > i + 1 && j <= chars.len() && chars[j - 1] == '\'' {
                code.push_str("''");
                i = j;
                continue;
            }
            code.push(c);
            i += 1;
            continue;
        }
        if c == '\n' {
            line += 1;
        }
        code.push(c);
        i += 1;
    }
    Scanned { code, literals }
}

fn rust_sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&current)
            .unwrap_or_else(|err| panic!("read dir {}: {err}", current.display()))
            .map(|entry| entry.expect("dir entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

fn kotlin_sources(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&current)
            .unwrap_or_else(|err| panic!("read dir {}: {err}", current.display()))
            .map(|entry| entry.expect("dir entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("kt") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Finds calls `text("...")`, `.label("...")`, `help("...")`, `description("...")` or
/// `placeholder("...")` (also via `format!("...")`) with a literal argument.
fn literal_copy_calls(code: &str) -> Vec<String> {
    let chars: Vec<char> = code.chars().collect();
    let names = ["text", "label", "help", "description", "placeholder"];
    let mut found = Vec::new();
    for name in names {
        let needle: Vec<char> = name.chars().collect();
        let mut i = 0usize;
        while i + needle.len() < chars.len() {
            if chars[i..i + needle.len()] == needle[..] {
                let boundary = i == 0 || !is_ident(chars[i - 1]);
                if boundary && chars[i + needle.len()] == '(' {
                    let mut j = i + needle.len() + 1;
                    while j < chars.len() && chars[j].is_whitespace() {
                        j += 1;
                    }
                    // Allow format!("…") wrappers.
                    let format: Vec<char> = "format!".chars().collect();
                    if j + format.len() < chars.len() && chars[j..j + format.len()] == format[..] {
                        j += format.len();
                        while j < chars.len() && chars[j].is_whitespace() {
                            j += 1;
                        }
                        if j < chars.len() && chars[j] == '(' {
                            j += 1;
                            while j < chars.len() && chars[j].is_whitespace() {
                                j += 1;
                            }
                        }
                    }
                    if j < chars.len() && chars[j] == '"' {
                        let line = code[..code
                            .char_indices()
                            .nth(i)
                            .map(|(byte, _)| byte)
                            .unwrap_or(0)]
                            .chars()
                            .filter(|&c| c == '\n')
                            .count()
                            + 1;
                        found.push(format!(
                            "line {line}: literal {name}(...) call: {:?}",
                            code.lines().nth(line - 1).unwrap_or("").trim()
                        ));
                    }
                }
            }
            i += 1;
        }
    }
    found
}

#[test]
fn non_catalogue_rust_sources_have_no_hardcoded_chinese_copy() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut violations = Vec::new();
    for path in rust_sources(&src) {
        if path.file_name().and_then(|name| name.to_str()) == Some("strings.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read rust source");
        let scanned = scan_rust(&text);
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap_or(&path);
        for (line, literal) in scanned.literals {
            if literal.chars().any(is_cjk) {
                violations.push(format!("{}:{line}: {literal:?}", rel.display()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "zh-CN copy must live in src/strings.rs; found hardcoded literals outside comments:\n{}",
        violations.join("\n")
    );
}

#[test]
fn ui_rendering_sources_do_not_pass_literal_text_to_widgets() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut violations = Vec::new();
    for path in rust_sources(&src) {
        if path.file_name().and_then(|name| name.to_str()) == Some("strings.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read rust source");
        let scanned = scan_rust(&text);
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap_or(&path);
        for finding in literal_copy_calls(&scanned.code) {
            violations.push(format!("{}: {finding}", rel.display()));
        }
    }
    assert!(
        violations.is_empty(),
        "UI copy must come from src/strings.rs (only dynamic expressions or strings::* constants):\n{}",
        violations.join("\n")
    );
}

#[test]
fn kotlin_shell_contains_no_user_visible_copy_or_cjk() {
    let android = Path::new(env!("CARGO_MANIFEST_DIR")).join("android");
    let files = kotlin_sources(&android);
    assert!(!files.is_empty(), "Kotlin shell sources found");
    let mut violations = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).expect("read Kotlin source");
        let rel = path
            .strip_prefix(env!("CARGO_MANIFEST_DIR"))
            .unwrap_or(&path);
        for (index, line) in text.lines().enumerate() {
            if line.chars().any(is_cjk) {
                violations.push(format!(
                    "{}:{}: CJK text in Kotlin shell: {}",
                    rel.display(),
                    index + 1,
                    line.trim()
                ));
            }
            for api in ["Toast.", "AlertDialog", ".setTitle(", ".setMessage("] {
                if line.contains(api) {
                    violations.push(format!(
                        "{}:{}: user-visible dialog/toast copy in Kotlin shell: {}",
                        rel.display(),
                        index + 1,
                        line.trim()
                    ));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Kotlin shell stays UI-copy-free (Rust renders and labels every surface):\n{}",
        violations.join("\n")
    );
}
