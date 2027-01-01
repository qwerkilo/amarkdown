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

use crate::block_index::{LeafBlock, LeafKind, LeafUpdate};
use crate::blocks::{
    Block, BlockKind, ListKind, ListPrefix, instant_atx_heading_content as atx_heading_content,
    instant_block_starter_line as block_starter_line, instant_is_closing_fence as is_closing_fence,
    instant_is_html_comment_start as is_html_comment_start, instant_is_quote_line as is_quote_line,
    instant_leading_indent_columns as leading_indent_columns,
    instant_opening_fence as opening_fence_raw,
    instant_setext_underline_level as setext_underline_level,
    instant_thematic_break as thematic_break, parse_list_prefix, shift_offset,
};
use crate::format::{self, FormatAction};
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
    Toc,
    ThematicBreak,
    Html,
    Other,
}

const BLOCK_LABELS: [&str; 13] = [
    strings::BLOCK_PARAGRAPH,
    strings::BLOCK_HEADING,
    strings::BLOCK_LIST,
    strings::BLOCK_TASK_LIST,
    strings::BLOCK_QUOTE,
    strings::BLOCK_CODE,
    strings::BLOCK_TABLE,
    strings::BLOCK_MATH,
    strings::BLOCK_IMAGE,
    strings::BLOCK_TOC,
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
    let prefix = parse_list_prefix(line)?;
    Some(ListMarker {
        marker_indent: prefix.marker_indent,
        content_indent: prefix.content_indent,
        has_content: prefix.has_content,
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

/// Above this many preview slots the instant-preview document renders through Rune's
/// `virtual_rows`, mounting only the visible blocks plus overscan.
pub(crate) const PREVIEW_VIRTUAL_THRESHOLD: usize = 256;

/// One render slot in the instant-preview document order, cached per source revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PreviewSlot {
    Standard {
        ordinal: usize,
        block: EditableBlock,
        range: Range<usize>,
        key: String,
    },
    Custom {
        ordinal: usize,
        block_index: usize,
        range: Range<usize>,
        key: String,
    },
}

impl PreviewSlot {
    pub(crate) fn range(&self) -> &Range<usize> {
        match self {
            PreviewSlot::Standard { range, .. } | PreviewSlot::Custom { range, .. } => range,
        }
    }

    pub(crate) fn base_key(&self) -> &str {
        match self {
            PreviewSlot::Standard { key, .. } | PreviewSlot::Custom { key, .. } => key,
        }
    }

    pub(crate) fn standard(&self) -> Option<&EditableBlock> {
        match self {
            PreviewSlot::Standard { block, .. } => Some(block),
            PreviewSlot::Custom { .. } => None,
        }
    }

    fn ordinal(&self) -> usize {
        match self {
            PreviewSlot::Standard { ordinal, .. } | PreviewSlot::Custom { ordinal, .. } => *ordinal,
        }
    }
}

/// Source-derived preview slots, definitions, and editable block ranges cached once per
/// document revision so the view does not rescan the whole Markdown source every frame.
#[derive(Default, Clone, Debug)]
pub(crate) struct PreviewModel {
    slots: Vec<PreviewSlot>,
    editable: Vec<EditableBlock>,
    definitions: String,
}

impl PreviewModel {
    pub(crate) fn build(source: &str, blocks: &[Block]) -> Self {
        let mut slots = Vec::new();
        let mut editable = Vec::new();
        let mut ordinal = 0usize;
        for (block_index, block) in blocks.iter().enumerate() {
            match &block.kind {
                BlockKind::Markdown { start, text } => {
                    let slice = source.get(*start..*start + text.len()).unwrap_or("");
                    for block in scan_markdown_blocks(slice, *start) {
                        let key = rendered_block_key(ordinal);
                        editable.push(block.clone());
                        slots.push(PreviewSlot::Standard {
                            ordinal,
                            range: block.range.clone(),
                            block,
                            key,
                        });
                        ordinal += 1;
                    }
                }
                BlockKind::Toc => {
                    let block = EditableBlock {
                        range: block.range.clone(),
                        kind: InstantBlockKind::Toc,
                    };
                    let key = rendered_block_key(ordinal);
                    editable.push(block.clone());
                    slots.push(PreviewSlot::Standard {
                        ordinal,
                        range: block.range.clone(),
                        block,
                        key,
                    });
                    ordinal += 1;
                }
                kind => {
                    let range = block.range.clone();
                    let key = custom_source_keys(kind)
                        .map(|(key, _)| key)
                        .unwrap_or_else(|| format!("preview-row-{}", slots.len()));
                    slots.push(PreviewSlot::Custom {
                        ordinal,
                        block_index,
                        range,
                        key,
                    });
                }
            }
        }
        if slots.is_empty() && source.trim().is_empty() {
            let block = EditableBlock {
                range: 0..source.len(),
                kind: InstantBlockKind::Paragraph,
            };
            editable.push(block.clone());
            slots.push(PreviewSlot::Standard {
                ordinal: 0,
                range: block.range.clone(),
                block,
                key: rendered_block_key(0),
            });
        }
        Self {
            slots,
            editable,
            definitions: document_reference_definitions(source, blocks),
        }
    }

    /// Applies an ordinary in-text leaf update without rebuilding the whole preview model:
    /// only the affected leaf window's slots/editable blocks are rebuilt, later slots and
    /// editable ranges shift by the edit delta, and document-wide definitions stay cached.
    /// Returns `false` without mutating when the update shape or ranges cannot be applied.
    pub(crate) fn apply_incremental(
        &mut self,
        update: &LeafUpdate,
        blocks: &[Block],
        leaves: &[LeafBlock],
    ) -> bool {
        let Some((standard_before, old_standard)) = self.replacement_bounds(update, leaves.len())
        else {
            return false;
        };
        let Some((new_slots, new_editable, standard_after)) = build_leaf_slots(
            blocks,
            leaves,
            update.replace_start,
            update.replace_end,
            standard_before,
        ) else {
            return false;
        };
        let Some(editable_end) = replacement_editable_end(
            standard_before,
            old_standard,
            standard_after,
            self.editable.len(),
        ) else {
            return false;
        };
        if !tail_shiftable(
            &self.slots,
            &self.editable,
            update.replace_end,
            editable_end,
            update.delta,
        ) {
            return false;
        }
        self.replace_and_shift(
            update,
            standard_before,
            editable_end,
            new_slots,
            new_editable,
        );
        true
    }

    fn replacement_bounds(&self, update: &LeafUpdate, leaf_count: usize) -> Option<(usize, usize)> {
        if self.slots.len() != leaf_count
            || update.replace_start > update.replace_end
            || update.replace_end > self.slots.len()
            || update.replace_end - update.replace_start != update.rescanned
        {
            return None;
        }
        let standard_before = self.standard_before(update.replace_start)?;
        let old_standard =
            standard_in_slots(&self.slots, update.replace_start, update.replace_end)?;
        Some((standard_before, old_standard))
    }

    fn standard_before(&self, slot_index: usize) -> Option<usize> {
        if let Some(slot) = self.slots.get(slot_index) {
            return Some(slot.ordinal());
        }
        (slot_index == self.slots.len()).then_some(self.editable.len())
    }

    fn replace_and_shift(
        &mut self,
        update: &LeafUpdate,
        standard_before: usize,
        editable_end: usize,
        new_slots: Vec<PreviewSlot>,
        new_editable: Vec<EditableBlock>,
    ) {
        replace_in_place(
            &mut self.slots,
            update.replace_start..update.replace_end,
            new_slots,
        );
        replace_in_place(
            &mut self.editable,
            standard_before..editable_end,
            new_editable,
        );
        shift_after(
            &mut self.slots,
            &mut self.editable,
            update.replace_end,
            editable_end,
            update.delta,
        );
    }

    pub(crate) fn slots(&self) -> &[PreviewSlot] {
        &self.slots
    }

    /// Cached standard editable blocks in document order (same result as [`editable_blocks`]).
    pub(crate) fn editable(&self) -> &[EditableBlock] {
        &self.editable
    }

    pub(crate) fn definitions(&self) -> &str {
        &self.definitions
    }

    /// Rebuilds only the cached document-wide reference-definition string after a definition
    /// block edit; preview slots/editable ranges remain incrementally maintained.
    pub(crate) fn rebuild_definitions(&mut self, source: &str, blocks: &[Block]) {
        self.definitions = document_reference_definitions(source, blocks);
    }

    pub(crate) fn is_virtualized(&self) -> bool {
        self.slots.len() > PREVIEW_VIRTUAL_THRESHOLD
    }

    /// Row key for slot `index`, accounting for the currently active inline block.
    pub(crate) fn row_key(&self, index: usize, active: Option<&Range<usize>>) -> &str {
        let slot = &self.slots[index];
        match slot {
            PreviewSlot::Standard { block, .. } if active == Some(&block.range) => ACTIVE_BLOCK_KEY,
            _ => slot.base_key(),
        }
    }

    /// Whether `active` exactly matches a cached standard slot (otherwise the view falls back to
    /// the legacy dynamic split path for pending trailing-gap / transient ranges).
    pub(crate) fn active_matches_slot(&self, active: Option<&Range<usize>>) -> bool {
        match active {
            None => true,
            Some(range) => self
                .slots
                .iter()
                .any(|slot| slot.standard().is_some_and(|block| block.range == *range)),
        }
    }

    /// Row key of the slot containing source byte `offset`, for outline jumps in virtualized
    /// preview lists.
    pub(crate) fn row_key_for_offset(
        &self,
        offset: usize,
        active: Option<&Range<usize>>,
    ) -> Option<&str> {
        let index = self.slots.iter().position(|slot| {
            let range = slot.range();
            range.start <= offset && offset < range.end
        })?;
        Some(self.row_key(index, active))
    }
}

fn standard_in_slots(slots: &[PreviewSlot], start: usize, end: usize) -> Option<usize> {
    let range = slots.get(start..end)?;
    Some(
        range
            .iter()
            .filter(|slot| slot.standard().is_some())
            .count(),
    )
}

fn replacement_editable_end(
    standard_before: usize,
    old_standard: usize,
    standard_after: usize,
    editable_len: usize,
) -> Option<usize> {
    let editable_end = standard_before.checked_add(old_standard)?;
    if standard_after < standard_before
        || standard_after - standard_before != old_standard
        || editable_end > editable_len
    {
        return None;
    }
    Some(editable_end)
}

fn build_leaf_slots(
    blocks: &[Block],
    leaves: &[LeafBlock],
    start: usize,
    end: usize,
    standard_before: usize,
) -> Option<(Vec<PreviewSlot>, Vec<EditableBlock>, usize)> {
    let new_leaves = leaves.get(start..end)?;
    let mut slots = Vec::with_capacity(new_leaves.len());
    let mut editable = Vec::new();
    let mut ordinal = standard_before;
    for (offset, leaf) in new_leaves.iter().enumerate() {
        match leaf.kind {
            LeafKind::Standard(kind) => {
                let block = EditableBlock {
                    range: leaf.range.clone(),
                    kind,
                };
                let key = rendered_block_key(ordinal);
                slots.push(PreviewSlot::Standard {
                    ordinal,
                    range: leaf.range.clone(),
                    block: block.clone(),
                    key,
                });
                editable.push(block);
                ordinal += 1;
            }
            LeafKind::Custom => {
                let slot_index = start + offset;
                let key = blocks
                    .get(leaf.owner)
                    .and_then(|block| custom_source_keys(&block.kind))
                    .map(|(key, _)| key)
                    .unwrap_or_else(|| format!("preview-row-{slot_index}"));
                slots.push(PreviewSlot::Custom {
                    ordinal,
                    block_index: leaf.owner,
                    range: leaf.range.clone(),
                    key,
                });
            }
        }
    }
    Some((slots, editable, ordinal))
}

fn shifted_range(range: &Range<usize>, delta: isize) -> Option<Range<usize>> {
    Some(shift_offset(range.start, delta)?..shift_offset(range.end, delta)?)
}

fn replace_in_place<T>(target: &mut [T], range: Range<usize>, replacement: Vec<T>) {
    for (slot, new_value) in target[range].iter_mut().zip(replacement) {
        *slot = new_value;
    }
}

fn tail_shiftable(
    slots: &[PreviewSlot],
    editable: &[EditableBlock],
    slot_start: usize,
    editable_start: usize,
    delta: isize,
) -> bool {
    let slots_ok = crate::blocks::shiftable_bounds(
        slots.get(slot_start).map(|slot| slot.range().start),
        slots.last().map(|slot| slot.range().end),
        delta,
    );
    let editable_ok = crate::blocks::shiftable_bounds(
        editable.get(editable_start).map(|block| block.range.start),
        editable.last().map(|block| block.range.end),
        delta,
    );
    slots_ok && editable_ok
}

fn shift_after(
    slots: &mut [PreviewSlot],
    editable: &mut [EditableBlock],
    slot_start: usize,
    editable_start: usize,
    delta: isize,
) {
    for slot in &mut slots[slot_start..] {
        shift_slot(slot, delta);
    }
    for block in &mut editable[editable_start..] {
        if let Some(range) = shifted_range(&block.range, delta) {
            block.range = range;
        }
    }
}

fn shift_slot(slot: &mut PreviewSlot, delta: isize) {
    match slot {
        PreviewSlot::Standard { range, block, .. } => {
            let Some(new) = shifted_range(range, delta) else {
                return;
            };
            block.range = new.clone();
            *range = new;
        }
        PreviewSlot::Custom { range, .. } => {
            if let Some(new) = shifted_range(range, delta) {
                *range = new;
            }
        }
    }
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
    /// Whether the active document uses CRLF line endings for inserted structure lines.
    crlf: bool,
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
        self.crlf = false;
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
        self.crlf = source.contains("\r\n");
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

    /// Replaces `range` in the active local field model and applies `selection` as the resulting
    /// local selection. Used by toolbar formatting, slash insertion and smart structure keys;
    /// callers commit through the shared [`EditingSession`] afterwards.
    fn replace_local(
        &mut self,
        range: Range<usize>,
        replacement: &str,
        selection: Range<usize>,
    ) -> bool {
        if self.active.is_none() {
            return false;
        }
        let len = self.editor.text.len();
        let start = floor_char_boundary(&self.editor.text, range.start.min(len));
        let end = floor_char_boundary(&self.editor.text, range.end.max(range.start).min(len));
        if start > end {
            return false;
        }
        let mut next =
            String::with_capacity(self.editor.text.len() - (end - start) + replacement.len());
        next.push_str(&self.editor.text[..start]);
        next.push_str(replacement);
        next.push_str(&self.editor.text[end..]);
        let max_sel = next.len();
        let sel_start = floor_char_boundary(&next, selection.start.min(max_sel));
        let sel_end = floor_char_boundary(&next, selection.end.max(selection.start).min(max_sel));
        self.editor.replace_text(next);
        self.editor.set_selection(sel_start, sel_end);
        true
    }

    /// Applies one pure formatting action to the active block's local source selection/caret.
    /// Returns false when no block is active. The caller commits the resulting local edit through
    /// [`Self::commit_edit`] so it enters the shared undo history and autosave path.
    pub fn apply_format_local(&mut self, action: FormatAction) -> bool {
        let Some((anchor, focus)) = self.local_selection() else {
            return false;
        };
        let text = self.editor.text.clone();
        let edit = format::apply(&text, anchor.min(focus)..anchor.max(focus), action);
        self.replace_local(edit.range, &edit.replacement, edit.selection)
    }

    /// Replaces the entire active block's local field text with `text` and places the caret at
    /// its end. Used to replace an existing image block through the image embed flow.
    pub fn replace_all_local(&mut self, text: &str) -> bool {
        if self.active.is_none() {
            return false;
        }
        self.editor.replace_text(text.to_owned());
        let caret = self.editor.text.len();
        self.editor.set_selection(caret, caret);
        true
    }

    /// Replaces the active block's local selection (or inserts at its caret) with `snippet` and
    /// places the caret after it, matching the Source editor's palette insertion semantics.
    pub fn insert_local(&mut self, snippet: &str) -> bool {
        let Some((anchor, focus)) = self.local_selection() else {
            return false;
        };
        let start = anchor.min(focus);
        let end = anchor.max(focus);
        let snippet = self.local_line_endings(snippet);
        let caret = start.saturating_add(snippet.len());
        self.replace_local(start..end, &snippet, caret..caret)
    }

    fn local_line_endings(&self, text: &str) -> String {
        if !self.crlf {
            return text.to_owned();
        }
        text.replace("\r\n", "\n").replace('\n', "\r\n")
    }

    fn line_ending(&self) -> &'static str {
        if self.crlf { "\r\n" } else { "\n" }
    }

    /// Smart Enter inside the active block: on a list/task/ordered list line with content it
    /// inserts a newline plus the next list marker (continuation); on an empty list item it
    /// exits the list into a new paragraph context. Literal blocks keep plain newlines. Returns
    /// false for ordinary lines so the TextArea inserts a normal newline and live reparsing
    /// handles soft breaks and previews.
    pub fn smart_enter(&mut self) -> bool {
        let Some(kind) = self.active.as_ref().map(|active| active.kind) else {
            return false;
        };
        let Some((anchor, focus)) = self.local_selection() else {
            return false;
        };
        if anchor != focus {
            return self.crlf && self.insert_plain_newline(anchor, focus);
        }
        if !allows_smart_list_structure(kind) {
            return self.crlf && self.insert_plain_newline(anchor, focus);
        }
        let text = self.editor.text.clone();
        let (line_start, content_end, _) = line_bounds(&text, focus);
        let line = &text[line_start..content_end];
        let Some(prefix) = parse_list_line_prefix(line) else {
            return self.crlf && self.insert_plain_newline(anchor, focus);
        };
        let caret = focus.min(content_end);
        if caret < line_start + prefix.content_start {
            return self.crlf && self.insert_plain_newline(anchor, focus);
        }
        let content = &line[prefix.content_start..];
        if content.trim_matches([' ', '\t']).is_empty() {
            return self.exit_empty_list_item(&text, line_start, content_end);
        }
        let ending = self.line_ending();
        let insertion = format!("{ending}{}", prefix.next_line_prefix(line));
        let next_caret = caret + insertion.len();
        self.replace_local(caret..caret, &insertion, next_caret..next_caret)
    }

    fn insert_plain_newline(&mut self, anchor: usize, focus: usize) -> bool {
        let start = anchor.min(focus);
        let end = anchor.max(focus);
        let ending = self.line_ending();
        let caret = start + ending.len();
        self.replace_local(start..end, ending, caret..caret)
    }

    fn exit_empty_list_item(&mut self, text: &str, line_start: usize, content_end: usize) -> bool {
        if line_start == 0 && content_end == text.len() {
            return self.replace_local(0..content_end, "", 0..0);
        }
        let ending = self.line_ending();
        let caret = line_start + ending.len();
        self.replace_local(line_start..content_end, ending, caret..caret)
    }

    /// Smart Backspace inside the active block: immediately after a line-leading Markdown block
    /// prefix (`# `, `> `, `- `, `- [ ] `, `1. `, ``` etc.) it removes the whole prefix (preserving
    /// leading indentation) so block structure changes cleanly under live re-parsing. Inside
    /// literal blocks it only removes a fenced block's own opening/closing fence prefix, and
    /// otherwise returns false so the TextArea deletes one character.
    pub fn smart_backspace(&mut self) -> bool {
        let Some(kind) = self.active.as_ref().map(|active| active.kind) else {
            return false;
        };
        let Some((anchor, focus)) = self.local_selection() else {
            return false;
        };
        if anchor != focus || focus == 0 {
            return false;
        }
        let text = self.editor.text.clone();
        let (line_start, content_end, _) = line_bounds(&text, focus);
        let caret = focus.min(content_end);
        if caret <= line_start {
            return false;
        }
        let prefix = &text[line_start..caret];
        let indent_len = match kind {
            InstantBlockKind::Paragraph
            | InstantBlockKind::Heading
            | InstantBlockKind::Quote
            | InstantBlockKind::List
            | InstantBlockKind::TaskList => {
                let Some(indent_len) = matching_block_prefix_len(prefix) else {
                    return false;
                };
                indent_len
            }
            InstantBlockKind::Code => {
                if !is_active_fence_line(&text, line_start) {
                    return false;
                }
                let Some(indent_len) = matching_fence_prefix_len(prefix) else {
                    return false;
                };
                indent_len
            }
            _ => return false,
        };
        let remove_start = line_start + indent_len;
        self.replace_local(remove_start..caret, "", remove_start..remove_start)
    }

    /// Reconciles the active block after a local edit was committed to the shared source: keeps
    /// an exact single-block match (updating its kind), retargets the caret-containing block when
    /// an edit splits or merges blocks, keeps a blank trailing gap open so typing can start a new
    /// paragraph, and closes when the edited region became an unknown/custom block. Returns
    /// whether the active editor was retargeted to a different block/range (the caller should
    /// restore keyboard focus after the active card moves).
    pub fn reconcile_active(&mut self, source: &str, editable: &[EditableBlock]) -> bool {
        let Some(active) = self.active.clone() else {
            return false;
        };
        if !valid_active_range(&active.range, source) {
            self.reset();
            return false;
        }
        if let Some(block) = editable.iter().find(|block| block.range == active.range) {
            self.set_active_kind(block.kind);
            return false;
        }
        if source
            .get(active.range.clone())
            .is_some_and(|text| !text.trim().is_empty())
            && !standard_content_covers(source, &active.range, editable)
        {
            self.close();
            return false;
        }
        let Some((anchor_local, focus_local)) = self.local_selection() else {
            return false;
        };
        let anchor_src = active.range.start + anchor_local;
        let focus_src = active.range.start + focus_local;
        if let Some(block) =
            block_containing(editable, focus_src).or_else(|| block_containing(editable, anchor_src))
        {
            self.retarget_active(source, block, anchor_src, focus_src);
            return true;
        }
        self.reconcile_region(source, editable, &active, focus_src)
    }

    fn reconcile_region(
        &mut self,
        source: &str,
        editable: &[EditableBlock],
        active: &ActiveBlock,
        focus_src: usize,
    ) -> bool {
        let start = active.range.start;
        let end = active.range.end;
        let active_text = source.get(start..end).unwrap_or("");
        if active_text.trim().is_empty() {
            return false;
        }
        let contained: Vec<&EditableBlock> = editable
            .iter()
            .filter(|block| block.range.start >= start && block.range.end <= end)
            .collect();
        let Some(last) = contained.last() else {
            self.close();
            return false;
        };
        if is_pending_trailing_gap(source, active, last, contained.len()) {
            // A trailing blank line after the single contained block stays in the active
            // editor so the caret can begin the next paragraph; once text appears the next
            // reconcile retargets to the newly scanned block.
            return false;
        }
        if focus_in_leading_or_internal_gap(source, &active.range, &contained, focus_src) {
            // Exiting an empty list item between list blocks leaves the caret in the blank gap;
            // keep the region open until typing creates the new standard block there.
            return false;
        }
        let gap = source.get(last.range.end..end).unwrap_or("");
        if !gap.chars().all(char::is_whitespace) {
            self.close();
            return false;
        }
        self.retarget_active(source, last, focus_src, focus_src);
        true
    }

    fn retarget_active(
        &mut self,
        source: &str,
        block: &EditableBlock,
        anchor_src: usize,
        focus_src: usize,
    ) {
        let anchor = local_selection_offset(block, anchor_src);
        let focus = local_selection_offset(block, focus_src);
        self.open(
            source,
            block.range.clone(),
            block.kind,
            Some((anchor, focus)),
        );
    }

    /// Ends an active IME composition, committing its preedit text into the local field model.
    /// Returns whether a composition was finished.
    pub fn finish_composition(&mut self) -> bool {
        self.editor.finish_composition()
    }

    /// Re-seeds the active block and selection after the shared source changed underneath it
    /// (shared undo/redo). Maps the old block/selection offsets through `change`, selects the
    /// editable block containing the mapped caret, retargets split blocks, preserves a pending
    /// blank trailing gap when undoing new-block text, and clamps the selection into it.
    /// Returns false and resets instant state when no editable standard block remains.
    pub fn resync_after_source_change(
        &mut self,
        source: &str,
        editable: &[EditableBlock],
        change: Option<&SourceChange>,
        old_active: &ActiveBlock,
        old_selection: (usize, usize),
    ) -> bool {
        let map = |offset: usize, prefer_right: bool| {
            change.map_or(offset, |change| change.map_offset(offset, prefer_right))
        };
        let mapped_start = map(old_active.range.start, false);
        let mapped_end = map(old_active.range.end, true);
        let mapped_anchor = floor_char_boundary(source, map(old_selection.0, true));
        let mapped_focus = floor_char_boundary(source, map(old_selection.1, true));
        let containing = |pos: usize| {
            editable
                .iter()
                .find(|block| pos >= block.range.start && pos <= block.range.end)
        };
        if let Some(block) = containing(mapped_focus)
            .or_else(|| containing(mapped_anchor))
            .or_else(|| containing(mapped_start))
        {
            let anchor = local_selection_offset(block, mapped_anchor);
            let focus = local_selection_offset(block, mapped_focus);
            self.open(
                source,
                block.range.clone(),
                block.kind,
                Some((anchor, focus)),
            );
            return true;
        }
        // Undoing new-block text can leave the caret in a whitespace gap right after the
        // preceding editable block. Re-open that block plus the trailing gap so the next edit
        // (or redo) continues in the new paragraph rather than collapsing into the old block.
        let pos = mapped_focus.min(source.len());
        let preceding = editable.iter().rev().find(|block| {
            block.range.end <= pos
                && source
                    .get(block.range.end..pos)
                    .is_some_and(|gap| gap.chars().all(char::is_whitespace))
        });
        if let Some(block) = preceding {
            let mut end = pos;
            if mapped_end > end
                && mapped_end <= source.len()
                && source
                    .get(block.range.end..mapped_end)
                    .is_some_and(|gap| gap.chars().all(char::is_whitespace))
            {
                end = mapped_end;
            }
            if end > block.range.end {
                let anchor = local_offset_in_range(block.range.start, end, mapped_anchor);
                let focus = local_offset_in_range(block.range.start, end, mapped_focus);
                let pending = EditableBlock {
                    range: block.range.start..end,
                    kind: block.kind,
                };
                self.open(
                    source,
                    pending.range.clone(),
                    pending.kind,
                    Some((anchor, focus)),
                );
                return true;
            }
        }
        let Some(block) = block_at_offset(editable, mapped_focus, source.len()).cloned() else {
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
    /// Byte-length delta of the replacement (`new_len - old_len`), or `None` on invalid ranges.
    pub(crate) fn delta(&self) -> Option<isize> {
        let old_len = self.old.end.checked_sub(self.old.start)?;
        let new_len = self.new.end.checked_sub(self.new.start)?;
        isize::try_from(new_len)
            .ok()?
            .checked_sub(isize::try_from(old_len).ok()?)
    }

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
    let prefix = minimal_prefix_boundary(old, new);
    if prefix == old.len() && prefix == new.len() {
        return None;
    }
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

/// Compare bytes in large chunks so a long unchanged prefix/suffix uses the optimized slice
/// comparison instead of a byte-at-a-time Rust loop.
const CHANGE_SCAN_CHUNK: usize = 4096;

fn common_prefix_len(a: &[u8], b: &[u8]) -> usize {
    let max = a.len().min(b.len());
    let mut index = 0usize;
    while index + CHANGE_SCAN_CHUNK <= max
        && a[index..index + CHANGE_SCAN_CHUNK] == b[index..index + CHANGE_SCAN_CHUNK]
    {
        index += CHANGE_SCAN_CHUNK;
    }
    if index + CHANGE_SCAN_CHUNK <= max {
        let end = index + CHANGE_SCAN_CHUNK;
        while index < end && a[index] == b[index] {
            index += 1;
        }
        return index;
    }
    while index < max && a[index] == b[index] {
        index += 1;
    }
    index
}

fn common_suffix_len(a: &[u8], b: &[u8]) -> usize {
    let max = a.len().min(b.len());
    let mut suffix = 0usize;
    while suffix + CHANGE_SCAN_CHUNK <= max {
        let a_start = a.len() - suffix - CHANGE_SCAN_CHUNK;
        let b_start = b.len() - suffix - CHANGE_SCAN_CHUNK;
        if a[a_start..a_start + CHANGE_SCAN_CHUNK] != b[b_start..b_start + CHANGE_SCAN_CHUNK] {
            let mut matched = 0usize;
            while matched < CHANGE_SCAN_CHUNK
                && a[a.len() - 1 - suffix - matched] == b[b.len() - 1 - suffix - matched]
            {
                matched += 1;
            }
            return suffix + matched;
        }
        suffix += CHANGE_SCAN_CHUNK;
    }
    while suffix < max && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix] {
        suffix += 1;
    }
    suffix
}

fn minimal_prefix_boundary(old: &str, new: &str) -> usize {
    let mut prefix = common_prefix_len(old.as_bytes(), new.as_bytes());
    while prefix > 0 && (!old.is_char_boundary(prefix) || !new.is_char_boundary(prefix)) {
        prefix -= 1;
    }
    prefix
}

fn minimal_suffix_boundary(old: &str, new: &str) -> usize {
    let mut suffix = common_suffix_len(old.as_bytes(), new.as_bytes());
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
/// the chunk excluding surrounding blank separator lines. A UTF-8 BOM at the start of the
/// document is an encoding prefix, not editable content, so ranges begin after it.
pub fn scan_markdown_blocks(text: &str, base: usize) -> Vec<EditableBlock> {
    let (text, base) = if base == 0 {
        match text.strip_prefix('\u{feff}') {
            Some(rest) => (rest, base + '\u{feff}'.len_utf8()),
            None => (text, base),
        }
    } else {
        (text, base)
    };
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
    if let Some(last) = scan_indented_code(lines, i) {
        return (last, InstantBlockKind::Code);
    }
    if parse_list_marker(lines[i].text).is_some() {
        return scan_list(lines, i);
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
    parse_list_prefix(line).is_some_and(|prefix| {
        matches!(
            prefix.kind,
            ListKind::Task { .. } | ListKind::OrderedTask { .. }
        )
    })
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

pub(crate) fn is_link_definition_text(text: &str) -> bool {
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

/// Splits the ordered block-view pipeline into editable standard Markdown blocks, including
/// standalone `[TOC]` blocks. Custom blocks (`tabs`/`fold`/enhanced code) are left out; a
/// blank-only ordinary document gets one placeholder block covering the source so it can still be
/// edited inline.
pub fn editable_blocks(source: &str, blocks: &[Block]) -> Vec<EditableBlock> {
    let mut out = Vec::new();
    for block in blocks {
        match &block.kind {
            BlockKind::Markdown { start, text } => {
                out.extend(scan_markdown_blocks(text, *start));
            }
            BlockKind::Toc => out.push(EditableBlock {
                range: block.range.clone(),
                kind: InstantBlockKind::Toc,
            }),
            _ => {}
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
    local_offset_in_range(block.range.start, block.range.end, source_offset)
}

fn local_offset_in_range(start: usize, end: usize, source_offset: usize) -> usize {
    if source_offset <= start {
        0
    } else if source_offset >= end {
        end - start
    } else {
        source_offset - start
    }
}

/// Parses one list/task/ordered line prefix for smart keys, requiring the marker's separating
/// whitespace while sharing the canonical grammar with the block scanner.
fn parse_list_line_prefix(line: &str) -> Option<ListPrefix> {
    let prefix = parse_list_prefix(line)?;
    prefix.marker_spaced.then_some(prefix)
}

fn allows_smart_list_structure(kind: InstantBlockKind) -> bool {
    matches!(
        kind,
        InstantBlockKind::Paragraph
            | InstantBlockKind::Heading
            | InstantBlockKind::Quote
            | InstantBlockKind::List
            | InstantBlockKind::TaskList
    )
}

/// Byte offsets of the line containing `offset`: start, content end excluding `\r`/`\n`, and the
/// raw line break position (or text end).
fn line_bounds(text: &str, offset: usize) -> (usize, usize, usize) {
    let offset = offset.min(text.len());
    let line_start = text[..offset].rfind('\n').map_or(0, |index| index + 1);
    let line_end = text[line_start..]
        .find('\n')
        .map_or(text.len(), |index| line_start + index);
    let content_end = if line_end > line_start && text.as_bytes()[line_end - 1] == b'\r' {
        line_end - 1
    } else {
        line_end
    };
    (line_start, content_end, line_end)
}

/// Whether `line_start` belongs to the opening or first closing fence of the active fenced block
/// (always false for indented code and code body lines).
fn is_active_fence_line(text: &str, line_start: usize) -> bool {
    let target = text[..line_start.min(text.len())].matches('\n').count();
    let mut lines = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    let Some(first) = lines.next() else {
        return false;
    };
    let Some((marker, len, _)) = opening_fence_raw(first) else {
        return false;
    };
    if target == 0 {
        return true;
    }
    for (index, line) in lines.enumerate() {
        let line_index = index + 1;
        if line_index == target {
            return is_closing_fence(line, marker, len);
        }
        if is_closing_fence(line, marker, len) {
            return false;
        }
    }
    false
}

fn whitespace_len(text: &str) -> usize {
    text.bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count()
}

fn valid_active_range(range: &Range<usize>, source: &str) -> bool {
    range.start <= range.end
        && range.end <= source.len()
        && source.is_char_boundary(range.start)
        && source.is_char_boundary(range.end)
}

fn block_containing(editable: &[EditableBlock], pos: usize) -> Option<&EditableBlock> {
    editable
        .iter()
        .find(|block| pos >= block.range.start && pos <= block.range.end)
}

fn standard_content_covers(source: &str, range: &Range<usize>, editable: &[EditableBlock]) -> bool {
    let mut cursor = range.start;
    for block in editable
        .iter()
        .filter(|block| block.range.start >= range.start && block.range.end <= range.end)
    {
        let gap = source.get(cursor..block.range.start).unwrap_or("");
        if !gap.chars().all(char::is_whitespace) {
            return false;
        }
        cursor = cursor.max(block.range.end);
    }
    source
        .get(cursor..range.end)
        .unwrap_or("")
        .chars()
        .all(char::is_whitespace)
}

fn is_pending_trailing_gap(
    source: &str,
    active: &ActiveBlock,
    last: &EditableBlock,
    contained_len: usize,
) -> bool {
    let gap = source.get(last.range.end..active.range.end).unwrap_or("");
    contained_len == 1
        && last.range.start == active.range.start
        && !gap.is_empty()
        && gap.chars().all(char::is_whitespace)
}

fn focus_in_leading_or_internal_gap(
    source: &str,
    range: &Range<usize>,
    contained: &[&EditableBlock],
    focus_src: usize,
) -> bool {
    let mut cursor = range.start;
    for block in contained {
        if focus_src >= cursor
            && focus_src < block.range.start
            && source
                .get(cursor..block.range.start)
                .unwrap_or("")
                .chars()
                .all(char::is_whitespace)
        {
            return true;
        }
        cursor = cursor.max(block.range.end);
    }
    false
}

/// If `prefix` (the active line text before the caret) consists solely of leading indentation
/// plus a Markdown block prefix, returns the leading indentation byte length so the whole marker
/// can be removed while preserving indentation. List/task/ordered prefixes require their full
/// shared grammar plus trailing whitespace.
fn matching_block_prefix_len(prefix: &str) -> Option<usize> {
    let indent_len = whitespace_len(prefix);
    let rest = &prefix[indent_len..];
    let first = *rest.as_bytes().first()?;
    let matched = match first {
        b'#' => atx_heading_content(rest).is_some_and(str::is_empty),
        b'>' => is_quote_prefix(rest),
        b'-' | b'+' | b'*' => is_full_list_prefix(prefix),
        b'`' | b'~' => is_fence_prefix(rest),
        byte => byte.is_ascii_digit() && is_full_list_prefix(prefix),
    };
    matched.then_some(indent_len)
}

fn is_full_list_prefix(prefix: &str) -> bool {
    parse_list_prefix(prefix).is_some_and(|parsed| {
        parsed.marker_spaced && parsed.trailing_space && parsed.content_start == prefix.len()
    })
}

fn is_quote_prefix(rest: &str) -> bool {
    is_quote_line(rest)
        && rest.bytes().all(|byte| matches!(byte, b'>' | b' ' | b'\t'))
        && rest.contains(' ')
}

fn matching_fence_prefix_len(prefix: &str) -> Option<usize> {
    let indent_len = whitespace_len(prefix);
    let rest = &prefix[indent_len..];
    is_fence_prefix(rest).then_some(indent_len)
}

fn is_fence_prefix(rest: &str) -> bool {
    opening_fence_raw(rest).is_some_and(|(_, _, info)| info.is_empty())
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
    fn source_change_scans_long_prefixes_suffixes_and_utf8_boundaries() {
        let prefix = "a".repeat(5_000);
        let suffix = "🚀".repeat(2_000);
        let old = format!("{prefix}old{suffix}");
        let new = format!("{prefix}new{suffix}");
        let change = source_change(&old, &new).unwrap();
        assert_eq!(change.old, 5_000..5_003);
        assert_eq!(change.new, 5_000..5_003);

        let old = format!("{prefix}中{suffix}");
        let new = format!("{prefix}文{suffix}");
        let change = source_change(&old, &new).unwrap();
        assert_eq!(change.old, 5_000..5_003);
        assert_eq!(change.new, 5_000..5_003);

        let old = "b".repeat(8_192);
        let new = format!("{}X{}", &old[..4_096], &old[4_096..]);
        let change = source_change(&old, &new).unwrap();
        assert_eq!(change.old, 4_096..4_096);
        assert_eq!(change.new, 4_096..4_097);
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
    fn parses_list_and_block_prefixes_for_smart_keys() {
        let bullet = parse_list_line_prefix("- 甲").unwrap();
        assert_eq!(bullet.content_start, 2);
        assert_eq!(bullet.next_line_prefix("- 甲"), "- ");
        let indented = parse_list_line_prefix("  * 甲").unwrap();
        assert_eq!(indented.indent_end, 2);
        assert_eq!(indented.next_line_prefix("  * 甲"), "  * ");
        let ordered = parse_list_line_prefix(" 12) 项").unwrap();
        assert_eq!(ordered.content_start, 5);
        assert_eq!(ordered.next_line_prefix(" 12) 项"), " 13) ");
        let task = parse_list_line_prefix("- [x] 完成").unwrap();
        assert_eq!(task.content_start, 6);
        assert_eq!(task.next_line_prefix("- [x] 完成"), "- [ ] ");
        assert_eq!(parse_list_line_prefix("- [x] 完成").unwrap().indent_end, 0);
        assert_eq!(parse_list_line_prefix("- [x]").unwrap().content_start, 5);
        assert_eq!(
            parse_list_line_prefix("* [x] 待办")
                .unwrap()
                .next_line_prefix("* [x] 待办"),
            "* [ ] "
        );
        assert_eq!(
            parse_list_line_prefix("+ [ ] 待办")
                .unwrap()
                .next_line_prefix("+ [ ] 待办"),
            "+ [ ] "
        );
        let ordered_task = parse_list_line_prefix("1. [x] 项").unwrap();
        assert_eq!(ordered_task.content_start, 7);
        assert_eq!(ordered_task.next_line_prefix("1. [x] 项"), "2. [ ] ");
        assert_eq!(
            parse_list_line_prefix("1) [ ] 项")
                .unwrap()
                .next_line_prefix("1) [ ] 项"),
            "2) [ ] "
        );
        assert!(parse_list_line_prefix("").is_none());
        assert!(parse_list_line_prefix("   ").is_none());
        assert!(parse_list_line_prefix("-甲").is_none());
        assert!(parse_list_line_prefix("1.甲").is_none());
        assert!(parse_list_line_prefix("1: 甲").is_none());
        assert!(parse_list_line_prefix("1").is_none());
        assert!(parse_list_line_prefix("-").is_none());
        assert!(parse_list_line_prefix("1234567890. 项").is_none());
        assert_eq!(
            parse_list_line_prefix("- [x]tail").unwrap().content_start,
            2
        );
        assert!(parse_list_line_prefix("普通").is_none());

        assert_eq!(matching_block_prefix_len("## "), Some(0));
        assert_eq!(matching_block_prefix_len("  > "), Some(2));
        assert_eq!(matching_block_prefix_len("- [ ] "), Some(0));
        assert_eq!(matching_block_prefix_len("* [x] "), Some(0));
        assert_eq!(matching_block_prefix_len("1. [ ] "), Some(0));
        assert_eq!(matching_block_prefix_len("  12. "), Some(2));
        assert_eq!(matching_block_prefix_len("```"), Some(0));
        assert_eq!(matching_block_prefix_len("~~~"), Some(0));
        assert_eq!(matching_block_prefix_len("#"), None);
        assert_eq!(matching_block_prefix_len(">"), None);
        assert_eq!(matching_block_prefix_len("- [ ]"), None);
        assert_eq!(matching_block_prefix_len("- [x]"), None);
        assert_eq!(matching_block_prefix_len("1. [ ]"), None);
        assert_eq!(matching_block_prefix_len("- [  ] "), None);
        assert_eq!(matching_block_prefix_len("```rust"), None);
        assert_eq!(matching_block_prefix_len(""), None);
        assert_eq!(matching_block_prefix_len("  "), None);
        assert_eq!(matching_block_prefix_len("-"), None);
        assert_eq!(matching_block_prefix_len("-x"), None);
        assert_eq!(matching_block_prefix_len("1"), None);
        assert_eq!(matching_block_prefix_len("1234567890. "), None);
        assert_eq!(matching_block_prefix_len("1x "), None);
        assert_eq!(matching_block_prefix_len("普通"), None);
    }

    #[test]
    fn smart_keys_guard_literal_blocks_crlf_task_markers_and_empty_exit() {
        let fenced = "```rust\n- item\n# literal\n```";
        let mut preview = InstantPreview::default();
        preview.open(
            fenced,
            0..fenced.len(),
            InstantBlockKind::Code,
            Some((
                fenced.find("- item").unwrap() + "- item".len(),
                fenced.find("- item").unwrap() + 6,
            )),
        );
        assert!(!preview.smart_enter());
        assert_eq!(preview.editor().text, fenced);
        let hash_caret = fenced.find("# literal").unwrap() + 2;
        preview.editor_mut().set_selection(hash_caret, hash_caret);
        assert!(!preview.smart_backspace());
        assert_eq!(preview.editor().text, fenced);
        let closing_caret = fenced.rfind("```").unwrap() + 3;
        preview
            .editor_mut()
            .set_selection(closing_caret, closing_caret);
        assert!(preview.smart_backspace());
        assert_eq!(preview.editor().text, "```rust\n- item\n# literal\n");

        let indented = "    - item";
        preview.open(
            indented,
            0..indented.len(),
            InstantBlockKind::Code,
            Some((indented.len(), indented.len())),
        );
        assert!(!preview.smart_enter());
        let indented_hash = "    # ";
        preview.open(
            indented_hash,
            0..indented_hash.len(),
            InstantBlockKind::Code,
            Some((indented_hash.len(), indented_hash.len())),
        );
        assert!(!preview.smart_backspace());
        assert_eq!(preview.editor().text, indented_hash);

        let math = "$$\n- item\n$$";
        preview.open(math, 0..math.len(), InstantBlockKind::Math, Some((3, 3)));
        assert!(!preview.smart_enter());
        assert!(!preview.smart_backspace());
        assert_eq!(preview.editor().text, math);

        let opening = "```rust";
        preview.open(
            opening,
            0..opening.len(),
            InstantBlockKind::Code,
            Some((3, 3)),
        );
        assert!(preview.smart_backspace());
        assert_eq!(preview.editor().text, "rust");

        let task = "* [x] 待办";
        preview.open(
            task,
            0..task.len(),
            InstantBlockKind::TaskList,
            Some((task.len(), task.len())),
        );
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "* [x] 待办\n* [ ] ");
        let ordered_task = "1. [ ] 项";
        preview.open(
            ordered_task,
            0..ordered_task.len(),
            InstantBlockKind::TaskList,
            Some((ordered_task.len(), ordered_task.len())),
        );
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "1. [ ] 项\n2. [ ] ");

        let crlf = "- 甲\r\n";
        preview.open(
            crlf,
            0..crlf.trim_end_matches("\r\n").len(),
            InstantBlockKind::List,
            Some((5, 5)),
        );
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "- 甲\r\n- ");
        assert_eq!(preview.local_selection(), Some((9, 9)));

        let empty = "- 甲\n- ";
        preview.open(
            empty,
            0..empty.len(),
            InstantBlockKind::List,
            Some((empty.len(), empty.len())),
        );
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "- 甲\n\n");
        assert_eq!(preview.local_selection(), Some((7, 7)));

        let sole_empty = "- ";
        preview.open(
            sole_empty,
            0..sole_empty.len(),
            InstantBlockKind::List,
            Some((sole_empty.len(), sole_empty.len())),
        );
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "");
    }

    #[test]
    fn smart_enter_backspace_format_insert_and_reconcile_active_work_locally() {
        let mut preview = InstantPreview::default();
        assert!(!preview.smart_enter());
        assert!(!preview.smart_backspace());
        assert!(!preview.apply_format_local(FormatAction::Bold));
        assert!(!preview.insert_local("x"));

        let source = "- 甲";
        preview.open(source, 0..source.len(), InstantBlockKind::List, None);
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "- 甲\n- ");
        // Empty list item Enter removes its marker.
        let empty = "- ";
        preview.open(empty, 0..empty.len(), InstantBlockKind::List, None);
        assert!(preview.smart_enter());
        assert_eq!(preview.editor().text, "");

        // Smart Backspace removes a heading prefix only when the caret is after the prefix.
        let heading = "# 标题";
        preview.open(
            heading,
            0..heading.len(),
            InstantBlockKind::Heading,
            Some((2, 2)),
        );
        assert!(preview.smart_backspace());
        assert_eq!(preview.editor().text, "标题");
        preview.open(heading, 0..heading.len(), InstantBlockKind::Heading, None);
        assert!(!preview.smart_backspace());

        // Toolbar format and slash insertion operate on the active local selection/caret.
        let doc = "word";
        preview.open(doc, 0..doc.len(), InstantBlockKind::Paragraph, Some((0, 4)));
        assert!(preview.apply_format_local(FormatAction::Bold));
        assert_eq!(preview.editor().text, "**word**");
        assert_eq!(preview.local_selection(), Some((2, 6)));
        preview.editor_mut().set_selection(2, 6);
        assert!(preview.insert_local("X"));
        assert_eq!(preview.editor().text, "**X**");

        // Reconcile retargets the caret's block after a paragraph split.
        let old = "甲乙";
        let mut split = InstantPreview::default();
        split.open(old, 0..old.len(), InstantBlockKind::Paragraph, None);
        split.editor.replace_text("甲\n\n乙");
        split.editor.set_selection(5, 5);
        split.active.as_mut().unwrap().range.end = 8;
        let editable = scan_markdown_blocks("甲\n\n乙", 0);
        assert!(split.reconcile_active("甲\n\n乙", &editable));
        assert_eq!(split.active_range(), Some(5..8));
        assert_eq!(split.editor().text, "乙");

        // Trailing blank lines stay open as a pending active block until text appears.
        split.editor.replace_text("甲\n\n");
        split.editor.set_selection(5, 5);
        split.active.as_mut().unwrap().range = 0..5;
        let one = scan_markdown_blocks("甲\n\n", 0);
        assert!(!split.reconcile_active("甲\n\n", &one));
        assert_eq!(split.active_range(), Some(0..5));

        // Custom/unknown non-whitespace content closes the inline editor cleanly.
        let custom = "甲\n\n<!-- tabs -->\n# | 标签\n- x\n<!-- /tabs -->";
        split.editor.replace_text(custom);
        split.editor.set_selection(custom.len(), custom.len());
        split.active.as_mut().unwrap().range = 0..custom.len();
        let mut view = BlockView::default();
        view.sync(custom);
        let editable_custom = editable_blocks(custom, view.blocks());
        assert!(!split.reconcile_active(custom, &editable_custom));
        assert!(split.active().is_none());

        // An out-of-range active block resets cleanly instead of panicking.
        split.open("x", 0..1, InstantBlockKind::Paragraph, None);
        split.active.as_mut().unwrap().range = 100..200;
        assert!(!split.reconcile_active("x", &scan_markdown_blocks("x", 0)));
        assert!(split.active().is_none());
    }

    #[test]
    fn resync_preserves_pending_blank_gap_and_block_at_selection() {
        let old = "abc\n\n新";
        let new_source = "abc\n\n";
        let change = source_change(old, new_source).unwrap();
        let editable = scan_markdown_blocks(new_source, 0);
        let mut preview = InstantPreview::default();
        assert!(preview.resync_after_source_change(
            new_source,
            &editable,
            Some(&change),
            &ActiveBlock {
                range: 5..8,
                kind: InstantBlockKind::Paragraph,
            },
            (8, 8),
        ));
        assert_eq!(preview.active_range(), Some(0..5));
        assert_eq!(preview.editor().text, "abc\n\n");
        assert_eq!(preview.local_selection(), Some((5, 5)));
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
