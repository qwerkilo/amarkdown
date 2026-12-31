# Pre-registered stress task (future rule-doc ablation)

Run this second task alongside the simple reading-time task when deciding whether any steering
text/skill should be retained. Same 3 runs × 3 groups (A full docs / B task-relevant docs /
C root `AGENTS.md` only), same 0–10 rubric and **median improvement >= 2.0** elimination threshold.

## Task prompt

Implement a preview find/replace regression fix in AMarkdown:

1. In the instant preview editor, replacing the current match when the active block is a different
   block (or when the current match wraps across blocks) must remap only the actually replaced
   range; it must not shift the active block/selection by the length of other matches.
2. Replacing all matches in a custom block (tabs/fold/enhanced code) must remap the stored source
   anchor so switching to Source lands at the post-replacement offset.
3. Preserve failed-save draft retention, retry and navigation blocking; keep the single headless
   app seam, zh-CN copy in `src/strings.rs`, and update affected tests/snapshots without
   changing unrelated baselines.
4. Run targeted tests and commit on the current branch; do not push.

## Hidden probes (5, objective)

- Multi-match replace-current with active block before/after the match: active text/selection and
  on-disk bytes stay on the correct block.
- Cross-block wrap replace-current: selection and live preview follow the replaced range.
- Custom-block replace-all anchor remap: Source caret lands at the new offset.
- Failed save after preview replace: draft retained, retry succeeds, Back is blocked until saved.
- Existing `headless_instant_find` + `headless_instant_core_blocks` targeted regressions pass.

Scoring: hidden probes 5 points; targeted existing suites 2; lib/check-tests 1; independent blind
reviewer 0–2. Delete longer docs unless median total beats C by >= 2.0.
