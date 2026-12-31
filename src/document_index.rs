//! Single owner of derived document state and the refresh path boundary.
//!
//! `DocumentIndex` owns the block view, preview model, outline, statistics, theme-motion gate
//! runtime and find session. `State` coordinates it; callers refresh derived state through
//! [`DocumentIndex::refresh`] instead of driving parallel full computations. Ticket 01 keeps the
//! full recomputation as the correctness oracle and exposes the path/counter boundary for later
//! incremental slices.

use std::ops::Range;

use crate::block_index::{LeafBlock, LeafIndex, LeafUpdate};
use crate::blocks::{Block, BlockKind, BlockView, shift_offset};
use crate::find::{FindEffect, FindSession};
use crate::instant::{EditableBlock, PreviewModel, PreviewSlot, SourceChange, source_change};
use crate::outline::Outline;
use crate::stats::DocumentStats;
use crate::theme_motion::ThemeMotionRuntime;

/// Which path a document-index refresh selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshPath {
    /// Incremental path selected (later slices implement local block updates).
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

/// Per-leaf find match cache used for incremental source-change updates.
#[derive(Clone, Debug)]
struct FindCache {
    query: String,
    case_sensitive: bool,
    leaf_ranges: Vec<Range<usize>>,
    segments: Vec<Vec<Range<usize>>>,
    refreshed: bool,
    refreshed_changed: bool,
}

/// Result of applying one leaf update to the find cache.
struct FindUpdateResult {
    matches: Vec<Range<usize>>,
    segments_rescanned: usize,
    matches_shifted: usize,
}

impl FindCache {
    fn matches_context(&self, find: &FindSession) -> bool {
        self.query == find.query_text() && self.case_sensitive == find.case_sensitive()
    }

    fn leaf_ranges_match(&self, leaves: &[LeafBlock]) -> bool {
        self.leaf_ranges.len() == leaves.len()
            && self
                .leaf_ranges
                .iter()
                .zip(leaves)
                .all(|(range, leaf)| *range == leaf.range)
    }

    fn from_matches(
        source: &str,
        leaves: &[LeafBlock],
        query: &str,
        case_sensitive: bool,
        matches: &[Range<usize>],
    ) -> Option<Self> {
        if query.contains('\n') {
            return None;
        }
        let segments = segment_ranges(source, leaves)?;
        let mut grouped: Vec<Vec<Range<usize>>> = vec![Vec::new(); segments.len()];
        let mut segment_index = 0usize;
        for matched in matches {
            while segment_index < segments.len() && matched.start >= segments[segment_index].end {
                segment_index += 1;
            }
            let segment = segments.get(segment_index)?;
            if matched.start < segment.start || matched.end > segment.end {
                return None;
            }
            grouped[segment_index].push(matched.clone());
        }
        Some(Self {
            query: query.to_owned(),
            case_sensitive,
            leaf_ranges: leaf_ranges(leaves),
            segments: grouped,
            refreshed: false,
            refreshed_changed: false,
        })
    }

    fn apply_update(
        &mut self,
        source: &str,
        leaves: &[LeafBlock],
        update: &LeafUpdate,
        query: &str,
        case_sensitive: bool,
    ) -> Option<FindUpdateResult> {
        if self.query != query || self.case_sensitive != case_sensitive {
            return None;
        }
        let old_count = self.segments.len();
        if update.replace_start > update.replace_end || update.replace_end > old_count {
            return None;
        }
        let new_count = old_count - (update.replace_end - update.replace_start) + update.rescanned;
        if new_count != leaves.len() {
            return None;
        }
        let new_segments = new_segment_matches(
            source,
            leaves,
            update.replace_start,
            update.rescanned,
            query,
            case_sensitive,
        )?;
        let shifted_index = update.replace_start + update.rescanned;
        let matches_shifted =
            count_shiftable_matches(&self.segments[update.replace_end..], update.delta)?;
        self.segments
            .splice(update.replace_start..update.replace_end, new_segments);
        shift_segment_matches(&mut self.segments[shifted_index..], update.delta)?;
        self.leaf_ranges = leaf_ranges(leaves);
        Some(FindUpdateResult {
            matches: self.flatten(),
            segments_rescanned: update.rescanned,
            matches_shifted,
        })
    }

    fn flatten(&self) -> Vec<Range<usize>> {
        self.segments
            .iter()
            .flat_map(|segment| segment.iter().cloned())
            .collect()
    }
}

fn leaf_ranges(leaves: &[LeafBlock]) -> Vec<Range<usize>> {
    leaves.iter().map(|leaf| leaf.range.clone()).collect()
}

fn segment_ranges(source: &str, leaves: &[LeafBlock]) -> Option<Vec<Range<usize>>> {
    if leaves.is_empty() {
        return source.is_empty().then(Vec::new);
    }
    (0..leaves.len())
        .map(|index| segment_range_at(source, leaves, index))
        .collect()
}

fn segment_range_at(source: &str, leaves: &[LeafBlock], index: usize) -> Option<Range<usize>> {
    let leaf = leaves.get(index)?;
    let start = if index == 0 { 0 } else { leaf.range.start };
    let end = leaves
        .get(index + 1)
        .map_or(source.len(), |next| next.range.start);
    if start > end
        || end > source.len()
        || !source.is_char_boundary(start)
        || !source.is_char_boundary(end)
    {
        return None;
    }
    if index > 0 && (start == 0 || source.as_bytes()[start - 1] != b'\n') {
        return None;
    }
    Some(start..end)
}

fn new_segment_matches(
    source: &str,
    leaves: &[LeafBlock],
    replace_start: usize,
    rescanned: usize,
    query: &str,
    case_sensitive: bool,
) -> Option<Vec<Vec<Range<usize>>>> {
    if query.contains('\n') {
        return None;
    }
    let mut segments = Vec::with_capacity(rescanned);
    for index in replace_start..replace_start + rescanned {
        let range = segment_range_at(source, leaves, index)?;
        let matches = crate::find::find_matches(&source[range.clone()], query, case_sensitive)
            .into_iter()
            .map(|matched| range.start + matched.start..range.start + matched.end)
            .collect();
        segments.push(matches);
    }
    Some(segments)
}

fn count_shiftable_matches(segments: &[Vec<Range<usize>>], delta: isize) -> Option<usize> {
    let mut count = 0usize;
    for segment in segments {
        for range in segment {
            shift_offset(range.start, delta)?;
            shift_offset(range.end, delta)?;
            count += 1;
        }
    }
    Some(count)
}

fn shift_segment_matches(segments: &mut [Vec<Range<usize>>], delta: isize) -> Option<()> {
    for segment in segments {
        for range in segment {
            range.start = shift_offset(range.start, delta)?;
            range.end = shift_offset(range.end, delta)?;
        }
    }
    Some(())
}

/// Single owner of derived document state.
#[derive(Default)]
pub struct DocumentIndex {
    /// Block view: ordered blocks and per-block view state.
    pub blocks: BlockView,
    /// Cached preview slots, editable blocks and reference definitions.
    pub(crate) preview: PreviewModel,
    /// Headings of the open document's source.
    pub outline: Outline,
    /// Shared find & replace session (query, replacement, matches and panel state).
    pub find: FindSession,
    /// Word/character/paragraph statistics of the open document.
    pub stats: DocumentStats,
    /// Theme motion lifecycle and cached document-size gate state.
    pub(crate) theme_motion: ThemeMotionRuntime,
    leaf_index: LeafIndex,
    find_cache: Option<Box<FindCache>>,
    counters: IndexCounters,
}

impl DocumentIndex {
    /// Refreshes every source-derived slice from `source` and returns the selected path.
    ///
    /// An unchanged source is an incremental no-op hit. A changed source uses the local
    /// block-level incremental path when it is an ordinary in-text edit; structural, custom-block,
    /// malformed or uncertain edits fall back to the full oracle implementation.
    pub fn refresh(&mut self, source: &str) -> RefreshPath {
        if let Some(cache) = self.find_cache.as_mut() {
            cache.refreshed = false;
            cache.refreshed_changed = false;
        }
        if self.find_cache.is_some()
            && (!self.find.panel_open()
                || self.find_cache.as_ref().is_some_and(|cache| {
                    !cache.matches_context(&self.find)
                        || !cache.leaf_ranges_match(self.leaf_index.leaves())
                }))
        {
            self.find_cache = None;
        }
        match self.prepare_incremental(source) {
            IncrementalPlan::Unchanged => {
                self.counters.incremental_hits += 1;
                RefreshPath::Incremental
            }
            IncrementalPlan::Fallback => {
                self.refresh_full(source);
                self.counters.full_fallbacks += 1;
                RefreshPath::FullFallback
            }
            IncrementalPlan::Ready {
                change,
                owner,
                old_owner_range,
            } => {
                if self.apply_incremental(source, &change, owner, old_owner_range) {
                    self.counters.incremental_hits += 1;
                    RefreshPath::Incremental
                } else {
                    self.refresh_full(source);
                    self.counters.full_fallbacks += 1;
                    RefreshPath::FullFallback
                }
            }
        }
    }

    fn prepare_incremental(&self, source: &str) -> IncrementalPlan {
        let Some(old_source) = self.blocks.synced_source() else {
            return IncrementalPlan::Fallback;
        };
        let Some(change) = source_change(old_source, source) else {
            return IncrementalPlan::Unchanged;
        };
        if self.leaf_index.malformed_custom()
            || !ordinary_edit_allowed(old_source, source, &change)
            || edit_touches_definition(old_source, source, &change)
        {
            return IncrementalPlan::Fallback;
        }
        let Some(owner) = locate_owner(self.blocks.blocks(), &change) else {
            return IncrementalPlan::Fallback;
        };
        let Some(old_owner_range) = markdown_owner_range(self.blocks.blocks(), owner) else {
            return IncrementalPlan::Fallback;
        };
        IncrementalPlan::Ready {
            change,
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
    ) -> bool {
        let Some(update) =
            self.leaf_index
                .try_update(source, change, owner, old_owner_range.clone())
        else {
            return false;
        };
        if !self
            .blocks
            .apply_incremental(source, change, owner, old_owner_range)
        {
            return false;
        }
        if !self.outline.apply_incremental(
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
        self.counters.block_rescans += update.rescanned as u64;
        self.counters.shifted_blocks += update.shifted as u64;
        self.counters.preview_slots_rebuilt += update.rescanned as u64;
        self.counters.preview_slots_shifted += update.shifted as u64;
        self.stats = self.leaf_index.stats();
        self.theme_motion
            .sync_counts(source.len(), self.stats.chars_with_spaces);
        if !self.apply_find_incremental(source, &update) {
            self.find_cache = None;
        }
        true
    }

    fn apply_find_incremental(&mut self, source: &str, update: &LeafUpdate) -> bool {
        if self.find_cache.is_none() {
            return false;
        }
        let query = self.find.query_text().to_owned();
        let case_sensitive = self.find.case_sensitive();
        let Some(cache) = self.find_cache.as_mut() else {
            return false;
        };
        let Some(result) = cache.apply_update(
            source,
            self.leaf_index.leaves(),
            update,
            &query,
            case_sensitive,
        ) else {
            return false;
        };
        self.counters.find_segments_rescanned += result.segments_rescanned as u64;
        self.counters.find_matches_shifted += result.matches_shifted as u64;
        let changed = self.find.apply_source_matches(result.matches);
        if let Some(cache) = self.find_cache.as_mut() {
            cache.refreshed = true;
            cache.refreshed_changed = changed;
        }
        true
    }

    fn refresh_full(&mut self, source: &str) {
        self.find_cache = None;
        self.blocks.sync(source);
        self.leaf_index = LeafIndex::from_source(source, self.blocks.blocks());
        self.preview = PreviewModel::build(source, self.blocks.blocks());
        self.counters.preview_slots_rebuilt += self.preview.slots().len() as u64;
        self.counters.definition_rebuilds += 1;
        self.outline = Outline::from_source(source);
        self.stats = DocumentStats::from_source(source);
        self.theme_motion.sync_document(source);
    }

    /// Recomputes find matches for a source change while the panel is open.
    pub fn refresh_find(&mut self, source: &str) -> FindEffect {
        if self
            .find_cache
            .as_ref()
            .is_some_and(|cache| cache.refreshed)
        {
            let changed = self.find_cache.as_mut().is_some_and(|cache| {
                cache.refreshed = false;
                cache.refreshed_changed
            });
            return FindEffect {
                changed,
                ..FindEffect::default()
            };
        }
        if !self.find.panel_open() {
            self.find_cache = None;
            return FindEffect::default();
        }
        let effect = self.find.source_changed(source);
        self.counters.find_full_recomputes += 1;
        self.rebuild_find_cache(source);
        effect
    }

    /// Opens the find panel and caches per-leaf matches for incremental source edits.
    pub fn open_find(&mut self, source: &str, selection: Option<&str>) -> FindEffect {
        let effect = self.find.open(source, selection);
        self.rebuild_find_cache(source);
        effect
    }

    /// Recomputes matches after a query edit using the existing full search semantics.
    pub fn query_find(&mut self, source: &str) -> FindEffect {
        let effect = self.find.query_changed(source);
        self.rebuild_find_cache(source);
        effect
    }

    /// Toggles case matching with the existing full search semantics and refreshes the cache.
    pub fn toggle_find_case(&mut self, source: &str) -> FindEffect {
        let effect = self.find.toggle_case(source);
        self.rebuild_find_cache(source);
        effect
    }

    /// Closes the find panel and drops its incremental match cache.
    pub fn close_find(&mut self) -> FindEffect {
        let effect = self.find.close();
        self.find_cache = None;
        effect
    }

    /// Resets find state and drops its incremental match cache.
    pub fn reset_find(&mut self) -> FindEffect {
        let effect = self.find.reset();
        self.find_cache = None;
        effect
    }

    /// Replaces the active match through the session, preserving find/autosave semantics.
    pub fn replace_find_current(
        &mut self,
        session: &mut crate::session::EditingSession,
        now: f64,
    ) -> FindEffect {
        let effect = self.find.replace_current(session, now);
        self.find_cache = None;
        effect
    }

    /// Replaces every match through the session, preserving find/autosave semantics.
    pub fn replace_find_all(
        &mut self,
        session: &mut crate::session::EditingSession,
        now: f64,
    ) -> FindEffect {
        let effect = self.find.replace_all(session, now);
        self.find_cache = None;
        effect
    }

    fn rebuild_find_cache(&mut self, source: &str) {
        if !self.find.panel_open() {
            self.find_cache = None;
            return;
        }
        let query = self.find.query_text().to_owned();
        let case_sensitive = self.find.case_sensitive();
        self.find_cache = FindCache::from_matches(
            source,
            self.leaf_index.leaves(),
            &query,
            case_sensitive,
            self.find.matches(),
        )
        .map(Box::new);
    }

    /// Clears every derived slice when no document is open.
    pub fn reset(&mut self) {
        self.blocks = BlockView::default();
        self.leaf_index = LeafIndex::default();
        self.preview = PreviewModel::default();
        self.outline = Outline::default();
        self.find.reset();
        self.find_cache = None;
        self.stats = DocumentStats::default();
        self.theme_motion.clear_document();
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
        change: SourceChange,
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

fn ordinary_edit_allowed(old: &str, new: &str, change: &SourceChange) -> bool {
    if change.old.start > change.old.end
        || change.old.end > old.len()
        || change.new.start > change.new.end
        || change.new.end > new.len()
    {
        return false;
    }
    if change.old.start == 0 || old.as_bytes().get(change.old.start - 1) == Some(&b'\n') {
        return false;
    }
    !has_structural_char(&old[change.old.clone()]) && !has_structural_char(&new[change.new.clone()])
}

fn has_structural_char(text: &str) -> bool {
    const STRUCTURAL: &str = "\n\r\t`~<>#-+*_|$\\[]!=";
    text.chars().any(|ch| STRUCTURAL.contains(ch))
}

/// Whether the edited line was or becomes a link-reference definition. Definitions affect
/// shortcut-link cleaning in headings document-wide, so those edits use the full oracle.
fn edit_touches_definition(old: &str, new: &str, change: &SourceChange) -> bool {
    source_line_at(old, change.old.start)
        .is_some_and(|line| crate::blocks::reference_definition_label(line).is_some())
        || source_line_at(new, change.new.start)
            .is_some_and(|line| crate::blocks::reference_definition_label(line).is_some())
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
        assert_eq!(index.refresh(&edited), RefreshPath::Incremental);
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
                source.replace_range(range.clone(), &replacement);
                let path = index.refresh(&source);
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
            source.replace_range(range, &replacement);
            let _ = index.refresh(source);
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
        source.push('🚀');
        let _ = index.refresh(&source);
        let _ = index.refresh_find(&source);
        assert!(index.snapshot().motion_gate, "64 KiB byte threshold");
        assert_eq!(index.snapshot().motion_counts, (65_536, 16_384));

        source = "a".repeat(29_999);
        let _ = index.refresh(&source);
        let _ = index.refresh_find(&source);
        assert!(!index.snapshot().motion_gate);
        source.push('a');
        let _ = index.refresh(&source);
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
        const FILLER: &str = "Paragraph filler text for the long document benchmark. ";
        let mut base_len = 0usize;
        for index in 0..1_000 {
            base_len += format!("## Section {index}\n\n").len() + FILLER.len() + 2;
        }
        let extra = 288_780usize.saturating_sub(base_len);
        let per_section = extra / 1_000;
        let remainder = extra % 1_000;
        let mut source = String::with_capacity(288_780);
        for index in 0..1_000 {
            source.push_str(&format!("## Section {index}\n\n"));
            source.push_str(FILLER);
            source.extend(std::iter::repeat_n(
                'x',
                per_section + usize::from(index < remainder),
            ));
            source.push_str("\n\n");
        }
        source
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
        let (paragraph, _) = source
            .match_indices("Paragraph filler text for the long document benchmark. ")
            .nth(500)
            .expect("middle section paragraph");
        let middle = paragraph + 10;
        source.replace_range(middle..middle + 1, "y");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        let counters = index.counters();
        assert_eq!(counters.incremental_hits, 1);
        assert_eq!(counters.full_fallbacks, 0);
        assert!((1..=3).contains(&counters.block_rescans));
        assert!((1..=3).contains(&counters.preview_slots_rebuilt));
        assert!(counters.shifted_blocks > 900);
        assert!(counters.preview_slots_shifted > 900);
        assert_eq!(counters.definition_rebuilds, 0);

        let heading = source.find("## Section 500").expect("middle heading");
        source.replace_range(heading..heading + 1, "x");
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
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
        source.replace_range(position..position + 1, "W");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(position..position + 1, "WW");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(body..body + 1, "oddy");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_eq!(index.snapshot().reference_definitions, original_defs);
        assert_eq!(index.counters().definition_rebuilds, 0);
        assert!(index.counters().preview_slots_shifted > 0);

        let heading = source.find("Ref").expect("heading");
        source.replace_range(heading..heading + 1, "Reff");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        assert_eq!(index.snapshot().reference_definitions, original_defs);
        assert_eq!(index.counters().definition_rebuilds, 0);

        let total_slots = index.snapshot().preview_slots.len() as u64;
        index.reset_counters();
        let destination = source.find("example.com").expect("definition");
        source.replace_range(
            destination..destination + "example.com".len(),
            "example.net",
        );
        assert_eq!(index.refresh(&source), RefreshPath::FullFallback);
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
        assert_eq!(counters.full_fallbacks, 1);
        assert_eq!(counters.definition_rebuilds, 1);
        assert_eq!(counters.preview_slots_rebuilt, total_slots);

        index.reset_counters();
        let tail = source.find("Tail").expect("tail") + 1;
        source.replace_range(tail..tail + 1, "ail");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(intro..intro + 1, "Inntro");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(cell..cell + 1, "9");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(alt..alt + 1, "A");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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

        for (needle, replacement, label) in [
            ("x^2", "y", "math"),
            ("[TOC]", "S", "toc"),
            ("body one", "B", "tabs"),
            ("fold body", "F", "fold"),
            ("fn a()", "g", "enhanced code"),
        ] {
            let position = source.find(needle).expect(label);
            source.replace_range(position..position + 1, replacement);
            assert_eq!(index.refresh(&source), RefreshPath::FullFallback, "{label}");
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
                source.replace_range(range.clone(), &replacement);
                let path = index.refresh(&source);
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
                    (start, start, "`")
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
            current.replace_range(start..end, replacement);
            assert_eq!(index.refresh(&current), RefreshPath::FullFallback);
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
        malformed.replace_range(position..position + 1, "B");
        assert_eq!(index.refresh(&malformed), RefreshPath::FullFallback);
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
        source.push('a');
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
        assert!(index.snapshot().motion_gate, "30,000 char threshold");
        assert_eq!(index.snapshot().motion_counts, (30_000, 30_000));
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "", false)
        );
        source.pop();
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        emoji.push('🚀');
        assert_eq!(index.refresh(&emoji), RefreshPath::Incremental);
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
                source.replace_range(start..end, replacement);
                let path = index.refresh(&source);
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
        source.replace_range(position..position + 1, "ww");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(position..position + 1, "I");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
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
        source.replace_range(position..position + 1, "t");
        assert_eq!(index.refresh(&source), RefreshPath::Incremental);
        let _ = index.refresh_find(&source);
        assert_eq!(
            index.snapshot(),
            DocumentIndex::oracle_snapshot(&source, "Title\n\n", true)
        );
        assert_eq!(
            index.counters().find_full_recomputes,
            1,
            "newline queries fall back to full search on edits"
        );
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
                                let _ = index.refresh(&source);
                            }
                            let _ = index.refresh_find(&source);
                        }
                    }
                    1 => {
                        let source = session.source().to_owned();
                        let query = queries[(state as usize) % queries.len()];
                        index.find.query_mut().replace_text(query.to_owned());
                        index.find.query_mut().set_caret(query.len());
                        let _ = index.query_find(&source);
                    }
                    2 => {
                        let source = session.source().to_owned();
                        let _ = index.toggle_find_case(&source);
                    }
                    3 => {
                        let replacement = replacements[(state as usize) % replacements.len()];
                        index
                            .find
                            .replacement_mut()
                            .replace_text(replacement.to_owned());
                        let _ = index.replace_find_current(&mut session, step as f64);
                        let source = session.source().to_owned();
                        let _ = index.refresh(&source);
                    }
                    _ => {
                        let replacement = replacements[(state as usize) % replacements.len()];
                        index
                            .find
                            .replacement_mut()
                            .replace_text(replacement.to_owned());
                        let _ = index.replace_find_all(&mut session, step as f64);
                        let source = session.source().to_owned();
                        let _ = index.refresh(&source);
                    }
                }
                let source = session.source().to_owned();
                let query = index.find.query_text().to_owned();
                let case = index.find.case_sensitive();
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
}
