//! Document outline: ordered top-level Markdown headings of the open document, each with its
//! level, plain display text, source byte offset and a content-derived preview anchor key.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use crate::blocks::{self, Block, BlockKind, TopLevelMarkdownItem};

/// One top-level heading of the open document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineEntry {
    /// Heading level (`1..=6`).
    pub level: usize,
    /// Plain display text with Markdown inline markers cleaned away.
    pub text: String,
    /// UTF-8 byte offset of the heading's first source line in the document source.
    pub offset: usize,
    /// Content-derived stable anchor key (see [`Outline::from_source`]).
    key: String,
}

impl OutlineEntry {
    /// Stable preview-block anchor key for this heading. Derived from the cleaned heading text
    /// (collapsed whitespace, lowercased, FNV-1a 64-bit hash) plus the 1-based occurrence
    /// ordinal among entries with the same hash: inserting/removing an unrelated heading leaves
    /// other headings' keys unchanged, duplicate texts get distinct keys, and hash collisions
    /// stay distinct through the ordinal.
    pub(crate) fn key(&self) -> &str {
        &self.key
    }
}

/// Ordered top-level Markdown headings of a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outline {
    entries: Vec<OutlineEntry>,
}

impl Outline {
    /// Extracts the outline from `source`: only top-level ordinary Markdown headings are kept
    /// (ATX `#`…`######` and Setext `===`/`---` underlines); fenced/indented code, HTML comments,
    /// blockquotes, lists, tabs/fold/enhanced-code blocks and link-reference definitions are
    /// excluded. Each entry's anchor key is derived from its cleaned display text and a
    /// same-hash occurrence ordinal.
    pub fn from_source(source: &str) -> Self {
        Self::from_spans(source, blocks::markdown_spans(source))
    }

    /// Extracts the outline from already-parsed block-view Markdown spans, avoiding a full
    /// document reparse on the incremental refresh path.
    pub(crate) fn from_blocks(source: &str, blocks: &[Block]) -> Self {
        let spans = blocks.iter().filter_map(|block| match &block.kind {
            BlockKind::Markdown { .. } => Some(block.range.clone()),
            _ => None,
        });
        Self::from_spans(source, spans)
    }

    fn from_spans(source: &str, spans: impl IntoIterator<Item = Range<usize>>) -> Self {
        let definitions = collect_reference_definitions(source);
        let mut hash_occurrences = HashMap::new();
        let mut entries = Vec::new();
        for span in spans {
            for item in blocks::scan_top_level_markdown(&source[span.clone()], span.start) {
                if let TopLevelMarkdownItem::Heading {
                    level,
                    text,
                    offset,
                } = item
                {
                    let text = plain_heading_text(&text, &definitions);
                    if !text.is_empty() {
                        let key = heading_key(&text, &mut hash_occurrences);
                        entries.push(OutlineEntry {
                            level,
                            text,
                            offset,
                            key,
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

    /// Stable anchor key of the heading at `index`, when present.
    pub(crate) fn anchor_key(&self, index: usize) -> Option<&str> {
        self.entries.get(index).map(OutlineEntry::key)
    }

    /// `(offset relative to chunk start, stable anchor key)` pairs for headings inside the
    /// top-level Markdown chunk `start..end`, for `Markdown::block_keys`.
    pub(crate) fn block_keys_in(&self, start: usize, end: usize) -> Vec<(usize, String)> {
        let first = self.entries.partition_point(|entry| entry.offset < start);
        self.entries[first..]
            .iter()
            .take_while(|entry| entry.offset < end)
            .map(|entry| (entry.offset - start, entry.key.clone()))
            .collect()
    }
}

/// FNV-1a 64-bit anchor key for `text`, with a 1-based ordinal among headings sharing the same
/// normalized-text hash so duplicate headings (and hash collisions) stay distinct.
fn heading_key(text: &str, occurrences: &mut HashMap<u64, usize>) -> String {
    let normalized = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let ordinal = occurrences.entry(hash).or_insert(0);
    *ordinal += 1;
    format!("outline-heading-{hash:016x}-{ordinal}")
}

#[derive(Clone, Debug)]
enum Inline {
    Text(char),
    Delim {
        ch: char,
        count: usize,
        can_open: bool,
        can_close: bool,
    },
}

/// Cleans a heading's raw Markdown source text into its plain display text: strips closing ATX
/// hashes (done by the scanner), valid emphasis/strong delimiter runs while keeping literal
/// `*`/`_` characters (for example `foo_bar_baz` and `2 * 3`), inline-code backticks (keeping
/// their content), links/images (inline, reference, collapsed and defined shortcut forms) to
/// their cleaned label/alt text, URI/email autolinks to their inner text, and backslash escapes
/// of ASCII punctuation. Whitespace runs collapse to one space and the result is trimmed.
fn plain_heading_text(raw: &str, definitions: &HashSet<String>) -> String {
    let mut out = String::new();
    for atom in resolve_emphasis(parse_inline(raw, definitions)) {
        match atom {
            Inline::Text(ch) => push_text(&mut out, ch),
            Inline::Delim { ch, count, .. } => {
                for _ in 0..count {
                    push_text(&mut out, ch);
                }
            }
        }
    }
    out.trim().to_owned()
}

fn parse_inline(raw: &str, definitions: &HashSet<String>) -> Vec<Inline> {
    let mut atoms = Vec::new();
    let bytes = raw.as_bytes();
    let mut index = 0usize;
    while index < raw.len() {
        let ch = raw[index..].chars().next().expect("char at boundary");
        if ch == '\\' {
            let rest = &raw[index + 1..];
            if let Some(next) = rest.chars().next()
                && next.is_ascii_punctuation()
            {
                atoms.push(Inline::Text(next));
                index += 1 + next.len_utf8();
            } else {
                atoms.push(Inline::Text('\\'));
                index += 1;
            }
            continue;
        }
        if ch == '`' {
            let run = bytes[index..].iter().take_while(|&&b| b == b'`').count();
            let content_start = index + run;
            if let Some(close_start) = find_backtick_close(raw, content_start, run) {
                let content: String = raw[content_start..close_start]
                    .chars()
                    .map(|ch| if ch == '\n' || ch == '\r' { ' ' } else { ch })
                    .collect();
                let rendered = if content.len() >= 2
                    && content.starts_with(' ')
                    && content.ends_with(' ')
                    && content.chars().any(|ch| ch != ' ')
                {
                    &content[1..content.len() - 1]
                } else {
                    content.as_str()
                };
                for code_char in rendered.chars() {
                    atoms.push(Inline::Text(code_char));
                }
                index = close_start + run;
                continue;
            }
            for _ in 0..run {
                atoms.push(Inline::Text('`'));
            }
            index += run;
            continue;
        }
        if ch == '!'
            && raw[index + 1..].starts_with('[')
            && let Some((label, after_close)) = parse_bracket(raw, index + 1)
            && let Some(end) = link_end(raw, after_close, definitions, &label)
        {
            for label_char in plain_heading_text(&label, definitions).chars() {
                atoms.push(Inline::Text(label_char));
            }
            index = end;
            continue;
        }
        if ch == '[' {
            if let Some((label, after_close)) = parse_bracket(raw, index)
                && let Some(end) = link_end(raw, after_close, definitions, &label)
            {
                for label_char in plain_heading_text(&label, definitions).chars() {
                    atoms.push(Inline::Text(label_char));
                }
                index = end;
                continue;
            }
            atoms.push(Inline::Text('['));
            index += 1;
            continue;
        }
        if ch == '<' {
            if let Some(relative_end) = raw[index + 1..].find('>') {
                let inner = &raw[index + 1..index + 1 + relative_end];
                if is_autolink(inner) {
                    for link_char in inner.chars() {
                        atoms.push(Inline::Text(link_char));
                    }
                    index += 1 + relative_end + 1;
                    continue;
                }
            }
            atoms.push(Inline::Text('<'));
            index += 1;
            continue;
        }
        if ch == '*' || ch == '_' {
            let start = index;
            let mut end = index + ch.len_utf8();
            while raw[end..].starts_with(ch) {
                end += ch.len_utf8();
            }
            let count = (end - start) / ch.len_utf8();
            let prev = raw[..start].chars().next_back();
            let next = raw[end..].chars().next();
            let prev_ws = prev.is_none_or(char::is_whitespace);
            let next_ws = next.is_none_or(char::is_whitespace);
            let prev_punct = prev.is_some_and(is_punctuation);
            let next_punct = next.is_some_and(is_punctuation);
            let left = !next_ws && (!next_punct || prev_ws || prev_punct);
            let right = !prev_ws && (!prev_punct || next_ws || next_punct);
            let (can_open, can_close) = if ch == '_' {
                (
                    left && (!right || prev_punct),
                    right && (!left || next_punct),
                )
            } else {
                (left, right)
            };
            atoms.push(Inline::Delim {
                ch,
                count,
                can_open,
                can_close,
            });
            index = end;
            continue;
        }
        atoms.push(Inline::Text(ch));
        index += ch.len_utf8();
    }
    atoms
}

fn resolve_emphasis(mut atoms: Vec<Inline>) -> Vec<Inline> {
    let mut openers: Vec<usize> = Vec::new();
    for index in 0..atoms.len() {
        let (ch, mut can_close, can_open) = match &atoms[index] {
            Inline::Delim {
                ch,
                can_close,
                can_open,
                ..
            } => (*ch, *can_close, *can_open),
            Inline::Text(_) => continue,
        };
        while can_close {
            let found = openers.iter().rposition(|&opener| {
                matches!(
                    &atoms[opener],
                    Inline::Delim { ch: open_ch, count, .. } if *open_ch == ch && *count > 0
                )
            });
            let Some(position) = found else {
                break;
            };
            let opener = openers[position];
            let opener_count = match &atoms[opener] {
                Inline::Delim { count, .. } => *count,
                Inline::Text(_) => 0,
            };
            let closer_count = match &atoms[index] {
                Inline::Delim { count, .. } => *count,
                Inline::Text(_) => 0,
            };
            let use_count = if opener_count >= 2 && closer_count >= 2 {
                2
            } else {
                1
            };
            if let Inline::Delim { count, .. } = &mut atoms[opener] {
                *count -= use_count;
            }
            if let Inline::Delim { count, .. } = &mut atoms[index] {
                *count -= use_count;
            }
            if let Inline::Delim { count: 0, .. } = &atoms[opener] {
                openers.remove(position);
            }
            if let Inline::Delim {
                count,
                can_close: closer_can_close,
                ..
            } = &atoms[index]
            {
                can_close = *count > 0 && *closer_can_close;
            } else {
                can_close = false;
            }
        }
        let remaining = match &atoms[index] {
            Inline::Delim { count, .. } => *count,
            Inline::Text(_) => 0,
        };
        if can_open && remaining > 0 {
            openers.push(index);
        }
    }
    atoms
}

fn is_punctuation(ch: char) -> bool {
    ch.is_ascii_punctuation() || (!ch.is_alphanumeric() && !ch.is_whitespace() && !ch.is_control())
}

fn parse_bracket(raw: &str, open: usize) -> Option<(String, usize)> {
    let bytes = raw.as_bytes();
    let mut depth = 0usize;
    let mut index = open;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => {
                index += 1;
                if let Some(ch) = raw.get(index..).and_then(|rest| rest.chars().next()) {
                    index += ch.len_utf8();
                }
                continue;
            }
            b'[' => depth += 1,
            b']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some((raw[open + 1..index].to_owned(), index + 1));
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

/// If the text after a bracketed label closes a link/image, returns the byte index just past the
/// whole construct. Inline `(destination)` and full/collapsed reference `[ref]`/`[]` forms are
/// accepted syntactically; shortcut `[label]` requires a matching reference definition.
fn link_end(
    raw: &str,
    after_close: usize,
    definitions: &HashSet<String>,
    label: &str,
) -> Option<usize> {
    let rest = &raw[after_close..];
    if rest.starts_with('(') {
        let bytes = raw.as_bytes();
        let mut depth = 0usize;
        let mut index = after_close;
        while index < bytes.len() {
            match bytes[index] {
                b'\\' => {
                    index += 1;
                    if let Some(ch) = raw.get(index..).and_then(|tail| tail.chars().next()) {
                        index += ch.len_utf8();
                    }
                    continue;
                }
                b'(' => depth += 1,
                b')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(index + 1);
                    }
                }
                _ => {}
            }
            index += 1;
        }
        return None;
    }
    if rest.starts_with('[') {
        let bytes = raw.as_bytes();
        let mut index = after_close + 1;
        while index < bytes.len() {
            match bytes[index] {
                b'\\' => {
                    index += 1;
                    if let Some(ch) = raw.get(index..).and_then(|tail| tail.chars().next()) {
                        index += ch.len_utf8();
                    }
                    continue;
                }
                b'[' => return None,
                b']' => return Some(index + 1),
                _ => {}
            }
            index += 1;
        }
        return None;
    }
    definitions
        .contains(&normalize_label(label))
        .then_some(after_close)
}

fn is_autolink(inner: &str) -> bool {
    if inner.is_empty()
        || inner
            .chars()
            .any(|ch| ch.is_whitespace() || ch == '<' || ch == '>')
    {
        return false;
    }
    let uri = inner.split_once(':').is_some_and(|(scheme, rest)| {
        (2..=32).contains(&scheme.len())
            && !rest.is_empty()
            && scheme.bytes().enumerate().all(|(i, b)| {
                if i == 0 {
                    b.is_ascii_alphabetic()
                } else {
                    b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-')
                }
            })
    });
    if uri {
        return true;
    }
    let Some((local, domain)) = inner.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&b))
        && domain
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

fn collect_reference_definitions(source: &str) -> HashSet<String> {
    let mut definitions = HashSet::new();
    let mut fence: Option<(u8, usize)> = None;
    for line in source.lines() {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        if let Some((marker, len)) = fence {
            let run = trimmed.bytes().take_while(|&b| b == marker).count();
            if indent <= 3 && run >= len && trimmed[run..].trim().is_empty() {
                fence = None;
            }
            continue;
        }
        if let Some(marker) = trimmed.bytes().next()
            && (marker == b'`' || marker == b'~')
        {
            let run = trimmed.bytes().take_while(|&b| b == marker).count();
            if run >= 3 && !(marker == b'`' && trimmed[run..].contains('`')) {
                fence = Some((marker, run));
                continue;
            }
        }
        if let Some(label) = blocks::reference_definition_label(line) {
            definitions.insert(normalize_label(label));
        }
    }
    definitions
}

fn normalize_label(label: &str) -> String {
    label
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_keys_are_content_stable_and_distinguish_duplicates() {
        let before = Outline::from_source("# Start\n\n## Target\n\n### Repeat\n\n### Repeat\n");
        let keys_before: Vec<String> = before
            .entries()
            .iter()
            .map(|entry| entry.key().to_owned())
            .collect();
        assert_eq!(keys_before.len(), 4);
        assert_ne!(keys_before[2], keys_before[3], "duplicate headings differ");

        let after = Outline::from_source(
            "# Inserted\n\n# Start\n\n## Target\n\n### Repeat\n\n### Repeat\n\n## Extra\n",
        );
        let keys_after: Vec<String> = after
            .entries()
            .iter()
            .map(|entry| entry.key().to_owned())
            .collect();
        assert_eq!(keys_after[1], keys_before[0], "Start key unchanged");
        assert_eq!(keys_after[2], keys_before[1], "Target key unchanged");
        assert_eq!(keys_after[3], keys_before[2], "first Repeat key unchanged");
        assert_eq!(keys_after[4], keys_before[3], "second Repeat key unchanged");
        assert_ne!(keys_after[0], keys_before[0], "new heading has its own key");
        assert_ne!(keys_after[5], keys_before[1]);
    }

    #[test]
    fn plain_heading_text_keeps_literal_markers_and_cleans_links() {
        let definitions = collect_reference_definitions("[ref]: /ref\n[shortcut]: /y\n");
        for (raw, expected) in [
            ("foo_bar_baz", "foo_bar_baz"),
            ("2 * 3", "2 * 3"),
            (
                "**bold** and *italic* and __bold__ and _italic_",
                "bold and italic and bold and italic",
            ),
            ("[Docs][d]", "Docs"),
            ("[doc](example:doc)", "doc"),
            ("[defined][ref] and [shortcut]", "defined and shortcut"),
            ("[collapsed][]", "collapsed"),
            ("[missing]", "[missing]"),
            ("<urn:example:1>", "urn:example:1"),
            ("<mail@example.com>", "mail@example.com"),
            ("![alt](img.png)", "alt"),
            (
                r"escaped \*star\* and \_under\_",
                r"escaped *star* and _under_",
            ),
            ("`code_name`", "code_name"),
        ] {
            assert_eq!(
                plain_heading_text(raw, &definitions),
                expected,
                "plain text for {raw:?}"
            );
        }
    }
}
