//! Block pipeline: splits a document's Markdown source into an ordered block sequence.
//!
//! Standard Markdown runs are passed verbatim (still slices of the original `source`) to Rune
//! kit's built-in `Markdown` component. Recognised custom info-string fences are isolated as
//! their own blocks and rendered by app-owned Rune elements so they can read and update UI state
//! (for example the selected tab of a `tabs` block) without touching `source`.
//!
//! Parsing rules:
//! - Only top-level fenced code blocks (up to 3 leading spaces, ``` or ~~~, at least 3 markers)
//!   are considered. Fences inside blockquotes/lists stay part of the standard Markdown chunk.
//! - A custom fence must be closed before EOF. Unclosed fences, unknown info-string first words
//!   and malformed `tabs` bodies stay inside the surrounding Markdown chunk, so the built-in
//!   renderer displays them as ordinary fenced code blocks (graceful degradation).
//! - `tabs` is matched on the info string's first word (ASCII case-insensitive). Its body is
//!   split on lines that start exactly with `## ` at the first column of the fence body (outside
//!   nested fenced code blocks). Each heading needs a non-blank title, at least one section is
//!   required, and any non-blank content before the first `## ` heading makes the block malformed.
//!   The title becomes the pill label; the remaining lines of the section are the body, rendered
//!   as standard Markdown. `###` and deeper headings remain ordinary Markdown inside the body.
//! - `fold` is matched on the info string's first word (ASCII case-insensitive) and requires a
//!   closed fence. Its body must contain at least one non-blank line; leading and trailing blank
//!   lines are trimmed. The first remaining line (trimmed) is the collapsed summary and the full
//!   trimmed body (including that first line) is the expanded Markdown content. An empty or
//!   blank-only body is malformed, and unclosed / malformed fences stay inside the surrounding
//!   Markdown chunk so the built-in renderer shows them as ordinary fenced code blocks.
//!
//! Adding another custom kind (ticket 07 enhanced code blocks) only needs a new `BlockKind`
//! variant and a branch in [`custom_block`]; the fence scanner, closed-fence check, source
//! slicing and Markdown chunking stay unchanged. The surrounding Markdown remains one contiguous
//! slice either side of a custom block, so custom blocks never alter source bytes.

/// One item of the ordered render pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
}

/// A rendered unit: either standard Markdown text or a recognised custom fence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// Verbatim slice of `source` rendered by Rune kit's built-in `Markdown` component.
    Markdown(String),
    /// A `tabs` info-string fence.
    Tabs {
        /// Ordinal among custom blocks in the document; keys per-block UI state.
        id: usize,
        /// Parsed tab sections in source order.
        tabs: TabsBlock,
    },
    /// A `fold` info-string fence.
    Fold {
        /// Ordinal among custom blocks in the document; keys per-block UI state.
        id: usize,
        /// Parsed summary and full body of the fold.
        fold: FoldBlock,
    },
}

/// Parsed body of a `fold` fence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldBlock {
    /// Trimmed first line of the fence body, shown as the collapsed one-line summary.
    pub summary: String,
    /// Full fence body (leading/trailing blank lines trimmed), rendered as standard Markdown
    /// when expanded; includes the summary line.
    pub body: String,
}

/// Parsed body of a `tabs` fence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsBlock {
    pub sections: Vec<TabsSection>,
}

/// One `## 标题` section of a `tabs` fence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsSection {
    /// Trimmed heading text, shown as the pill label.
    pub title: String,
    /// Remaining lines of the section, rendered as standard Markdown.
    pub body: String,
}

/// Splits `source` into ordered blocks. When no custom fence is recognised the whole source is
/// returned as one `Markdown` block, so plain documents render exactly as before.
pub fn parse(source: &str) -> Vec<Block> {
    let lines = source_lines(source);
    let mut blocks = Vec::new();
    let mut markdown_start = 0usize;
    let mut custom_id = 0usize;
    let mut i = 0usize;

    while i < lines.len() {
        let Some(open) = opening_fence(lines[i].text) else {
            i += 1;
            continue;
        };
        let Some(close) =
            (i + 1..lines.len()).find(|&j| is_closing_fence(lines[j].text, open.marker, open.len))
        else {
            // Unclosed fence: everything from here on stays in the standard Markdown chunk and
            // the built-in renderer shows it as an ordinary fenced code block to EOF.
            break;
        };
        let inner = &source[lines[i].end..lines[close].start];
        if let Some(kind) = custom_block(open.info, inner, custom_id) {
            let before = &source[markdown_start..lines[i].start];
            if !before.trim().is_empty() {
                blocks.push(Block {
                    kind: BlockKind::Markdown(before.to_owned()),
                });
            }
            blocks.push(Block { kind });
            custom_id += 1;
            markdown_start = lines[close].end;
        }
        i = close + 1;
    }

    if custom_id == 0 {
        return vec![Block {
            kind: BlockKind::Markdown(source.to_owned()),
        }];
    }
    let rest = &source[markdown_start..];
    if !rest.trim().is_empty() {
        blocks.push(Block {
            kind: BlockKind::Markdown(rest.to_owned()),
        });
    }
    blocks
}

/// Dispatches a closed top-level fence by its info-string first word. Returning `None` keeps
/// the fence inside the surrounding Markdown chunk (unknown or malformed → code-block fallback).
fn custom_block(info: &str, inner: &str, id: usize) -> Option<BlockKind> {
    let lang = info.split_whitespace().next().unwrap_or("");
    if lang.eq_ignore_ascii_case("tabs") {
        return parse_tabs(inner).map(|tabs| BlockKind::Tabs { id, tabs });
    }
    if lang.eq_ignore_ascii_case("fold") {
        return parse_fold(inner).map(|fold| BlockKind::Fold { id, fold });
    }
    None
}

/// Parses a closed `fold` fence body. Empty or blank-only bodies are malformed (`None`) and stay
/// in the Markdown stream as ordinary fenced code blocks.
fn parse_fold(inner: &str) -> Option<FoldBlock> {
    let lines: Vec<&str> = source_lines(inner)
        .into_iter()
        .map(|line| line.text)
        .collect();
    let body = trim_body(&lines);
    let summary = body.lines().next()?.trim();
    if summary.is_empty() {
        return None;
    }
    Some(FoldBlock {
        summary: summary.to_owned(),
        body,
    })
}

fn parse_tabs(inner: &str) -> Option<TabsBlock> {
    let mut sections: Vec<TabsSection> = Vec::new();
    let mut title: Option<String> = None;
    let mut body: Vec<&str> = Vec::new();
    let mut nested_fence: Option<(u8, usize)> = None;

    for SourceLine { text: line, .. } in source_lines(inner) {
        if let Some((marker, len)) = nested_fence {
            if is_closing_fence(line, marker, len) {
                nested_fence = None;
            }
            push_body_line(&mut title, &mut body, line)?;
            continue;
        }
        if let Some(open) = opening_fence(line) {
            if title.is_none() {
                return None;
            }
            nested_fence = Some((open.marker, open.len));
            body.push(line);
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            let heading = rest.trim();
            if !heading.is_empty() {
                if let Some(previous) = title.take() {
                    sections.push(TabsSection {
                        title: previous,
                        body: trim_body(&body),
                    });
                    body.clear();
                }
                title = Some(heading.to_owned());
                continue;
            }
        }
        push_body_line(&mut title, &mut body, line)?;
    }

    let title = title?;
    sections.push(TabsSection {
        title,
        body: trim_body(&body),
    });
    Some(TabsBlock { sections })
}

fn push_body_line<'a>(
    title: &mut Option<String>,
    body: &mut Vec<&'a str>,
    line: &'a str,
) -> Option<()> {
    if title.is_none() {
        // Blank lines may precede the first `## ` heading; anything else is not a tabs block.
        return line.trim().is_empty().then_some(());
    }
    body.push(line);
    Some(())
}

fn trim_body(lines: &[&str]) -> String {
    let start = lines
        .iter()
        .position(|line| !line.trim().is_empty())
        .unwrap_or(lines.len());
    let end = lines[start..]
        .iter()
        .rposition(|line| !line.trim().is_empty())
        .map_or(start, |last| start + last + 1);
    lines[start..end].join("\n")
}

struct SourceLine<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

/// Lines with byte offsets; `text` excludes the line's `\n` (and optional `\r`).
fn source_lines(source: &str) -> Vec<SourceLine<'_>> {
    let mut lines = Vec::new();
    let mut offset = 0usize;
    for raw in source.split_inclusive('\n') {
        let start = offset;
        offset += raw.len();
        let text = raw.strip_suffix('\n').unwrap_or(raw);
        let text = text.strip_suffix('\r').unwrap_or(text);
        lines.push(SourceLine {
            start,
            end: offset,
            text,
        });
    }
    lines
}

struct OpeningFence<'a> {
    marker: u8,
    len: usize,
    info: &'a str,
}

/// CommonMark opening fence: up to 3 leading spaces, a run of 3+ backticks or tildes, then the
/// info string. Backtick fence info strings may not contain backticks.
fn opening_fence(line: &str) -> Option<OpeningFence<'_>> {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let marker = *rest.as_bytes().first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let len = rest.bytes().take_while(|&b| b == marker).count();
    if len < 3 {
        return None;
    }
    let info = &rest[len..];
    if marker == b'`' && info.contains('`') {
        return None;
    }
    Some(OpeningFence { marker, len, info })
}

/// CommonMark closing fence: up to 3 leading spaces, at least as many markers as the opening
/// fence, and only whitespace after them.
fn is_closing_fence(line: &str, marker: u8, len: usize) -> bool {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return false;
    }
    let rest = &line[indent..];
    let run = rest.bytes().take_while(|&b| b == marker).count();
    run >= len
        && rest.as_bytes()[run..]
            .iter()
            .all(|&b| b == b' ' || b == b'\t')
}
