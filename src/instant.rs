//! Block-level instant preview editing state: scan top-level standard Markdown blocks in the open
//! document, track the single active block's inline source editor and map mode-switch offsets.
//!
//! The canonical document source lives only in [`EditingSession`]; the active block's Rune
//! `TextEdit` is a transient field model whose every change is committed back into the session
//! through `replace_range`, preserving the shared undo history, autosave debounce and failure
//! handling. The scanner never rewrites Markdown: it only finds top-level block byte ranges for
//! click-to-edit and live re-render, while Rune kit's built-in Markdown component does all
//! rendering.

use std::ops::Range;

use rune::TextEdit;

use crate::blocks::{
    Block, BlockKind, instant_atx_heading_content as atx_heading_content,
    instant_block_starter_line as block_starter_line, instant_is_closing_fence as is_closing_fence,
    instant_is_html_comment_start as is_html_comment_start, instant_is_quote_line as is_quote_line,
    instant_leading_indent_columns as leading_indent_columns,
    instant_opening_fence as opening_fence_raw, instant_parse_list_marker as parse_list_marker_raw,
    instant_setext_underline_level as setext_underline_level,
    instant_thematic_break as thematic_break,
};
use crate::session::{EditOutcome, EditingSession};
use crate::strings;

/// Element key of the active inline block card (stable across local edits).
pub(crate) const ACTIVE_BLOCK_KEY: &str = "preview-block-active";

/// Element key of one rendered clickable block by its standard-block ordinal.
pub(crate) fn rendered_block_key(ordinal: usize) -> String {
    format!("preview-block-{ordinal}")
}

/// Visual/behavioural category of one top-level standard Markdown block.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstantBlockKind {
    Paragraph,
    Heading,
    List,
    TaskList,
    Quote,
    Code,
    Table,
    Math,
    Image,
    ThematicBreak,
    Html,
    Other,
}

const BLOCK_LABELS: [&str; 12] = [
    strings::BLOCK_PARAGRAPH,
    strings::BLOCK_HEADING,
    strings::BLOCK_LIST,
    strings::BLOCK_TASK_LIST,
    strings::BLOCK_QUOTE,
    strings::BLOCK_CODE,
    strings::BLOCK_TABLE,
    strings::BLOCK_MATH,
    strings::BLOCK_IMAGE,
    strings::BLOCK_THEMATIC_BREAK,
    strings::BLOCK_HTML,
    strings::BLOCK_OTHER,
];

impl InstantBlockKind {
    /// Readable zh-CN block type name used in block edit labels.
    pub fn label(self) -> &'static str {
        BLOCK_LABELS[self as usize]
    }
}

#[derive(Clone, Copy)]
struct ListMarker {
    marker_indent: usize,
    content_indent: usize,
    has_content: bool,
}

fn parse_list_marker(line: &str) -> Option<ListMarker> {
    let (marker_indent, content_indent, has_content) = parse_list_marker_raw(line)?;
    Some(ListMarker {
        marker_indent,
        content_indent,
        has_content,
    })
}

#[derive(Clone, Copy)]
struct OpeningFence {
    marker: u8,
    len: usize,
}

fn opening_fence(line: &str) -> Option<OpeningFence> {
    let (marker, len, _info) = opening_fence_raw(line)?;
    Some(OpeningFence { marker, len })
}

/// One editable top-level standard Markdown block and its byte range in the document source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableBlock {
    pub range: Range<usize>,
    pub kind: InstantBlockKind,
}

/// The block currently open in its inline source editor. `range` tracks the edited region in the
/// shared source as the local field text grows or shrinks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveBlock {
    pub range: Range<usize>,
    pub kind: InstantBlockKind,
}

/// Previously active standard block captured when a custom block opened the full-page Source
/// editor, so returning restores that same inline editor and selection.
struct SourceReturnActive {
    range: Range<usize>,
    selection: (usize, usize),
}

/// Location/state captured when a custom block's whole-block 源码 button opened the Source editor:
/// the custom block range plus the source snapshot used to remap positions if Source edits land
/// before returning to instant preview.
struct CustomSourceReturn {
    range: Range<usize>,
    source_at_entry: String,
    active: Option<SourceReturnActive>,
}

/// Target returned to instant preview after a Source-editor visit: the element to scroll into
/// view and an optional element to focus once shown.
pub struct RestoredPosition {
    pub scroll_key: String,
    pub focus_key: Option<String>,
}

impl RestoredPosition {
    fn active() -> Self {
        Self {
            scroll_key: ACTIVE_BLOCK_KEY.to_owned(),
            focus_key: Some("block-editor".to_owned()),
        }
    }
}

/// Instant preview editing state shared by the view and the app coordinator.
#[derive(Default)]
pub struct InstantPreview {
    active: Option<ActiveBlock>,
    /// Rune field model for the active block's source text (only mounted while `active` is set).
    editor: TextEdit,
    /// Last known block/selection source byte offset for preview <-> Source editor positioning.
    anchor: Option<usize>,
    /// Pending return target while the Source editor was opened from a custom block's 源码 button.
    source_return: Option<CustomSourceReturn>,
}

impl InstantPreview {
    /// Active block metadata, if one is being edited inline.
    pub fn active(&self) -> Option<&ActiveBlock> {
        self.active.as_ref()
    }

    /// Active block byte range in the shared document source.
    pub fn active_range(&self) -> Option<Range<usize>> {
        self.active.as_ref().map(|active| active.range.clone())
    }

    /// Read-only view of the inline block field model.
    pub fn editor(&self) -> &TextEdit {
        &self.editor
    }

    /// Mutable inline block field model for the Rune `TextArea` binding.
    pub fn editor_mut(&mut self) -> &mut TextEdit {
        &mut self.editor
    }

    /// Last remembered source offset (active block selection or mode-switch caret).
    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    /// Remembers an explicit source offset for later mode-switch positioning.
    pub fn set_anchor(&mut self, offset: Option<usize>) {
        self.anchor = offset;
    }

    /// Drops all instant-preview editing state (leaving the document/library or reading mode).
    pub fn reset(&mut self) {
        self.active = None;
        self.editor = TextEdit::default();
        self.anchor = None;
        self.source_return = None;
    }

    /// Captures the custom-block Source-editor return state before the app switches screens. The
    /// active inline block (if any) stays mounted so it can be restored on return.
    pub fn begin_custom_source_return(&mut self, source: &str, range: Range<usize>) {
        let active = self.active.as_ref().and_then(|active| {
            self.selection_in_source()
                .map(|selection| SourceReturnActive {
                    range: active.range.clone(),
                    selection,
                })
        });
        self.source_return = Some(CustomSourceReturn {
            range,
            source_at_entry: source.to_owned(),
            active,
        });
    }

    /// Drops a pending custom-block Source return target (entering Source normally or reading).
    pub fn clear_custom_source_return(&mut self) {
        self.source_return = None;
    }

    /// Whether a Source-editor visit opened from a custom block still needs its preview state
    /// restored on return.
    pub fn has_custom_source_return(&self) -> bool {
        self.source_return.is_some()
    }

    /// Restores the preview target captured by [`Self::begin_custom_source_return`] against the
    /// current source/block view, mapping byte ranges through any edits made in Source. The return
    /// state is always consumed. If a previously active standard block was deleted in Source,
    /// `block_at_offset` deterministically reopens the containing/next/first/last remaining
    /// editable block with a clamped selection, or clears active state and returns `None` when no
    /// editable standard block remains. For a custom-block visit without an active standard block,
    /// the mapped range resolves to an overlapping source-entry custom block or, if the original
    /// block was deleted/moved, to the nearest remaining source-entry custom block (document-order
    /// tie-break); when no source-entry custom block remains it returns `None` so the caller falls
    /// back to ordinary source-position restoration.
    pub fn finish_custom_source_return(
        &mut self,
        source: &str,
        blocks: &[Block],
    ) -> Option<RestoredPosition> {
        let ret = self.source_return.take()?;
        let change = source_change(&ret.source_at_entry, source);
        let map = |offset: usize| {
            change
                .as_ref()
                .map_or(offset, |c| c.map_offset(offset, true))
        };
        if let Some(active) = ret.active {
            let editable = editable_blocks(source, blocks);
            let mapped_start = map(active.range.start);
            if let Some(block) = block_at_offset(&editable, mapped_start, source.len()).cloned() {
                let anchor = local_selection_offset(&block, map(active.selection.0));
                let focus = local_selection_offset(&block, map(active.selection.1));
                self.open(source, block.range, block.kind, Some((anchor, focus)));
                return Some(RestoredPosition::active());
            }
            self.active = None;
            self.editor = TextEdit::default();
            return None;
        }
        self.active = None;
        self.editor = TextEdit::default();
        let mapped_start = map(ret.range.start);
        let mapped_end = map(ret.range.end);
        let target = find_custom_source_block(blocks, mapped_start..mapped_end)?;
        let (scroll_key, focus_key) = custom_source_keys(&target.kind)?;
        self.anchor = Some(target.range.start);
        Some(RestoredPosition {
            scroll_key,
            focus_key: Some(focus_key),
        })
    }

    /// Opens `range` as the active inline block, seeding the field with its source slice and
    /// optional local caret/selection offsets.
    pub fn open(
        &mut self,
        source: &str,
        range: Range<usize>,
        kind: InstantBlockKind,
        selection: Option<(usize, usize)>,
    ) {
        let start = floor_char_boundary(source, range.start.min(source.len()));
        let end = floor_char_boundary(source, range.end.clamp(start, source.len()));
        let text = source[start..end].to_owned();
        let mut editor = TextEdit::new(text);
        let len = editor.text.len();
        match selection {
            Some((anchor, focus)) => {
                let anchor = floor_char_boundary(&editor.text, anchor.min(len));
                let focus = floor_char_boundary(&editor.text, focus.min(len));
                editor.set_selection(anchor, focus);
            }
            None => editor.set_caret(len),
        }
        editor.clear_history();
        self.editor = editor;
        self.active = Some(ActiveBlock {
            range: start..end,
            kind,
        });
        self.anchor = Some(start);
    }

    /// Closes the active block, remembering its local caret offset as the source-mode anchor so
    /// switching to the Source editor lands back in the same block.
    pub fn close(&mut self) {
        if let Some(active) = self.active.take() {
            let local = floor_char_boundary(
                &self.editor.text,
                self.editor.anchor.min(self.editor.text.len()),
            );
            self.anchor = Some(active.range.start + local);
        }
        self.editor = TextEdit::default();
    }

    /// Clamped local selection `(anchor, focus)` inside the active block field.
    pub fn local_selection(&self) -> Option<(usize, usize)> {
        self.active.as_ref()?;
        let len = self.editor.text.len();
        let anchor = floor_char_boundary(&self.editor.text, self.editor.anchor.min(len));
        let focus = floor_char_boundary(&self.editor.text, self.editor.focus.min(len));
        Some((anchor, focus))
    }

    /// Source selection `(anchor, focus)` corresponding to the active block's local selection.
    pub fn selection_in_source(&self) -> Option<(usize, usize)> {
        let active = self.active.as_ref()?;
        let (anchor, focus) = self.local_selection()?;
        Some((active.range.start + anchor, active.range.start + focus))
    }

    /// Updates the active block's kind after an in-place reclassification (e.g. `# ` typed at
    /// the block start) without disturbing the field model or selection.
    pub fn set_active_kind(&mut self, kind: InstantBlockKind) {
        if let Some(active) = self.active.as_mut() {
            active.kind = kind;
        }
    }

    /// Ends an active IME composition, committing its preedit text into the local field model.
    /// Returns whether a composition was finished.
    pub fn finish_composition(&mut self) -> bool {
        self.editor.finish_composition()
    }

    /// Re-seeds the active block and selection after the shared source changed underneath it
    /// (shared undo/redo). Maps the old block start and selection offsets through `change`,
    /// selects the editable block containing the mapped start, and clamps the selection into it.
    /// Returns false and resets instant state when no editable standard block remains.
    pub fn resync_after_source_change(
        &mut self,
        source: &str,
        editable: &[EditableBlock],
        change: Option<&SourceChange>,
        old_active: &ActiveBlock,
        old_selection: (usize, usize),
    ) -> bool {
        let map = |offset: usize| change.map_or(offset, |change| change.map_offset(offset, true));
        let mapped_start = map(old_active.range.start);
        let mapped_anchor = map(old_selection.0);
        let mapped_focus = map(old_selection.1);
        let Some(block) = block_at_offset(editable, mapped_start, source.len()).cloned() else {
            self.reset();
            return false;
        };
        let anchor = local_selection_offset(&block, mapped_anchor);
        let focus = local_selection_offset(&block, mapped_focus);
        self.open(source, block.range, block.kind, Some((anchor, focus)));
        true
    }

    /// Applies the active block's local field edits back into the shared [`EditingSession`] as a
    /// minimal source range replacement so the session keeps its own undo history and autosave
    /// debounce. Returns the edit outcome when the source changed; stale/out-of-range active
    /// ranges are left untouched (no data loss or corruption).
    pub fn commit_edit(&mut self, session: &mut EditingSession, now: f64) -> Option<EditOutcome> {
        let range = self.active.as_ref()?.range.clone();
        let source = session.source();
        if !editable_range(source, &range) {
            return None;
        }
        let old = &source[range.clone()];
        let new = self.editor.text.clone();
        let (rel_start, rel_end, replacement) = minimal_change(old, &new)?;
        let global = (range.start + rel_start)..(range.start + rel_end);
        let outcome = session.replace_range(global, &replacement, now);
        if let Some(active) = self.active.as_mut() {
            active.range.end = active.range.start + new.len();
        }
        // The shared EditingSession owns undo history; the inline field model is only a view.
        self.editor.clear_history();
        self.anchor = Some(range.start);
        Some(outcome)
    }
}

fn editable_range(source: &str, range: &Range<usize>) -> bool {
    if range.start > range.end || range.end > source.len() {
        return false;
    }
    source.is_char_boundary(range.start) && source.is_char_boundary(range.end)
}

/// A minimal single byte-range replacement turning one source string into another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceChange {
    pub old: Range<usize>,
    pub new: Range<usize>,
}

impl SourceChange {
    /// Maps a byte offset in the old source to the corresponding offset in the new source.
    /// Offsets before/after the replaced range shift by the length delta; offsets inside the
    /// old range clamp into the replacement range. A zero-width old range at `offset` maps to
    /// the end of an insertion when `prefer_right` is set, so a caret after a redone insertion
    /// stays after the restored text.
    pub fn map_offset(&self, offset: usize, prefer_right: bool) -> usize {
        if offset < self.old.start {
            offset
        } else if offset > self.old.end {
            offset - self.old.end + self.new.end
        } else if self.old.is_empty() {
            if prefer_right {
                self.new.end
            } else {
                self.new.start
            }
        } else {
            let inserted = self.new.end - self.new.start;
            self.new.start + (offset - self.old.start).min(inserted)
        }
    }
}

/// Minimal single byte replacement from `old` to `new`, or `None` when equal.
pub fn source_change(old: &str, new: &str) -> Option<SourceChange> {
    if old == new {
        return None;
    }
    let prefix = minimal_prefix_boundary(old, new);
    let suffix = minimal_suffix_boundary(&old[prefix..], &new[prefix..]);
    Some(SourceChange {
        old: prefix..old.len() - suffix,
        new: prefix..new.len() - suffix,
    })
}

/// Byte range + replacement text of the minimal single edit turning `old` into `new`.
fn minimal_change(old: &str, new: &str) -> Option<(usize, usize, String)> {
    let change = source_change(old, new)?;
    Some((
        change.old.start,
        change.old.end,
        new[change.new.clone()].to_owned(),
    ))
}

fn minimal_prefix_boundary(old: &str, new: &str) -> usize {
    let old_bytes = old.as_bytes();
    let new_bytes = new.as_bytes();
    let max_prefix = old_bytes.len().min(new_bytes.len());
    let mut prefix = 0usize;
    while prefix < max_prefix && old_bytes[prefix] == new_bytes[prefix] {
        prefix += 1;
    }
    while prefix > 0 && (!old.is_char_boundary(prefix) || !new.is_char_boundary(prefix)) {
        prefix -= 1;
    }
    prefix
}

fn minimal_suffix_boundary(old: &str, new: &str) -> usize {
    let old_bytes = old.as_bytes();
    let new_bytes = new.as_bytes();
    let max_suffix = old_bytes.len().min(new_bytes.len());
    let mut suffix = 0usize;
    while suffix < max_suffix
        && old_bytes[old_bytes.len() - 1 - suffix] == new_bytes[new_bytes.len() - 1 - suffix]
    {
        suffix += 1;
    }
    while suffix > 0
        && (!old.is_char_boundary(old.len() - suffix) || !new.is_char_boundary(new.len() - suffix))
    {
        suffix -= 1;
    }
    suffix
}

/// One source line with offsets recorded relative to the supplied chunk.
struct BlockLine<'a> {
    start: usize,
    text: &'a str,
    text_end: usize,
}

fn block_lines(source: &str) -> Vec<BlockLine<'_>> {
    let mut lines = Vec::new();
    let mut offset = 0usize;
    for raw in source.split_inclusive('\n') {
        let start = offset;
        offset += raw.len();
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let text = line.strip_suffix('\r').unwrap_or(line);
        lines.push(BlockLine {
            start,
            text,
            text_end: start + text.len(),
        });
    }
    lines
}

/// Scans one top-level ordinary Markdown chunk into editable top-level blocks. Fenced/indented
/// code, headings, lists/task lists, blockquotes, tables, display math, standalone images,
/// thematic breaks and HTML comments stay whole; every returned range is a contiguous slice of
/// the chunk excluding surrounding blank separator lines.
pub fn scan_markdown_blocks(text: &str, base: usize) -> Vec<EditableBlock> {
    let lines = block_lines(text);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        if lines[i].text.trim().is_empty() {
            i += 1;
            continue;
        }
        let (last, kind) = scan_block(&lines, i);
        push_block(&mut out, &lines, i, last, base, kind);
        i = last + 1;
    }
    out
}

fn scan_block(lines: &[BlockLine<'_>], i: usize) -> (usize, InstantBlockKind) {
    if let Some(block) = scan_simple_block(lines, i) {
        return block;
    }
    if let Some(last) = scan_fenced_code(lines, i) {
        return (last, InstantBlockKind::Code);
    }
    if let Some((last, kind)) = display_math_block(lines, i) {
        return (last, kind);
    }
    if is_quote_line(lines[i].text) {
        return (consume_blockquote(lines, i), InstantBlockKind::Quote);
    }
    if parse_list_marker(lines[i].text).is_some() {
        return scan_list(lines, i);
    }
    if let Some(last) = scan_indented_code(lines, i) {
        return (last, InstantBlockKind::Code);
    }
    scan_paragraph(lines, i)
}

fn scan_simple_block(lines: &[BlockLine<'_>], i: usize) -> Option<(usize, InstantBlockKind)> {
    if atx_heading_content(lines[i].text).is_some() {
        return Some((i, InstantBlockKind::Heading));
    }
    if thematic_break(lines[i].text) {
        return Some((i, InstantBlockKind::ThematicBreak));
    }
    if is_html_comment_start(lines[i].text) {
        return Some((scan_html_comment(lines, i), InstantBlockKind::Html));
    }
    None
}

fn scan_fenced_code(lines: &[BlockLine<'_>], i: usize) -> Option<usize> {
    let open = opening_fence(lines[i].text)?;
    let close = lines
        .iter()
        .enumerate()
        .skip(i + 1)
        .find(|(_, line)| is_closing_fence(line.text, open.marker, open.len))
        .map(|(index, _)| index);
    Some(close.unwrap_or(lines.len() - 1))
}

fn scan_html_comment(lines: &[BlockLine<'_>], i: usize) -> usize {
    lines
        .iter()
        .enumerate()
        .skip(i)
        .find(|(_, line)| line.text.contains("-->"))
        .map_or(lines.len() - 1, |(index, _)| index)
}

fn scan_list(lines: &[BlockLine<'_>], i: usize) -> (usize, InstantBlockKind) {
    let last = consume_list(lines, i);
    let kind = if lines[i..=last].iter().any(|line| is_task_line(line.text)) {
        InstantBlockKind::TaskList
    } else {
        InstantBlockKind::List
    };
    (last, kind)
}

fn scan_indented_code(lines: &[BlockLine<'_>], i: usize) -> Option<usize> {
    if leading_indent_columns(lines[i].text) < 4 {
        return None;
    }
    let mut last = i;
    for (j, line) in lines.iter().enumerate().skip(i + 1) {
        if line.text.trim().is_empty() {
            continue;
        }
        if leading_indent_columns(line.text) >= 4 {
            last = j;
            continue;
        }
        break;
    }
    Some(last)
}

fn scan_paragraph(lines: &[BlockLine<'_>], i: usize) -> (usize, InstantBlockKind) {
    let mut last = i;
    let mut j = i + 1;
    while j < lines.len() {
        let line = lines[j].text;
        if line.trim().is_empty() {
            break;
        }
        if setext_underline_level(line).is_some() {
            if !is_link_definition_only(&lines[i..j]) {
                return (j, InstantBlockKind::Heading);
            }
            break;
        }
        if block_starter_line(line) {
            break;
        }
        last = j;
        j += 1;
    }
    (last, classify_paragraph(&lines[i..=last]))
}

fn push_block(
    out: &mut Vec<EditableBlock>,
    lines: &[BlockLine<'_>],
    first: usize,
    last: usize,
    base: usize,
    kind: InstantBlockKind,
) {
    let start = base + lines[first].start;
    let end = base + lines[last].text_end;
    if end > start {
        out.push(EditableBlock {
            range: start..end,
            kind,
        });
    }
}

fn display_math_block(lines: &[BlockLine<'_>], i: usize) -> Option<(usize, InstantBlockKind)> {
    let trimmed = lines[i].text.trim_start();
    let (open, close) = if let Some(rest) = trimmed.strip_prefix("$$") {
        (rest, "$$")
    } else {
        (trimmed.strip_prefix("\\[")?, "\\]")
    };
    let trimmed_end = trimmed.trim_end();
    if open.contains(close) {
        // Single-line `$$...$$` / `\[...\]` display math closes on the same line.
        return trimmed_end
            .ends_with(close)
            .then_some((i, InstantBlockKind::Math));
    }
    let mut j = i + 1;
    while j < lines.len() && !lines[j].text.trim().is_empty() {
        if lines[j].text.contains(close) {
            return Some((j, InstantBlockKind::Math));
        }
        j += 1;
    }
    None
}

fn consume_blockquote(lines: &[BlockLine<'_>], start: usize) -> usize {
    let mut last = start;
    let mut quote_lazy = true;
    let mut j = start + 1;
    while j < lines.len() {
        let text = lines[j].text;
        if is_quote_line(text) {
            let content = text.trim_start().trim_start_matches('>').trim_start();
            quote_lazy = !content.trim().is_empty();
            last = j;
            j += 1;
            continue;
        }
        if text.trim().is_empty() {
            break;
        }
        if quote_lazy && !block_starter_line(text) {
            last = j;
            j += 1;
            continue;
        }
        break;
    }
    last
}

struct ListScan {
    stack: Vec<ListMarker>,
    last: usize,
    lazy: bool,
    after_blank: bool,
}

fn consume_list(lines: &[BlockLine<'_>], start: usize) -> usize {
    let Some(first) = parse_list_marker(lines[start].text) else {
        return start;
    };
    let mut state = ListScan {
        stack: vec![first],
        last: start,
        lazy: first.has_content,
        after_blank: false,
    };
    for (j, line) in lines.iter().enumerate().skip(start + 1) {
        if !list_step(&mut state, line.text, j) {
            break;
        }
    }
    state.last
}

fn list_step(state: &mut ListScan, text: &str, j: usize) -> bool {
    if text.trim().is_empty() {
        state.after_blank = true;
        state.lazy = false;
        return true;
    }
    if let Some(marker) = parse_list_marker(text) {
        pop_list_stack(&mut state.stack, &marker);
        state.lazy = marker.has_content;
        state.after_blank = false;
        state.stack.push(marker);
        state.last = j;
        return true;
    }
    list_continuation(state, text, j)
}

fn list_continuation(state: &mut ListScan, text: &str, j: usize) -> bool {
    let indent = leading_indent_columns(text);
    let block_starter = block_starter_line(text);
    let content_indent = state.stack.last().map_or(0, |entry| entry.content_indent);
    if state.after_blank {
        if indent < content_indent {
            return false;
        }
        state.after_blank = false;
    } else if indent < content_indent && !(state.lazy && !block_starter) {
        return false;
    }
    state.lazy = !block_starter;
    state.last = j;
    true
}
fn pop_list_stack(stack: &mut Vec<ListMarker>, marker: &ListMarker) {
    while stack
        .last()
        .is_some_and(|entry| entry.content_indent > marker.marker_indent)
    {
        stack.pop();
    }
}

fn is_task_line(line: &str) -> bool {
    if parse_list_marker(line).is_none() {
        return false;
    }
    let rest = line.trim_start_matches([' ', '\t']);
    let content = if let Some(after) = rest.strip_prefix(['-', '+', '*']) {
        after
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let Some(after_marker) = rest.get(digits..).and_then(|s| s.strip_prefix(['.', ')'])) else {
            return false;
        };
        after_marker
    };
    let content = content.trim_start_matches([' ', '\t']);
    let Some(after) = content.strip_prefix('[') else {
        return false;
    };
    let mut chars = after.chars();
    let Some(mark) = chars.next() else {
        return false;
    };
    if !matches!(mark, ' ' | 'x' | 'X') || chars.next() != Some(']') {
        return false;
    }
    matches!(chars.next(), None | Some(' ' | '\t'))
}

fn is_link_definition_only(lines: &[BlockLine<'_>]) -> bool {
    !lines.is_empty()
        && lines
            .iter()
            .all(|line| crate::blocks::reference_definition_label(line.text).is_some())
}

fn classify_paragraph(lines: &[BlockLine<'_>]) -> InstantBlockKind {
    let first = lines[0].text.trim();
    if is_table_start(lines) {
        return InstantBlockKind::Table;
    }
    if is_standalone_image(lines) {
        return InstantBlockKind::Image;
    }
    if first.starts_with('<') {
        return InstantBlockKind::Html;
    }
    InstantBlockKind::Paragraph
}

fn is_table_start(lines: &[BlockLine<'_>]) -> bool {
    lines.len() >= 2 && lines[1].text.contains('|') && is_table_delimiter(lines[1].text)
}

fn is_standalone_image(lines: &[BlockLine<'_>]) -> bool {
    let first = lines[0].text.trim();
    lines.len() == 1 && first.starts_with("![") && first.ends_with(')')
}

fn is_table_delimiter(line: &str) -> bool {
    let trimmed = line.trim();
    if !trimmed.contains('|') && !trimmed.contains('-') {
        return false;
    }
    let mut cells = 0usize;
    for cell in trimmed.trim_matches('|').split('|') {
        if !valid_table_cell(cell) {
            return false;
        }
        cells += 1;
    }
    cells > 0
}

fn valid_table_cell(cell: &str) -> bool {
    let cell = cell.trim();
    if cell.is_empty() {
        return false;
    }
    let cell = cell.trim_start_matches(':').trim_end_matches(':');
    cell.len() >= 3 && cell.bytes().all(|b| b == b'-')
}

/// Document-wide link reference definitions grouped for per-block Markdown rendering context, so
/// a reference-style link in one standard block still resolves a definition in another block.
/// Only definition-only paragraphs recognised by the scanner (single-line `[label]: destination`
/// form) are included; lines inside code/custom blocks are excluded.
pub fn document_reference_definitions(source: &str, blocks: &[Block]) -> String {
    let mut definitions = Vec::new();
    for block in blocks {
        if let BlockKind::Markdown { start, text } = &block.kind {
            for editable in scan_markdown_blocks(text, *start) {
                let slice = source.get(editable.range.clone()).unwrap_or("");
                if is_link_definition_text(slice) {
                    definitions.push(slice);
                }
            }
        }
    }
    definitions.join("\n\n")
}

fn is_link_definition_text(text: &str) -> bool {
    let mut any = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        any = true;
        if crate::blocks::reference_definition_label(line).is_none() {
            return false;
        }
    }
    any
}

/// Splits the ordered block-view pipeline into editable standard Markdown blocks. Custom blocks
/// (`tabs`/`fold`/enhanced code) and `[TOC]` are left out; a blank-only ordinary document gets one
/// placeholder block covering the source so it can still be edited inline.
pub fn editable_blocks(source: &str, blocks: &[Block]) -> Vec<EditableBlock> {
    let mut out = Vec::new();
    for block in blocks {
        if let BlockKind::Markdown { start, text } = &block.kind {
            out.extend(scan_markdown_blocks(text, *start));
        }
    }
    if out.is_empty()
        && blocks
            .iter()
            .all(|block| matches!(block.kind, BlockKind::Markdown { .. }))
        && source.trim().is_empty()
    {
        out.push(EditableBlock {
            range: 0..source.len(),
            kind: InstantBlockKind::Paragraph,
        });
    }
    out
}

/// Finds the editable block containing or nearest to `offset`, falling back to the first block
/// near the document start and the last block for out-of-range offsets past the source end.
pub fn block_at_offset(
    blocks: &[EditableBlock],
    offset: usize,
    source_len: usize,
) -> Option<&EditableBlock> {
    let first = blocks.first()?;
    let last = blocks.last()?;
    if offset <= first.range.start {
        return Some(first);
    }
    if offset >= source_len || offset > last.range.end {
        return Some(last);
    }
    if let Some(block) = blocks
        .iter()
        .find(|block| offset >= block.range.start && offset <= block.range.end)
    {
        return Some(block);
    }
    blocks
        .iter()
        .find(|block| block.range.start >= offset)
        .or(Some(last))
}

/// Stable element key of the accessible 源码 button belonging to the custom block with `id`.
pub fn custom_source_button_key(id: usize) -> String {
    format!("custom-source-{id}")
}

/// Element keys `(scroll_root, source_button)` of a source-entry custom block, or `None` for
/// standard Markdown and `[TOC]` blocks.
pub fn custom_source_keys(kind: &BlockKind) -> Option<(String, String)> {
    match kind {
        BlockKind::Tabs { id, .. } => {
            Some((format!("tabs-block-{id}"), custom_source_button_key(*id)))
        }
        BlockKind::Fold { id, .. } => {
            Some((format!("fold-wrapper-{id}"), custom_source_button_key(*id)))
        }
        BlockKind::Code { id, .. } => {
            Some((format!("code-group-{id}"), custom_source_button_key(*id)))
        }
        _ => None,
    }
}

/// Which source-entry custom block kind a 源码 button belongs to; used to re-resolve the clicked
/// block's live range after any pending edit/composition commits at click time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomSourceKind {
    Tabs,
    Fold,
    Code,
}

/// Resolves a source-entry custom block's live byte range by its stable custom-block ordinal and
/// kind from the current parsed blocks; returns `None` when that block no longer exists.
pub fn source_entry_range(
    blocks: &[Block],
    id: usize,
    kind: CustomSourceKind,
) -> Option<Range<usize>> {
    blocks.iter().find_map(|block| match (&block.kind, kind) {
        (BlockKind::Tabs { id: block_id, .. }, CustomSourceKind::Tabs)
        | (BlockKind::Fold { id: block_id, .. }, CustomSourceKind::Fold)
        | (BlockKind::Code { id: block_id, .. }, CustomSourceKind::Code)
            if *block_id == id =>
        {
            Some(block.range.clone())
        }
        _ => None,
    })
}

/// Finds the source-entry custom block that overlaps the mapped non-empty range; if the original
/// custom block was deleted/moved and no block overlaps, falls back to the nearest remaining
/// source-entry custom block by byte distance from `range.start` (earlier block wins ties); returns
/// `None` only when the document has no source-entry custom block left.
fn find_custom_source_block(blocks: &[Block], range: Range<usize>) -> Option<&Block> {
    let start = range.start.min(range.end);
    let end = range.start.max(range.end);
    let is_custom = |block: &&Block| {
        matches!(
            block.kind,
            BlockKind::Tabs { .. } | BlockKind::Fold { .. } | BlockKind::Code { .. }
        )
    };
    if start < end
        && let Some(direct) = blocks
            .iter()
            .filter(is_custom)
            .find(|block| start < block.range.end && block.range.start < end)
    {
        return Some(direct);
    }
    blocks.iter().filter(is_custom).min_by_key(|block| {
        let before = block.range.start.saturating_sub(start);
        let after = start.saturating_sub(block.range.end);
        before.max(after)
    })
}

/// Largest UTF-8 char boundary at or below `offset`, clamped to `source.len()`.
pub fn floor_char_boundary(source: &str, offset: usize) -> usize {
    let mut index = offset.min(source.len());
    while index > 0 && !source.is_char_boundary(index) {
        index -= 1;
    }
    index
}

/// Local selection offset of `source_offset` inside `block`, clamped to the block boundaries.
pub fn local_selection_offset(block: &EditableBlock, source_offset: usize) -> usize {
    if source_offset <= block.range.start {
        0
    } else if source_offset >= block.range.end {
        block.range.end - block.range.start
    } else {
        source_offset - block.range.start
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::BlockView;

    fn kinds(text: &str) -> Vec<(Range<usize>, InstantBlockKind)> {
        scan_markdown_blocks(text, 0)
            .into_iter()
            .map(|block| (block.range, block.kind))
            .collect()
    }

    #[test]
    fn scans_basic_standard_blocks_with_exact_ranges() {
        let doc =
            "# 标题\n\n段落一\n第二行\n\n- 甲\n- 乙\n\n> 引用\n\n```rust\nfn main() {}\n```\n";
        let blocks = kinds(doc);
        assert_eq!(
            blocks.iter().map(|(_, kind)| *kind).collect::<Vec<_>>(),
            vec![
                InstantBlockKind::Heading,
                InstantBlockKind::Paragraph,
                InstantBlockKind::List,
                InstantBlockKind::Quote,
                InstantBlockKind::Code
            ]
        );
        for (range, _) in &blocks {
            assert!(range.end > range.start);
            assert!(doc[range.clone()].trim() == &doc[range.clone()]);
            assert!(!doc[range.clone()].ends_with('\n'));
        }
        assert_eq!(&doc[blocks[0].0.clone()], "# 标题");
        assert_eq!(&doc[blocks[2].0.clone()], "- 甲\n- 乙");
        assert_eq!(&doc[blocks[4].0.clone()], "```rust\nfn main() {}\n```");
    }

    #[test]
    fn scans_task_lists_tables_math_images_rules_and_custom_offsets() {
        let doc = "- [ ] 待办\n- [x] 完成\n\n| 甲 | 乙 |\n| --- | --- |\n| 1 | 2 |\n\n$$\nE = mc^2\n$$\n\n\\[\nF = ma\n\\]\n\n\\[x^2\\]\n\n![图](a.png)\n\n---\n";
        let blocks = kinds(doc);
        let kinds: Vec<_> = blocks.iter().map(|(_, kind)| *kind).collect();
        assert_eq!(
            kinds,
            vec![
                InstantBlockKind::TaskList,
                InstantBlockKind::Table,
                InstantBlockKind::Math,
                InstantBlockKind::Math,
                InstantBlockKind::Math,
                InstantBlockKind::Image,
                InstantBlockKind::ThematicBreak,
            ]
        );
        // Both `$$` and `\[...\]` display-math delimiters keep exact whole-block ranges.
        assert_eq!(&doc[blocks[3].0.clone()], "\\[\nF = ma\n\\]");
        assert_eq!(&doc[blocks[4].0.clone()], "\\[x^2\\]");
        // Base offset is added to every range.
        let shifted = scan_markdown_blocks("段落", 10);
        assert_eq!(shifted[0].range, 10..16);
    }

    #[test]
    fn collects_document_reference_definitions_for_cross_block_links() {
        let doc = "[文字][ref]\n\n[ref]: note.md\n\n```\n[no]: code\n```\n\n[注释]: x\n";
        let mut view = BlockView::default();
        view.sync(doc);
        let defs = document_reference_definitions(doc, view.blocks());
        assert_eq!(defs, "[ref]: note.md\n\n[注释]: x");
        let empty = document_reference_definitions("普通段落", view.blocks());
        assert!(empty.is_empty());
    }

    #[test]
    fn source_change_maps_offsets_across_insertions_and_deletions() {
        let inserted = source_change("ab\ncd", "ab\nnewcd").unwrap();
        assert_eq!(inserted.old, 3..3);
        assert_eq!(inserted.new, 3..6);
        assert_eq!(inserted.map_offset(0, true), 0);
        assert_eq!(inserted.map_offset(3, false), 3);
        assert_eq!(inserted.map_offset(3, true), 6);
        assert_eq!(inserted.map_offset(4, true), 7);

        let deleted = source_change("ab\nnewcd", "ab\ncd").unwrap();
        assert_eq!(deleted.old, 3..6);
        assert_eq!(deleted.new, 3..3);
        assert_eq!(deleted.map_offset(4, true), 3);
        assert_eq!(deleted.map_offset(7, true), 4);
        assert_eq!(source_change("same", "same"), None);
    }

    #[test]
    fn resync_after_source_change_keeps_a_later_block_active() {
        let mut preview = InstantPreview::default();
        let old = "# A\n\nBBBB\n\nC。\n";
        preview.open(old, 11..15, InstantBlockKind::Paragraph, Some((4, 4)));
        assert_eq!(preview.active_range(), Some(11..15));
        let new_source = "# A\n\nB\n\nC。\n";
        let change = source_change(old, new_source).unwrap();
        let mut view = BlockView::default();
        view.sync(new_source);
        let editable = editable_blocks(new_source, view.blocks());
        assert!(preview.resync_after_source_change(
            new_source,
            &editable,
            Some(&change),
            &ActiveBlock {
                range: 11..15,
                kind: InstantBlockKind::Paragraph,
            },
            (15, 15),
        ));
        assert_eq!(preview.active_range(), Some(8..12));
        assert_eq!(preview.editor().text, "C。");
        assert_eq!(preview.selection_in_source(), Some((12, 12)));
    }

    #[test]
    fn handles_setext_heading_and_unclosed_fence_safely() {
        let doc = "标题\n===\n\n```\n未闭合\n";
        let blocks = kinds(doc);
        assert_eq!(blocks[0].1, InstantBlockKind::Heading);
        assert_eq!(&doc[blocks[0].0.clone()], "标题\n===");
        assert_eq!(blocks[1].1, InstantBlockKind::Code);
        assert_eq!(&doc[blocks[1].0.clone()], "```\n未闭合");
    }

    #[test]
    fn editable_blocks_skips_custom_blocks_and_covers_empty_documents() {
        let doc = "# 标题\n\n<!-- fold -->\n**摘要**\n\n正文\n<!-- /fold -->\n\n尾段";
        let mut view = BlockView::default();
        view.sync(doc);
        let editable = editable_blocks(doc, view.blocks());
        let texts: Vec<&str> = editable
            .iter()
            .map(|block| &doc[block.range.clone()])
            .collect();
        assert_eq!(texts, vec!["# 标题", "尾段"]);
        let mut empty_view = BlockView::default();
        empty_view.sync("");
        let placeholder = editable_blocks("", empty_view.blocks());
        assert_eq!(placeholder.len(), 1);
        assert_eq!(placeholder[0].range, 0..0);
    }

    #[test]
    fn minimal_change_computes_one_compact_replacement() {
        assert_eq!(minimal_change("abc", "abc"), None);
        assert_eq!(
            minimal_change("abcd", "abXYd"),
            Some((2, 3, "XY".to_owned()))
        );
        assert_eq!(
            minimal_change("你好世界", "你好朋友"),
            Some((6, 12, "朋友".to_owned()))
        );
        assert_eq!(
            minimal_change("旧", "新内容"),
            Some((0, 3, "新内容".to_owned()))
        );
    }

    #[test]
    fn active_block_tracks_local_edits_selection_and_close_anchor() {
        let dir = std::env::temp_dir().join(format!(
            "amarkdown-instant-unit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |time| time.as_nanos())
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("note.md"), "ab\ncd").unwrap();
        let files = crate::files::LocalDir::new(&dir);
        let mut session = EditingSession::default();
        session.open(&files, "note.md").unwrap();
        let mut preview = InstantPreview::default();
        assert!(preview.active().is_none());
        assert_eq!(preview.selection_in_source(), None);
        preview.open("ab\ncd", 3..5, InstantBlockKind::Paragraph, Some((0, 2)));
        assert_eq!(preview.active_range(), Some(3..5));
        assert_eq!(preview.editor().text, "cd");
        assert_eq!(preview.selection_in_source(), Some((3, 5)));
        // The local edit becomes a minimal range replacement in the shared session buffer.
        preview.editor_mut().set_selection(0, 2);
        preview.editor_mut().insert("cd!");
        assert_eq!(preview.active_range(), Some(3..5));
        preview.commit_edit(&mut session, 0.0);
        assert_eq!(preview.active_range(), Some(3..6));
        assert_eq!(session.source(), "ab\ncd!");
        assert_eq!(preview.selection_in_source(), Some((6, 6)));
        // An unchanged field model commits nothing.
        preview.commit_edit(&mut session, 0.0);
        preview.close();
        assert!(preview.active().is_none());
        assert_eq!(preview.anchor(), Some(6));
        // Opening an out-of-range selection clamps it to a valid boundary range explicitly.
        preview.open("ab\ncd!", 100..200, InstantBlockKind::Paragraph, None);
        assert_eq!(preview.active_range(), Some(6..6));
        assert_eq!(preview.editor().text, "");
        // A stale/out-of-range active range with a non-empty local edit is rejected without
        // touching the source.
        preview.editor_mut().insert("x");
        preview.active.as_mut().unwrap().range = 100..200;
        assert_eq!(preview.commit_edit(&mut session, 0.0), None);
        assert_eq!(session.source(), "ab\ncd!");
        preview.reset();
        assert_eq!(preview.anchor(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scans_ordered_indented_lazy_quote_html_and_math_variants() {
        let doc = "1. 第一项\n   续行\n2. 第二项\n\n段落\n\n    缩进代码\n\n> 引用首行\n懒惰续行\n\n<div>\n块 HTML\n</div>\n\n$$x^2$$\n\n$$\ny = 1\n$$\n";
        let found = kinds(doc);
        let got: Vec<_> = found.iter().map(|(_, kind)| *kind).collect();
        assert_eq!(
            got,
            vec![
                InstantBlockKind::List,
                InstantBlockKind::Paragraph,
                InstantBlockKind::Code,
                InstantBlockKind::Quote,
                InstantBlockKind::Html,
                InstantBlockKind::Math,
                InstantBlockKind::Math,
            ]
        );
        assert_eq!(&doc[found[0].0.clone()], "1. 第一项\n   续行\n2. 第二项");
        assert_eq!(&doc[found[2].0.clone()], "    缩进代码");
        assert_eq!(&doc[found[3].0.clone()], "> 引用首行\n懒惰续行");
    }

    #[test]
    fn parses_table_without_outer_pipes_and_ignores_definitions() {
        let doc = "甲 | 乙\n--- | ---\n1 | 2\n\n[ref]: destination\n\n%% 原样段落";
        let found = kinds(doc);
        assert_eq!(found[0].1, InstantBlockKind::Table);
        assert_eq!(&doc[found[0].0.clone()], "甲 | 乙\n--- | ---\n1 | 2");
        assert_eq!(found[1].1, InstantBlockKind::Paragraph);
        assert_eq!(&doc[found[1].0.clone()], "[ref]: destination");
        assert_eq!(found[2].1, InstantBlockKind::Paragraph);
    }

    #[test]
    fn block_offset_lookup_falls_back_to_first_and_last() {
        let blocks = vec![
            EditableBlock {
                range: 2..6,
                kind: InstantBlockKind::Paragraph,
            },
            EditableBlock {
                range: 8..12,
                kind: InstantBlockKind::Paragraph,
            },
        ];
        assert_eq!(block_at_offset(&blocks, 0, 12).unwrap().range, 2..6);
        assert_eq!(block_at_offset(&blocks, 5, 12).unwrap().range, 2..6);
        assert_eq!(block_at_offset(&blocks, 7, 12).unwrap().range, 8..12);
        assert_eq!(block_at_offset(&blocks, 99, 12).unwrap().range, 8..12);
        assert_eq!(local_selection_offset(&blocks[0], 1), 0);
        assert_eq!(local_selection_offset(&blocks[0], 4), 2);
        assert_eq!(local_selection_offset(&blocks[0], 99), 4);
    }
}
