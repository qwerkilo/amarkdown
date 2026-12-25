//! Block pipeline: splits a document's Markdown source into an ordered block sequence.
//!
//! Standard Markdown runs are passed verbatim (still slices of the original `source`) to Rune
//! kit's built-in `Markdown` component. Recognised custom blocks are isolated as their own blocks
//! and rendered by app-owned Rune elements so they can read and update UI state (for example the
//! selected tab of a `tabs` block) without touching `source`.
//!
//! - Content tabs use standalone HTML comment delimiters `<!-- tabs -->` and `<!-- /tabs -->`
//!   (trimmed compare; case-sensitive). Inside the group, top-level ATX headings (any level 1–6,
//!   up to 3 leading spaces) whose text starts with `| `, `|\t`, `\| ` or `\|\t` open a tab; the
//!   prefix is stripped for the pill label. Headings inside fenced code blocks, blockquotes and
//!   lists never split tabs. Content before the first tab heading is a preamble rendered as
//!   ordinary Markdown above the tabs. Complete nested `<!-- tabs -->`…`<!-- /tabs -->` groups
//!   stay inside the current tab body at the Markdown level (not interactive). A group without
//!   any marked heading, or an unclosed opener, stays on the built-in Markdown path.
//! - Fold blocks start with `<!-- fold -->` (collapsed by default) or `<!-- fold open -->`
//!   (expanded by default) and end with `<!-- /fold -->`. After optional blank lines, the first
//!   non-blank body line must be an ATX heading or a standalone bold paragraph (`**…**` / `__…__`)
//!   whose text becomes the summary; the remaining lines are the expanded Markdown body.
//!   Unclosed or unrecognised groups stay on the built-in Markdown path.
//! - Enhanced code blocks are top-level fenced code blocks whose info string is a language
//!   followed by metadata attributes in any order, each at most once: `title="<filename>"`,
//!   `{<line-selection>}` and `max-lines=<N>|none`; at least one attribute is required. Line
//!   selections accept comma-separated single positive lines and inclusive `a-b` ranges (trimmed
//!   around comma items, `a <= b`), stored as merged compact ranges clamped to the code line
//!   count. `max-lines=N` clips the rendered card to the first `N` code lines with an
//!   expand/collapse toggle when the code is longer; `max-lines=none` always shows full content.
//!   Plain language-only fences and malformed metadata stay on the built-in Markdown path. Old
//!   `tabs` / `fold` info-string fences are ordinary fenced code blocks now.
//! - Markers inside fenced code blocks never trigger blocks. Unclosed fences keep the remainder
//!   of the source in the surrounding Markdown chunk. Source bytes are never rewritten.

use std::collections::HashMap;

/// Content-tabs opener delimiter (trimmed line compare, case-sensitive).
const TABS_OPEN: &str = "<!-- tabs -->";
/// Content-tabs closer delimiter.
const TABS_CLOSE: &str = "<!-- /tabs -->";
/// Fold opener delimiter: collapsed by default.
const FOLD_OPEN: &str = "<!-- fold -->";
/// Fold opener delimiter: expanded by default.
const FOLD_OPEN_EXPANDED: &str = "<!-- fold open -->";
/// Fold closer delimiter.
const FOLD_CLOSE: &str = "<!-- /fold -->";

/// One item of the ordered render pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
}

/// A rendered unit: either standard Markdown text or a recognised custom block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// Verbatim slice of `source` rendered by Rune kit's built-in `Markdown` component.
    Markdown(String),
    /// A `<!-- tabs -->`…`<!-- /tabs -->` content-tabs group.
    Tabs {
        /// Ordinal among custom blocks in the document; keys per-block UI state.
        id: usize,
        /// Parsed preamble and tab sections in source order.
        tabs: TabsBlock,
    },
    /// A `<!-- fold -->` / `<!-- fold open -->`…`<!-- /fold -->` fold group.
    Fold {
        /// Ordinal among custom blocks in the document; keys per-block UI state.
        id: usize,
        /// Parsed summary, body and default state of the fold.
        fold: FoldBlock,
    },
    /// An enhanced code fence (`<lang> title="..." {N,M} max-lines=N|none`).
    Code {
        /// Ordinal among custom blocks in the document; keys per-block elements.
        id: usize,
        /// Parsed code block metadata and body.
        code: CodeBlock,
    },
}

/// Parsed body of a fold group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldBlock {
    /// Trimmed summary text (ATX heading marks or standalone bold wrappers stripped), shown as
    /// the collapsed one-line summary.
    pub summary: String,
    /// Remaining lines after the summary (leading/trailing blank lines trimmed), rendered as
    /// standard Markdown when expanded.
    pub body: String,
    /// Default state from the opener: `true` for `<!-- fold open -->`, `false` for `<!-- fold -->`.
    pub open: bool,
}

/// A compact inclusive 1-based line range from an enhanced code block's `{…}` selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LineRange {
    /// First highlighted line (inclusive, 1-based).
    pub start: usize,
    /// Last highlighted line (inclusive, 1-based).
    pub end: usize,
}

impl LineRange {
    /// True when `line` (1-based) falls inside this range.
    pub fn contains(&self, line: usize) -> bool {
        self.start <= line && line <= self.end
    }
}

/// Parsed body and metadata of an enhanced code fence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeBlock {
    /// Fence language word as written (first info-string word).
    pub language: String,
    /// Filename from `title="..."`, when present.
    pub title: Option<String>,
    /// Sorted, merged, deduplicated 1-based line ranges from `{…}`; empty when omitted.
    pub highlighted_lines: Vec<LineRange>,
    /// Maximum rendered code lines (`max-lines=N`), or `None` for `max-lines=none` / omitted.
    pub max_lines: Option<usize>,
    /// Code body without the final trailing newline; lines joined with `\n`.
    pub code: String,
}

impl CodeBlock {
    /// True when 1-based `line` is covered by this block's `{…}` highlight selection.
    pub fn is_highlighted(&self, line: usize) -> bool {
        self.highlighted_lines
            .iter()
            .any(|range| range.contains(line))
    }
}

/// Parsed body of a content-tabs group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsBlock {
    /// Content before the first marked heading (blank lines trimmed), rendered as Markdown above
    /// the tab pills; empty when the group starts directly with a marked heading.
    pub preamble: String,
    pub sections: Vec<TabsSection>,
}

/// One marked-heading section of a content-tabs group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabsSection {
    /// Trimmed heading text with the leading `|` marker stripped, shown as the pill label.
    pub title: String,
    /// Remaining lines of the section, rendered as standard Markdown.
    pub body: String,
}

/// Block view: the ordered blocks recognised in an open document's source together with their
/// per-block view state (selected tab, expanded fold, expanded clipped code block).
#[derive(Default)]
pub struct BlockView {
    /// Last source synchronised into this view; `None` before the first sync.
    synced_source: Option<String>,
    blocks: Vec<Block>,
    shape: Vec<CustomKind>,
    active_tabs: HashMap<usize, usize>,
    expanded_folds: HashMap<usize, bool>,
    fold_defaults: HashMap<usize, bool>,
    expanded_code: HashMap<usize, bool>,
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
            self.expanded_code.clear();
        }
        self.shape = shape;
        self.fold_defaults.clear();
        for block in &blocks {
            if let BlockKind::Fold { id, fold } = &block.kind {
                self.fold_defaults.insert(*id, fold.open);
            }
        }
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

    /// Whether the `fold` block with custom-block id `id` is expanded: the user's toggle
    /// override when present, else the block's parsed default (`<!-- fold open -->` or collapsed).
    pub fn fold_expanded(&self, id: usize) -> bool {
        self.expanded_folds
            .get(&id)
            .copied()
            .or_else(|| self.fold_defaults.get(&id).copied())
            .unwrap_or(false)
    }

    /// Toggles the expanded/collapsed UI state of a `fold` block (never edits `source`).
    pub fn toggle_fold(&mut self, id: usize) {
        let expanded = !self.fold_expanded(id);
        self.expanded_folds.insert(id, expanded);
    }

    /// Whether the enhanced code block with id `id` has been expanded past its `max-lines`
    /// clip. Defaults to clipped/collapsed.
    pub fn code_expanded(&self, id: usize) -> bool {
        self.expanded_code.get(&id).copied().unwrap_or(false)
    }

    /// Toggles the expanded/collapsed UI state of a clipped enhanced code block.
    pub fn toggle_code(&mut self, id: usize) {
        let expanded = !self.code_expanded(id);
        self.expanded_code.insert(id, expanded);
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

/// Splits `source` into ordered blocks. When no custom block is recognised the whole source is
/// returned as one `Markdown` block, so plain documents render exactly as before.
fn parse(source: &str) -> Vec<Block> {
    let lines = source_lines(source);
    let mut blocks = Vec::new();
    let mut markdown_start = 0usize;
    let mut custom_id = 0usize;
    let mut i = 0usize;

    while i < lines.len() {
        if let Some(open) = opening_fence(lines[i].text) {
            let Some(close) = find_closing_fence(&lines, i, &open) else {
                // Unclosed fence: everything from here on stays in the standard Markdown chunk.
                break;
            };
            let inner = &source[lines[i].end..lines[close].start];
            if let Some(kind) = custom_block(open.info, inner, custom_id) {
                push_markdown_chunk(&source[markdown_start..lines[i].start], &mut blocks);
                blocks.push(Block { kind });
                custom_id += 1;
                markdown_start = lines[close].end;
            }
            i = close + 1;
            continue;
        }

        let trimmed = lines[i].text.trim();
        if trimmed == TABS_OPEN {
            let Some(close) = find_tabs_closer(&lines, i) else {
                // Unclosed group: the remainder stays ordinary Markdown (comments are hidden by
                // the built-in renderer; headings and body stay readable).
                break;
            };
            if let Some(tabs) = parse_tabs(&lines[i + 1..close]) {
                push_markdown_chunk(&source[markdown_start..lines[i].start], &mut blocks);
                blocks.push(Block {
                    kind: BlockKind::Tabs {
                        id: custom_id,
                        tabs,
                    },
                });
                custom_id += 1;
                markdown_start = lines[close].end;
            }
            i = close + 1;
            continue;
        }
        if trimmed == FOLD_OPEN || trimmed == FOLD_OPEN_EXPANDED {
            let Some(close) = find_fold_closer(&lines, i) else {
                break;
            };
            let open = trimmed == FOLD_OPEN_EXPANDED;
            if let Some(fold) = parse_fold(&lines[i + 1..close], open) {
                push_markdown_chunk(&source[markdown_start..lines[i].start], &mut blocks);
                blocks.push(Block {
                    kind: BlockKind::Fold {
                        id: custom_id,
                        fold,
                    },
                });
                custom_id += 1;
                markdown_start = lines[close].end;
            }
            i = close + 1;
            continue;
        }
        i += 1;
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

fn push_markdown_chunk(text: &str, blocks: &mut Vec<Block>) {
    if !text.trim().is_empty() {
        blocks.push(Block {
            kind: BlockKind::Markdown(text.to_owned()),
        });
    }
}

/// Dispatches a closed top-level fence by its info string. Only enhanced code blocks are
/// recognised; every other fence (including old `tabs` / `fold` fences) stays in the surrounding
/// Markdown chunk as an ordinary fenced code block.
fn custom_block(info: &str, inner: &str, id: usize) -> Option<BlockKind> {
    parse_code(info, inner).map(|code| BlockKind::Code { id, code })
}

/// Finds the CommonMark closing fence for the fence opened at `open_line`.
fn find_closing_fence(
    lines: &[SourceLine<'_>],
    open_line: usize,
    open: &OpeningFence<'_>,
) -> Option<usize> {
    for (offset, line) in lines.iter().enumerate().skip(open_line + 1) {
        if is_closing_fence(line.text, open.marker, open.len) {
            return Some(offset);
        }
    }
    None
}

/// Finds the matching `<!-- /tabs -->` closer for the opener at `open_line`, skipping fenced code
/// blocks and complete nested `<!-- tabs -->` groups. A nested opener without a closer makes the
/// outer scan run past its own closer (returning `None`), which degrades the outer group to
/// ordinary Markdown.
fn find_tabs_closer(lines: &[SourceLine<'_>], open_line: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut fence: Option<(u8, usize)> = None;
    for (offset, line) in lines.iter().enumerate().skip(open_line + 1) {
        let text = line.text;
        if let Some((marker, len)) = fence {
            if is_closing_fence(text, marker, len) {
                fence = None;
            }
            continue;
        }
        if let Some(open) = opening_fence(text) {
            fence = Some((open.marker, open.len));
            continue;
        }
        let trimmed = text.trim();
        if trimmed == TABS_OPEN {
            depth += 1;
        } else if trimmed == TABS_CLOSE {
            if depth == 0 {
                return Some(offset);
            }
            depth -= 1;
        }
    }
    None
}

/// Finds the first `<!-- /fold -->` closer for the opener at `open_line`, skipping fenced code
/// blocks.
fn find_fold_closer(lines: &[SourceLine<'_>], open_line: usize) -> Option<usize> {
    let mut fence: Option<(u8, usize)> = None;
    for (offset, line) in lines.iter().enumerate().skip(open_line + 1) {
        let text = line.text;
        if let Some((marker, len)) = fence {
            if is_closing_fence(text, marker, len) {
                fence = None;
            }
            continue;
        }
        if let Some(open) = opening_fence(text) {
            fence = Some((open.marker, open.len));
            continue;
        }
        if text.trim() == FOLD_CLOSE {
            return Some(offset);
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
    let mut selected: Option<Vec<(usize, usize)>> = None;
    let mut max_lines: Option<Option<usize>> = None;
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
        } else if let Some(after) = rest.strip_prefix('{') {
            if selected.is_some() {
                return None;
            }
            let end = after.find('}')?;
            selected = Some(parse_line_selection(&after[..end])?);
            rest = &after[end + 1..];
        } else {
            let after = rest.strip_prefix("max-lines=")?;
            if max_lines.is_some() {
                return None;
            }
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            let value = &after[..end];
            max_lines = Some(if value == "none" {
                None
            } else {
                Some(parse_positive_usize(value)?)
            });
            rest = &after[end..];
        }
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return None;
        }
        rest = rest.trim_start();
    }
    if title.is_none() && selected.is_none() && max_lines.is_none() {
        return None;
    }

    let lines = source_lines(inner);
    let code = lines
        .iter()
        .map(|line| line.text)
        .collect::<Vec<_>>()
        .join("\n");
    let line_count = if code.is_empty() { 0 } else { lines.len() };
    let highlighted_lines = selected
        .map(|ranges| clamp_ranges(ranges, line_count))
        .unwrap_or_default();
    Some(CodeBlock {
        language: language.to_owned(),
        title,
        highlighted_lines,
        max_lines: max_lines.flatten(),
        code,
    })
}

/// Parses one positive decimal token (`max-lines=<N>`).
fn parse_positive_usize(value: &str) -> Option<usize> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: usize = value.parse().ok()?;
    (n > 0).then_some(n)
}

/// A syntactically valid positive decimal line selector value; values beyond `usize` stay valid
/// selectors (they simply never match a code line).
#[derive(Clone, Copy)]
enum Decimal {
    Finite(usize),
    Overflow,
}

fn parse_positive_decimal(s: &str) -> Option<Decimal> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if s.bytes().all(|b| b == b'0') {
        return None;
    }
    Some(match s.trim_start_matches('0').parse::<usize>() {
        Ok(n) => Decimal::Finite(n),
        Err(_) => Decimal::Overflow,
    })
}

/// Numeric comparison of two validated positive decimal digit strings.
fn decimal_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let a = a.trim_start_matches('0');
    let b = b.trim_start_matches('0');
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}

/// Parses `{...}` line-selection contents into raw inclusive ranges (not yet clamped/merged).
fn parse_line_selection(body: &str) -> Option<Vec<(usize, usize)>> {
    if body.trim().is_empty() {
        return None;
    }
    let mut ranges = Vec::new();
    for item in body.split(',') {
        let item = item.trim();
        if item.is_empty() {
            return None;
        }
        if let Some((start, end)) = item.split_once('-') {
            let start_val = parse_positive_decimal(start)?;
            let end_val = parse_positive_decimal(end)?;
            if decimal_cmp(start, end) == std::cmp::Ordering::Greater {
                return None;
            }
            let range = match (start_val, end_val) {
                (Decimal::Finite(a), Decimal::Finite(b)) => (a, b),
                (Decimal::Finite(a), Decimal::Overflow) => (a, usize::MAX),
                (Decimal::Overflow, Decimal::Finite(_)) => return None,
                (Decimal::Overflow, Decimal::Overflow) => (usize::MAX, usize::MAX),
            };
            ranges.push(range);
        } else {
            let range = match parse_positive_decimal(item)? {
                Decimal::Finite(n) => (n, n),
                Decimal::Overflow => (usize::MAX, usize::MAX),
            };
            ranges.push(range);
        }
    }
    (!ranges.is_empty()).then_some(ranges)
}

/// Clamps selected ranges to `line_count`, merges overlapping/adjacent ranges and sorts them.
fn clamp_ranges(mut ranges: Vec<(usize, usize)>, line_count: usize) -> Vec<LineRange> {
    ranges.retain(|&(start, _)| start <= line_count);
    ranges.sort_unstable();
    let mut merged: Vec<LineRange> = Vec::new();
    for (start, end) in ranges {
        let end = end.min(line_count);
        if let Some(last) = merged.last_mut()
            && start <= last.end.saturating_add(1)
        {
            last.end = last.end.max(end);
            continue;
        }
        merged.push(LineRange { start, end });
    }
    merged
}

/// Parses a closed `fold` group body. After optional blank lines, the first non-blank line must
/// be an ATX heading or standalone bold paragraph; it becomes the summary (markers stripped) and
/// the remaining lines become the expanded Markdown body.
fn parse_fold(lines: &[SourceLine<'_>], open: bool) -> Option<FoldBlock> {
    let raw: Vec<&str> = lines.iter().map(|line| line.text).collect();
    let first = raw.iter().position(|line| !line.trim().is_empty())?;
    let summary = parse_fold_summary(raw[first])?;
    let body = trim_body(&raw[first + 1..]);
    Some(FoldBlock {
        summary,
        body,
        open,
    })
}

fn parse_fold_summary(line: &str) -> Option<String> {
    if let Some(content) = atx_heading_content(line) {
        let summary = content.trim();
        return (!summary.is_empty()).then(|| summary.to_owned());
    }
    let trimmed = line.trim();
    let inner = trimmed
        .strip_prefix("**")
        .and_then(|rest| rest.strip_suffix("**"))
        .or_else(|| {
            trimmed
                .strip_prefix("__")
                .and_then(|rest| rest.strip_suffix("__"))
        })?;
    let summary = inner.trim();
    (!summary.is_empty()).then(|| summary.to_owned())
}

/// Parses a `<!-- tabs -->`…`<!-- /tabs -->` body into preamble and sections. Returns `None` when
/// no marked heading opens a tab (the group falls back to ordinary Markdown).
fn parse_tabs(lines: &[SourceLine<'_>]) -> Option<TabsBlock> {
    let mut sections: Vec<TabsSection> = Vec::new();
    let mut preamble = String::new();
    let mut title: Option<String> = None;
    let mut body: Vec<&str> = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut index = 0usize;

    while index < lines.len() {
        let line = lines[index].text;
        if let Some((marker, len)) = fence {
            body.push(line);
            if is_closing_fence(line, marker, len) {
                fence = None;
            }
            index += 1;
            continue;
        }
        if let Some(open) = opening_fence(line) {
            body.push(line);
            fence = Some((open.marker, open.len));
            index += 1;
            continue;
        }
        if line.trim() == TABS_OPEN
            && let Some(close) = find_tabs_closer(lines, index)
        {
            // Nested complete tabs groups stay as Markdown inside the current preamble/section.
            for nested in &lines[index..=close] {
                body.push(nested.text);
            }
            index = close + 1;
            continue;
        }
        if let Some(label) = parse_tab_heading(line) {
            if let Some(previous) = title.take() {
                sections.push(TabsSection {
                    title: previous,
                    body: trim_body(&body),
                });
            } else {
                preamble = trim_body(&body);
            }
            body.clear();
            title = Some(label);
            index += 1;
            continue;
        }
        body.push(line);
        index += 1;
    }

    let title = title?;
    sections.push(TabsSection {
        title,
        body: trim_body(&body),
    });
    Some(TabsBlock { preamble, sections })
}

/// Returns the trimmed content of an ATX heading line (1–6 `#`, up to 3 leading spaces, required
/// space/tab after the `#` run); `None` for non-heading lines.
fn atx_heading_content(line: &str) -> Option<&str> {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let hashes = rest.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let after = &rest[hashes..];
    let first = *after.as_bytes().first()?;
    if first != b' ' && first != b'\t' {
        return None;
    }
    Some(after.trim())
}

/// Parses a tab-opening heading: the heading content must start with `| `, `|\t`, `\| ` or
/// `\|\t`; the marker and one following space/tab are stripped and the label is trimmed.
fn parse_tab_heading(line: &str) -> Option<String> {
    let content = atx_heading_content(line)?;
    let label = content
        .strip_prefix("| ")
        .or_else(|| content.strip_prefix("|\t"))
        .or_else(|| content.strip_prefix("\\| "))
        .or_else(|| content.strip_prefix("\\|\t"))?;
    Some(label.trim().to_owned())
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
