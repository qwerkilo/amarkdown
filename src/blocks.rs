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
use std::ops::Range;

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
    /// Exact byte range of this block in the open document source (for custom blocks, from the
    /// opening delimiter/fence through the closing delimiter/fence end).
    pub range: Range<usize>,
    pub kind: BlockKind,
}

/// A rendered unit: either standard Markdown text, a recognised `[TOC]` block, or a custom block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// Verbatim slice of `source` (starting at `start`) rendered by Rune kit's built-in
    /// `Markdown` component.
    Markdown { start: usize, text: String },
    /// A standalone top-level `[TOC]` paragraph, rendered as a stateless outline list (and as an
    /// editable standard instant-preview block with an inline `[TOC]` source editor).
    Toc,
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

    fn count_code_lines(code: &str) -> usize {
        if code.is_empty() {
            0
        } else {
            code.split('\n').count()
        }
    }

    /// Number of code body lines (0 for an empty body).
    pub fn line_count(&self) -> usize {
        Self::count_code_lines(&self.code)
    }

    /// The `max-lines=N` cap when the body is longer than the cap; `None` when unclipped.
    pub fn clip_at(&self) -> Option<usize> {
        self.max_lines
            .filter(|&max_lines| self.line_count() > max_lines)
    }

    /// Number of code lines visible in the current expanded/collapsed state.
    pub fn visible_line_count(&self, expanded: bool) -> usize {
        let total = self.line_count();
        match self.clip_at() {
            Some(max_lines) if !expanded => max_lines,
            _ => total,
        }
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
        self.blocks = blocks;
        self.synced_source = Some(source.to_owned());
    }

    /// The last source synchronised into this view, when one exists.
    pub(crate) fn synced_source(&self) -> Option<&str> {
        self.synced_source.as_deref()
    }

    /// Applies an ordinary in-text edit to the Markdown block `owner` without reparsing the
    /// document: only that block's text is spliced and every later block's offsets are shifted.
    /// Returns `false` (without mutating) when the edit cannot be applied locally.
    pub(crate) fn apply_incremental(
        &mut self,
        source: &str,
        change: &crate::instant::SourceChange,
        owner: usize,
        old_owner_range: Range<usize>,
    ) -> bool {
        let Some((delta, new_end)) =
            self.incremental_target(source, change, owner, &old_owner_range)
        else {
            return false;
        };
        let replacement = &source[change.new.clone()];
        let relative =
            change.old.start - old_owner_range.start..change.old.end - old_owner_range.start;
        let owner_block = &mut self.blocks[owner];
        let BlockKind::Markdown { start, text } = &mut owner_block.kind else {
            return false;
        };
        if relative.end > text.len() {
            return false;
        }
        text.replace_range(relative, replacement);
        *start = old_owner_range.start;
        owner_block.range = old_owner_range.start..new_end;
        if !self.shift_later_blocks(owner, delta) {
            return false;
        }
        match self.synced_source.as_mut() {
            Some(synced) => synced.replace_range(change.old.clone(), replacement),
            None => self.synced_source = Some(source.to_owned()),
        }
        true
    }

    fn shift_later_blocks(&mut self, owner: usize, delta: isize) -> bool {
        for block in &mut self.blocks[owner + 1..] {
            let Some(new_start) = shift_offset(block.range.start, delta) else {
                return false;
            };
            let Some(new_end) = shift_offset(block.range.end, delta) else {
                return false;
            };
            if let BlockKind::Markdown { start, .. } = &mut block.kind {
                *start = new_start;
            }
            block.range = new_start..new_end;
        }
        true
    }

    fn incremental_target(
        &self,
        source: &str,
        change: &crate::instant::SourceChange,
        owner: usize,
        old_owner_range: &Range<usize>,
    ) -> Option<(isize, usize)> {
        let block = self.blocks.get(owner)?;
        let owner_matches =
            matches!(block.kind, BlockKind::Markdown { .. }) && block.range == *old_owner_range;
        if !owner_matches || !range_inside(&change.old, old_owner_range) {
            return None;
        }
        let delta = edit_delta(change);
        let new_end = shift_offset(old_owner_range.end, delta)?;
        if !valid_block_end(source, old_owner_range.start, new_end) {
            return None;
        }
        self.later_blocks_shiftable(owner, delta)
            .then_some((delta, new_end))
    }

    fn later_blocks_shiftable(&self, owner: usize, delta: isize) -> bool {
        let tail = &self.blocks[owner + 1..];
        match (tail.first(), tail.last()) {
            (Some(first), Some(last)) => {
                shift_offset(first.range.start, delta).is_some()
                    && shift_offset(last.range.end, delta).is_some()
            }
            _ => true,
        }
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
        self.expanded_folds.get(&id).copied().unwrap_or_else(|| {
            self.blocks
                .iter()
                .find_map(|block| match &block.kind {
                    BlockKind::Fold { id: block_id, fold } if *block_id == id => Some(fold.open),
                    _ => None,
                })
                .unwrap_or(false)
        })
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
    Toc,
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
            BlockKind::Markdown { .. } => None,
            BlockKind::Toc => Some(CustomKind::Toc),
            BlockKind::Tabs { .. } => Some(CustomKind::Tabs),
            BlockKind::Fold { .. } => Some(CustomKind::Fold),
            BlockKind::Code { .. } => Some(CustomKind::Code),
        })
        .collect()
}

/// Parsed document body: render blocks plus the top-level Markdown chunk spans.
struct ParsedDocument {
    blocks: Vec<Block>,
    markdown_spans: Vec<Range<usize>>,
}

/// One top-level construct before TOC splitting.
enum ParsedItem {
    Markdown(Range<usize>),
    Block {
        kind: BlockKind,
        range: Range<usize>,
    },
}

/// Splits `source` into ordered blocks. When no custom block is recognised the whole source is
/// returned as one `Markdown` block, so plain documents render exactly as before.
fn parse(source: &str) -> Vec<Block> {
    parse_document(source).blocks
}

/// Byte spans of top-level ordinary Markdown chunks in `source` (excluding recognised custom
/// blocks and standalone `[TOC]` markers). Used by outline extraction.
pub(crate) fn markdown_spans(source: &str) -> Vec<Range<usize>> {
    parse_document(source).markdown_spans
}

fn parse_document(source: &str) -> ParsedDocument {
    let items = scan_items(source);
    build_blocks(source, items)
}

/// One recognised custom construct discovered at line `i`.
enum CustomConstruct {
    Found {
        kind: BlockKind,
        next_i: usize,
        open_start: usize,
        close_end: usize,
    },
    Skip(usize),
    Unclosed,
}

fn scan_items(source: &str) -> Vec<ParsedItem> {
    let lines = source_lines(source);
    let mut items = Vec::new();
    let mut markdown_start = 0usize;
    let mut custom_id = 0usize;
    let mut i = 0usize;

    while i < lines.len() {
        match custom_construct_at(source, &lines, i, custom_id) {
            Some(CustomConstruct::Found {
                kind,
                next_i,
                open_start,
                close_end,
            }) => {
                emit_custom_block(
                    &mut items,
                    source,
                    &mut markdown_start,
                    open_start,
                    close_end,
                    &mut custom_id,
                    kind,
                );
                i = next_i;
            }
            Some(CustomConstruct::Skip(next_i)) => i = next_i,
            Some(CustomConstruct::Unclosed) => break,
            None => i += 1,
        }
    }

    if custom_id == 0 {
        items.push(ParsedItem::Markdown(0..source.len()));
    } else if !source[markdown_start..].trim().is_empty() {
        items.push(ParsedItem::Markdown(markdown_start..source.len()));
    }
    items
}

fn custom_construct_at(
    source: &str,
    lines: &[SourceLine<'_>],
    i: usize,
    custom_id: usize,
) -> Option<CustomConstruct> {
    if let Some(found) = fenced_custom_at(source, lines, i, custom_id) {
        return Some(found);
    }
    comment_custom_at(lines, i, custom_id)
}

fn fenced_custom_at(
    source: &str,
    lines: &[SourceLine<'_>],
    i: usize,
    custom_id: usize,
) -> Option<CustomConstruct> {
    let open = opening_fence(lines[i].text)?;
    let Some(close) = find_closing_fence(lines, i, &open) else {
        // Unclosed fence: everything from here on stays in the standard Markdown chunk.
        return Some(CustomConstruct::Unclosed);
    };
    let inner = &source[lines[i].end..lines[close].start];
    let Some(kind) = custom_block(open.info, inner, custom_id) else {
        return Some(CustomConstruct::Skip(close + 1));
    };
    Some(CustomConstruct::Found {
        kind,
        next_i: close + 1,
        open_start: lines[i].start,
        close_end: lines[close].end,
    })
}

fn comment_custom_at(
    lines: &[SourceLine<'_>],
    i: usize,
    custom_id: usize,
) -> Option<CustomConstruct> {
    let trimmed = lines[i].text.trim();
    if trimmed == TABS_OPEN {
        return tabs_construct_at(lines, i, custom_id);
    }
    if trimmed == FOLD_OPEN || trimmed == FOLD_OPEN_EXPANDED {
        return fold_construct_at(lines, i, custom_id, trimmed == FOLD_OPEN_EXPANDED);
    }
    None
}

fn tabs_construct_at(
    lines: &[SourceLine<'_>],
    i: usize,
    custom_id: usize,
) -> Option<CustomConstruct> {
    let Some(close) = find_tabs_closer(lines, i) else {
        // Unclosed group: the remainder stays ordinary Markdown (comments are hidden by
        // the built-in renderer; headings and body stay readable).
        return Some(CustomConstruct::Unclosed);
    };
    let Some(tabs) = parse_tabs(&lines[i + 1..close]) else {
        return Some(CustomConstruct::Skip(close + 1));
    };
    Some(CustomConstruct::Found {
        kind: BlockKind::Tabs {
            id: custom_id,
            tabs,
        },
        next_i: close + 1,
        open_start: lines[i].start,
        close_end: lines[close].end,
    })
}

fn fold_construct_at(
    lines: &[SourceLine<'_>],
    i: usize,
    custom_id: usize,
    open: bool,
) -> Option<CustomConstruct> {
    let Some(close) = find_fold_closer(lines, i) else {
        return Some(CustomConstruct::Unclosed);
    };
    let Some(fold) = parse_fold(&lines[i + 1..close], open) else {
        return Some(CustomConstruct::Skip(close + 1));
    };
    Some(CustomConstruct::Found {
        kind: BlockKind::Fold {
            id: custom_id,
            fold,
        },
        next_i: close + 1,
        open_start: lines[i].start,
        close_end: lines[close].end,
    })
}

fn build_blocks(source: &str, items: Vec<ParsedItem>) -> ParsedDocument {
    let mut blocks = Vec::new();
    let mut markdown_spans = Vec::new();
    for item in items {
        match item {
            ParsedItem::Block { kind, range } => blocks.push(Block { range, kind }),
            ParsedItem::Markdown(range) => {
                append_markdown_chunks(source, range, &mut blocks, &mut markdown_spans);
            }
        }
    }
    ParsedDocument {
        blocks,
        markdown_spans,
    }
}

fn append_markdown_chunks(
    source: &str,
    range: Range<usize>,
    blocks: &mut Vec<Block>,
    markdown_spans: &mut Vec<Range<usize>>,
) {
    let text = &source[range.clone()];
    let tocs: Vec<(usize, usize)> = scan_top_level_markdown(text, range.start)
        .into_iter()
        .filter_map(|item| match item {
            TopLevelMarkdownItem::TocParagraph { start, end } => Some((start, end)),
            TopLevelMarkdownItem::Heading { .. } => None,
        })
        .collect();
    if tocs.is_empty() {
        blocks.push(Block {
            range: range.clone(),
            kind: BlockKind::Markdown {
                start: range.start,
                text: text.to_owned(),
            },
        });
        markdown_spans.push(range);
        return;
    }
    let mut cursor = range.start;
    for (start, end) in tocs {
        push_markdown_chunk(source, cursor..start, blocks, markdown_spans);
        let trimmed_end = trim_custom_block_end(source, start, end);
        blocks.push(Block {
            range: start..trimmed_end,
            kind: BlockKind::Toc,
        });
        cursor = end;
    }
    push_markdown_chunk(source, cursor..range.end, blocks, markdown_spans);
}

fn push_markdown_chunk(
    source: &str,
    chunk: Range<usize>,
    blocks: &mut Vec<Block>,
    markdown_spans: &mut Vec<Range<usize>>,
) {
    if !source[chunk.clone()].trim().is_empty() {
        blocks.push(Block {
            range: chunk.clone(),
            kind: BlockKind::Markdown {
                start: chunk.start,
                text: source[chunk.clone()].to_owned(),
            },
        });
        markdown_spans.push(chunk);
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_custom_block(
    items: &mut Vec<ParsedItem>,
    source: &str,
    markdown_start: &mut usize,
    open_start: usize,
    close_end: usize,
    next_custom_id: &mut usize,
    kind: BlockKind,
) {
    if !source[*markdown_start..open_start].trim().is_empty() {
        items.push(ParsedItem::Markdown(*markdown_start..open_start));
    }
    items.push(ParsedItem::Block {
        kind,
        range: open_start..trim_custom_block_end(source, open_start, close_end),
    });
    *next_custom_id += 1;
    *markdown_start = close_end;
}

fn range_inside(inner: &Range<usize>, outer: &Range<usize>) -> bool {
    inner.start >= outer.start && inner.end <= outer.end
}

fn edit_delta(change: &crate::instant::SourceChange) -> isize {
    change.new.end.saturating_sub(change.new.start) as isize
        - change.old.end.saturating_sub(change.old.start) as isize
}

fn valid_block_end(source: &str, start: usize, end: usize) -> bool {
    end >= start && end <= source.len() && source.is_char_boundary(end)
}

pub(crate) fn shift_offset(offset: usize, delta: isize) -> Option<usize> {
    if delta >= 0 {
        offset.checked_add(delta as usize)
    } else {
        offset.checked_sub(delta.unsigned_abs())
    }
}

fn trim_custom_block_end(source: &str, open_start: usize, close_end: usize) -> usize {
    let mut range_end = close_end;
    while range_end > open_start
        && matches!(source.as_bytes().get(range_end - 1), Some(b'\n' | b'\r'))
    {
        range_end -= 1;
    }
    range_end
}

/// Standalone paragraph marker recognised as a table-of-contents block.
const TOC_MARKER: &str = "[TOC]";

/// One top-level ordinary-Markdown construct discovered by [`scan_top_level_markdown`].
pub(crate) enum TopLevelMarkdownItem {
    /// A top-level ATX or Setext heading, with raw inline text and its source line offset.
    Heading {
        level: usize,
        text: String,
        offset: usize,
    },
    /// A standalone single-line `[TOC]` paragraph covering `start..end` in the full source.
    TocParagraph { start: usize, end: usize },
}

struct ParagraphState {
    start: usize,
    end: usize,
    lines: Vec<String>,
    /// Every line so far is a link-reference definition, so this paragraph cannot become a
    /// Setext heading or a `[TOC]` marker.
    link_definition: bool,
}

fn finish_paragraph(paragraph: &mut Option<ParagraphState>, items: &mut Vec<TopLevelMarkdownItem>) {
    if let Some(paragraph) = paragraph.take()
        && !paragraph.link_definition
        && paragraph.lines.len() == 1
        && paragraph.lines[0].trim() == TOC_MARKER
    {
        items.push(TopLevelMarkdownItem::TocParagraph {
            start: paragraph.start,
            end: paragraph.end,
        });
    }
}

/// Scans one top-level Markdown chunk for headings and standalone `[TOC]` paragraphs. Fenced
/// code, indented code, HTML comments, blockquotes, lists, link-reference-definition paragraphs
/// (never Setext headings) and custom-block interiors (not part of the supplied chunk) are
/// excluded.
pub(crate) fn scan_top_level_markdown(markdown: &str, base: usize) -> Vec<TopLevelMarkdownItem> {
    let lines = source_lines(markdown);
    let mut items = Vec::new();
    let mut fence = FenceState::default();
    let mut html_comment = false;
    let mut lists: Vec<ListItemIndent> = Vec::new();
    let mut lazy_continuation = false;
    let mut after_blank = false;
    let mut quote_lazy = false;
    let mut paragraph: Option<ParagraphState> = None;

    for line in &lines {
        let text = line.text;
        let start = base + line.start;
        let end = base + line.end;

        if fence.is_open() {
            fence.consume(text);
            continue;
        }
        if html_comment {
            if text.contains("-->") {
                html_comment = false;
            }
            continue;
        }
        if text.trim().is_empty() {
            finish_paragraph(&mut paragraph, &mut items);
            if !lists.is_empty() {
                lazy_continuation = false;
                after_blank = true;
            }
            quote_lazy = false;
            continue;
        }
        if paragraph.is_none() && lists.is_empty() && leading_indent_columns(text) >= 4 {
            quote_lazy = false;
            continue;
        }

        if let Some(marker) = parse_list_marker(text) {
            finish_paragraph(&mut paragraph, &mut items);
            while let Some(entry) = lists.last() {
                if entry.content_indent > marker.marker_indent {
                    lists.pop();
                } else {
                    break;
                }
            }
            lazy_continuation = marker.has_content;
            lists.push(marker);
            after_blank = false;
            quote_lazy = false;
            continue;
        }

        let mut inside_list = false;
        if !lists.is_empty() {
            let indent = leading_indent_columns(text);
            let block_starter = block_starter_line(text);
            let content_indent = lists.last().map_or(0, |entry| entry.content_indent);
            if indent >= content_indent {
                lazy_continuation = !block_starter;
                after_blank = false;
                inside_list = true;
            } else if lazy_continuation && !after_blank && !block_starter {
                after_blank = false;
                inside_list = true;
            } else {
                while let Some(entry) = lists.last() {
                    if entry.content_indent > indent {
                        lists.pop();
                    } else {
                        break;
                    }
                }
                if lists.is_empty() {
                    lazy_continuation = false;
                } else {
                    lazy_continuation = !block_starter;
                    after_blank = false;
                    inside_list = true;
                }
            }
        }
        if inside_list {
            quote_lazy = false;
            continue;
        }

        if is_quote_line(text) {
            finish_paragraph(&mut paragraph, &mut items);
            let content = text.trim_start().trim_start_matches('>').trim_start();
            quote_lazy = !content.trim().is_empty();
            continue;
        }
        if quote_lazy && !block_starter_line(text) {
            continue;
        }

        if paragraph.is_some()
            && let Some(level) = setext_underline_level(text)
        {
            if paragraph
                .as_ref()
                .is_some_and(|paragraph| paragraph.link_definition)
            {
                // A link-reference definition paragraph is not heading text: the underline is
                // ordinary Markdown (a thematic break for `---`), matching the built-in renderer.
                finish_paragraph(&mut paragraph, &mut items);
            } else {
                if let Some(paragraph) = paragraph.take() {
                    items.push(TopLevelMarkdownItem::Heading {
                        level,
                        text: paragraph.lines.join("\n"),
                        offset: paragraph.start,
                    });
                }
                quote_lazy = false;
                continue;
            }
        }
        if thematic_break(text) {
            finish_paragraph(&mut paragraph, &mut items);
            quote_lazy = false;
            continue;
        }
        if let Some((level, content)) = atx_heading_parts(text) {
            finish_paragraph(&mut paragraph, &mut items);
            items.push(TopLevelMarkdownItem::Heading {
                level,
                text: strip_atx_closing_hashes(content).trim().to_owned(),
                offset: start,
            });
            quote_lazy = false;
            continue;
        }
        if opening_fence(text).is_some() {
            finish_paragraph(&mut paragraph, &mut items);
            let _ = fence.consume(text);
            quote_lazy = false;
            continue;
        }
        if is_html_comment_start(text) {
            finish_paragraph(&mut paragraph, &mut items);
            if !text.contains("-->") {
                html_comment = true;
            }
            quote_lazy = false;
            continue;
        }

        match &mut paragraph {
            Some(paragraph) => {
                paragraph.end = end;
                paragraph.lines.push(text.to_owned());
                if reference_definition_label(text).is_none() {
                    paragraph.link_definition = false;
                }
            }
            None => {
                paragraph = Some(ParagraphState {
                    start,
                    end,
                    lines: vec![text.to_owned()],
                    link_definition: reference_definition_label(text).is_some(),
                });
            }
        }
        quote_lazy = false;
    }
    finish_paragraph(&mut paragraph, &mut items);
    items
}

/// Returns the label when `line` is a CommonMark link-reference definition line
/// (`[label]: destination...`, up to 3 leading spaces). Such paragraphs are never Setext
/// headings or `[TOC]` markers, and outline plain text resolves shortcut references against them.
pub(crate) fn reference_definition_label(line: &str) -> Option<&str> {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = line[indent..].strip_prefix('[')?;
    let bytes = rest.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => {
                index += 1;
                if let Some(ch) = rest.get(index..).and_then(|tail| tail.chars().next()) {
                    index += ch.len_utf8();
                }
                continue;
            }
            b'[' => return None,
            b']' => {
                let label = &rest[..index];
                if label.trim().is_empty() {
                    return None;
                }
                let after = rest[index + 1..].strip_prefix(':')?;
                let after = after.trim_start_matches([' ', '\t']);
                if after.is_empty() {
                    return None;
                }
                if let Some(angle) = after.strip_prefix('<') {
                    return angle.find('>').map(|_| label);
                }
                return after
                    .chars()
                    .next()
                    .filter(|ch| !ch.is_whitespace())
                    .map(|_| label);
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn atx_heading_parts(line: &str) -> Option<(usize, &str)> {
    let content = atx_heading_content(line)?;
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    let level = line[indent..].bytes().take_while(|&b| b == b'#').count();
    Some((level, content))
}

fn setext_underline_level(line: &str) -> Option<usize> {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return None;
    }
    let rest = line[indent..].trim_end_matches([' ', '\t']);
    if rest.is_empty() {
        return None;
    }
    if rest.bytes().all(|b| b == b'=') {
        Some(1)
    } else if rest.bytes().all(|b| b == b'-') {
        Some(2)
    } else {
        None
    }
}

fn thematic_break(line: &str) -> bool {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    if indent > 3 {
        return false;
    }
    let mut marker = None;
    let mut count = 0usize;
    for ch in line[indent..].chars() {
        match ch {
            ' ' | '\t' => {}
            '-' | '*' | '_' => {
                if marker.is_some_and(|marker| marker != ch) {
                    return false;
                }
                marker = Some(ch);
                count += 1;
            }
            _ => return false,
        }
    }
    marker.is_some() && count >= 3
}

fn is_quote_line(line: &str) -> bool {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    indent <= 3 && line[indent..].starts_with('>')
}

fn is_html_comment_start(line: &str) -> bool {
    let indent = line.bytes().take_while(|&b| b == b' ').count();
    indent <= 3 && line[indent..].starts_with("<!--")
}

fn block_starter_line(line: &str) -> bool {
    atx_heading_content(line).is_some()
        || opening_fence(line).is_some()
        || is_quote_line(line)
        || is_html_comment_start(line)
        || thematic_break(line)
        || is_list_starter_line(line)
}

fn is_list_starter_line(line: &str) -> bool {
    leading_indent_columns(line) <= 3 && parse_list_marker(line).is_some()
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
    find_block_closer(lines, open_line, TABS_CLOSE, Some(TABS_OPEN))
}

/// Finds the first `<!-- /fold -->` closer for the opener at `open_line`, skipping fenced code
/// blocks.
fn find_fold_closer(lines: &[SourceLine<'_>], open_line: usize) -> Option<usize> {
    find_block_closer(lines, open_line, FOLD_CLOSE, None)
}

/// Shared closer scanner: skips fenced code blocks and optionally tracks nested groups opened by
/// `nested_opener` (which must be balanced before `close_delimiter` closes the outer group).
fn find_block_closer(
    lines: &[SourceLine<'_>],
    open_line: usize,
    close_delimiter: &str,
    nested_opener: Option<&str>,
) -> Option<usize> {
    let mut depth = 0usize;
    let mut fence = FenceState::default();
    for (offset, line) in lines.iter().enumerate().skip(open_line + 1) {
        let text = line.text;
        if fence.consume(text) {
            continue;
        }
        let trimmed = text.trim();
        if nested_opener.is_some_and(|opener| trimmed == opener) {
            depth += 1;
        } else if trimmed == close_delimiter {
            if depth == 0 {
                return Some(offset);
            }
            depth -= 1;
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
    let mut max_lines = MaxLinesSpec::Unset;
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
            if !matches!(max_lines, MaxLinesSpec::Unset) {
                return None;
            }
            let end = after.find(char::is_whitespace).unwrap_or(after.len());
            let value = &after[..end];
            max_lines = if value == "none" {
                MaxLinesSpec::Unlimited
            } else {
                MaxLinesSpec::Limited(parse_positive_usize(value)?)
            };
            rest = &after[end..];
        }
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return None;
        }
        rest = rest.trim_start();
    }
    if title.is_none() && selected.is_none() && matches!(max_lines, MaxLinesSpec::Unset) {
        return None;
    }

    let lines = source_lines(inner);
    let code = lines
        .iter()
        .map(|line| line.text)
        .collect::<Vec<_>>()
        .join("\n");
    let mut block = CodeBlock {
        language: language.to_owned(),
        title,
        highlighted_lines: Vec::new(),
        max_lines: match max_lines {
            MaxLinesSpec::Limited(max_lines) => Some(max_lines),
            MaxLinesSpec::Unlimited | MaxLinesSpec::Unset => None,
        },
        code,
    };
    let line_count = block.line_count();
    block.highlighted_lines = selected
        .map(|ranges| clamp_ranges(ranges, line_count))
        .unwrap_or_default();
    Some(block)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaxLinesSpec {
    Unset,
    Unlimited,
    Limited(usize),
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
        let content = strip_atx_closing_hashes(content);
        let summary = strip_standalone_bold(content).unwrap_or(content);
        return (!summary.is_empty()).then(|| summary.to_owned());
    }
    let summary = strip_standalone_bold(line.trim())?;
    (!summary.is_empty()).then(|| summary.to_owned())
}

/// Strips an optional CommonMark ATX closing `#` sequence (preceded by whitespace or alone).
fn strip_atx_closing_hashes(content: &str) -> &str {
    let trimmed = content.trim_end();
    let trailing_hashes = trimmed
        .bytes()
        .rev()
        .take_while(|&byte| byte == b'#')
        .count();
    if trailing_hashes == 0 {
        return trimmed;
    }
    let before = &trimmed[..trimmed.len() - trailing_hashes];
    if before.is_empty() {
        return "";
    }
    if before.ends_with(' ') || before.ends_with('\t') {
        return before.trim_end();
    }
    trimmed
}

/// Returns the trimmed inner text when `text` is exactly one standalone bold span (`**…**` or
/// `__…__`) with non-empty content and no internal matching delimiter or extra bold markers.
fn strip_standalone_bold(text: &str) -> Option<&str> {
    for (delimiter, marker) in [("**", '*'), ("__", '_')] {
        if let Some(rest) = text.strip_prefix(delimiter)
            && let Some(inner) = rest.strip_suffix(delimiter)
        {
            let inner = inner.trim();
            if inner.is_empty() || inner.contains(delimiter) {
                return None;
            }
            if inner.starts_with(marker) || inner.ends_with(marker) {
                return None;
            }
            return Some(inner);
        }
    }
    None
}

/// Parses a `<!-- tabs -->`…`<!-- /tabs -->` body into preamble and sections. Returns `None` when
/// no marked heading opens a tab (the group falls back to ordinary Markdown).
fn parse_tabs(lines: &[SourceLine<'_>]) -> Option<TabsBlock> {
    let mut sections: Vec<TabsSection> = Vec::new();
    let mut preamble = String::new();
    let mut title: Option<String> = None;
    let mut body: Vec<&str> = Vec::new();
    let mut fence = FenceState::default();
    let mut lists: Vec<ListItemIndent> = Vec::new();
    let mut lazy_continuation = false;
    let mut after_blank = false;
    let mut index = 0usize;

    while index < lines.len() {
        let line = lines[index].text;
        if fence.consume(line) {
            body.push(line);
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
        if line.trim().is_empty() {
            if !lists.is_empty() {
                lazy_continuation = false;
                after_blank = true;
            }
            body.push(line);
            index += 1;
            continue;
        }
        if let Some(marker) = parse_list_marker(line) {
            while let Some(entry) = lists.last() {
                if entry.content_indent > marker.marker_indent {
                    lists.pop();
                } else {
                    break;
                }
            }
            lazy_continuation = marker.has_content;
            lists.push(marker);
            after_blank = false;
            body.push(line);
            index += 1;
            continue;
        }
        let mut inside_list = !lists.is_empty();
        if inside_list {
            let indent = leading_indent_columns(line);
            let block_starter =
                atx_heading_content(line).is_some() || line.trim_start().starts_with('>');
            let content_indent = lists.last().map_or(0, |entry| entry.content_indent);
            if indent >= content_indent {
                lazy_continuation = !block_starter;
                after_blank = false;
            } else if lazy_continuation && !after_blank && !block_starter {
                // A lazy paragraph continuation keeps the active list (and its item indent) open.
                after_blank = false;
            } else {
                while let Some(entry) = lists.last() {
                    if entry.content_indent > indent {
                        lists.pop();
                    } else {
                        break;
                    }
                }
                if lists.is_empty() {
                    inside_list = false;
                    lazy_continuation = false;
                } else {
                    lazy_continuation = !block_starter;
                    after_blank = false;
                }
            }
        }
        if inside_list {
            body.push(line);
            index += 1;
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

#[derive(Clone, Copy)]
struct ListItemIndent {
    marker_indent: usize,
    content_indent: usize,
    has_content: bool,
}

/// Leading indentation of `line` in columns (tabs advance to the next multiple of 4).
fn leading_indent_columns(line: &str) -> usize {
    let mut columns = 0usize;
    for byte in line.bytes() {
        match byte {
            b' ' => columns += 1,
            b'\t' => columns = (columns / 4 + 1) * 4,
            _ => break,
        }
    }
    columns
}

/// Marker kind of one list line, including task checkboxes and the original bullet/delimiter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListKind {
    Bullet(char),
    Task {
        marker: char,
        checked: bool,
    },
    Ordered {
        number: u64,
        delimiter: char,
    },
    OrderedTask {
        number: u64,
        delimiter: char,
        checked: bool,
    },
}

/// One shared parse of a list/task line prefix used by both the block scanner and the instant
/// preview smart structure keys, so the two grammars cannot drift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ListPrefix {
    pub indent_end: usize,
    pub marker_indent: usize,
    pub content_indent: usize,
    pub content_start: usize,
    pub kind: ListKind,
    pub has_content: bool,
    pub marker_spaced: bool,
    pub trailing_space: bool,
}

impl ListPrefix {
    /// Next-line marker after Enter, preserving indentation and bullet/delimiter style while
    /// incrementing ordered numbers and resetting task checkboxes to unchecked.
    pub(crate) fn next_line_prefix(&self, line: &str) -> String {
        let indent = &line[..self.indent_end];
        match self.kind {
            ListKind::Bullet(marker) => format!("{indent}{marker} "),
            ListKind::Task { marker, .. } => format!("{indent}{marker} [ ] "),
            ListKind::Ordered { number, delimiter } => {
                format!("{indent}{}{delimiter} ", number.saturating_add(1))
            }
            ListKind::OrderedTask {
                number, delimiter, ..
            } => format!("{indent}{}{delimiter} [ ] ", number.saturating_add(1)),
        }
    }
}

fn parse_list_marker(line: &str) -> Option<ListItemIndent> {
    parse_list_prefix(line).map(|prefix| ListItemIndent {
        marker_indent: prefix.marker_indent,
        content_indent: prefix.content_indent,
        has_content: prefix.has_content,
    })
}

fn list_marker_base(rest: &str) -> Option<(ListMarkerBase, usize)> {
    match *rest.as_bytes().first()? {
        marker @ (b'-' | b'+' | b'*') => Some((ListMarkerBase::Bullet(marker as char), 1)),
        b'0'..=b'9' => ordered_marker_base(rest),
        _ => None,
    }
}

fn ordered_marker_base(rest: &str) -> Option<(ListMarkerBase, usize)> {
    let bytes = rest.as_bytes();
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits > 9 {
        return None;
    }
    let delimiter = match bytes.get(digits)? {
        b'.' => '.',
        b')' => ')',
        _ => return None,
    };
    let number = rest[..digits].parse::<u64>().ok()?;
    Some((ListMarkerBase::Ordered(number, delimiter), digits + 1))
}

#[derive(Clone, Copy)]
enum ListMarkerBase {
    Bullet(char),
    Ordered(u64, char),
}

impl ListMarkerBase {
    fn kind(self, task: Option<bool>) -> ListKind {
        match (self, task) {
            (Self::Bullet(marker), Some(checked)) => ListKind::Task { marker, checked },
            (Self::Bullet(marker), None) => ListKind::Bullet(marker),
            (Self::Ordered(number, delimiter), Some(checked)) => ListKind::OrderedTask {
                number,
                delimiter,
                checked,
            },
            (Self::Ordered(number, delimiter), None) => ListKind::Ordered { number, delimiter },
        }
    }
}

/// Parses one list line (including task checkboxes) with CommonMark-compatible indentation,
/// marker limits and spacing rules. Non-list lines return `None`.
pub(crate) fn parse_list_prefix(line: &str) -> Option<ListPrefix> {
    let indent_end = line
        .bytes()
        .take_while(|&b| b == b' ' || b == b'\t')
        .count();
    let rest = &line[indent_end..];
    let marker_indent = leading_indent_columns(line);
    let (base, marker_len) = list_marker_base(rest)?;
    let after = &rest[marker_len..];
    if after.is_empty() {
        return Some(bare_list_prefix(
            indent_end,
            marker_indent,
            marker_len,
            base,
        ));
    }
    if !after.starts_with([' ', '\t']) {
        return None;
    }
    Some(spaced_list_prefix(
        indent_end,
        marker_indent,
        rest,
        base,
        marker_len,
    ))
}

fn bare_list_prefix(
    indent_end: usize,
    marker_indent: usize,
    marker_len: usize,
    base: ListMarkerBase,
) -> ListPrefix {
    ListPrefix {
        indent_end,
        marker_indent,
        content_indent: marker_indent + marker_len + 1,
        content_start: indent_end + marker_len,
        kind: base.kind(None),
        has_content: false,
        marker_spaced: false,
        trailing_space: false,
    }
}

fn spaced_list_prefix(
    indent_end: usize,
    marker_indent: usize,
    rest: &str,
    base: ListMarkerBase,
    marker_len: usize,
) -> ListPrefix {
    let after = &rest[marker_len..];
    let marker_space_end = marker_len + whitespace_len(after);
    let tail = &rest[marker_space_end..];
    let (task, content_start, trailing_space) = list_task_info(indent_end, marker_space_end, tail);
    ListPrefix {
        indent_end,
        marker_indent,
        content_indent: list_content_indent(after, marker_indent, marker_len),
        content_start,
        kind: base.kind(task),
        has_content: !after.trim().is_empty(),
        marker_spaced: true,
        trailing_space,
    }
}

fn list_content_indent(after: &str, marker_indent: usize, marker_len: usize) -> usize {
    let mut columns = marker_indent + marker_len;
    let after_start = columns;
    for byte in after.bytes() {
        match byte {
            b' ' => columns += 1,
            b'\t' => columns = (columns / 4 + 1) * 4,
            _ => break,
        }
    }
    let spacing = columns - after_start;
    let spacing = if spacing > 4 { 1 } else { spacing };
    marker_indent + marker_len + spacing
}

fn list_task_info(
    indent_end: usize,
    marker_space_end: usize,
    tail: &str,
) -> (Option<bool>, usize, bool) {
    match parse_task_tail(tail) {
        Some((checked, task_len, trailing_space)) => (
            Some(checked),
            indent_end + marker_space_end + task_len,
            trailing_space,
        ),
        None => (None, indent_end + marker_space_end, true),
    }
}

fn parse_task_tail(tail: &str) -> Option<(bool, usize, bool)> {
    let bytes = tail.as_bytes();
    if bytes.len() < 3 || bytes[0] != b'[' || !matches!(bytes[1], b' ' | b'x' | b'X') {
        return None;
    }
    if bytes[2] != b']' {
        return None;
    }
    let after = &tail[3..];
    if !after.is_empty() && !after.starts_with([' ', '\t']) {
        return None;
    }
    let spaces = whitespace_len(after);
    Some((bytes[1] != b' ', 3 + spaces, spaces > 0))
}

fn whitespace_len(text: &str) -> usize {
    text.bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count()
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

/// Tracks one fenced code block while scanning source lines.
#[derive(Default)]
struct FenceState {
    open: Option<(u8, usize)>,
}

impl FenceState {
    fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Advances over `line`; returns `true` when the line belongs to a fenced code block (opener,
    /// closer or body) and block scanning must skip it.
    fn consume(&mut self, line: &str) -> bool {
        if let Some((marker, len)) = self.open {
            if is_closing_fence(line, marker, len) {
                self.open = None;
            }
            return true;
        }
        if let Some(open) = opening_fence(line) {
            self.open = Some((open.marker, open.len));
            return true;
        }
        false
    }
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

/// Crate-private forwarding helpers used by the instant-preview top-level block scanner so it can
/// reuse this module's Markdown line classification without exposing the internal parser types.
pub(crate) fn instant_setext_underline_level(line: &str) -> Option<usize> {
    setext_underline_level(line)
}
pub(crate) fn instant_thematic_break(line: &str) -> bool {
    thematic_break(line)
}
pub(crate) fn instant_is_quote_line(line: &str) -> bool {
    is_quote_line(line)
}
pub(crate) fn instant_is_html_comment_start(line: &str) -> bool {
    is_html_comment_start(line)
}
pub(crate) fn instant_block_starter_line(line: &str) -> bool {
    block_starter_line(line)
}
pub(crate) fn instant_leading_indent_columns(line: &str) -> usize {
    leading_indent_columns(line)
}
pub(crate) fn instant_atx_heading_content(line: &str) -> Option<&str> {
    atx_heading_content(line)
}
pub(crate) fn instant_opening_fence(line: &str) -> Option<(u8, usize, &str)> {
    opening_fence(line).map(|o| (o.marker, o.len, o.info))
}
pub(crate) fn instant_is_closing_fence(line: &str, marker: u8, len: usize) -> bool {
    is_closing_fence(line, marker, len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synced(source: &str) -> BlockView {
        let mut view = BlockView::default();
        view.sync(source);
        view
    }

    fn custom_code(view: &BlockView) -> (usize, &CodeBlock) {
        view.blocks()
            .iter()
            .find_map(|block| match &block.kind {
                BlockKind::Code { id, code } => Some((*id, code)),
                _ => None,
            })
            .expect("enhanced code block")
    }

    #[test]
    fn plain_and_old_fenced_documents_stay_markdown() {
        for source in [
            "",
            "just *text*\n",
            "```tabs\n# | old\n```\n",
            "```rust\nfn main() {}\n```\n",
        ] {
            let view = synced(source);
            assert_eq!(view.blocks().len(), 1, "source {source:?}");
            assert!(matches!(view.blocks()[0].kind, BlockKind::Markdown { .. }));
        }
        let source = "```tabs\n# | old\n```\nafter\n";
        let view = synced(source);
        assert!(match &view.blocks()[0].kind {
            BlockKind::Markdown { start, text } => *start == 0 && text == source,
            _ => false,
        });
    }

    #[test]
    fn unclosed_and_malformed_comment_groups_fall_back_to_markdown() {
        for source in [
            "<!-- tabs -->\n# | 甲\n正文\n",
            "<!-- tabs -->\n# 普通标题\n正文\n<!-- /tabs -->\n",
            "<!-- fold -->\n**A** and **B**\n正文\n<!-- /fold -->\n",
            "<!-- fold -->\n# 标题\n",
            "<!-- fold open -->\n\n<!-- /fold -->\n",
        ] {
            let view = synced(source);
            assert!(
                view.blocks()
                    .iter()
                    .all(|block| matches!(block.kind, BlockKind::Markdown { .. })),
                "source {source:?}: {:?}",
                view.blocks()
            );
        }
        for source in [
            "```rust title=\"\"\nfn main() {}\n```\n",
            "```rust title=\"a\" title=\"b\"\nfn main() {}\n```\n",
            "```rust {0}\nfn main() {}\n```\n",
            "```rust {3-1}\nfn main() {}\n```\n",
            "```rust max-lines=0\nfn main() {}\n```\n",
            "```rust unknown=1\nfn main() {}\n```\n",
            "```rust title=\"a\" trailing\nfn main() {}\n```\n",
            "```rust\nfn main() {}\n",
        ] {
            let view = synced(source);
            assert!(
                view.blocks()
                    .iter()
                    .all(|block| matches!(block.kind, BlockKind::Markdown { .. })),
                "malformed code source {source:?}: {:?}",
                view.blocks()
            );
        }
    }

    #[test]
    fn tabs_parse_preamble_sections_nested_fences_and_list_headings() {
        let source = "<!-- tabs -->\n前言\n\n# | 甲\n甲正文\n\n## \\| 乙\n- item\n  ## | 列表里的标题\n````\n```rust\ninner\n```\n````\n<!-- /tabs -->\n结尾\n";
        let view = synced(source);
        let (id, tabs) = view
            .blocks()
            .iter()
            .find_map(|block| match &block.kind {
                BlockKind::Tabs { id, tabs } => Some((*id, tabs)),
                _ => None,
            })
            .expect("tabs block");
        assert_eq!(id, 0);
        assert_eq!(tabs.preamble, "前言");
        assert_eq!(tabs.sections.len(), 2);
        assert_eq!(tabs.sections[0].title, "甲");
        assert!(tabs.sections[0].body.contains("甲正文"));
        assert_eq!(tabs.sections[1].title, "乙");
        assert!(
            tabs.sections[1].body.contains("列表里的标题"),
            "list-contained heading must not split tabs: {:?}",
            tabs.sections[1].body
        );
        assert!(tabs.sections[1].body.contains("inner"));
        assert!(
            tabs.sections
                .iter()
                .all(|section| { !section.title.contains("列表里的标题") })
        );
        assert!(
            view.blocks().iter().any(|block| matches!(
                &block.kind,
                BlockKind::Markdown { text, .. } if text.contains("结尾")
            )),
            "trailing Markdown stays a separate block: {:?}",
            view.blocks()
        );

        // Equal-length nested fences stay opaque to tab-heading scanning too.
        let equal = "<!-- tabs -->\n# | 甲\n````\n# | 非标签\n````\n正文\n<!-- /tabs -->";
        let equal_view = synced(equal);
        let equal_tabs = equal_view
            .blocks()
            .iter()
            .find_map(|block| match &block.kind {
                BlockKind::Tabs { tabs, .. } => Some(tabs),
                _ => None,
            })
            .expect("equal-length fence tabs block");
        assert_eq!(equal_tabs.sections.len(), 1);
        assert_eq!(equal_tabs.sections[0].title, "甲");
        assert!(equal_tabs.sections[0].body.contains("# | 非标签"));
    }

    #[test]
    fn fold_parses_summary_defaults_and_toggles_view_state() {
        let source = "<!-- fold open -->\n\n## **加粗摘要** ##\n折叠正文\n\n<!-- /fold -->";
        let mut view = synced(source);
        let (id, fold) = view
            .blocks()
            .iter()
            .find_map(|block| match &block.kind {
                BlockKind::Fold { id, fold } => Some((*id, fold)),
                _ => None,
            })
            .expect("fold block");
        assert_eq!(id, 0);
        assert_eq!(fold.summary, "加粗摘要");
        assert!(fold.open);
        assert_eq!(fold.body, "折叠正文");
        assert!(view.fold_expanded(0));
        view.toggle_fold(0);
        assert!(!view.fold_expanded(0));
        view.toggle_fold(0);
        assert!(view.fold_expanded(0));

        let source = "<!-- fold -->\n**粗体摘要**\n正文\n<!-- /fold -->";
        let view = synced(source);
        let fold = view
            .blocks()
            .iter()
            .find_map(|block| match &block.kind {
                BlockKind::Fold { fold, .. } => Some(fold),
                _ => None,
            })
            .expect("bold fold block");
        assert_eq!(fold.summary, "粗体摘要");
        assert!(!fold.open);
    }

    #[test]
    fn enhanced_code_parses_metadata_ranges_clipping_and_expansion() {
        let source = "```rust {1, 3-4, 3} title=\"main.rs\" max-lines=2\nline1\nline2\nline3\nline4\nline5\n```";
        let view = synced(source);
        let (id, code) = custom_code(&view);
        assert_eq!(id, 0);
        assert_eq!(code.language, "rust");
        assert_eq!(code.title.as_deref(), Some("main.rs"));
        assert_eq!(code.max_lines, Some(2));
        assert_eq!(
            code.highlighted_lines,
            vec![
                LineRange { start: 1, end: 1 },
                LineRange { start: 3, end: 4 }
            ]
        );
        assert_eq!(code.code, "line1\nline2\nline3\nline4\nline5");
        assert_eq!(code.line_count(), 5);
        assert_eq!(code.clip_at(), Some(2));
        assert_eq!(code.visible_line_count(false), 2);
        assert_eq!(code.visible_line_count(true), 5);
        assert!(code.is_highlighted(1));
        assert!(!code.is_highlighted(2));
        assert!(code.is_highlighted(3));
        assert!(code.is_highlighted(4));
        assert!(!code.is_highlighted(5));

        let source = "```js max-lines=none title=\"a.js\"\na\nb\n```";
        let view = synced(source);
        let (_, code) = custom_code(&view);
        assert_eq!(code.title.as_deref(), Some("a.js"));
        assert_eq!(code.max_lines, None);
        assert_eq!(code.clip_at(), None);
        assert_eq!(code.visible_line_count(false), 2);

        let source = "```rust {2-9, 8}\nline1\nline2\nline3\n```";
        let view = synced(source);
        let (_, code) = custom_code(&view);
        assert_eq!(
            code.highlighted_lines,
            vec![LineRange { start: 2, end: 3 }],
            "ranges clamp to the code line count"
        );

        let source = "```rust {9}\nline1\n```";
        let view = synced(source);
        let (_, code) = custom_code(&view);
        assert!(code.highlighted_lines.is_empty());
    }

    #[test]
    fn top_level_markdown_scan_finds_headings_and_toc_and_excludes_containers() {
        let source = "# 顶层\n\n二级\n---\n\n```\n# 围栏\n```\n\n    # 缩进\n\n> # 引用\n\n- list\n  # 列表项\n\n[TOC]\n\n`[TOC]`\n\n[ref]: dest\n---\n";
        let base = 100usize;
        let items = scan_top_level_markdown(source, base);
        let mut headings = Vec::new();
        let mut tocs = Vec::new();
        for item in items {
            match item {
                TopLevelMarkdownItem::Heading {
                    level,
                    text,
                    offset,
                } => {
                    headings.push((level, text, offset));
                }
                TopLevelMarkdownItem::TocParagraph { start, end } => tocs.push((start, end)),
            }
        }
        assert_eq!(
            headings
                .iter()
                .map(|(level, text, _)| (*level, text.as_str()))
                .collect::<Vec<_>>(),
            vec![(1, "顶层"), (2, "二级")],
            "only top-level ATX/Setext headings are reported"
        );
        assert_eq!(headings[0].2, base);
        assert_eq!(tocs.len(), 1, "[TOC] inside code/inline code is ignored");
        let (start, end) = tocs[0];
        assert_eq!(&source[start - base..end - base].trim(), &"[TOC]");
        assert_eq!(start, base + source.find("[TOC]").unwrap());
        assert_eq!(reference_definition_label("[ref]: dest"), Some("ref"));
        assert_eq!(
            reference_definition_label("[ref]: <dest path>"),
            Some("ref")
        );
        assert_eq!(reference_definition_label("    [ref]: dest"), None);
        assert_eq!(reference_definition_label("[not a ref]"), None);
    }

    #[test]
    fn custom_block_ranges_preserve_crlf_bom_blank_lines_and_indentation() {
        // CRLF tabs block with leading blank lines and indentation: the range starts at the
        // opening line's leading spaces, keeps CRLF inside, and strips the closing line's CRLF.
        let source = "\n\n  <!-- tabs -->\r\n# | 甲\r\n正文\r\n  <!-- /tabs -->\r\n\r\n";
        let view = synced(source);
        let tabs = view
            .blocks()
            .iter()
            .find(|block| matches!(block.kind, BlockKind::Tabs { .. }))
            .expect("crlf tabs block");
        let expected = "  <!-- tabs -->\r\n# | 甲\r\n正文\r\n  <!-- /tabs -->";
        assert_eq!(&source[tabs.range.clone()], expected);
        assert_eq!(tabs.range.start, source.find(expected).unwrap());
        assert_eq!(tabs.range.end, tabs.range.start + expected.len());

        // BOM elsewhere in the document shifts byte offsets; a BOM directly before a first-line
        // delimiter remains the documented pre-existing unsupported form.
        let bom_elsewhere = format!("\u{feff}# 标题\n\n{expected}\n");
        let view = synced(&bom_elsewhere);
        let tabs = view
            .blocks()
            .iter()
            .find(|block| matches!(block.kind, BlockKind::Tabs { .. }))
            .expect("bom elsewhere tabs block");
        assert_eq!(&bom_elsewhere[tabs.range.clone()], expected);
        assert_eq!(
            tabs.range.start,
            bom_elsewhere.find("  <!-- tabs -->").unwrap()
        );
        let bom_at_start = "\u{feff}<!-- tabs -->\n# | 甲\n正文\n<!-- /tabs -->";
        let view = synced(bom_at_start);
        assert!(
            view.blocks()
                .iter()
                .all(|block| matches!(block.kind, BlockKind::Markdown { .. })),
            "BOM directly before a custom delimiter is pre-existing unsupported"
        );

        // Enhanced fence at EOF without newline and with trailing blank lines: indentation is
        // included; closing newline/trailing blank lines are excluded.
        let fence = "   ```rust title=\"a.rs\"\r\nfn x() {}\r\n   ```";
        let view = synced(fence);
        let code = view
            .blocks()
            .iter()
            .find(|block| matches!(block.kind, BlockKind::Code { .. }))
            .expect("indented crlf code at EOF");
        assert_eq!(&fence[code.range.clone()], fence);
        let trailing = format!("{fence}\r\n\r\n\n");
        let view = synced(&trailing);
        let code = view
            .blocks()
            .iter()
            .find(|block| matches!(block.kind, BlockKind::Code { .. }))
            .expect("code with trailing blank lines");
        assert_eq!(&trailing[code.range.clone()], fence);

        // Fold at EOF without newline has an exact delimiter-to-delimiter range.
        let fold = "<!-- fold -->\n**摘要**\n正文\n<!-- /fold -->";
        let view = synced(fold);
        let block = view
            .blocks()
            .iter()
            .find(|block| matches!(block.kind, BlockKind::Fold { .. }))
            .expect("fold at EOF");
        assert_eq!(&fold[block.range.clone()], fold);
    }

    #[test]
    fn custom_block_ranges_cover_adjacent_and_nested_blocks() {
        let tabs = "<!-- tabs -->\n# | 甲\n甲\n<!-- /tabs -->";
        let fold = "<!-- fold -->\n**摘要**\n正文\n<!-- /fold -->";
        let code = "```rust title=\"a.rs\"\nfn x() {}\n```";
        let source = format!("{tabs}\n{fold}\n{code}\n");
        let view = synced(&source);
        let custom: Vec<&Block> = view
            .blocks()
            .iter()
            .filter(|block| !matches!(block.kind, BlockKind::Markdown { .. }))
            .collect();
        assert_eq!(custom.len(), 3);
        assert!(matches!(custom[0].kind, BlockKind::Tabs { .. }));
        assert!(matches!(custom[1].kind, BlockKind::Fold { .. }));
        assert!(matches!(custom[2].kind, BlockKind::Code { .. }));
        assert_eq!(&source[custom[0].range.clone()], tabs);
        assert_eq!(&source[custom[1].range.clone()], fold);
        assert_eq!(&source[custom[2].range.clone()], code);
        assert_eq!(custom[1].range.start, custom[0].range.end + 1);
        assert_eq!(custom[2].range.start, custom[1].range.end + 1);

        // Nested tabs/fold/code markers inside a custom block stay inside the outer block's one
        // range and do not create additional blocks.
        let nested = "<!-- tabs -->\n# | 甲\n<!-- fold -->\n**嵌套**\n<!-- /fold -->\n```rust title=\"inner.rs\"\nfn inner() {}\n```\n<!-- /tabs -->";
        let view = synced(nested);
        assert_eq!(view.blocks().len(), 1);
        assert!(matches!(view.blocks()[0].kind, BlockKind::Tabs { .. }));
        assert_eq!(&nested[view.blocks()[0].range.clone()], nested);

        // Markers inside an enhanced code body never create nested custom blocks.
        let fenced = "```rust title=\"outer.rs\"\n<!-- tabs -->\n# | 假\n<!-- /tabs -->\n```";
        let view = synced(fenced);
        assert_eq!(view.blocks().len(), 1);
        assert!(matches!(view.blocks()[0].kind, BlockKind::Code { .. }));
        assert_eq!(&fenced[view.blocks()[0].range.clone()], fenced);
    }

    #[test]
    fn markdown_spans_skip_custom_blocks_and_toc_markers() {
        let source = "<!-- tabs -->\n# | 甲\n正文\n<!-- /tabs -->\n\n[TOC]\n\n尾\n";
        let view = synced(source);
        let kinds: Vec<&str> = view
            .blocks()
            .iter()
            .map(|block| match block.kind {
                BlockKind::Markdown { .. } => "markdown",
                BlockKind::Toc => "toc",
                BlockKind::Tabs { .. } => "tabs",
                BlockKind::Fold { .. } => "fold",
                BlockKind::Code { .. } => "code",
            })
            .collect();
        assert_eq!(kinds, ["tabs", "toc", "markdown"]);
        let spans = markdown_spans(source);
        let chunks: Vec<&str> = spans.iter().map(|range| &source[range.clone()]).collect();
        assert!(chunks.iter().any(|chunk| chunk.contains("尾")));
        assert!(chunks.iter().all(|chunk| !chunk.contains("<!-- tabs -->")));
        assert!(chunks.iter().all(|chunk| chunk.trim() != "[TOC]"));
        let view = synced("<!-- tabs -->\n# | 甲\n正文\n<!-- /tabs -->");
        assert_eq!(view.blocks().len(), 1);
        assert!(matches!(view.blocks()[0].kind, BlockKind::Tabs { .. }));
    }

    #[test]
    fn shared_list_prefix_grammar_covers_tasks_markers_limits_and_spacing() {
        let bullet = parse_list_prefix("- 甲").unwrap();
        assert_eq!(bullet.kind, ListKind::Bullet('-'));
        assert_eq!(bullet.content_start, 2);
        assert_eq!(bullet.next_line_prefix("- 甲"), "- ");
        let asterisk_task = parse_list_prefix("* [x] 完").unwrap();
        assert_eq!(
            asterisk_task.kind,
            ListKind::Task {
                marker: '*',
                checked: true
            }
        );
        assert_eq!(asterisk_task.content_start, 6);
        assert_eq!(asterisk_task.next_line_prefix("* [x] 完"), "* [ ] ");
        assert!(asterisk_task.trailing_space);
        let bare_task = parse_list_prefix("+ [ ]").unwrap();
        assert_eq!(
            bare_task.kind,
            ListKind::Task {
                marker: '+',
                checked: false
            }
        );
        assert!(!bare_task.trailing_space);
        let ordered_task = parse_list_prefix("1) [x] 项").unwrap();
        assert_eq!(
            ordered_task.kind,
            ListKind::OrderedTask {
                number: 1,
                delimiter: ')',
                checked: true
            }
        );
        assert_eq!(ordered_task.content_start, 7);
        assert_eq!(ordered_task.next_line_prefix("1) [x] 项"), "2) [ ] ");
        let bare = parse_list_prefix("-").unwrap();
        assert!(!bare.marker_spaced);
        assert!(!bare.trailing_space);
        assert_eq!(parse_list_prefix("- [x]tail").unwrap().content_start, 2);
        assert!(parse_list_prefix("1234567890. 项").is_none());
        assert!(block_starter_line("- 甲"));
        assert!(!block_starter_line("    - 甲"));
    }
}
