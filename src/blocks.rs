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
//! - A custom fence must be closed before EOF. Unclosed fences, unknown info strings, trailing
//!   tokens after `tabs`/`fold`, and malformed `tabs`/`fold` bodies stay inside the surrounding
//!   Markdown chunk, so the built-in renderer displays them as ordinary fenced code blocks
//!   (graceful degradation).
//! - Outside a custom fence, the closing fence is the first standard CommonMark closing fence.
//!   Inside a `tabs` or `fold` fence, nested standard fenced code blocks (including fences with
//!   the same marker and length as the outer fence) are skipped as body content, so a normal
//!   ```rust block inside a ```tabs block does not prematurely close the outer custom block.
//! - `tabs` is matched only when the whole trimmed info string is `tabs` (ASCII case-insensitive;
//!   surrounding whitespace allowed, trailing tokens rejected). Its body is split on lines that
//!   start exactly with `## ` at the first column of the fence body (outside nested fenced code
//!   blocks). Each heading needs a non-blank title, at least one section is required, and any
//!   non-blank content before the first `## ` heading makes the block malformed. The title becomes
//!   the pill label; the remaining lines of the section are the body, rendered as standard
//!   Markdown. `###` and deeper headings remain ordinary Markdown inside the body.
//! - `fold` is matched only when the whole trimmed info string is `fold` (ASCII case-insensitive;
//!   surrounding whitespace allowed, trailing tokens rejected) and requires a closed fence. Its
//!   body must contain at least one non-blank line; leading and trailing blank lines are trimmed.
//!   The first remaining line (trimmed) is the collapsed summary and the full trimmed body
//!   (including that first line) is the expanded Markdown content. An empty or blank-only body is
//!   malformed, and unclosed / malformed fences stay inside the surrounding Markdown chunk so the
//!   built-in renderer shows them as ordinary fenced code blocks.
//! - Enhanced code blocks are matched on an info string of the form
//!   `<language> [title="<filename>"] [{N,M}]` (ASCII whitespace separated, `title=` and the
//!   brace list each optional and allowed in either order, at most once each; at least one of
//!   the two must be present). The language is the unquoted first word, `title="..."` carries
//!   a non-empty quoted filename with no embedded quote (no escapes), and `{N,M}` is a
//!   comma-separated list of positive decimal 1-based line numbers with optional whitespace
//!   around the numbers. A plain fence with only a language (no title or braces) stays on the
//!   standard Markdown path. An unterminated/empty/malformed title, an unterminated/empty/
//!   non-positive/non-numeric/duplicate brace list, or any unknown trailing token makes the
//!   whole fence fall back to an ordinary fenced code block in the Markdown stream. A valid
//!   metadata fence whose language has no built-in syntax lexer still renders as an enhanced
//!   block (title, language tag and highlighted rows) but without syntax colours. Out-of-range
//!   line numbers are ignored at render time.
//!
//! Adding another custom kind only needs a new `BlockKind` variant and a branch in
//! [`custom_block`]; the fence scanner, closed-fence check, source slicing and Markdown
//! chunking stay unchanged. The surrounding Markdown remains one contiguous slice either side
//! of a custom block, so custom blocks never alter source bytes.

use std::collections::HashMap;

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
    /// An enhanced code fence (`<lang> title="..." {N,M}`).
    Code {
        /// Ordinal among custom blocks in the document; keys per-block elements.
        id: usize,
        /// Parsed code block metadata and body.
        code: CodeBlock,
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

/// Parsed body and metadata of an enhanced code fence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeBlock {
    /// Fence language word as written (first info-string word).
    pub language: String,
    /// Filename from `title="..."`, when present.
    pub title: Option<String>,
    /// Sorted, deduplicated 1-based line numbers from `{N,M}`; empty when omitted.
    pub highlighted_lines: Vec<usize>,
    /// Code body without the final trailing newline; lines joined with `\n`.
    pub code: String,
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

/// Block view: the ordered blocks recognised in an open document's source together with their
/// per-block view state (selected tab, expanded fold).
#[derive(Default)]
pub struct BlockView {
    /// Last source synchronised into this view; `None` before the first sync.
    synced_source: Option<String>,
    blocks: Vec<Block>,
    shape: Vec<CustomKind>,
    active_tabs: HashMap<usize, usize>,
    expanded_folds: HashMap<usize, bool>,
}

impl BlockView {
    /// Synchronises the block view with `source`. An identical source is a no-op; a changed
    /// source is re-parsed once. If the custom-block kind sequence changed, per-block view state
    /// is cleared so it cannot migrate to another block; otherwise it is preserved.
    pub fn sync(&mut self, source: &str) {
        if self.synced_source.as_deref() == Some(source) {
            return;
        }
        let blocks = parse(source);
        let shape = custom_shape(&blocks);
        if shape != self.shape {
            self.active_tabs.clear();
            self.expanded_folds.clear();
        }
        self.shape = shape;
        self.blocks = blocks;
        self.synced_source = Some(source.to_owned());
    }

    /// Ordered blocks recognised in the last synced source.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Selected tab index of the `tabs` block with custom-block id `id`; defaults to the first.
    pub fn active_tab(&self, id: usize) -> usize {
        self.active_tabs.get(&id).copied().unwrap_or(0)
    }

    /// Records the selected tab of a `tabs` block (pure view state; `source` is untouched).
    pub fn select_tab(&mut self, id: usize, tab: usize) {
        self.active_tabs.insert(id, tab);
    }

    /// Whether the `fold` block with custom-block id `id` is expanded; defaults to collapsed.
    pub fn fold_expanded(&self, id: usize) -> bool {
        self.expanded_folds.get(&id).copied().unwrap_or(false)
    }

    /// Toggles the expanded/collapsed UI state of a `fold` block (never edits `source`).
    pub fn toggle_fold(&mut self, id: usize) {
        let expanded = !self.fold_expanded(id);
        self.expanded_folds.insert(id, expanded);
    }
}

/// Kind of a recognised custom block, without its payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CustomKind {
    Tabs,
    Fold,
    Code,
}

/// Ordered sequence of custom-block kinds in `blocks`. Used to detect when editing inserts,
/// removes or reorders custom blocks so per-block UI state does not migrate to another block.
fn custom_shape(blocks: &[Block]) -> Vec<CustomKind> {
    blocks
        .iter()
        .filter_map(|block| match block.kind {
            BlockKind::Markdown(_) => None,
            BlockKind::Tabs { .. } => Some(CustomKind::Tabs),
            BlockKind::Fold { .. } => Some(CustomKind::Fold),
            BlockKind::Code { .. } => Some(CustomKind::Code),
        })
        .collect()
}

/// Splits `source` into ordered blocks. When no custom fence is recognised the whole source is
/// returned as one `Markdown` block, so plain documents render exactly as before.
fn parse(source: &str) -> Vec<Block> {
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
        let Some(close) = find_closing_fence(&lines, i, &open) else {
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

/// Dispatches a closed top-level fence by its info string. `tabs` and `fold` require the whole
/// trimmed info string to be exactly that word (ASCII case-insensitive; trailing tokens are
/// rejected). Returning `None` keeps the fence inside the surrounding Markdown chunk (unknown or
/// malformed → code-block fallback).
fn custom_block(info: &str, inner: &str, id: usize) -> Option<BlockKind> {
    let info = info.trim();
    if info.eq_ignore_ascii_case("tabs") {
        return parse_tabs(inner).map(|tabs| BlockKind::Tabs { id, tabs });
    }
    if info.eq_ignore_ascii_case("fold") {
        return parse_fold(inner).map(|fold| BlockKind::Fold { id, fold });
    }
    parse_code(info, inner).map(|code| BlockKind::Code { id, code })
}

/// True for the two custom block info strings whose bodies may contain standard fenced code
/// blocks (including same-length fences) that must not close the outer custom fence.
fn is_tabs_or_fold(info: &str) -> bool {
    let info = info.trim();
    info.eq_ignore_ascii_case("tabs") || info.eq_ignore_ascii_case("fold")
}

/// Finds the closing line of the fence opened at `open_line`. For `tabs`/`fold` fences, nested
/// opening fences inside the body are tracked so their closing fence closes the nested block, not
/// the outer custom block. Other fences use plain CommonMark closing-fence scanning.
fn find_closing_fence(
    lines: &[SourceLine<'_>],
    open_line: usize,
    open: &OpeningFence<'_>,
) -> Option<usize> {
    let track_nested = is_tabs_or_fold(open.info);
    let mut nested: Option<(u8, usize)> = None;
    for (offset, line) in lines.iter().enumerate().skip(open_line + 1) {
        if let Some((marker, len)) = nested {
            if is_closing_fence(line.text, marker, len) {
                nested = None;
            }
            continue;
        }
        if is_closing_fence(line.text, open.marker, open.len) {
            return Some(offset);
        }
        if track_nested && let Some(inner) = opening_fence(line.text) {
            nested = Some((inner.marker, inner.len));
        }
    }
    None
}

/// Parses an enhanced code fence info string and its body. Returns `None` for plain language-only
/// fences and for any malformed metadata, keeping the fence on the standard Markdown path.
fn parse_code(info: &str, inner: &str) -> Option<CodeBlock> {
    let rest = info.trim_start();
    let lang_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let language = &rest[..lang_end];
    if language.is_empty()
        || language
            .chars()
            .any(|c| matches!(c, '"' | '{' | '}' | '=') || c.is_control())
    {
        return None;
    }
    let mut rest = rest[lang_end..].trim_start();
    if rest.is_empty() {
        return None;
    }

    let mut title: Option<String> = None;
    let mut highlighted_lines: Option<Vec<usize>> = None;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("title=") {
            if title.is_some() {
                return None;
            }
            let after = after.strip_prefix('"')?;
            let end = after.find('"')?;
            let value = &after[..end];
            if value.trim().is_empty() || value.chars().any(char::is_control) {
                return None;
            }
            title = Some(value.to_owned());
            rest = &after[end + 1..];
        } else {
            let after = rest.strip_prefix('{')?;
            if highlighted_lines.is_some() {
                return None;
            }
            let end = after.find('}')?;
            highlighted_lines = Some(parse_line_list(&after[..end])?);
            rest = &after[end + 1..];
        }
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return None;
        }
        rest = rest.trim_start();
    }
    if title.is_none() && highlighted_lines.is_none() {
        return None;
    }

    let lines = source_lines(inner);
    let code = lines
        .iter()
        .map(|line| line.text)
        .collect::<Vec<_>>()
        .join("\n");
    Some(CodeBlock {
        language: language.to_owned(),
        title,
        highlighted_lines: highlighted_lines.unwrap_or_default(),
        code,
    })
}

/// Parses `{N,M}` contents into sorted, deduplicated positive line numbers.
fn parse_line_list(body: &str) -> Option<Vec<usize>> {
    if body.trim().is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    for item in body.split(',') {
        let item = item.trim();
        if item.is_empty() || !item.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if item.bytes().all(|b| b == b'0') {
            return None;
        }
        // A positive integer too large for usize can never match a code line: ignore it like any
        // other out-of-range line number instead of rejecting the fence.
        if let Ok(line) = item.parse::<usize>() {
            lines.push(line);
        }
    }
    lines.sort_unstable();
    lines.dedup();
    (!lines.is_empty()).then_some(lines)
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
            title.as_ref()?;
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
