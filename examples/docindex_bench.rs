//! Repeatable long-document DocumentIndex refresh benchmark.
//!
//! Generates a deterministic 288,780-byte / 2,000-block Markdown document, performs middle
//! single-character edits and reports median/p95 refresh latency plus process RSS. Run in both
//! profiles through `bash scripts/bench-document-index.sh`.

use std::time::Instant;

use amarkdown::document_index::DocumentIndex;

const TARGET_BYTES: usize = 288_780;
const TARGET_BLOCKS: usize = 2_000;
const SECTIONS: usize = 1_000;
const DEFAULT_EDITS: usize = 1_000;

fn long_document_source() -> String {
    let mut source = String::new();
    for index in 0..SECTIONS {
        source.push_str(&format!("## Section {index}\n\n"));
        source.push_str("Paragraph filler text for the long document benchmark. ");
        source.push_str("\n\n");
    }
    let padding = TARGET_BYTES.saturating_sub(source.len());
    let insert_at = source.len() - 2;
    source.insert_str(insert_at, &"x".repeat(padding));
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

fn main() {
    let edits = parse_edits();
    let mut source = long_document_source();
    let mut index = DocumentIndex::default();
    let _ = index.refresh(&source);
    assert_eq!(source.len(), TARGET_BYTES);
    assert_eq!(index.preview_slot_count(), TARGET_BLOCKS);
    let middle = source
        .char_indices()
        .map(|(offset, _)| offset)
        .min_by_key(|offset| offset.abs_diff(source.len() / 2))
        .unwrap_or(0);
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
    samples.sort_unstable();
    let median_ms = percentile(&samples, 50) as f64 / 1_000_000.0;
    let p95_ms = percentile(&samples, 95) as f64 / 1_000_000.0;
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    println!(
        "profile={profile} bytes={} preview_slots={} leaf_blocks={} edits={edits} median_ms={median_ms:.3} p95_ms={p95_ms:.3} rss_kib={} counters={:?}",
        source.len(),
        index.preview_slot_count(),
        index.leaf_block_count(),
        rss_kib(),
        index.counters()
    );
}
