//! Repeatable long-document DocumentIndex refresh benchmark.
//!
//! Generates a deterministic 288,780-byte / 2,000-block (1,000-section) Markdown document with
//! filler distributed across every section paragraph, performs middle-section single-character
//! edits and reports median/p95 refresh latency plus process RSS. Run in both profiles through
//! `bash scripts/bench-document-index.sh`.

use std::fmt::Write as _;
use std::time::Instant;

use amarkdown::document_index::DocumentIndex;

const TARGET_BYTES: usize = 288_780;
const TARGET_BLOCKS: usize = 2_000;
const SECTIONS: usize = 1_000;
const DEFAULT_EDITS: usize = 1_000;
const FILLER: &str = "Paragraph filler text for the long document benchmark. ";

fn long_document_source() -> String {
    let mut base_len = 0usize;
    for index in 0..SECTIONS {
        base_len += format!("## Section {index}\n\n").len() + FILLER.len() + 2;
    }
    let extra = TARGET_BYTES.saturating_sub(base_len);
    let per_section = extra / SECTIONS;
    let remainder = extra % SECTIONS;
    let mut source = String::with_capacity(TARGET_BYTES);
    for index in 0..SECTIONS {
        let _ = writeln!(source, "## Section {index}");
        source.push('\n');
        source.push_str(FILLER);
        let padding = per_section + usize::from(index < remainder);
        source.extend(std::iter::repeat_n('x', padding));
        source.push_str("\n\n");
    }
    source
}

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
    let (start, _) = source
        .match_indices(FILLER)
        .nth(SECTIONS / 2)
        .expect("middle section paragraph");
    let offset = start + 10;
    assert!(
        offset > source.len() / 4 && offset < source.len() * 3 / 4,
        "benchmark edit sits near the document middle"
    );
    offset
}

fn main() {
    let edits = parse_edits();
    let mut source = long_document_source();
    assert_eq!(source.len(), TARGET_BYTES);
    let mut index = DocumentIndex::default();
    let full_start = Instant::now();
    let _ = index.refresh(&source);
    let initial_full_ms = full_start.elapsed().as_nanos() as f64 / 1_000_000.0;
    assert_eq!(index.preview_slot_count(), TARGET_BLOCKS);
    assert_eq!(index.leaf_block_count(), TARGET_BLOCKS);
    let middle = middle_edit_offset(&source);
    let mut samples = Vec::with_capacity(edits);
    for iteration in 0..edits {
        let replacement = if iteration % 2 == 0 { "y" } else { "z" };
        source.replace_range(middle..middle + 1, replacement);
        let start = Instant::now();
        let path = index.refresh(&source);
        let elapsed = start.elapsed().as_nanos();
        assert_eq!(path, amarkdown::document_index::RefreshPath::Incremental);
        samples.push(elapsed);
    }
    let counters = index.counters();
    assert_eq!(counters.incremental_hits, edits as u64);
    assert_eq!(counters.full_fallbacks, 1);
    assert!(counters.block_rescans >= edits as u64);
    assert!(counters.shifted_blocks > 0);
    assert!(counters.preview_slots_shifted > 0);
    assert!(counters.preview_slots_rebuilt < (edits as u64) * 100);
    samples.sort_unstable();
    let median_ms = percentile(&samples, 50) as f64 / 1_000_000.0;
    let p95_ms = percentile(&samples, 95) as f64 / 1_000_000.0;
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!(
        "profile={profile} bytes={} preview_slots={} leaf_blocks={} edits={edits} median_ms={median_ms:.3} p95_ms={p95_ms:.3} initial_full_ms={initial_full_ms:.3} rss_kib={} counters={:?}",
        source.len(),
        index.preview_slot_count(),
        index.leaf_block_count(),
        rss_kib(),
        counters
    );
}
