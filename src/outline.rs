//! Document outline: ordered top-level Markdown headings of the open document, each with its
//! level, plain display text, and source byte offset for preview scrolling / editor caret jumps.

use crate::blocks::{self, TopLevelMarkdownItem};

/// One top-level heading of the open document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineEntry {
    /// Heading level (`1..=6`).
    pub level: usize,
    /// Plain display text with Markdown inline markers cleaned away.
    pub text: String,
    /// UTF-8 byte offset of the heading's first source line in the document source.
    pub offset: usize,
}

/// Ordered top-level Markdown headings of a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outline {
    entries: Vec<OutlineEntry>,
}

impl Outline {
    /// Extracts the outline from `source`: only top-level ordinary Markdown headings are kept
    /// (ATX `#`…`######` and Setext `===`/`---` underlines); fenced/indented code, HTML comments,
    /// blockquotes, lists and tabs/fold/enhanced-code blocks are excluded.
    pub fn from_source(source: &str) -> Self {
        let mut entries = Vec::new();
        for span in blocks::markdown_spans(source) {
            for item in blocks::scan_top_level_markdown(&source[span.clone()], span.start) {
                if let TopLevelMarkdownItem::Heading {
                    level,
                    text,
                    offset,
                } = item
                {
                    let text = plain_heading_text(&text);
                    if !text.is_empty() {
                        entries.push(OutlineEntry {
                            level,
                            text,
                            offset,
                        });
                    }
                }
            }
        }
        Self { entries }
    }

    /// Headings in source order.
    pub fn entries(&self) -> &[OutlineEntry] {
        &self.entries
    }

    /// Number of headings in the outline.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the document has no top-level headings.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Stable element key attached to the top-level preview block of outline heading `index`; used
/// by outline and `[TOC]` clicks with `Tx::scroll_into_view`.
pub(crate) fn heading_key(index: usize) -> String {
    format!("outline-heading-{index}")
}

/// Cleans a heading's raw Markdown source text into its plain display text: strips closing ATX
/// hashes (done by the scanner), emphasis/strong `*`/`_` markers, inline-code backticks (keeping
/// their content), and link/image destinations (`[text](url)` → `text`, `![alt](url)` → `alt`).
fn plain_heading_text(raw: &str) -> String {
    let mut out = String::new();
    let mut index = 0usize;
    while index < raw.len() {
        let ch = raw[index..].chars().next().expect("char at boundary");
        if ch == '\\' {
            let rest = &raw[index + 1..];
            if let Some(next) = rest.chars().next()
                && next.is_ascii_punctuation()
            {
                push_text(&mut out, next);
                index += 1 + next.len_utf8();
                continue;
            }
        }
        if ch == '`' {
            let run = raw[index..].bytes().take_while(|&b| b == b'`').count();
            let content_start = index + run;
            if let Some(close_start) = find_backtick_close(raw, content_start, run) {
                for code_char in raw[content_start..close_start].trim().chars() {
                    push_text(&mut out, code_char);
                }
                index = close_start + run;
                continue;
            }
        }
        if ch == '!' && raw[index + 1..].starts_with('[') {
            if let Some((label, consumed)) = parse_link_like(&raw[index + 1..]) {
                for label_char in plain_heading_text(&label).chars() {
                    push_text(&mut out, label_char);
                }
                index += 1 + consumed;
                continue;
            }
        }
        if ch == '['
            && let Some((label, consumed)) = parse_link_like(&raw[index..])
        {
            for label_char in plain_heading_text(&label).chars() {
                push_text(&mut out, label_char);
            }
            index += consumed;
            continue;
        }
        if ch == '*' || ch == '_' {
            index += 1;
            continue;
        }
        push_text(&mut out, ch);
        index += ch.len_utf8();
    }
    out.trim().to_owned()
}

fn push_text(out: &mut String, ch: char) {
    if ch.is_whitespace() {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    } else {
        out.push(ch);
    }
}

fn find_backtick_close(text: &str, from: usize, run: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut index = from;
    while index < bytes.len() {
        if bytes[index] == b'`' {
            let start = index;
            while index < bytes.len() && bytes[index] == b'`' {
                index += 1;
            }
            if index - start == run {
                return Some(start);
            }
        } else {
            let ch = text[index..].chars().next()?;
            index += ch.len_utf8();
        }
    }
    None
}

/// Parses `[label](destination)` at the start of `text`, returning the label and consumed bytes.
fn parse_link_like(text: &str) -> Option<(String, usize)> {
    if !text.starts_with('[') {
        return None;
    }
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut close = None;
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => {
                index += 1;
                if index < bytes.len() {
                    index += text[index..].chars().next()?.len_utf8();
                }
                continue;
            }
            b'[' => depth += 1,
            b']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    close = Some(index);
                    break;
                }
            }
            _ => {}
        }
        index += 1;
    }
    let close = close?;
    if bytes.get(close + 1) != Some(&b'(') {
        return None;
    }
    let mut parens = 0usize;
    let mut index = close + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => {
                index += 1;
                if index < bytes.len() {
                    index += text[index..].chars().next()?.len_utf8();
                }
                continue;
            }
            b'(' => parens += 1,
            b')' => {
                parens = parens.saturating_sub(1);
                if parens == 0 {
                    return Some((text[1..close].to_owned(), index + 1));
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}
