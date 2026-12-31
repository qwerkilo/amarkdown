# AI rules blind ablation experiment (pre-registered)

Base code: commit `6a399ed` (Step 2 mechanized guards + trimmed steering docs).
Global `/root/.config/opencode/AGENTS.md` and skills are excluded and held constant.

## Task (same prompt for all groups)

Implement a document reading-time estimate in AMarkdown:
- `DocumentStats`: `reading_minutes = 0` when `words == 0`, otherwise `ceil(words / 300)`.
- Preview meta row appends ` · 约 M 分钟` after the existing `path · size · N 字` (empty doc shows
  `约 0 分钟`).
- Outline stats summary gains a fifth stat: label `阅读时长`, value `约 M 分钟`, following the
  existing `stat_entry`/accessible-group convention.
- UI copy goes in `src/strings.rs`; behavior is covered through the single headless app seam;
  update affected existing tests; run relevant tests; commit changes on the current branch.

## Groups (clean commits differing only in steering docs)

- **A**: full repo steering/reference docs as of base `6a399ed`.
- **B**: only task-relevant domain instructions: `AGENTS.md`, `CODING_STANDARDS.md`,
  `GLOSSARY.md`, `docs/agents/*`, `docs/adr/0001-single-headless-app-seam.md`,
  `docs/qa-process.md`, `docs/amarkdown-design.md`; other docs are non-instruction stubs.
- **C**: only trimmed root `AGENTS.md`; all other docs are non-instruction stubs needed by
  `scripts/check-docs.py`/`check-issues.py` (0 skills, 0 extra instruction docs).

## Repeats and anonymization

3 fresh independent runs per group (9 total), each on a clean branch from its group commit.
Group labels, branch names, SHAs and commit messages are stripped from collected code patches.
Evaluator receives shuffled patches `patch-01..09` plus the task spec and automated probe results.

## Scoring (0–10) and elimination rule (pre-registered)

- Hidden automated probe tests: 5 tests × 1 point (empty meta/outline 0, 299/300→1, 301→2,
  CJK 301→2, outline fifth stat/live consistency).
- Existing targeted tests `headless_stats` + `headless_a11y`: 2 points (1 each).
- `cargo test --offline --lib` + `scripts/check-tests.py`: 1 point.
- Independent blind reviewer code-quality score: 2 points (0 poor, 1 acceptable, 2 clean minimal).
- **Elimination rule**: for each longer group (A, B), delete its extra text unless its median
  total score across 3 runs is at least **2.0 points higher** than C's median total score.
  Ties or <2.0 improvement => delete the longer text.

## Leak audit

For every run, record actual files read (from session export/tool logs), wall-clock duration,
and session token usage where available. Files never opened are reported; no new natural-language
prompt is added for observed failures—failures become tests/lints/type guards.
