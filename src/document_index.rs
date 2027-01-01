//! Single owner of derived document state and the refresh path boundary.
//!
//! `DocumentIndex` owns the block view, preview model, outline, statistics, theme-motion gate
//! runtime and find session behind a narrow query/command interface. `State` coordinates it;
//! callers read and mutate derived document state only through those methods, so sub-model
//! layout and refresh/find ordering stay internal. Ticket 01 keeps the full recomputation as the
//! correctness oracle and exposes the path/counter boundary for later incremental slices.

use std::hash::{Hash, Hasher};
use std::ops::Range;

use rune::{TextEdit, Tx, WakeKey};

use crate::block_index::{LeafBlock, LeafIndex, LeafUpdate};
use crate::blocks::{Block, BlockKind, BlockView, shift_offset};
use crate::find::{FindEffect, FindSession};
use crate::instant::{EditableBlock, PreviewModel, PreviewSlot, SourceChange};
use crate::outline::{Outline, OutlineEntry};
use crate::stats::DocumentStats;
use crate::theme_motion::ThemeMotionRuntime;

/// Which path a document-index refresh selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshPath {
    /// Incremental path selected (local block/window updates and offset shifting).
    Incremental,
    /// Full recomputation fallback selected.
    FullFallback,
}

/// Cumulative refresh path counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexCounters {
    /// Number of refreshes served by the incremental path.
    pub incremental_hits: u64,
    /// Number of refreshes that fell back to full recomputation.
    pub full_fallbacks: u64,
    /// Leaf blocks rescanned locally by the incremental path.
    pub block_rescans: u64,
    /// Later leaf blocks whose offsets were translated without reparsing.
    pub shifted_blocks: u64,
    /// Preview slots constructed (full rebuild counts every slot; incremental counts affected).
    pub preview_slots_rebuilt: u64,
    /// Later preview slots whose ranges were translated without rebuilding.
    pub preview_slots_shifted: u64,
    /// Times the document-wide reference-definition string was rebuilt.
    pub definition_rebuilds: u64,
    /// Find segments rescanned locally by the incremental find path.
    pub find_segments_rescanned: u64,
    /// Later find matches whose offsets were shifted without rescanning.
    pub find_matches_shifted: u64,
    /// Times find matches fell back to a full document scan.
    pub find_full_recomputes: u64,
}

/// Deterministic derived-state snapshot used by the full-oracle differential seam.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedSnapshot {
    pub(crate) blocks: Vec<Block>,
    pub(crate) preview_slots: Vec<PreviewSlot>,
    pub(crate) preview_editable: Vec<EditableBlock>,
    pub(crate) reference_definitions: String,
    pub(crate) outline: Outline,
    pub(crate) stats: DocumentStats,
    pub(crate) motion_gate: bool,
    pub(crate) motion_counts: (usize, usize),
    pub(crate) find_matches: Vec<Range<usize>>,
    pub(crate) find_query: String,
    pub(crate) find_case_sensitive: bool,
    pub(crate) leaf_blocks: Vec<LeafBlock>,
    pub(crate) leaf_malformed: bool,
}

/// Result of applying one leaf update to the open find session's match list.
struct FindUpdateResult {
    matches: Vec<Range<usize>>,
    segments_rescanned: usize,
    matches_shifted: usize,
}

/// Padding (in source bytes) guaranteed to cover any match overlapping the edited leaf window,
/// including multiline and Unicode case-folded queries.
fn find_padding(query: &str) -> usize {
    query
        .len()
        .max(query.chars().count())
        .saturating_mul(4)
        .saturating_add(16)
}

/// Recomputes find matches only in the edited window expanded by query padding, retaining and
/// shifting matches outside it. Works for single-line and multiline queries alike.
fn incremental_find_update(
    source: &str,
    old_matches: &[Range<usize>],
    old_len: usize,
    query: &str,
    case_sensitive: bool,
    update: &LeafUpdate,
) -> Option<FindUpdateResult> {
    if query.is_empty() {
        return Some(FindUpdateResult {
            matches: Vec::new(),
            segments_rescanned: update.rescanned,
            matches_shifted: 0,
        });
    }
    let padding = find_padding(query);
    let old_region_start = update.old_window.start.saturating_sub(padding);
    let old_region_end = old_len.min(update.old_window.end.saturating_add(padding));
    let classified = classify_old_matches(old_matches, old_region_start, old_region_end)?;
    let shifted_after = shift_matches(classified.after, update.delta)?;
    let region = find_region(source, old_region_start, old_region_end, update.delta)?;
    let middle = matches_in_region(source, region, query, case_sensitive)?;
    let matches_shifted = shifted_after.len();
    let matches = merge_find_matches(classified.before, middle, shifted_after)?;
    Some(FindUpdateResult {
        matches,
        segments_rescanned: update.rescanned.max(1),
        matches_shifted,
    })
}

struct ClassifiedMatches {
    before: Vec<Range<usize>>,
    after: Vec<Range<usize>>,
}

fn classify_old_matches(
    old_matches: &[Range<usize>],
    region_start: usize,
    region_end: usize,
) -> Option<ClassifiedMatches> {
    let mut before = Vec::new();
    let mut after = Vec::new();
    for matched in old_matches {
        if matched.end <= region_start {
            before.push(matched.clone());
        } else if matched.start >= region_end {
            after.push(matched.clone());
        } else if matched.start < region_start || matched.end > region_end {
            return None;
        }
    }
    Some(ClassifiedMatches { before, after })
}

fn shift_matches(matches: Vec<Range<usize>>, delta: isize) -> Option<Vec<Range<usize>>> {
    matches
        .into_iter()
        .map(|matched| Some(shift_offset(matched.start, delta)?..shift_offset(matched.end, delta)?))
        .collect()
}

fn find_region(
    source: &str,
    old_start: usize,
    old_end: usize,
    delta: isize,
) -> Option<Range<usize>> {
    let mut start = old_start;
    while start < source.len() && !source.is_char_boundary(start) {
        start += 1;
    }
    let mut end = shift_offset(old_end, delta)?.min(source.len());
    while end > start && !source.is_char_boundary(end) {
        end -= 1;
    }
    (start <= end).then_some(start..end)
}

fn matches_in_region(
    source: &str,
    region: Range<usize>,
    query: &str,
    case_sensitive: bool,
) -> Option<Vec<Range<usize>>> {
    let start = region.start;
    let slice = source.get(region)?;
    Some(
        crate::find::find_matches(slice, query, case_sensitive)
            .into_iter()
            .map(|matched| start + matched.start..start + matched.end)
            .collect(),
    )
}

fn merge_find_matches(
    mut before: Vec<Range<usize>>,
    mut middle: Vec<Range<usize>>,
    mut after: Vec<Range<usize>>,
) -> Option<Vec<Range<usize>>> {
    before.append(&mut middle);
    before.append(&mut after);
    if before.windows(2).any(|pair| pair[0].end > pair[1].start) {
        return None;
    }
    Some(before)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SourceFingerprint {
    len: usize,
    hash: u64,
}

fn source_fingerprint(source: &str) -> SourceFingerprint {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in source.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    SourceFingerprint {
        len: source.len(),
        hash,
    }
}

/// Deterministic 288,780-byte / 2,000-block (1,000-section) benchmark document shared by the
/// benchmark example and the long-document regression tests. Padding is concentrated in the
/// final section paragraph exactly like the original ticket-01 benchmark shape.
pub fn benchmark_document_source() -> String {
    const FILLER: &str = "Paragraph filler text for the long document benchmark. ";
    const TARGET_BYTES: usize = 288_780;
    let mut source = String::new();
    for index in 0..1_000 {
        source.push_str(&format!("## Section {index}\n\n"));
        source.push_str(FILLER);
        source.push_str("\n\n");
    }
    let padding = TARGET_BYTES.saturating_sub(source.len());
    let insert_at = source.len().saturating_sub(2);
    source.insert_str(insert_at, &"x".repeat(padding));
    source
}

/// Single owner of derived document state.
#[derive(Default)]
pub struct DocumentIndex {
    /// Block view: ordered blocks and per-block view state.
    blocks: BlockView,
    /// Cached preview slots, editable blocks and reference definitions.
    preview: PreviewModel,
    /// Headings of the open document's source.
    outline: Outline,
    /// Shared find & replace session (query, replacement, matches and panel state).
    find: FindSession,
    /// Word/character/paragraph statistics of the open document.
    stats: DocumentStats,
    /// Theme motion lifecycle and cached document-size gate state.
    theme_motion: ThemeMotionRuntime,
    leaf_index: LeafIndex,
    counters: IndexCounters,
    sync: Box<IndexSyncState>,
}

#[derive(Default)]
struct IndexSyncState {
    source_fingerprint: Option<SourceFingerprint>,
    find_synced: bool,
    find_sync_changed: bool,
    find_pre_synced: bool,
}

impl DocumentIndex {
    /// Refreshes every source-derived slice from `source` and returns the selected path.
    ///
    /// Incremental updates consume explicit edit changes via [`Self::refresh_with_change`] /
    /// [`Self::refresh_with_changes`]; direct callers with no change compare a lightweight source
    /// fingerprint and fall back to the full oracle when the source differs. The find slice is
    /// always synchronized while its panel is open.
    pub fn refresh(&mut self, source: &str) -> RefreshPath {
        let fingerprint = source_fingerprint(source);
        if self.sync.source_fingerprint == Some(fingerprint) {
            self.counters.incremental_hits += 1;
            self.sync_find_unchanged(source);
            return RefreshPath::Incremental;
        }
        self.refresh_with_change(source, None)
    }

    /// Refreshes derived state for a batch of non-overlapping edits against the final `source`.
    /// Independent single-leaf edits are applied incrementally in old-coordinate order; any
    /// overlap, structural edit or failure falls back once to the full oracle over `source`.
    pub fn refresh_with_changes(
        &mut self,
        source: &str,
        changes: Vec<SourceChange>,
    ) -> RefreshPath {
        if changes.is_empty() {
            return self.refresh_with_change(source, None);
        }
        if changes.len() == 1 {
            let change = changes.into_iter().next();
            return self.refresh_with_change(source, change);
        }
        if !self.batch_edits_independent(&changes) {
            return self.refresh_with_change(source, None);
        }
        let pre_synced = self.sync.find_pre_synced;
        let mut cumulative_delta = 0isize;
        for change in changes {
            let (Some(old_start), Some(old_end), Some(delta)) = (
                shift_offset(change.old.start, cumulative_delta),
                shift_offset(change.old.end, cumulative_delta),
                change.delta(),
            ) else {
                return self.refresh_with_change(source, None);
            };
            let adjusted = SourceChange {
                old: old_start..old_end,
                new: change.new,
            };
            if pre_synced {
                self.sync.find_pre_synced = true;
            }
            let path = self.refresh_with_change(source, Some(adjusted));
            if path == RefreshPath::FullFallback {
                return path;
            }
            cumulative_delta += delta;
        }
        RefreshPath::Incremental
    }

    fn batch_edits_independent(&self, changes: &[SourceChange]) -> bool {
        let mut cumulative_delta = 0isize;
        for (index, change) in changes.iter().enumerate() {
            let Some(adjusted) = shifted_change(change, cumulative_delta) else {
                return false;
            };
            let Some(window) = self.leaf_index.batch_edit_window(&adjusted) else {
                return false;
            };
            if changes[index + 1..]
                .iter()
                .any(|later| overlaps_window(&window, later, cumulative_delta))
            {
                return false;
            }
            let Some(delta) = change.delta() else {
                return false;
            };
            cumulative_delta += delta;
        }
        true
    }

    /// Refreshes every source-derived slice from `source` using an explicit edit change when
    /// available. Structural, custom-block, malformed or uncertain edits fall back to full.
    pub fn refresh_with_change(
        &mut self,
        source: &str,
        change: Option<SourceChange>,
    ) -> RefreshPath {
        self.sync.find_sync_changed = false;
        let pre_synced = std::mem::take(&mut self.sync.find_pre_synced);
        if !pre_synced {
            self.sync.find_synced = false;
        }
        match change {
            None => {
                self.refresh_full(source, pre_synced);
                self.counters.full_fallbacks += 1;
                RefreshPath::FullFallback
            }
            Some(change) => match self.prepare_incremental(source, &change) {
                IncrementalPlan::Unchanged => {
                    self.counters.incremental_hits += 1;
                    self.sync_find_unchanged(source);
                    RefreshPath::Incremental
                }
                IncrementalPlan::Fallback => {
                    self.refresh_full(source, pre_synced);
                    self.counters.full_fallbacks += 1;
                    RefreshPath::FullFallback
                }
                IncrementalPlan::Ready {
                    owner,
                    old_owner_range,
                } => {
                    if self.apply_incremental(source, &change, owner, old_owner_range, pre_synced) {
                        self.counters.incremental_hits += 1;
                        self.sync.source_fingerprint = None;
                        RefreshPath::Incremental
                    } else {
                        self.refresh_full(source, pre_synced);
                        self.counters.full_fallbacks += 1;
                        RefreshPath::FullFallback
                    }
                }
            },
        }
    }

    fn prepare_incremental(&self, source: &str, change: &SourceChange) -> IncrementalPlan {
        if change.old.is_empty() && change.new.is_empty() {
            return IncrementalPlan::Unchanged;
        }
        if self.leaf_index.malformed_custom() {
            return IncrementalPlan::Fallback;
        }
        let Some(owner) = locate_owner(self.blocks.blocks(), change) else {
            return IncrementalPlan::Fallback;
        };
        let Some(old_owner_range) = markdown_owner_range(self.blocks.blocks(), owner) else {
            return IncrementalPlan::Fallback;
        };
        let Some(old_owner_text) = markdown_owner_text(self.blocks.blocks(), owner) else {
            return IncrementalPlan::Fallback;
        };
        let affected_kind = self.leaf_index.leaf_kind_at(change.old.start);
        if !ordinary_edit_allowed(
            source,
            old_owner_text,
            &old_owner_range,
            change,
            affected_kind,
        ) {
            return IncrementalPlan::Fallback;
        }
        IncrementalPlan::Ready {
            owner,
            old_owner_range,
        }
    }

    fn apply_incremental(
        &mut self,
        source: &str,
        change: &SourceChange,
        owner: usize,
        old_owner_range: Range<usize>,
        pre_synced: bool,
    ) -> bool {
        let Some(old_owner_text) = markdown_owner_text(self.blocks.blocks(), owner) else {
            return false;
        };
        let Some(update) = self.leaf_index.try_update(
            source,
            old_owner_text,
            change,
            owner,
            old_owner_range.clone(),
        ) else {
            return false;
        };
        if !self
            .blocks
            .apply_incremental(source, change, owner, old_owner_range)
        {
            return false;
        }
        if update.definitions_changed {
            self.outline = Outline::from_source(source);
        } else if update.headings_stable {
            if !self
                .outline
                .shift_after(update.old_window.start, update.delta)
            {
                return false;
            }
        } else if !self.outline.apply_incremental(
            source,
            update.old_window.clone(),
            update.new_window.clone(),
            update.delta,
        ) {
            return false;
        }
        if !self
            .preview
            .apply_incremental(&update, self.blocks.blocks(), self.leaf_index.leaves())
        {
            return false;
        }
        if update.definitions_changed {
            self.preview
                .rebuild_definitions(source, self.blocks.blocks());
            self.counters.definition_rebuilds += 1;
        }
        self.counters.block_rescans += update.rescanned as u64;
        self.counters.shifted_blocks += update.shifted as u64;
        self.counters.preview_slots_rebuilt += update.rescanned as u64;
        self.counters.preview_slots_shifted += update.shifted as u64;
        self.stats = self.leaf_index.stats();
        self.theme_motion
            .sync_counts(source.len(), self.stats.chars_with_spaces);
        self.sync_find_after_incremental(source, &update, pre_synced);
        true
    }

    fn sync_find_after_incremental(&mut self, source: &str, update: &LeafUpdate, pre_synced: bool) {
        if pre_synced {
            self.sync.find_synced = true;
            self.sync.find_sync_changed = true;
            return;
        }
        if !self.find.panel_open() {
            self.sync.find_synced = false;
            return;
        }
        let old_len = usize::try_from(source.len() as isize - update.delta).unwrap_or(0);
        let query = self.find.query_text().to_owned();
        let case_sensitive = self.find.case_sensitive();
        let result = incremental_find_update(
            source,
            self.find.matches(),
            old_len,
            &query,
            case_sensitive,
            update,
        );
        let Some(result) = result else {
            self.sync_find_full(source);
            return;
        };
        self.counters.find_segments_rescanned += result.segments_rescanned as u64;
        self.counters.find_matches_shifted += result.matches_shifted as u64;
        let changed = self.find.apply_source_matches(result.matches);
        self.sync.find_synced = true;
        self.sync.find_sync_changed = changed;
    }

    fn sync_find_full(&mut self, source: &str) {
        if !self.find.panel_open() {
            self.sync.find_synced = false;
            return;
        }
        let effect = self.find.source_changed(source);
        self.counters.find_full_recomputes += 1;
        self.sync.find_synced = true;
        self.sync.find_sync_changed = effect.changed;
    }

    fn sync_find_unchanged(&mut self, source: &str) {
        if !self.find.panel_open() {
            self.sync.find_synced = false;
            return;
        }
        if !self.sync.find_synced {
            self.sync_find_full(source);
        } else {
            self.sync.find_sync_changed = false;
        }
    }

    fn refresh_full(&mut self, source: &str, pre_synced: bool) {
        self.blocks.sync(source);
        self.leaf_index = LeafIndex::from_source(source, self.blocks.blocks());
        self.preview = PreviewModel::build(source, self.blocks.blocks());
        self.counters.preview_slots_rebuilt += self.preview.slots().len() as u64;
        self.counters.definition_rebuilds += 1;
        self.outline = Outline::from_source(source);
        self.stats = DocumentStats::from_source(source);
        self.theme_motion.sync_document(source);
        self.sync.source_fingerprint = Some(source_fingerprint(source));
        if pre_synced {
            self.sync.find_synced = true;
            self.sync.find_sync_changed = true;
        } else {
            self.sync_find_full(source);
        }
    }

    /// Recomputes find matches for a source change while the panel is open.
    pub fn refresh_find(&mut self, source: &str) -> FindEffect {
        if self.sync.find_synced {
            let changed = std::mem::take(&mut self.sync.find_sync_changed);
            return FindEffect {
                changed,
                ..FindEffect::default()
            };
        }
        if !self.find.panel_open() {
            return FindEffect::default();
        }
        self.sync_find_full(source);
        let changed = std::mem::take(&mut self.sync.find_sync_changed);
        FindEffect {
            changed,
            ..FindEffect::default()
        }
    }

    /// Opens the find panel; its matches are current for subsequent incremental updates.
    pub fn open_find(&mut self, source: &str, selection: Option<&str>) -> FindEffect {
        let effect = self.find.open(source, selection);
        self.sync.find_synced = true;
        self.sync.find_sync_changed = false;
        effect
    }

    /// Recomputes matches after a query edit using the existing full search semantics.
    pub fn query_find(&mut self, source: &str) -> FindEffect {
        let effect = self.find.query_changed(source);
        self.sync.find_synced = true;
        self.sync.find_sync_changed = false;
        effect
    }

    /// Toggles case matching with the existing full search semantics and refreshes matches.
    pub fn toggle_find_case(&mut self, source: &str) -> FindEffect {
        let effect = self.find.toggle_case(source);
        self.sync.find_synced = true;
        self.sync.find_sync_changed = false;
        effect
    }

    /// Closes the find panel; matches are retained by the session per existing semantics.
    pub fn close_find(&mut self) -> FindEffect {
        let effect = self.find.close();
        self.sync.find_synced = false;
        self.sync.find_sync_changed = false;
        effect
    }

    /// Resets find state and its incremental synchronization flags.
    pub fn reset_find(&mut self) -> FindEffect {
        let effect = self.find.reset();
        self.sync.find_synced = false;
        self.sync.find_sync_changed = false;
        self.sync.find_pre_synced = false;
        effect
    }

    /// Replaces the active match through the session, preserving find/autosave semantics, and
    /// refreshes derived document state (including find synchronization) before returning.
    pub fn replace_find_current(
        &mut self,
        session: &mut crate::session::EditingSession,
        now: f64,
    ) -> FindEffect {
        let changes = self
            .find
            .current_range()
            .map(|range| {
                vec![SourceChange {
                    old: range.clone(),
                    new: range.start..range.start + self.find.replacement_edit().text.len(),
                }]
            })
            .unwrap_or_default();
        let effect = self.find.replace_current(session, now);
        self.finish_replace(effect, changes, session.source());
        effect
    }

    /// Replaces every match through the session, preserving find/autosave semantics, and
    /// refreshes derived document state (including find synchronization) before returning.
    pub fn replace_find_all(
        &mut self,
        session: &mut crate::session::EditingSession,
        now: f64,
    ) -> FindEffect {
        let changes = self.replace_all_changes();
        let effect = self.find.replace_all(session, now);
        self.finish_replace(effect, changes, session.source());
        effect
    }

    fn replace_all_changes(&self) -> Vec<SourceChange> {
        let replacement_len = self.find.replacement_edit().text.len();
        let mut cumulative_delta = 0isize;
        let mut changes = Vec::with_capacity(self.find.matches().len());
        for range in self.find.matches() {
            let Some(new_start) = shift_offset(range.start, cumulative_delta) else {
                return Vec::new();
            };
            let new_end = new_start + replacement_len;
            changes.push(SourceChange {
                old: range.clone(),
                new: new_start..new_end,
            });
            cumulative_delta += replacement_len as isize - (range.end - range.start) as isize;
        }
        changes
    }

    fn finish_replace(&mut self, effect: FindEffect, changes: Vec<SourceChange>, source: &str) {
        if effect.source_changed {
            self.sync.find_pre_synced = true;
        }
        self.sync.find_synced = true;
        self.sync.find_sync_changed = effect.changed;
        if effect.source_changed {
            if changes.is_empty() {
                let _ = self.refresh(source);
            } else {
                let _ = self.refresh_with_changes(source, changes);
            }
        }
    }

    /// Clears every derived slice when no document is open.
    pub fn reset(&mut self) {
        self.blocks = BlockView::default();
        self.leaf_index = LeafIndex::default();
        self.preview = PreviewModel::default();
        self.outline = Outline::default();
        self.find.reset();
        self.sync.find_synced = false;
        self.sync.find_sync_changed = false;
        self.sync.find_pre_synced = false;
        self.sync.source_fingerprint = None;
        self.stats = DocumentStats::default();
        self.theme_motion.clear_document();
    }

    /// Ordered top-level blocks derived from the open document source.
    pub fn blocks(&self) -> &[Block] {
        self.blocks.blocks()
    }

    /// Whether a fold block's UI state is expanded.
    pub fn fold_expanded(&self, id: usize) -> bool {
        self.blocks.fold_expanded(id)
    }

    /// Toggles a fold block's UI state only.
    pub fn toggle_fold(&mut self, id: usize) {
        self.blocks.toggle_fold(id);
    }

    /// Whether an enhanced code block is expanded beyond its line cap.
    pub fn code_expanded(&self, id: usize) -> bool {
        self.blocks.code_expanded(id)
    }

    /// Toggles an enhanced code block's expanded UI state.
    pub fn toggle_code(&mut self, id: usize) {
        self.blocks.toggle_code(id);
    }

    /// Active section index of a tabs block.
    pub fn active_tab(&self, id: usize) -> usize {
        self.blocks.active_tab(id)
    }

    /// Selects a tabs block's active section.
    pub fn select_tab(&mut self, id: usize, tab: usize) {
        self.blocks.select_tab(id, tab);
    }

    /// Cached standard editable preview blocks in document order.
    pub fn editable_blocks(&self) -> &[EditableBlock] {
        self.preview.editable()
    }

    /// Cached preview slot at `index`, if any.
    pub(crate) fn preview_slot(&self, index: usize) -> Option<&PreviewSlot> {
        self.preview.slots().get(index)
    }

    /// Cached document-wide reference definitions for preview rendering.
    pub(crate) fn preview_definitions(&self) -> &str {
        self.preview.definitions()
    }

    /// Whether the preview has enough slots to render through virtual rows.
    pub(crate) fn preview_is_virtualized(&self) -> bool {
        self.preview.is_virtualized()
    }

    /// Row key for preview slot `index`, accounting for the active inline block.
    pub(crate) fn preview_row_key(&self, index: usize, active: Option<&Range<usize>>) -> &str {
        self.preview.row_key(index, active)
    }

    /// Whether the active inline block range matches a cached standard preview slot.
    pub(crate) fn preview_active_matches_slot(&self, active: Option<&Range<usize>>) -> bool {
        self.preview.active_matches_slot(active)
    }

    /// Row key of the preview slot containing source byte `offset`.
    pub(crate) fn preview_row_key_for_offset(
        &self,
        offset: usize,
        active: Option<&Range<usize>>,
    ) -> Option<&str> {
        self.preview.row_key_for_offset(offset, active)
    }

    /// Base key of the custom preview slot containing source byte `offset`, if any.
    pub(crate) fn preview_custom_slot_key_for_offset(&self, offset: usize) -> Option<&str> {
        self.preview
            .slots()
            .iter()
            .find(|slot| {
                slot.standard().is_none()
                    && slot.range().start <= offset
                    && offset < slot.range().end
            })
            .map(|slot| slot.base_key())
    }

    /// Ordered outline heading entries of the open document.
    pub fn outline_entries(&self) -> &[OutlineEntry] {
        self.outline.entries()
    }

    /// Outline heading entry at `index`, if any.
    pub fn outline_entry(&self, index: usize) -> Option<&OutlineEntry> {
        self.outline.entries().get(index)
    }

    /// Stable preview anchor key for outline entry `index`, if any.
    pub fn outline_anchor_key(&self, index: usize) -> Option<&str> {
        self.outline.anchor_key(index)
    }

    /// Preview block keys for headings within `start..end`.
    pub fn outline_block_keys_in(&self, start: usize, end: usize) -> Vec<(usize, String)> {
        self.outline.block_keys_in(start, end)
    }

    /// Stable signature of the outline's heading structure and text.
    pub fn outline_signature(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        let entries = self.outline.entries();
        entries.len().hash(&mut hasher);
        for entry in entries {
            entry.level.hash(&mut hasher);
            entry.text.hash(&mut hasher);
        }
        hasher.finish()
    }

    /// Word/character/paragraph statistics of the open document.
    pub fn document_stats(&self) -> DocumentStats {
        self.stats
    }

    /// Whether the inline find panel is showing.
    pub fn find_panel_open(&self) -> bool {
        self.find.panel_open()
    }

    /// Query text currently typed in the find panel.
    pub fn find_query_text(&self) -> &str {
        self.find.query_text()
    }

    /// Whether the find session currently has any matches.
    pub fn find_has_matches(&self) -> bool {
        !self.find.matches().is_empty()
    }

    /// Number of matches for the current query.
    pub fn find_match_count(&self) -> usize {
        self.find.matches().len()
    }

    /// 0-based index of the active find match.
    pub fn find_current_index(&self) -> usize {
        self.find.current_index()
    }

    /// Active find match range, if there is one.
    pub fn find_current_range(&self) -> Option<Range<usize>> {
        self.find.current_range()
    }

    /// Computed non-overlapping literal match ranges in source byte offsets.
    pub fn find_matches(&self) -> &[Range<usize>] {
        self.find.matches()
    }

    /// Whether matching is case-sensitive (`Aa` toggled on).
    pub fn find_case_sensitive(&self) -> bool {
        self.find.case_sensitive()
    }

    /// Bound find query buffer (read).
    pub fn find_query_edit(&self) -> &TextEdit {
        self.find.query_edit()
    }

    /// Bound find query buffer (mutable, for the Rune `TextInput` edit lens).
    pub fn find_query_edit_mut(&mut self) -> &mut TextEdit {
        self.find.query_mut()
    }

    /// Bound find replacement buffer (read).
    pub fn find_replacement_edit(&self) -> &TextEdit {
        self.find.replacement_edit()
    }

    /// Bound find replacement buffer (mutable, for the Rune `TextInput` edit lens).
    pub fn find_replacement_edit_mut(&mut self) -> &mut TextEdit {
        self.find.replacement_mut()
    }

    /// Byte length of the current replacement text.
    pub fn find_replacement_len(&self) -> usize {
        self.find.replacement_edit().text.len()
    }

    /// Advances to the next find match, wrapping around.
    pub fn find_next_match(&mut self) -> FindEffect {
        self.find.next_match()
    }

    /// Steps to the previous find match, wrapping around.
    pub fn find_prev_match(&mut self) -> FindEffect {
        self.find.prev_match()
    }

    /// Clears the theme-motion typing pause (used when the protection is turned off).
    pub fn clear_theme_motion_typing_pause(&mut self) {
        self.theme_motion.clear_typing_pause();
    }

    /// Records user input for theme motion and returns the typing-pause deadline, if armed.
    pub fn note_theme_motion_input(&mut self, now: f64, protection: bool) -> Option<f64> {
        self.theme_motion.note_input(now, protection)
    }

    /// Records the window focus state for theme motion.
    pub fn set_theme_motion_focused(&mut self, focused: bool) {
        self.theme_motion.set_focused(focused);
    }

    /// Records the window visibility state for theme motion.
    pub fn set_theme_motion_visible(&mut self, visible: bool) {
        self.theme_motion.set_visible(visible);
    }

    /// Whether the open document trips the large-file theme-motion gate.
    pub fn theme_motion_large_document(&self) -> bool {
        self.theme_motion.large_document()
    }

    /// Whether the theme-motion typing pause is currently active.
    pub fn theme_motion_typing_paused(&self) -> bool {
        self.theme_motion.typing_paused()
    }

    /// Whether the window currently has focus.
    pub fn theme_motion_focused(&self) -> bool {
        self.theme_motion.focused()
    }

    /// Whether the window is currently visible.
    pub fn theme_motion_visible(&self) -> bool {
        self.theme_motion.visible()
    }

    /// Polls the theme-motion typing-pause deadline through the shared wake handle.
    pub fn poll_theme_motion_typing(
        &mut self,
        now: f64,
        protection: bool,
        tx: &mut Tx,
        wake: WakeKey,
    ) -> bool {
        self.theme_motion.poll_typing(now, protection, tx, wake)
    }

    /// Number of preview slots derived for the current source (benchmark/diagnostic seam).
    pub fn preview_slot_count(&self) -> usize {
        self.preview.slots().len()
    }

    /// Number of leaf blocks in the incremental block index (diagnostic seam).
    pub fn leaf_block_count(&self) -> usize {
        self.leaf_index.leaves().len()
    }

    /// Cumulative path counters.
    pub fn counters(&self) -> IndexCounters {
        self.counters
    }

    /// Resets cumulative path counters.
    pub fn reset_counters(&mut self) {
        self.counters = IndexCounters::default();
    }

    /// Captures the current derived state for differential comparison.
    pub fn snapshot(&self) -> DerivedSnapshot {
        DerivedSnapshot {
            blocks: self.blocks.blocks().to_vec(),
            preview_slots: self.preview.slots().to_vec(),
            preview_editable: self.preview.editable().to_vec(),
            reference_definitions: self.preview.definitions().to_owned(),
            outline: self.outline.clone(),
            stats: self.stats,
            motion_gate: self.theme_motion.large_document(),
            motion_counts: self.theme_motion.document_counts(),
            find_matches: self.find.matches().to_vec(),
            find_query: self.find.query_text().to_owned(),
            find_case_sensitive: self.find.case_sensitive(),
            leaf_blocks: self.leaf_index.leaves().to_vec(),
            leaf_malformed: self.leaf_index.malformed_custom(),
        }
    }

    /// Computes the full-recomputation oracle snapshot directly from `source`.
    pub fn oracle_snapshot(source: &str, query: &str, case_sensitive: bool) -> DerivedSnapshot {
        let mut blocks = BlockView::default();
        blocks.sync(source);
        let leaf_index = LeafIndex::from_source(source, blocks.blocks());
        let preview = PreviewModel::build(source, blocks.blocks());
        let mut motion = ThemeMotionRuntime::default();
        motion.sync_document(source);
        let mut find = FindSession::default();
        let _ = find.open(source, None);
        find.query_mut().replace_text(query.to_owned());
        let _ = find.query_changed(source);
        if case_sensitive {
            find.toggle_case(source);
        }
        DerivedSnapshot {
            blocks: blocks.blocks().to_vec(),
            preview_slots: preview.slots().to_vec(),
            preview_editable: preview.editable().to_vec(),
            reference_definitions: preview.definitions().to_owned(),
            outline: Outline::from_source(source),
            stats: DocumentStats::from_source(source),
            motion_gate: motion.large_document(),
            motion_counts: motion.document_counts(),
            find_matches: find.matches().to_vec(),
            find_query: find.query_text().to_owned(),
            find_case_sensitive: find.case_sensitive(),
            leaf_blocks: leaf_index.leaves().to_vec(),
            leaf_malformed: leaf_index.malformed_custom(),
        }
    }

    /// Whether the current derived state equals the full oracle for `source`.
    pub fn matches_oracle(&self, source: &str, query: &str, case_sensitive: bool) -> bool {
        self.snapshot() == Self::oracle_snapshot(source, query, case_sensitive)
    }
}

enum IncrementalPlan {
    Unchanged,
    Fallback,
    Ready {
        owner: usize,
        old_owner_range: Range<usize>,
    },
}

fn locate_owner(blocks: &[Block], change: &SourceChange) -> Option<usize> {
    let old = &change.old;
    if old.start > old.end {
        return None;
    }
    let index = if old.is_empty() {
        blocks.partition_point(|block| block.range.end < old.start)
    } else {
        blocks.partition_point(|block| block.range.end <= old.start)
    };
    let block = blocks.get(index)?;
    (block.range.start <= old.start && old.end <= block.range.end).then_some(index)
}

fn markdown_owner_range(blocks: &[Block], owner: usize) -> Option<Range<usize>> {
    match &blocks.get(owner)?.kind {
        BlockKind::Markdown { .. } => Some(blocks[owner].range.clone()),
        _ => None,
    }
}

fn markdown_owner_text(blocks: &[Block], owner: usize) -> Option<&str> {
    match &blocks.get(owner)?.kind {
        BlockKind::Markdown { text, .. } => Some(text.as_str()),
        _ => None,
    }
}

/// Ordinary in-text edits are allowed broadly (including line-start and inline punctuation);
/// the local leaf rescan validates block boundaries/kinds and falls back when they change. Only
/// edits that could turn a Markdown line into a custom-block delimiter or standalone `[TOC]`
/// block (which live above the Markdown leaf scanner) are rejected up front.
fn shifted_change(change: &SourceChange, delta: isize) -> Option<SourceChange> {
    Some(SourceChange {
        old: shift_offset(change.old.start, delta)?..shift_offset(change.old.end, delta)?,
        new: change.new.clone(),
    })
}

fn overlaps_window(window: &Range<usize>, later: &SourceChange, delta: isize) -> bool {
    let Some(later) = shifted_change(later, delta) else {
        return true;
    };
    later.old.start <= window.end && later.old.end >= window.start
}

fn range_within(range: &Range<usize>, min: usize, max: usize) -> bool {
    range.start <= range.end && range.start >= min && range.end <= max
}

fn edit_changed_slices<'a>(
    new: &'a str,
    old_owner_text: &'a str,
    old_owner_range: &Range<usize>,
    change: &SourceChange,
) -> Option<(&'a str, &'a str)> {
    if !range_within(&change.old, old_owner_range.start, old_owner_range.end)
        || !range_within(&change.new, 0, new.len())
    {
        return None;
    }
    let old_relative =
        change.old.start - old_owner_range.start..change.old.end - old_owner_range.start;
    Some((
        old_owner_text.get(old_relative)?,
        new.get(change.new.clone())?,
    ))
}

fn is_code_leaf(affected_kind: Option<crate::block_index::LeafKind>) -> bool {
    affected_kind
        == Some(crate::block_index::LeafKind::Standard(
            crate::instant::InstantBlockKind::Code,
        ))
}

fn line_touches_special(
    new: &str,
    old_owner_text: &str,
    old_owner_range: &Range<usize>,
    change: &SourceChange,
) -> bool {
    let old_line = source_line_at(old_owner_text, change.old.start - old_owner_range.start);
    let new_line = source_line_at(new, change.new.start);
    old_line.is_some_and(line_is_special) || new_line.is_some_and(line_is_special)
}

fn line_is_special(line: &str) -> bool {
    is_toc_or_custom_line(line) || is_fence_line(line)
}

fn ordinary_edit_allowed(
    new: &str,
    old_owner_text: &str,
    old_owner_range: &Range<usize>,
    change: &SourceChange,
    affected_kind: Option<crate::block_index::LeafKind>,
) -> bool {
    let Some((old_changed, new_changed)) =
        edit_changed_slices(new, old_owner_text, old_owner_range, change)
    else {
        return false;
    };
    if structural_marker_text(old_changed) || structural_marker_text(new_changed) {
        return false;
    }
    let simple_inline = plain_alnum_slice(old_changed) && plain_alnum_slice(new_changed);
    if simple_inline && !is_code_leaf(affected_kind) {
        return true;
    }
    !line_touches_special(new, old_owner_text, old_owner_range, change)
}

fn plain_alnum_slice(text: &str) -> bool {
    text.chars().all(|ch| ch.is_alphanumeric() || ch == ' ')
}

fn is_fence_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("```") || trimmed.starts_with("~~~")
}

fn structural_marker_text(text: &str) -> bool {
    text.contains("<!--") || text.contains("-->")
}

fn is_toc_or_custom_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed == "[TOC]" || is_custom_delimiter_line(trimmed)
}

fn is_custom_delimiter_line(trimmed: &str) -> bool {
    const DELIMITERS: [&str; 5] = [
        "<!-- tabs -->",
        "<!-- /tabs -->",
        "<!-- fold -->",
        "<!-- fold open -->",
        "<!-- /fold -->",
    ];
    DELIMITERS.contains(&trimmed)
}

fn source_line_at(source: &str, offset: usize) -> Option<&str> {
    if offset > source.len() || !source.is_char_boundary(offset) {
        return None;
    }
    let start = source[..offset].rfind('\n').map_or(0, |index| index + 1);
    let end = source[offset..]
        .find('\n')
        .map_or(source.len(), |index| offset + index);
    let line = &source[start..end];
    Some(line.strip_suffix('\r').unwrap_or(line))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instant::InstantBlockKind;

    fn refresh_change(index: &mut DocumentIndex, old: &str, new: &str) -> RefreshPath {
        index.refresh_with_change(new, crate::instant::source_change(old, new))
    }

    fn refresh_edit(
        index: &mut DocumentIndex,
        source: &mut String,
        range: Range<usize>,
        replacement: &str,
    ) -> RefreshPath {
        let old = source.clone();
        source.replace_range(range, replacement);
        refresh_change(index, &old, source)
    }

    #[test]
    fn refresh_counts_full_fallback_then_incremental_hit_for_unchanged_source() {
        let mut index = DocumentIndex::default();
        assert_eq!(index.counters(), IndexCounters::default());
        assert_eq!(index.refresh("# Title\n\nbody"), RefreshPath::FullFallback);
        assert_eq!(
            index.counters(),
            IndexCounters {
                incremental_hits: 0,
                full_fallbacks: 1,
                block_rescans: 0,
                shifted_blocks: 0,
                preview_slots_rebuilt: 2,
                preview_slots_shifted: 0,
                definition_rebuilds: 1,
                find_segments_rescanned: 0,
                find_matches_shifted: 0,
                find_full_recomputes: 0,
            }
        );
        assert_eq!(index.refresh("# Title\n\nbody"), RefreshPath::Incremental);
        assert_eq!(
            index.counters(),
            IndexCounters {
                incremental_hits: 1,
                full_fallbacks: 1,
                block_rescans: 0,
                shifted_blocks: 0,
                preview_slots_rebuilt: 2,
                preview_slots_shifted: 0,
                definition_rebuilds: 1,
                find_segments_rescanned: 0,
                find_matches_shifted: 0,
                find_full_recomputes: 0,
            }
        );
        index.reset_counters();
        assert_eq!(index.counters(), IndexCounters::default());
    }

    #[test]
    fn refresh_selects_fallback_again_after_source_changes() {
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh("one"), RefreshPath::FullFallback);
        assert_eq!(index.refresh("one"), RefreshPath::Incremental);
        assert_eq!(index.refresh("two"), RefreshPath::FullFallback);
        assert_eq!(
            index.counters(),
            IndexCounters {
                incremental_hits: 1,
                full_fallbacks: 2,
                block_rescans: 0,
                shifted_blocks: 0,
                preview_slots_rebuilt: 2,
                preview_slots_shifted: 0,
                definition_rebuilds: 2,
                find_segments_rescanned: 0,
                find_matches_shifted: 0,
                find_full_recomputes: 0,
            }
        );
    }

    fn fixtures() -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        let mut paths: Vec<_> = std::fs::read_dir(&dir)
            .expect("fixtures directory")
            .map(|entry| entry.expect("fixture entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
            .collect();
        paths.sort();
        paths
            .into_iter()
            .map(|path| {
                let name = path
                    .file_name()
                    .expect("fixture name")
                    .to_string_lossy()
                    .into_owned();
                (
                    name,
                    std::fs::read_to_string(&path).expect("fixture source"),
                )
            })
            .collect()
    }

    fn edge_documents() -> Vec<(&'static str, String)> {
        let mut long = String::new();
        for index in 0..300 {
            long.push_str(&format!(
                "## Heading {index}\n\nParagraph {index} with words.\n\n"
            ));
        }
        vec![
            ("empty", String::new()),
            ("bom_crlf", "\u{feff}# Title\r\n\r\nBody\r\n".to_owned()),
            ("isolated_cr", "alpha\rbeta\r# Head\r".to_owned()),
            ("unicode_cjk_emoji", "# 标题 🚀\n\n你好 world Café\n\n- item\n".to_owned()),
            (
                "nested_unclosed_tabs",
                "<!-- tabs -->\n# | One\nbody\n<!-- tabs -->\n# | Inner\n<!-- /tabs -->\n<!-- /tabs -->\n".to_owned(),
            ),
            (
                "unclosed_fold",
                "<!-- fold -->\n# Summary\nbody without close\n".to_owned(),
            ),
            (
                "enhanced_code",
                "```rust title=\"a.rs\" {1-2} max-lines=2\nfn a() {}\nfn b() {}\nfn c() {}\n```\n".to_owned(),
            ),
            (
                "unclosed_enhanced_code",
                "```rust title=\"a.rs\" max-lines=2\nfn a() {}\nfn b() {}\n".to_owned(),
            ),
            ("toc", "# A\n\n[TOC]\n\n## B\n".to_owned()),
            (
                "reference_definitions",
                "# Ref [link][a]\n\n[a]: example.com \"Title\"\n\nBody [a]\n".to_owned(),
            ),
            (
                "duplicate_headings",
                "# Same\n\n# Same\n\n## Same\n".to_owned(),
            ),
            (
                "table_math_image",
                "# Table\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n$$x^2$$\n\n![alt](pic.png)\n".to_owned(),
            ),
            ("virtualized_long", long),
        ]
    }

    fn char_boundary_at_or_before(source: &str, index: usize) -> usize {
        let mut boundary = index.min(source.len());
        while boundary > 0 && !source.is_char_boundary(boundary) {
            boundary -= 1;
        }
        boundary
    }

    fn char_boundary_at_or_after(source: &str, index: usize) -> usize {
        let mut boundary = index.min(source.len());
        while boundary < source.len() && !source.is_char_boundary(boundary) {
            boundary += 1;
        }
        boundary
    }

    fn edit_at(source: &str, step: usize) -> (Range<usize>, String) {
        let len = source.len();
        let a = char_boundary_at_or_before(source, len / 3);
        let b = char_boundary_at_or_before(source, (len * 2) / 3);
        match step {
            0 => (a..a, "x".to_owned()),
            1 => (a..char_boundary_at_or_after(source, a + 1), String::new()),
            2 => (b..b, "\n\n## Inserted Heading\n\nbody ".to_owned()),
            3 => (a..b, "cross block replacement".to_owned()),
            4 => (
                len..len,
                "<!-- tabs -->\n# | New\n<!-- /tabs -->".to_owned(),
            ),
            5 => (a..a, "[ref]: example.com\n".to_owned()),
            _ => (0..0, "---\r\n".to_owned()),
        }
    }

    fn heading_edit(source: &str, step: usize, state: u64) -> (Range<usize>, String) {
        let len = source.len();
        let op = ((state >> 32) as usize + step) % 6;
        match op {
            0 => {
                if let Some(start) = source.find("# ") {
                    let tail = &source[start + 2..];
                    if let Some((rel, ch)) = tail.char_indices().find(|(_, ch)| ch.is_alphabetic())
                    {
                        let pos = start + 2 + rel;
                        let replacement = if ch == 'a' { "b" } else { "a" };
                        return (pos..pos + ch.len_utf8(), replacement.to_owned());
                    }
                }
            }
            1 => {
                let mid = char_boundary_at_or_before(source, len / 2);
                let pos = source[mid..]
                    .find('\n')
                    .map_or(len, |index| mid + index + 1);
                let pos = char_boundary_at_or_before(source, pos);
                return (pos..pos, format!("\n## Inserted {step}\n\n"));
            }
            2 => {
                if let Some(start) = source.find("# ") {
                    let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
                    let line_end = source[line_start..]
                        .find('\n')
                        .map_or(len, |index| line_start + index);
                    return (line_start..line_end, String::new());
                }
            }
            3 => {
                if let Some(start) = source.find("# ") {
                    return (start..start + 1, "##".to_owned());
                }
            }
            4 => {
                if let Some(start) = source.rfind("# ") {
                    let tail = &source[start + 2..];
                    if let Some((rel, ch)) = tail.char_indices().find(|(_, ch)| ch.is_alphabetic())
                    {
                        let pos = start + 2 + rel;
                        return (pos..pos + ch.len_utf8(), "Same".to_owned());
                    }
                }
            }
            _ => {
                if let Some(start) = source.find("# ") {
                    let line_start = source[..start].rfind('\n').map_or(0, |index| index + 1);
                    return (line_start..line_start, "# ".to_owned());
                }
            }
        }
        let pos = char_boundary_at_or_before(source, len / 2);
        if pos < len {
            let ch = source[pos..].chars().next().expect("char at boundary");
            let replacement = if ch == 'x' { "y" } else { "x" };
            (pos..pos + ch.len_utf8(), replacement.to_owned())
        } else {
            (len..len, "x".to_owned())
        }
    }

    #[test]
    fn incremental_heading_text_edit_updates_duplicate_ordinals_and_keys() {
        let source = "# Same\n\n# Same\n\n## Same\n";
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(source), RefreshPath::FullFallback);
        let before: Vec<String> = index
            .outline
            .entries()
            .iter()
            .map(|entry| entry.key().to_owned())
            .collect();
        index.reset_counters();
        let second = source
            .match_indices("# Same")
            .nth(1)
            .expect("second duplicate")
            .0;
        let mut edited = source.to_owned();
        let pos = second + "# Sam".len();
        edited.replace_range(pos..pos + 1, "x");
        assert_eq!(
            refresh_change(&mut index, source, &edited),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot().outline,
            DocumentIndex::oracle_snapshot(&edited, "", false).outline
        );
        let after: Vec<String> = index
            .outline
            .entries()
            .iter()
            .map(|entry| entry.key().to_owned())
            .collect();
        assert_eq!(after[0], before[0], "earlier heading key stays stable");
        assert!(after[1].ends_with("-1"));
        assert!(after[2].ends_with("-2"), "third duplicate ordinal shifts");
        assert_ne!(after[2], before[2]);
    }

    #[test]
    fn random_heading_edits_match_outline_oracle_across_all_fixtures() {
        let mut incremental = 0usize;
        let mut fallback = 0usize;
        for (doc_index, (name, initial)) in fixtures().into_iter().enumerate() {
            let mut source = initial;
            let mut index = DocumentIndex::default();
            let _ = index.refresh(&source);
            let _ = index.find.open(&source, Some("a"));
            let mut state = 0x243f_6a88_85a3_08d3u64 ^ doc_index as u64;
            for step in 0..16 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let (range, replacement) = heading_edit(&source, step, state);
                let old = source.clone();
                source.replace_range(range.clone(), &replacement);
                let path = refresh_change(&mut index, &old, &source);
                match path {
                    RefreshPath::Incremental => incremental += 1,
                    RefreshPath::FullFallback => fallback += 1,
                }
                let _ = index.refresh_find(&source);
                assert_eq!(
                    index.snapshot().outline,
                    DocumentIndex::oracle_snapshot(&source, "a", false).outline,
                    "fixture {name} step {step} diverged after replacing {range:?} with {replacement:?} in {source:?}"
                );
                assert_eq!(
                    index.snapshot(),
                    DocumentIndex::oracle_snapshot(&source, "a", false),
                    "fixture {name} step {step} full snapshot"
                );
            }
        }
        assert!(incremental > 0, "heading edits exercise incremental path");
        assert!(fallback > 0, "heading edits exercise full fallback");
    }

    fn apply_sequence(
        index: &mut DocumentIndex,
        source: &mut String,
        query: &str,
        sensitive: bool,
    ) {
        for step in 0..7 {
            let (range, replacement) = edit_at(source, step);
            let old = source.clone();
            source.replace_range(range, &replacement);
            let _ = refresh_change(index, &old, source);
            let _ = index.refresh_find(source);
            assert_eq!(
                index.snapshot(),
                DocumentIndex::oracle_snapshot(source, query, sensitive),
                "derived state diverged after edit {replacement:?} on source {source:?}"
            );
        }
    }

    #[test]
    fn fixtures_match_full_oracle_across_edit_sequences() {
        for (name, source) in fixtures() {
            let mut source = source;
            let mut index = DocumentIndex::default();
            assert_eq!(index.refresh(&source), RefreshPath::FullFallback, "{name}");
            let _ = index.find.open(&source, Some("a"));
            assert_eq!(
                index.snapshot(),
                DocumentIndex::oracle_snapshot(&source, "a", false),
                "fixture {name} initial snapshot"
            );
            assert!(index.matches_oracle(&source, "a", false), "fixture {name}");
            apply_sequence(&mut index, &mut source, "a", false);
        }
    }

    #[test]
    fn edge_documents_match_full_oracle_across_edit_sequences() {
        for (name, source) in edge_documents() {
            let mut source = source;
            let mut index = DocumentIndex::default();
            let _ = index.refresh(&source);
            let _ = index.find.open(&source, Some("o"));
            assert_eq!(
                index.snapshot(),
                DocumentIndex::oracle_snapshot(&source, "o", false),
                "document {name} initial snapshot"
            );
            apply_sequence(&mut index, &mut source, "o", false);
        }
    }

    #[test]
    fn case_sensitive_find_and_theme_gate_match_oracle() {
        let mut source = "Alpha alpha ALPHA".to_owned();
        let mut index = DocumentIndex::default();
        let _ = index.refresh(&source);
        let _ = index.find.open(&source, Some("ALPHA"));
        let _ = index.find.toggle_case(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "ALPHA", true)
        );
        assert_eq!(index.snapshot().find_matches, vec![12..17]);
        assert!(index.snapshot().find_case_sensitive);

        source = "🚀".repeat(16_383);
        let _ = index.refresh(&source);
        let _ = index.refresh_find(&source);
        assert!(!index.snapshot().motion_gate);
        assert_eq!(index.snapshot().motion_counts, (65_532, 16_383));
        let old = source.clone();
        source.push('🚀');
        let _ = refresh_change(&mut index, &old, &source);
        let _ = index.refresh_find(&source);
        assert!(index.snapshot().motion_gate, "64 KiB byte threshold");
        assert_eq!(index.snapshot().motion_counts, (65_536, 16_384));

        source = "a".repeat(29_999);
        let _ = index.refresh(&source);
        let _ = index.refresh_find(&source);
        assert!(!index.snapshot().motion_gate);
        let old = source.clone();
        source.push('a');
        let _ = refresh_change(&mut index, &old, &source);
        let _ = index.refresh_find(&source);
        assert!(index.snapshot().motion_gate, "30,000 char threshold");
        assert_eq!(index.snapshot().motion_counts, (30_000, 30_000));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "ALPHA", true)
        );
    }

    #[test]
    fn reset_clears_all_derived_slices() {
        let source = "# Title\n\n[TOC]\n\n[a]: example.com\n\nBody [a]";
        let mut index = DocumentIndex::default();
        let _ = index.refresh(source);
        let _ = index.find.open(source, Some("Body"));
        assert!(index.preview_slot_count() > 0);
        index.reset();
        assert_eq!(index.preview_slot_count(), 0);
        let snapshot = index.snapshot();
        assert!(snapshot.blocks.is_empty());
        assert!(snapshot.preview_slots.is_empty());
        assert!(snapshot.preview_editable.is_empty());
        assert!(snapshot.reference_definitions.is_empty());
        assert!(snapshot.outline.entries().is_empty());
        assert_eq!(snapshot.stats, DocumentStats::default());
        assert!(!snapshot.motion_gate);
        assert_eq!(snapshot.motion_counts, (0, 0));
        assert!(snapshot.find_matches.is_empty());
        assert_eq!(snapshot.find_query, "");
        assert_eq!(index.refresh(source), RefreshPath::FullFallback);
    }

    fn long_document(sections: usize) -> String {
        let mut source = String::new();
        for index in 0..sections {
            source.push_str(&format!(
                "## Heading {index}\n\nParagraph {index} with words.\n\n"
            ));
        }
        source
    }

    fn benchmark_document() -> String {
        benchmark_document_source()
    }

    #[test]
    fn long_document_middle_edit_is_incremental_and_structural_edit_falls_back() {
        let mut source = benchmark_document();
        assert_eq!(source.len(), 288_780);
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        assert_eq!(index.preview_slot_count(), 2_000);
        assert_eq!(index.leaf_block_count(), 2_000);
        index.reset_counters();
        let middle = source
            .char_indices()
            .map(|(offset, _)| offset)
            .min_by_key(|offset| offset.abs_diff(source.len() / 2))
            .unwrap_or(0);
        assert_eq!(
            refresh_edit(&mut index, &mut source, middle..middle + 1, "y"),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        let counters = index.counters();
        assert_eq!(counters.incremental_hits, 1);
        assert_eq!(counters.full_fallbacks, 0);
        assert_eq!(counters.block_rescans, 1);
        assert_eq!(counters.preview_slots_rebuilt, 1);
        assert_eq!(counters.definition_rebuilds, 0);

        let heading = source.find("## Section 500").expect("middle heading");
        assert_eq!(
            refresh_edit(&mut index, &mut source, heading..heading + 1, "x"),
            RefreshPath::FullFallback
        );
        assert_eq!(index.counters().full_fallbacks, 1);
        assert_eq!(index.counters().incremental_hits, 1);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
    }

    #[test]
    fn ordinary_edit_rescans_local_blocks_and_shifts_later_blocks() {
        let mut source = long_document(60);
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        let before_leaf_blocks = index.snapshot().leaf_blocks.len();
        assert_eq!(before_leaf_blocks, 120);
        index.reset_counters();

        let needle = "with";
        let position = source.find(needle).expect("middle paragraph text") + 1;
        assert_eq!(
            refresh_edit(&mut index, &mut source, position..position + 1, "W"),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        let counters = index.counters();
        assert_eq!(counters.incremental_hits, 1);
        assert_eq!(counters.full_fallbacks, 0);
        assert!(
            (1..=3).contains(&counters.block_rescans),
            "rescanned blocks: {}",
            counters.block_rescans
        );
        assert!(
            counters.shifted_blocks >= before_leaf_blocks as u64 - 3,
            "shifted blocks: {}",
            counters.shifted_blocks
        );
        assert_eq!(index.snapshot().leaf_blocks.len(), before_leaf_blocks);
    }

    #[test]
    fn ordinary_edit_updates_only_affected_preview_slots_and_keeps_definitions() {
        let mut source =
            "# Title\n\n[a]: example.com \"Title\"\n\n".to_owned() + &long_document(60);
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        let before = index.snapshot();
        let total_slots = before.preview_slots.len();
        assert_eq!(total_slots, index.snapshot().leaf_blocks.len());
        assert_eq!(before.reference_definitions, "[a]: example.com \"Title\"");
        index.reset_counters();

        let needle = "with";
        let position = source.find(needle).expect("middle paragraph text");
        assert_eq!(
            refresh_edit(&mut index, &mut source, position..position + 1, "WW"),
            RefreshPath::Incremental
        );
        let after = index.snapshot();
        assert_eq!(after, DocumentIndex::oracle_snapshot(&source, "", false));
        assert_eq!(after.reference_definitions, before.reference_definitions);
        assert_eq!(after.preview_slots.len(), total_slots);
        assert_eq!(
            after.preview_slots[0].base_key(),
            before.preview_slots[0].base_key()
        );
        let counters = index.counters();
        assert_eq!(counters.incremental_hits, 1);
        assert_eq!(counters.full_fallbacks, 0);
        assert!(
            (1..=3).contains(&counters.preview_slots_rebuilt),
            "rebuilt slots: {}",
            counters.preview_slots_rebuilt
        );
        assert!(
            counters.preview_slots_rebuilt < total_slots as u64,
            "ordinary edit must not rebuild the whole preview model"
        );
        assert!(
            counters.preview_slots_shifted > 0,
            "later slots shift without rebuilding"
        );
        assert_eq!(counters.definition_rebuilds, 0);
    }

    fn slot_keys(snapshot: &DerivedSnapshot) -> Vec<String> {
        snapshot
            .preview_slots
            .iter()
            .map(|slot| slot.base_key().to_owned())
            .collect()
    }

    fn assert_preview_slots_consistent(snapshot: &DerivedSnapshot) {
        use crate::block_index::LeafKind;
        use crate::instant::{custom_source_keys, rendered_block_key};
        assert_eq!(snapshot.preview_slots.len(), snapshot.leaf_blocks.len());
        for (slot, leaf) in snapshot.preview_slots.iter().zip(&snapshot.leaf_blocks) {
            assert_eq!(slot.range(), &leaf.range);
            match slot {
                PreviewSlot::Standard {
                    ordinal,
                    block,
                    range,
                    key,
                } => {
                    assert_eq!(block.range, *range);
                    assert_eq!(key, &rendered_block_key(*ordinal));
                    assert_eq!(leaf.kind, LeafKind::Standard(block.kind));
                }
                PreviewSlot::Custom {
                    block_index,
                    range,
                    key,
                    ..
                } => {
                    assert_eq!(leaf.kind, LeafKind::Custom);
                    let block = &snapshot.blocks[*block_index];
                    assert_eq!(block.range, *range);
                    if let Some((expected, _)) = custom_source_keys(&block.kind) {
                        assert_eq!(key, &expected);
                    }
                }
            }
        }
        let editable: Vec<EditableBlock> = snapshot
            .preview_slots
            .iter()
            .filter_map(|slot| slot.standard().cloned())
            .collect();
        assert_eq!(snapshot.preview_editable, editable);
    }

    fn assert_custom_source_entries(snapshot: &DerivedSnapshot, source: &str) {
        use crate::instant::{CustomSourceKind, source_entry_range};
        for block in &snapshot.blocks {
            let entry = match &block.kind {
                BlockKind::Tabs { id, .. } => Some((*id, CustomSourceKind::Tabs)),
                BlockKind::Fold { id, .. } => Some((*id, CustomSourceKind::Fold)),
                BlockKind::Code { id, .. } => Some((*id, CustomSourceKind::Code)),
                _ => None,
            };
            if let Some((id, kind)) = entry {
                assert_eq!(
                    source_entry_range(&snapshot.blocks, id, kind),
                    Some(block.range.clone())
                );
                assert!(source.get(block.range.clone()).is_some());
            }
        }
    }

    #[test]
    fn definition_edits_rebuild_definitions_and_ordinary_edits_keep_them_cached() {
        let mut source = "# Ref [a]\n\n[a]: example.com \"A\"\n\nBody [a] and [b].\n\n[b]: example.org \"B\"\n\nTail [b].\n".to_owned();
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        let original_defs = index.snapshot().reference_definitions;
        assert!(original_defs.contains("[a]: example.com \"A\""));
        assert!(original_defs.contains("[b]: example.org \"B\""));
        index.reset_counters();

        let body = source.find("Body").expect("body") + 1;
        assert_eq!(
            refresh_edit(&mut index, &mut source, body..body + 1, "oddy"),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_eq!(index.snapshot().reference_definitions, original_defs);
        assert_eq!(index.counters().definition_rebuilds, 0);
        assert!(index.counters().preview_slots_shifted > 0);

        let heading = source.find("Ref").expect("heading");
        assert_eq!(
            refresh_edit(&mut index, &mut source, heading..heading + 1, "Reff"),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_eq!(index.snapshot().reference_definitions, original_defs);
        assert_eq!(index.counters().definition_rebuilds, 0);

        let total_slots = index.snapshot().preview_slots.len() as u64;
        index.reset_counters();
        let destination = source.find("example.com").expect("definition");
        assert_eq!(
            refresh_edit(
                &mut index,
                &mut source,
                destination..destination + "example.com".len(),
                "example.net",
            ),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert!(
            index
                .snapshot()
                .reference_definitions
                .contains("example.net")
        );
        assert!(
            !index
                .snapshot()
                .reference_definitions
                .contains("example.com")
        );
        let counters = index.counters();
        assert_eq!(counters.full_fallbacks, 0);
        assert_eq!(counters.definition_rebuilds, 1);
        assert!(counters.preview_slots_rebuilt < total_slots);
        assert!(counters.preview_slots_shifted > 0);

        index.reset_counters();
        let tail = source.find("Tail").expect("tail") + 1;
        assert_eq!(
            refresh_edit(&mut index, &mut source, tail..tail + 1, "ail"),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_eq!(index.counters().definition_rebuilds, 0);
    }

    #[test]
    fn core_and_custom_preview_slots_match_oracle_after_edits() {
        let mut source = "# Title\n\nIntro paragraph with words.\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n$$x^2 + y^2$$\n\n![alt](pic.png)\n\n[TOC]\n\n<!-- tabs -->\n# | One\nbody one\n<!-- /tabs -->\n\n<!-- fold -->\n**Summary**\nfold body\n<!-- /fold -->\n\n```rust title=\"a.rs\" {1-2} max-lines=2\nfn a() {}\nfn b() {}\n```\n\n## Ending\n\nTail paragraph.\n".to_owned();
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        let initial = index.snapshot();
        assert_preview_slots_consistent(&initial);
        assert_custom_source_entries(&initial, &source);
        for kind in [
            InstantBlockKind::Table,
            InstantBlockKind::Math,
            InstantBlockKind::Image,
            InstantBlockKind::Toc,
        ] {
            assert!(
                initial
                    .preview_editable
                    .iter()
                    .any(|block| block.kind == kind),
                "editable core block {kind:?}"
            );
        }
        assert!(
            initial
                .blocks
                .iter()
                .any(|block| matches!(block.kind, BlockKind::Tabs { .. }))
        );
        assert!(
            initial
                .blocks
                .iter()
                .any(|block| matches!(block.kind, BlockKind::Fold { .. }))
        );
        assert!(
            initial
                .blocks
                .iter()
                .any(|block| matches!(block.kind, BlockKind::Code { .. }))
        );
        index.reset_counters();

        let intro = source.find("Intro").expect("intro");
        assert_eq!(
            refresh_edit(&mut index, &mut source, intro..intro + 1, "Inntro"),
            RefreshPath::Incremental
        );
        let after_intro = index.snapshot();
        assert_eq!(
            after_intro,
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_preview_slots_consistent(&after_intro);
        assert_custom_source_entries(&after_intro, &source);
        assert_eq!(slot_keys(&after_intro), slot_keys(&initial));
        assert!(index.counters().preview_slots_shifted > 0);

        let cell = source.find("| 1 |").expect("table cell") + 2;
        assert_eq!(
            refresh_edit(&mut index, &mut source, cell..cell + 1, "9"),
            RefreshPath::Incremental
        );
        let after_table = index.snapshot();
        assert_eq!(
            after_table,
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_preview_slots_consistent(&after_table);
        assert!(
            after_table
                .preview_editable
                .iter()
                .any(|block| block.kind == InstantBlockKind::Table)
        );

        let alt = source.find("![alt]").expect("image") + 2;
        assert_eq!(
            refresh_edit(&mut index, &mut source, alt..alt + 1, "A"),
            RefreshPath::Incremental
        );
        let after_image = index.snapshot();
        assert_eq!(
            after_image,
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_preview_slots_consistent(&after_image);
        assert!(
            after_image
                .preview_editable
                .iter()
                .any(|block| block.kind == InstantBlockKind::Image)
        );

        for (needle, replacement, label, expected) in [
            ("x^2", "y", "math", RefreshPath::Incremental),
            ("[TOC]", "S", "toc", RefreshPath::FullFallback),
            ("body one", "B", "tabs", RefreshPath::FullFallback),
            ("fold body", "F", "fold", RefreshPath::FullFallback),
            ("fn a()", "g", "enhanced code", RefreshPath::FullFallback),
        ] {
            let position = source.find(needle).expect(label);
            assert_eq!(
                refresh_edit(&mut index, &mut source, position..position + 1, replacement,),
                expected,
                "{label}"
            );
            let snapshot = index.snapshot();
            assert_eq!(
                snapshot,
                DocumentIndex::oracle_snapshot(&source, "", false),
                "{label}"
            );
            assert_preview_slots_consistent(&snapshot);
            assert_custom_source_entries(&snapshot, &source);
        }
    }

    fn random_body_edit(source: &str, state: u64) -> Option<(Range<usize>, String)> {
        let mut candidates = Vec::new();
        let mut offset = 0usize;
        for line in source.split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            for (relative, ch) in line.char_indices() {
                let position = start + relative;
                if ch.is_alphanumeric() && position > 0 && source.as_bytes()[position - 1] != b'\n'
                {
                    candidates.push((position, ch.len_utf8()));
                }
            }
        }
        if candidates.is_empty() {
            return None;
        }
        let (start, len) = candidates[(state as usize) % candidates.len()];
        let replacement = if state & 1 == 0 {
            "q".to_owned()
        } else {
            "qq".to_owned()
        };
        Some((start..start + len, replacement))
    }

    #[test]
    fn random_preview_edits_match_oracle_and_keep_slot_keys() {
        let mut sources = fixtures();
        sources.extend(
            edge_documents()
                .into_iter()
                .map(|(name, source)| (name.to_owned(), source)),
        );
        let mut incremental = 0usize;
        let mut fallback = 0usize;
        for (doc_index, (name, initial)) in sources.into_iter().enumerate() {
            let mut source = initial;
            let mut index = DocumentIndex::default();
            let _ = index.refresh(&source);
            let _ = index.find.open(&source, Some("a"));
            let mut state = 0xd1b5_4a32_d192_ed03u64 ^ doc_index as u64;
            for step in 0..16 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let Some((range, replacement)) = random_body_edit(&source, state) else {
                    break;
                };
                let before_keys = slot_keys(&index.snapshot());
                let old = source.clone();
                source.replace_range(range.clone(), &replacement);
                let path = refresh_change(&mut index, &old, &source);
                let _ = index.refresh_find(&source);
                let snapshot = index.snapshot();
                assert_eq!(
                    snapshot,
                    DocumentIndex::oracle_snapshot(&source, "a", false),
                    "doc {name} step {step} diverged after replacing {range:?} with {replacement:?} in {source:?}"
                );
                assert_preview_slots_consistent(&snapshot);
                assert_custom_source_entries(&snapshot, &source);
                match path {
                    RefreshPath::Incremental => {
                        incremental += 1;
                        assert_eq!(slot_keys(&snapshot), before_keys, "doc {name} step {step}");
                    }
                    RefreshPath::FullFallback => fallback += 1,
                }
            }
        }
        assert!(
            incremental > 0,
            "random body edits exercise incremental path"
        );
        assert!(fallback > 0, "random body edits exercise fallback path");
    }

    #[test]
    fn structural_edits_fall_back_to_full_oracle() {
        let source = "<!-- tabs -->\n# | 甲\n甲正文\n<!-- /tabs -->\n\n# A\n\n[TOC]\n\nparagraph one\n\nparagraph two\n";
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(source), RefreshPath::FullFallback);
        index.reset_counters();
        let mut current = source.to_owned();
        for edit in 0..4 {
            let (start, end, replacement) = match edit {
                0 => {
                    let start = current.find("甲正文").expect("tabs body");
                    (start, start + "甲".len(), "乙")
                }
                1 => {
                    let start = current.find("paragraph one").expect("paragraph");
                    (start, start, "\n\n## New Heading\n\n")
                }
                2 => {
                    let start = current.find("[TOC]").expect("toc");
                    (start, start + 1, "X")
                }
                _ => {
                    let start = current.find("paragraph one").expect("paragraph");
                    let end =
                        current.find("paragraph two").expect("paragraph two") + "paragraph".len();
                    (start, end, "merged")
                }
            };
            let old = current.clone();
            current.replace_range(start..end, replacement);
            assert_eq!(
                refresh_change(&mut index, &old, &current),
                RefreshPath::FullFallback,
                "edit {edit}"
            );
            assert_eq!(
                index.snapshot(),
                DocumentIndex::oracle_snapshot(&current, "", false)
            );
        }
        assert_eq!(index.counters().full_fallbacks, 4);
        assert_eq!(index.counters().incremental_hits, 0);

        let mut malformed = "<!-- fold -->\n**A**\nbody without close\n".to_owned();
        let mut index = DocumentIndex::default();
        let _ = index.refresh(&malformed);
        index.reset_counters();
        let position = malformed.find("body").expect("body") + 1;
        assert_eq!(
            refresh_edit(&mut index, &mut malformed, position..position + 1, "B"),
            RefreshPath::FullFallback
        );
        assert_eq!(index.counters().full_fallbacks, 1);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&malformed, "", false)
        );
    }

    #[test]
    fn motion_gate_counts_update_incrementally_across_thresholds() {
        let mut source = "a".repeat(29_999);
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        assert!(!index.snapshot().motion_gate);
        let old = source.clone();
        source.push('a');
        assert_eq!(
            refresh_change(&mut index, &old, &source),
            RefreshPath::Incremental
        );
        assert!(index.snapshot().motion_gate, "30,000 char threshold");
        assert_eq!(index.snapshot().motion_counts, (30_000, 30_000));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        let old = source.clone();
        source.pop();
        assert_eq!(
            refresh_change(&mut index, &old, &source),
            RefreshPath::Incremental
        );
        assert!(!index.snapshot().motion_gate, "shrinking clears the gate");
        assert_eq!(index.snapshot().motion_counts, (29_999, 29_999));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );

        let mut emoji = "🚀".repeat(16_383);
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&emoji), RefreshPath::FullFallback);
        assert!(!index.snapshot().motion_gate);
        let old = emoji.clone();
        emoji.push('🚀');
        assert_eq!(
            refresh_change(&mut index, &old, &emoji),
            RefreshPath::Incremental
        );
        assert!(index.snapshot().motion_gate, "64 KiB byte threshold");
        assert_eq!(index.snapshot().motion_counts, (65_536, 16_384));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&emoji, "", false)
        );
    }

    #[test]
    fn random_edit_sequences_match_full_oracle_and_exercise_both_paths() {
        let mut sources: Vec<String> = fixtures().into_iter().map(|(_, source)| source).collect();
        sources.extend(edge_documents().into_iter().map(|(_, source)| source));
        let alphabet: Vec<&str> = vec![
            "a", "Z", "0", " ", "中", "🚀", "\n", "#", "`", "<", "[", "|", "-", "\r\n", "  ",
        ];
        let mut incremental = 0usize;
        let mut fallback = 0usize;
        for (doc_index, initial) in sources.into_iter().enumerate() {
            let mut source = initial;
            let mut index = DocumentIndex::default();
            let _ = index.refresh(&source);
            let _ = index.find.open(&source, Some("a"));
            let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ doc_index as u64;
            for _ in 0..24 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let len = source.len();
                let start = char_boundary_at_or_before(&source, (state as usize) % (len + 1));
                let end = if state & 1 == 0 {
                    start
                } else {
                    char_boundary_at_or_after(
                        &source,
                        (start + ((state >> 8) as usize % 5)).min(len),
                    )
                };
                let replacement = alphabet[(state >> 16) as usize % alphabet.len()];
                let old = source.clone();
                source.replace_range(start..end, replacement);
                let path = refresh_change(&mut index, &old, &source);
                match path {
                    RefreshPath::Incremental => incremental += 1,
                    RefreshPath::FullFallback => fallback += 1,
                }
                let _ = index.refresh_find(&source);
                assert_eq!(
                    index.snapshot(),
                    DocumentIndex::oracle_snapshot(&source, "a", false),
                    "doc {doc_index} diverged after replacing {start}..{end} with {replacement:?} in {source:?}"
                );
            }
        }
        assert!(
            incremental > 0,
            "random edits must exercise incremental path"
        );
        assert!(fallback > 0, "random edits must exercise fallback path");
    }
    #[test]
    fn incremental_find_updates_affected_blocks_and_shifts_other_matches() {
        let mut source = long_document(60);
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        let _ = index.open_find(&source, Some("with"));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "with", false)
        );
        index.reset_counters();
        let position = source.find("with").expect("first needle");
        assert_eq!(
            refresh_edit(&mut index, &mut source, position..position + 1, "ww"),
            RefreshPath::Incremental
        );
        let effect = index.refresh_find(&source);
        assert!(effect.changed, "incremental find reports changed matches");
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "with", false)
        );
        let counters = index.counters();
        assert_eq!(counters.incremental_hits, 1);
        assert_eq!(counters.find_full_recomputes, 0);
        assert!(
            (1..=3).contains(&counters.find_segments_rescanned),
            "find rescanned segments: {}",
            counters.find_segments_rescanned
        );
        assert!(
            counters.find_matches_shifted >= 50,
            "later matches shifted: {}",
            counters.find_matches_shifted
        );
    }

    #[test]
    fn find_query_and_case_changes_keep_full_search_semantics() {
        let mut source = "# Title\n\nalpha beta ALPHA\n\n第二段 alpha\n".to_owned();
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        let _ = index.open_find(&source, Some("alpha"));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "alpha", false)
        );
        index.find.query_mut().replace_text("ALPHA".to_owned());
        let _ = index.query_find(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "ALPHA", false)
        );
        let _ = index.toggle_find_case(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "ALPHA", true)
        );
        index.reset_counters();
        let position = source.find("Title").expect("title") + 1;
        assert_eq!(
            refresh_edit(&mut index, &mut source, position..position + 1, "I"),
            RefreshPath::Incremental
        );
        let _ = index.refresh_find(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "ALPHA", true)
        );
        assert_eq!(index.counters().find_full_recomputes, 0);
        assert!(index.counters().find_segments_rescanned > 0);

        index.find.query_mut().replace_text("Title\n\n".to_owned());
        let _ = index.query_find(&source);
        index.reset_counters();
        let position = source.find("TItle").expect("title");
        assert_eq!(
            refresh_edit(&mut index, &mut source, position..position + 1, "t"),
            RefreshPath::Incremental
        );
        let _ = index.refresh_find(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "Title\n\n", true)
        );
        assert_eq!(
            index.counters().find_full_recomputes,
            0,
            "newline queries update incrementally on edits"
        );
        assert!(index.counters().find_segments_rescanned > 0);
    }

    struct MemoryNote {
        text: std::cell::RefCell<String>,
    }

    impl MemoryNote {
        fn new(text: &str) -> Self {
            Self {
                text: std::cell::RefCell::new(text.to_owned()),
            }
        }
    }

    impl crate::files::FileProvider for MemoryNote {
        fn list_dir(
            &self,
            _dir: &str,
        ) -> Result<Vec<crate::files::Entry>, crate::files::FileError> {
            Ok(Vec::new())
        }

        fn read(&self, _name: &str) -> Result<Vec<u8>, crate::files::FileError> {
            Ok(self.text.borrow().as_bytes().to_vec())
        }

        fn write(&self, _name: &str, bytes: &[u8]) -> Result<(), crate::files::FileError> {
            *self.text.borrow_mut() = String::from_utf8_lossy(bytes).into_owned();
            Ok(())
        }

        fn read_text(&self, _name: &str) -> Result<String, crate::files::FileError> {
            Ok(self.text.borrow().clone())
        }
    }

    fn random_session_edit(source: &str, state: u64) -> Option<(Range<usize>, String)> {
        let len = source.len();
        let start = char_boundary_at_or_before(source, (state as usize) % (len + 1));
        let end = if state & 1 == 0 {
            start
        } else {
            char_boundary_at_or_after(source, (start + ((state >> 8) as usize % 5)).min(len))
        };
        let alphabet = ["a", "Z", " ", "中", "🚀", "\n", "#", "`", "[", "  "];
        let replacement = alphabet[(state >> 16) as usize % alphabet.len()];
        Some((start..end, replacement.to_owned()))
    }

    #[test]
    fn random_edit_and_find_replace_sequences_match_full_oracle() {
        let mut sources: Vec<(String, String)> = fixtures().into_iter().collect();
        sources.extend(
            edge_documents()
                .into_iter()
                .map(|(name, source)| (name.to_owned(), source)),
        );
        let queries = ["a", "o", "with", "中", " ", "aa"];
        let replacements = ["x", "yy", "", "z"];
        let mut find_incremental = 0u64;
        let mut find_fallbacks = 0u64;
        for (doc_index, (name, initial)) in sources.into_iter().enumerate() {
            let files = MemoryNote::new(&initial);
            let mut session = crate::session::EditingSession::default();
            session.open(&files, "doc.md").expect("open memory note");
            let mut index = DocumentIndex::default();
            let _ = index.refresh(&initial);
            let query = queries[doc_index % queries.len()];
            let _ = index.open_find(&initial, Some(query));
            assert_eq!(
                index.snapshot(),
                DocumentIndex::oracle_snapshot(&initial, query, false),
                "{name} initial"
            );
            let mut state = 0x1234_5678_9abc_def1u64 ^ doc_index as u64;
            for step in 0..18 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                match ((state >> 8) % 5) as usize {
                    0 => {
                        let source = session.source().to_owned();
                        if let Some((range, replacement)) = random_session_edit(&source, state) {
                            let outcome = session.replace_range(range, &replacement, step as f64);
                            let source = session.source().to_owned();
                            if outcome.source_changed {
                                let _ = index.refresh_with_changes(&source, outcome.changes);
                            }
                            let _ = index.refresh_find(&source);
                        }
                    }
                    1 => {
                        let source = session.source().to_owned();
                        let query = queries[(state as usize) % queries.len()];
                        index.find_query_edit_mut().replace_text(query.to_owned());
                        index.find_query_edit_mut().set_caret(query.len());
                        let _ = index.query_find(&source);
                    }
                    2 => {
                        let source = session.source().to_owned();
                        let _ = index.toggle_find_case(&source);
                    }
                    3 => {
                        let replacement = replacements[(state as usize) % replacements.len()];
                        index
                            .find_replacement_edit_mut()
                            .replace_text(replacement.to_owned());
                        let _ = index.replace_find_current(&mut session, step as f64);
                    }
                    _ => {
                        let replacement = replacements[(state as usize) % replacements.len()];
                        index
                            .find_replacement_edit_mut()
                            .replace_text(replacement.to_owned());
                        let _ = index.replace_find_all(&mut session, step as f64);
                    }
                }
                let source = session.source().to_owned();
                let query = index.find_query_text().to_owned();
                let case = index.find_case_sensitive();
                assert_eq!(
                    index.snapshot(),
                    DocumentIndex::oracle_snapshot(&source, &query, case),
                    "{name} step {step} diverged for query {query:?} case {case}"
                );
            }
            find_incremental += index.counters().find_segments_rescanned;
            find_fallbacks += index.counters().find_full_recomputes;
        }
        assert!(
            find_incremental > 0,
            "random sequences exercise incremental find updates"
        );
        assert!(
            find_fallbacks > 0,
            "query changes/fallback exercise full find search"
        );
    }

    #[test]
    fn late_incremental_failure_reparses_blocks_from_source() {
        let mut source = "\u{feff}# Title\n\nfirst paragraph body\n".to_owned();
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        index.reset_counters();
        let position = source.find("first").expect("paragraph") + 2;
        let old = source.clone();
        source.replace_range(position..position + 1, "X!");
        let path = index.refresh_with_change(&source, crate::instant::source_change(&old, &source));
        assert_eq!(path, RefreshPath::FullFallback);
        assert_eq!(index.counters().full_fallbacks, 1);
        assert_eq!(index.counters().incremental_hits, 0);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
    }

    #[test]
    fn math_and_inline_punctuation_edits_stay_incremental() {
        let mut source =
            "# Title\n\nintro line one\nwrapped line two\n\n$$x^2 + y^2$$\n\n- list item\n"
                .to_owned();
        let mut index = DocumentIndex::default();
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
        index.reset_counters();
        let math = source.find("x^2").expect("math");
        let old = source.clone();
        source.replace_range(math..math + 1, "z");
        assert_eq!(
            refresh_change(&mut index, &old, &source),
            RefreshPath::Incremental,
            "math"
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        let intro = source.find("intro").expect("intro");
        let old = source.clone();
        source.replace_range(intro..intro + "intro".len(), "in-tro");
        assert_eq!(
            refresh_change(&mut index, &old, &source),
            RefreshPath::Incremental,
            "inline punctuation"
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        // Editing at the start of a wrapped paragraph line stays incremental when the block
        // structure does not change.
        let line_start = source.find("wrapped").expect("wrapped line");
        let old = source.clone();
        source.insert_str(line_start, "pre");
        assert_eq!(
            refresh_change(&mut index, &old, &source),
            RefreshPath::Incremental
        );
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert!(index.counters().incremental_hits >= 3);
        assert_eq!(index.counters().full_fallbacks, 0);
    }

    #[test]
    fn refresh_always_syncs_find_matches_without_refresh_find() {
        let mut source = "# Title\n\nalpha beta\n\ngamma delta\n".to_owned();
        let mut index = DocumentIndex::default();
        let _ = index.refresh(&source);
        let _ = index.open_find(&source, None);
        index
            .find
            .query_mut()
            .replace_text("beta\n\ngamma".to_owned());
        let _ = index.query_find(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "beta\n\ngamma", false)
        );
        index.reset_counters();
        let position = source.find("beta").expect("beta");
        let old = source.clone();
        source.replace_range(position..position + 1, "B");
        let _ = index.refresh_with_change(&source, crate::instant::source_change(&old, &source));
        // No separate refresh_find call: refresh itself keeps matches consistent.
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "beta\n\ngamma", false)
        );
        assert_eq!(index.counters().find_full_recomputes, 0);
        assert!(index.counters().find_segments_rescanned > 0);
    }

    #[test]
    fn undo_redo_sequences_match_full_oracle() {
        let mut sources: Vec<(String, String)> = fixtures().into_iter().collect();
        sources.extend(
            edge_documents()
                .into_iter()
                .map(|(name, source)| (name.to_owned(), source)),
        );
        let mut incremental = 0u64;
        let mut fallback = 0u64;
        for (doc_index, (name, initial)) in sources.into_iter().enumerate() {
            let files = MemoryNote::new(&initial);
            let mut session = crate::session::EditingSession::default();
            session.open(&files, "doc.md").expect("open memory note");
            let mut index = DocumentIndex::default();
            let _ = index.refresh(&initial);
            let _ = index.open_find(&initial, Some("a"));
            let mut state = 0xfeed_face_cafe_beefu64 ^ doc_index as u64;
            for step in 0..12 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let outcome = if step % 3 == 2 {
                    if step % 2 == 0 {
                        session.redo(step as f64)
                    } else {
                        session.undo(step as f64)
                    }
                } else {
                    let source = session.source().to_owned();
                    let (range, replacement) =
                        random_session_edit(&source, state).expect("random edit");
                    session.replace_range(range, &replacement, step as f64)
                };
                if outcome.source_changed {
                    let source = session.source().to_owned();
                    let path = index.refresh_with_changes(&source, outcome.changes);
                    match path {
                        RefreshPath::Incremental => incremental += 1,
                        RefreshPath::FullFallback => fallback += 1,
                    }
                }
                let source = session.source().to_owned();
                assert_eq!(
                    index.snapshot(),
                    DocumentIndex::oracle_snapshot(&source, "a", false),
                    "{name} step {step} diverged after undo/redo"
                );
            }
        }
        assert!(incremental > 0, "undo/redo exercises incremental path");
        assert!(fallback > 0, "undo/redo exercises fallback path");
    }

    #[test]
    fn long_document_random_edits_match_oracle_and_exercise_both_paths() {
        let mut source = benchmark_document_source();
        assert_eq!(source.len(), 288_780);
        let mut index = DocumentIndex::default();
        let _ = index.refresh(&source);
        let _ = index.open_find(&source, Some("filler"));
        let mut state = 0x5eed_1234_abcd_ef01u64;
        let mut incremental = 0u64;
        let mut fallback = 0u64;
        for step in 0..12 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let old = source.clone();
            let (start, end, replacement) = if step % 4 == 3 {
                let heading = source
                    .match_indices("## Section ")
                    .nth(step % 50)
                    .expect("heading")
                    .0;
                (heading, heading + 1, "x".to_owned())
            } else {
                let len = source.len();
                let start = char_boundary_at_or_before(&source, (state as usize) % (len + 1));
                let end = if state & 1 == 0 {
                    start
                } else {
                    char_boundary_at_or_after(
                        &source,
                        (start + ((state >> 8) as usize % 5)).min(len),
                    )
                };
                let alphabet = ["a", "Z", " ", "中", "🚀", "\n", "#", "-", "[", "  "];
                let replacement = alphabet[(state >> 16) as usize % alphabet.len()];
                (start, end, replacement.to_owned())
            };
            source.replace_range(start..end, &replacement);
            let path = refresh_change(&mut index, &old, &source);
            match path {
                RefreshPath::Incremental => incremental += 1,
                RefreshPath::FullFallback => fallback += 1,
            }
            assert_eq!(
                index.snapshot(),
                DocumentIndex::oracle_snapshot(&source, "filler", false),
                "long document step {step} diverged"
            );
        }
        assert!(incremental > 0);
        assert!(fallback > 0);
    }

    #[test]
    fn replace_find_preserves_incremental_find_for_following_edit() {
        let mut source = long_document(40);
        let files = MemoryNote::new(&source);
        let mut session = crate::session::EditingSession::default();
        session.open(&files, "doc.md").expect("open memory note");
        let mut index = DocumentIndex::default();
        let _ = index.refresh(&source);
        let _ = index.open_find(&source, Some("with"));
        index
            .find_replacement_edit_mut()
            .replace_text("and".to_owned());
        let effect = index.replace_find_current(&mut session, 1.0);
        assert!(effect.source_changed);
        source = session.source().to_owned();
        // Replace owns the index refresh and find sync; no explicit refresh is needed here.
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "with", false)
        );
        index.reset_counters();
        let position = source.find("and").expect("replacement");
        let old = source.clone();
        source.replace_range(position..position + 1, "A");
        let _ = index.refresh_with_change(&source, crate::instant::source_change(&old, &source));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "with", false)
        );
        assert_eq!(index.counters().find_full_recomputes, 0);
        assert!(index.counters().find_segments_rescanned > 0);
    }

    #[test]
    fn replace_commands_own_derived_refresh_undo_and_autosave() {
        let original = "# Title\n\nalpha alpha\n\n## Next\n\nalpha end\n";
        let files = MemoryNote::new(original);
        let mut session = crate::session::EditingSession::default();
        session.open(&files, "doc.md").expect("open memory note");
        let mut index = DocumentIndex::default();
        let _ = index.refresh(original);
        let _ = index.open_find(original, Some("alpha"));
        index
            .find_replacement_edit_mut()
            .replace_text("omega".to_owned());

        // Replace-current refreshes every derived slice and find matches before returning.
        let effect = index.replace_find_current(&mut session, 1.0);
        assert!(effect.changed && effect.source_changed);
        assert!(effect.due.is_some());
        assert_eq!(session.due(), effect.due);
        let source = session.source().to_owned();
        assert_eq!(source, "# Title\n\nomega alpha\n\n## Next\n\nalpha end\n");
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "alpha", false)
        );
        assert_eq!(index.find_matches().len(), 2);

        // Replace-all likewise leaves derived state synced without a separate refresh.
        let effect = index.replace_find_all(&mut session, 2.0);
        assert!(effect.changed && effect.source_changed);
        assert!(effect.due.is_some());
        assert_eq!(session.due(), effect.due);
        let source = session.source().to_owned();
        assert_eq!(source, "# Title\n\nomega omega\n\n## Next\n\nomega end\n");
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "alpha", false)
        );
        assert_eq!(index.find_matches().len(), 0);

        // Undo through the shared history keeps autosave armed and the derived state
        // consistent once the normal edit-outcome refresh path applies.
        let outcome = session.undo(3.0);
        assert!(outcome.source_changed);
        assert!(outcome.due.is_some());
        let source = session.source().to_owned();
        assert_eq!(source, "# Title\n\nomega alpha\n\n## Next\n\nalpha end\n");
        let _ = index.refresh_with_changes(&source, outcome.changes);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "alpha", false)
        );
    }
}
