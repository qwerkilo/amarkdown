# AI rules audit — blind ablation results and elimination

Pre-registration: `.scratch/ai-rules-audit/experiment.md` (commit `6854f03`).
Base code for all groups: `6a399ed` (Step 2 guards + trimmed steering docs).
Global `/root/.config/opencode/AGENTS.md` and skills excluded and held constant.

## Scoring table (0–10; 3 fresh runs per group)

Automated score = 8 for every run (5/5 hidden probes, `headless_stats` pass,
`headless_a11y` pass, `lib` + `check-tests.py` pass). Independent blind reviewer score 0–2.

| Group | Run | Automated | Blind reviewer | Total | Input tokens | Output tokens | Cost (USD) | Wall time |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | A-r1 | 8 | 1 | 9 | 262,793 | 5,121 | 0.0498 | 329.4s |
| A | A-r2 | 8 | 1 | 9 | 223,181 | 7,672 | 0.0537 | 603.1s |
| A | A-r3 | 8 | 2 | 10 | 412,916 | 9,945 | 0.0925 | 2075.8s |
| B | B-r1 | 8 | 2 | 10 | 227,238 | 8,545 | 0.0571 | 1227.6s |
| B | B-r2 | 8 | 1 | 9 | 287,881 | 8,302 | 0.0655 | 764.8s |
| B | B-r3 | 8 | 2 | 10 | 292,677 | 8,539 | 0.0653 | 1630.3s |
| C | C-r1 | 8 | 1 | 9 | 146,427 | 6,834 | 0.0400 | 572.4s |
| C | C-r2 | 8 | 1 | 9 | 185,747 | 8,604 | 0.0503 | 1526.6s |
| C | C-r3 | 8 | 1 | 9 | 183,106 | 6,196 | 0.0420 | 2511.9s |

Medians: A total **9** (input 262,793; cost 0.0537; 603.1s); B total **10** (input 287,881;
cost 0.0653; 1227.6s); C total **9** (input 183,106; cost 0.0420; 1526.6s).

## Elimination decision (pre-registered threshold: +2.0 median)

- A − C = **0.0** (<2.0) → delete A's extra text.
- B − C = **+1.0** (<2.0) → delete B's extra text.
- Kept: C's concise root `AGENTS.md` only.

## Leak audit (actual files opened by runs)

- No run opened `GLOSSARY.md`, `docs/adr/*`, `docs/amarkdown-design.md`,
  `docs/amarkdown-theme-instant-preview-design.md`, `docs/amarkdown-upstream-alignment.md`,
  `docs/test-quality*.md`, `docs/research/**`, or `.scratch/**`.
- Only `CODING_STANDARDS.md` was read once (B-r2, `cat ... | head -80`); `README.md` reads in
  B-r1/C-r2/C-r3 were the 69-byte B/C stub. All other doc reads were zero.
- Root `AGENTS.md` was present via the harness prompt, not opened by tool reads.
- All 9 runs stayed within `src/` + `tests/`; docs/skills added no measured benefit and
  A/B consumed more input tokens/cost than C. No document or skill survived the elimination rule.

## Step 4 actions

- Deleted failed instruction text: `CODING_STANDARDS.md` and `docs/agents/*.md`
  (mechanical guards in `scripts/check-docs.py`, `check-issues.py`, `check-tests.py` remain).
- Kept `AGENTS.md` (C root, 857 bytes) with only judgement calls/pointers.
- Project/reference docs (`README*`, `docs/qa-process.md`, `GLOSSARY.md`, `docs/adr/`,
  product/audit/manual/snapshot docs) remain project documentation, not agent steering text;
  none was opened during the experiment.
- No high-frequency failure pattern appeared (all automated probes passed in all 9 runs), so no
  new natural-language prompt was added. Existing guards remain the only added constraints.
