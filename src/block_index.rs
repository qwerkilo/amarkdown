//! Incremental leaf-block index and composable per-block statistics summaries.
//!
//! Leaf blocks reuse the existing block pipeline and Markdown block scanner as leaf parsers. An
//! ordinary edit inside a single Markdown leaf rescans only that leaf plus its immediate boundary
//! neighbours; every later leaf only has its byte range translated. Structural, custom-block,
//! malformed or uncertain edits are rejected so the caller falls back to the full oracle.

use std::ops::Range;

use crate::blocks::{Block, BlockKind, shift_offset};
use crate::instant::{
    InstantBlockKind, SourceChange, is_link_definition_text, scan_markdown_blocks,
};
use crate::stats::{BlockSummary, DocumentStats};

/// Kind of one leaf block in the incremental index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LeafKind {
    /// Top-level standard Markdown block (or standalone `[TOC]`) from the editable block scanner.
    Standard(InstantBlockKind),
    /// Recognised custom block (`tabs`, `fold`, enhanced code).
    Custom,
}

const EDITABLE_LEAF_KINDS: [InstantBlockKind; 8] = [
    InstantBlockKind::Paragraph,
    InstantBlockKind::Heading,
    InstantBlockKind::List,
    InstantBlockKind::TaskList,
    InstantBlockKind::Quote,
    InstantBlockKind::Table,
    InstantBlockKind::Image,
    InstantBlockKind::Other,
];

impl LeafKind {
    /// Whether an ordinary in-text edit may rescan just this leaf and its neighbours.
    fn allows_ordinary_edit(self) -> bool {
        match self {
            LeafKind::Standard(kind) => EDITABLE_LEAF_KINDS.contains(&kind),
            LeafKind::Custom => false,
        }
    }
}

/// One leaf block with its exact source range, owning block index, statistics summary and
/// link-reference-definition flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeafBlock {
    pub(crate) range: Range<usize>,
    pub(crate) kind: LeafKind,
    pub(crate) owner: usize,
    summary: BlockSummary,
    pub(crate) link_definition: bool,
}

impl LeafBlock {
    fn new(range: Range<usize>, kind: LeafKind, owner: usize) -> Self {
        Self {
            range,
            kind,
            owner,
            summary: BlockSummary::default(),
            link_definition: false,
        }
    }
}

/// Result of a successful local leaf update, including the rescan windows in both sources.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeafUpdate {
    pub(crate) rescanned: usize,
    pub(crate) shifted: usize,
    pub(crate) replace_start: usize,
    pub(crate) replace_end: usize,
    pub(crate) old_window: Range<usize>,
    pub(crate) new_window: Range<usize>,
    pub(crate) delta: isize,
}

/// Ordered leaf blocks plus the incremental statistics/definition metadata derived from them.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(crate) struct LeafIndex {
    leaves: Vec<LeafBlock>,
    malformed_custom: bool,
}

impl LeafIndex {
    /// Builds the full leaf index from the current block view (used on open and full fallback).
    pub(crate) fn from_source(source: &str, blocks: &[Block]) -> Self {
        let mut leaves = Vec::new();
        for (owner, block) in blocks.iter().enumerate() {
            match &block.kind {
                BlockKind::Markdown { start, text } => {
                    for editable in scan_markdown_blocks(text, *start) {
                        leaves.push(LeafBlock::new(
                            editable.range,
                            LeafKind::Standard(editable.kind),
                            owner,
                        ));
                    }
                }
                BlockKind::Toc => leaves.push(LeafBlock::new(
                    block.range.clone(),
                    LeafKind::Standard(InstantBlockKind::Toc),
                    owner,
                )),
                _ => leaves.push(LeafBlock::new(block.range.clone(), LeafKind::Custom, owner)),
            }
        }
        if leaves.is_empty()
            && blocks
                .iter()
                .all(|block| matches!(block.kind, BlockKind::Markdown { .. }))
            && source.trim().is_empty()
        {
            leaves.push(LeafBlock::new(
                0..source.len(),
                LeafKind::Standard(InstantBlockKind::Paragraph),
                0,
            ));
        }
        let mut index = Self {
            leaves,
            malformed_custom: malformed_custom(source, blocks),
        };
        index.recompute_range(source, 0, index.leaves.len());
        index
    }

    pub(crate) fn leaves(&self) -> &[LeafBlock] {
        &self.leaves
    }

    pub(crate) fn malformed_custom(&self) -> bool {
        self.malformed_custom
    }

    /// Aggregated document statistics from the per-block summaries.
    pub(crate) fn stats(&self) -> DocumentStats {
        self.leaves
            .iter()
            .fold(BlockSummary::default(), |summary, leaf| {
                summary.combine(leaf.summary)
            })
            .to_document_stats()
    }

    /// Attempts a local incremental update for `change` inside the Markdown block `owner`.
    ///
    /// Returns the rescan windows and counters on success, or `None` when the edit needs the
    /// full oracle fallback (the index is left unchanged).
    pub(crate) fn try_update(
        &mut self,
        new_source: &str,
        change: &SourceChange,
        owner: usize,
        old_owner_range: Range<usize>,
    ) -> Option<LeafUpdate> {
        let plan = self.plan_update(new_source, change, owner, &old_owner_range)?;
        let old_included = &self.leaves[plan.include_start..plan.include_end];
        let (Some(first_old), Some(last_old)) = (old_included.first(), old_included.last()) else {
            return None;
        };
        let old_window = first_old.range.start..last_old.range.end;
        let scanned = scan_markdown_blocks(
            &new_source[plan.window_start..plan.window_end],
            plan.window_start,
        );
        if !validated_rescan(&scanned, old_included, plan.affected_offset, plan.delta) {
            return None;
        }
        if !self.can_shift_from(plan.include_end, plan.delta) {
            return None;
        }
        let rescanned = scanned.len();
        let new_leaves: Vec<LeafBlock> = scanned
            .into_iter()
            .map(|block| LeafBlock::new(block.range, LeafKind::Standard(block.kind), owner))
            .collect();
        let old_len = plan.include_end - plan.include_start;
        if new_leaves.len() == old_len {
            for (slot, new_leaf) in self.leaves[plan.include_start..plan.include_end]
                .iter_mut()
                .zip(new_leaves)
            {
                *slot = new_leaf;
            }
        } else {
            self.leaves
                .splice(plan.include_start..plan.include_end, new_leaves);
        }
        let shifted_start = plan.include_start + rescanned;
        self.shift_from(shifted_start, plan.delta)?;
        self.recompute_range(new_source, plan.include_start, shifted_start);
        Some(LeafUpdate {
            rescanned,
            shifted: self.leaves.len() - shifted_start,
            replace_start: plan.include_start,
            replace_end: plan.include_end,
            old_window,
            new_window: plan.window_start..plan.window_end,
            delta: plan.delta,
        })
    }

    fn plan_update(
        &self,
        new_source: &str,
        change: &SourceChange,
        owner: usize,
        old_owner_range: &Range<usize>,
    ) -> Option<UpdatePlan> {
        let delta = change_delta(change)?;
        let (owner_start, owner_end) = self.owner_bounds(owner)?;
        let affected = find_affected(&self.leaves[owner_start..owner_end], change)? + owner_start;
        if !self.leaves[affected].kind.allows_ordinary_edit() {
            return None;
        }
        let (include_start, include_end) = window_indices(owner_start, owner_end, affected);
        let old_included = &self.leaves[include_start..include_end];
        let window_start = if include_start < affected {
            old_included[0].range.start
        } else {
            old_owner_range.start
        };
        let window_end = shift_offset(old_included.last()?.range.end, delta)?;
        if !valid_window(new_source, window_start, window_end) {
            return None;
        }
        Some(UpdatePlan {
            include_start,
            include_end,
            affected_offset: affected - include_start,
            window_start,
            window_end,
            delta,
        })
    }

    fn owner_bounds(&self, owner: usize) -> Option<(usize, usize)> {
        let start = self.leaves.partition_point(|leaf| leaf.owner < owner);
        let end = self.leaves.partition_point(|leaf| leaf.owner <= owner);
        (start < end).then_some((start, end))
    }

    fn can_shift_from(&self, index: usize, delta: isize) -> bool {
        let tail = &self.leaves[index..];
        match (tail.first(), tail.last()) {
            (Some(first), Some(last)) => {
                shift_offset(first.range.start, delta).is_some()
                    && shift_offset(last.range.end, delta).is_some()
            }
            _ => true,
        }
    }

    fn shift_from(&mut self, index: usize, delta: isize) -> Option<()> {
        for leaf in &mut self.leaves[index..] {
            leaf.range.start = shift_offset(leaf.range.start, delta)?;
            leaf.range.end = shift_offset(leaf.range.end, delta)?;
        }
        Some(())
    }

    fn recompute_range(&mut self, source: &str, start: usize, end: usize) {
        for index in start..end {
            let range = self.leaves[index].range.clone();
            let segment_start = if index == 0 { 0 } else { range.start };
            let segment_end = self
                .leaves
                .get(index + 1)
                .map_or(source.len(), |next| next.range.start);
            self.leaves[index].summary =
                BlockSummary::from_text(&source[segment_start..segment_end]);
            self.leaves[index].link_definition =
                matches!(self.leaves[index].kind, LeafKind::Standard(_))
                    && is_link_definition_text(&source[range]);
        }
    }
}

fn change_delta(change: &SourceChange) -> Option<isize> {
    let old_len = change.old.end.checked_sub(change.old.start)?;
    let new_len = change.new.end.checked_sub(change.new.start)?;
    isize::try_from(new_len)
        .ok()?
        .checked_sub(isize::try_from(old_len).ok()?)
}

fn find_affected(leaves: &[LeafBlock], change: &SourceChange) -> Option<usize> {
    let old = &change.old;
    if old.start > old.end {
        return None;
    }
    let index = if old.is_empty() {
        leaves.partition_point(|leaf| leaf.range.end < old.start)
    } else {
        leaves.partition_point(|leaf| leaf.range.end <= old.start)
    };
    let leaf = leaves.get(index)?;
    let inside = leaf.range.start <= old.start
        && if old.is_empty() {
            old.start <= leaf.range.end
        } else {
            old.end <= leaf.range.end
        };
    inside.then_some(index)
}

fn validated_rescan(
    scanned: &[crate::instant::EditableBlock],
    old_included: &[LeafBlock],
    affected_offset: usize,
    delta: isize,
) -> bool {
    let (Some(first_new), Some(last_new), Some(first_old), Some(last_old)) = (
        scanned.first(),
        scanned.last(),
        old_included.first(),
        old_included.last(),
    ) else {
        return false;
    };
    if scanned.len() != old_included.len() {
        return false;
    }
    let Some(expected_last_end) = shift_offset(last_old.range.end, delta) else {
        return false;
    };
    boundaries_match(first_new, last_new, first_old, expected_last_end)
        && kinds_match(
            scanned,
            old_included,
            first_new,
            last_new,
            first_old,
            last_old,
            affected_offset,
        )
}

fn boundaries_match(
    first_new: &crate::instant::EditableBlock,
    last_new: &crate::instant::EditableBlock,
    first_old: &LeafBlock,
    expected_last_end: usize,
) -> bool {
    first_new.range.start == first_old.range.start && last_new.range.end == expected_last_end
}

#[allow(clippy::too_many_arguments)]
fn kinds_match(
    scanned: &[crate::instant::EditableBlock],
    old_included: &[LeafBlock],
    first_new: &crate::instant::EditableBlock,
    last_new: &crate::instant::EditableBlock,
    first_old: &LeafBlock,
    last_old: &LeafBlock,
    affected_offset: usize,
) -> bool {
    let edge_kinds = first_old.kind == LeafKind::Standard(first_new.kind)
        && last_old.kind == LeafKind::Standard(last_new.kind);
    let affected = match (
        old_included.get(affected_offset),
        scanned.get(affected_offset),
    ) {
        (Some(old), Some(new)) => old.kind == LeafKind::Standard(new.kind),
        _ => false,
    };
    edge_kinds && affected
}

struct UpdatePlan {
    include_start: usize,
    include_end: usize,
    affected_offset: usize,
    window_start: usize,
    window_end: usize,
    delta: isize,
}

fn window_indices(owner_start: usize, owner_end: usize, affected: usize) -> (usize, usize) {
    (
        affected.saturating_sub(1).max(owner_start),
        (affected + 2).min(owner_end),
    )
}

fn valid_window(source: &str, start: usize, end: usize) -> bool {
    start <= end
        && end <= source.len()
        && source.is_char_boundary(start)
        && source.is_char_boundary(end)
}

const CUSTOM_DELIMITERS: [&str; 5] = [
    "<!-- tabs -->",
    "<!-- /tabs -->",
    "<!-- fold -->",
    "<!-- fold open -->",
    "<!-- /fold -->",
];

fn malformed_custom(source: &str, blocks: &[Block]) -> bool {
    let mut offset = 0usize;
    for raw in source.split_inclusive('\n') {
        let start = offset;
        offset += raw.len();
        let text = raw.strip_suffix('\n').unwrap_or(raw);
        let text = text.strip_suffix('\r').unwrap_or(text);
        if CUSTOM_DELIMITERS.contains(&text.trim()) && !line_in_custom_block(blocks, start) {
            return true;
        }
    }
    false
}

fn line_in_custom_block(blocks: &[Block], offset: usize) -> bool {
    blocks.iter().any(|block| {
        !matches!(block.kind, BlockKind::Markdown { .. } | BlockKind::Toc)
            && block.range.start <= offset
            && offset < block.range.end
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::BlockView;
    use crate::document_index::DocumentIndex;

    #[test]
    fn malformed_custom_delimiter_outside_recognised_blocks_is_flagged() {
        let source = "<!-- fold -->\n**A**\nbody\n";
        let mut view = BlockView::default();
        view.sync(source);
        let index = LeafIndex::from_source(source, view.blocks());
        assert!(index.malformed_custom());
        let source = "<!-- fold -->\n**A**\nbody\n<!-- /fold -->\n";
        let mut view = BlockView::default();
        view.sync(source);
        let index = LeafIndex::from_source(source, view.blocks());
        assert!(!index.malformed_custom());
        let _ = DocumentIndex::default();
    }
}
