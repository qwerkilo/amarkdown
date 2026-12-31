//! Single owner of derived document state and the refresh path boundary.
//!
//! `DocumentIndex` owns the block view, preview model, outline, statistics, theme-motion gate
//! runtime and find session. `State` coordinates it; callers refresh derived state through
//! [`DocumentIndex::refresh`] instead of driving parallel full computations. Ticket 01 keeps the
//! full recomputation as the correctness oracle and exposes the path/counter boundary for later
//! incremental slices.

use std::ops::Range;

use crate::blocks::{Block, BlockView};
use crate::find::{FindEffect, FindSession};
use crate::instant::{EditableBlock, PreviewModel, PreviewSlot};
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
    counters: IndexCounters,
}

impl DocumentIndex {
    /// Refreshes every source-derived slice from `source` and returns the selected path.
    ///
    /// An unchanged source is an incremental no-op hit; ticket 01 routes every changed source
    /// through the full oracle implementation and counts the fallback.
    pub fn refresh(&mut self, source: &str) -> RefreshPath {
        let path = self.select_refresh_path(source);
        match path {
            RefreshPath::Incremental => self.counters.incremental_hits += 1,
            RefreshPath::FullFallback => {
                self.refresh_full(source);
                self.counters.full_fallbacks += 1;
            }
        }
        path
    }

    fn select_refresh_path(&self, source: &str) -> RefreshPath {
        if self.blocks.is_synced_to(source) {
            RefreshPath::Incremental
        } else {
            RefreshPath::FullFallback
        }
    }

    fn refresh_full(&mut self, source: &str) {
        self.blocks.sync(source);
        self.preview = PreviewModel::build(source, self.blocks.blocks());
        self.outline = Outline::from_source(source);
        self.stats = DocumentStats::from_source(source);
        self.theme_motion.sync_document(source);
    }

    /// Recomputes find matches for a source change while the panel is open.
    pub fn refresh_find(&mut self, source: &str) -> FindEffect {
        self.find.source_changed(source)
    }

    /// Clears every derived slice when no document is open.
    pub fn reset(&mut self) {
        self.blocks = BlockView::default();
        self.preview = PreviewModel::default();
        self.outline = Outline::default();
        self.find.reset();
        self.stats = DocumentStats::default();
        self.theme_motion.clear_document();
    }

    /// Number of preview slots derived for the current source (benchmark/diagnostic seam).
    pub fn preview_slot_count(&self) -> usize {
        self.preview.slots().len()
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
        }
    }

    /// Computes the full-recomputation oracle snapshot directly from `source`.
    pub fn oracle_snapshot(source: &str, query: &str, case_sensitive: bool) -> DerivedSnapshot {
        let mut blocks = BlockView::default();
        blocks.sync(source);
        let preview = PreviewModel::build(source, blocks.blocks());
        let mut motion = ThemeMotionRuntime::default();
        motion.sync_document(source);
        let mut find = FindSession::default();
        find.open(source, Some(query));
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
        }
    }

    /// Whether the current derived state equals the full oracle for `source`.
    pub fn matches_oracle(&self, source: &str, query: &str, case_sensitive: bool) -> bool {
        self.snapshot() == Self::oracle_snapshot(source, query, case_sensitive)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            }
        );
        assert_eq!(index.refresh("# Title\n\nbody"), RefreshPath::Incremental);
        assert_eq!(
            index.counters(),
            IndexCounters {
                incremental_hits: 1,
                full_fallbacks: 1,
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
}
