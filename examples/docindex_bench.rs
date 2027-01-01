//! Repeatable long-document DocumentIndex refresh benchmark.
//!
//! Uses the deterministic 288,780-byte / 2,000-block (1,000-section) Markdown document from the
//! original ticket-01 benchmark shape, performs middle single-character edits and reports
//! median/p95 refresh latency plus process RSS. Release runs must meet the spec acceptance gate
//! (median <= 0.054 ms, >= 100x over the 5.401 ms baseline) or the example exits non-zero. Run in
//! both profiles through `bash scripts/bench-document-index.sh`.

use std::time::Instant;

use amarkdown::document_index::{DocumentIndex, RefreshPath, benchmark_document_source};
use amarkdown::instant::SourceChange;

const TARGET_BYTES: usize = 288_780;
const TARGET_BLOCKS: usize = 2_000;
const DEFAULT_EDITS: usize = 1_000;
const BASELINE_MS: f64 = 5.401;
const ACCEPTANCE_MS: f64 = 0.054;

fn percentile(sorted: &[u128], percent: usize) -> u128 {
    let rank = (sorted.len() * percent).div_ceil(100);
    sorted[rank.saturating_sub(1).min(sorted.len() - 1)]
}

fn rss_kib() -> u64 {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
        }
    }
    0
}

fn parse_edits() -> usize {
    std::env::args()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_EDITS)
}

fn middle_edit_offset(source: &str) -> usize {
    source
        .char_indices()
        .map(|(offset, _)| offset)
        .min_by_key(|offset| offset.abs_diff(source.len() / 2))
        .unwrap_or(0)
}

fn main() {
    let edits = parse_edits();
    let mut source = benchmark_document_source();
    assert_eq!(source.len(), TARGET_BYTES);
    let mut index = DocumentIndex::default();
    let full_start = Instant::now();
    let _ = index.refresh(&source);
    let initial_full_ms = full_start.elapsed().as_nanos() as f64 / 1_000_000.0;
    assert_eq!(index.preview_slot_count(), TARGET_BLOCKS);
    assert_eq!(index.leaf_block_count(), TARGET_BLOCKS);
    index.reset_counters();
    let middle = middle_edit_offset(&source);
    assert!(
        middle > source.len() / 4 && middle < source.len() * 3 / 4,
        "benchmark edit sits near the document middle"
    );
    let probe = {
        let mut edited = source.clone();
        edited.replace_range(middle..middle + 1, "y");
        let start = Instant::now();
        let _ = amarkdown::instant::source_change(&source, &edited);
        start.elapsed().as_nanos() as f64 / 1_000_000.0
    };
    let mut samples = Vec::with_capacity(edits);
    for iteration in 0..edits {
        let replacement = if iteration % 2 == 0 { "y" } else { "z" };
        source.replace_range(middle..middle + 1, replacement);
        let change = SourceChange {
            old: middle..middle + 1,
            new: middle..middle + 1,
        };
        let start = Instant::now();
        let path = index.refresh_with_change(&source, Some(change));
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(path, RefreshPath::Incremental);
        samples.push(elapsed);
    }
    let counters = index.counters();
    assert_eq!(counters.incremental_hits, edits as u64);
    assert_eq!(counters.full_fallbacks, 0);
    assert!(counters.block_rescans >= edits as u64);
    assert!(counters.preview_slots_rebuilt <= (edits as u64) * 3);
    samples.sort_unstable();
    let median_ms = percentile(&samples, 50) as f64 / 1_000_000.0;
    let p95_ms = percentile(&samples, 95) as f64 / 1_000_000.0;
    let speedup = BASELINE_MS / median_ms;
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!(
        "profile={profile} bytes={} preview_slots={} leaf_blocks={} edits={edits} median_ms={median_ms:.3} p95_ms={p95_ms:.3} speedup_vs_5_401={speedup:.1}x initial_full_ms={initial_full_ms:.3} source_change_ms={probe:.4} rss_kib={} counters={:?}",
        source.len(),
        index.preview_slot_count(),
        index.leaf_block_count(),
        rss_kib(),
        counters
    );
    if !cfg!(debug_assertions) {
        assert!(
            median_ms <= ACCEPTANCE_MS,
            "release median {median_ms:.4} ms exceeds {ACCEPTANCE_MS:.3} ms acceptance target"
        );
        assert!(
            speedup >= 100.0,
            "release speedup {speedup:.1}x is below 100x acceptance target"
        );
    }
}
