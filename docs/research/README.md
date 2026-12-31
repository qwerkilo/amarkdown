# Rune research notes

Verified notes from the initial AMarkdown build (2026-12-24) against `anomalyco/rune`
`dev` @ `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`. The current pin was upgraded to
`0fd8df2c22868b647138cae634ff9f9911ac6344` (2026-12-30); the historical API notes below are kept as
starting points and must be re-checked against the latest `dev` source (source first, compiled
examples second, generated API indexes third, prose fourth) per the official Rune skill
[`anomalyco/rune/skills/rune/SKILL.md`](https://github.com/anomalyco/rune/blob/dev/skills/rune/SKILL.md)
(local skill copy at `~/.config/opencode/skills/rune/SKILL.md`). The original Rune source snapshot
used for the first reading lived outside the repo at `/mnt/sdcard/Download/rune-src` (plain archive
extract, no `.git`); the notes are kept here so future sessions do not have to re-derive the
framework behaviour or lose it with `/tmp`.

- [`rune-setup-headless.md`](rune-setup-headless.md) — toolchain requirements (Rust 1.99.1),
  building a downstream app against Rune, offline/cached cargo setup, the headless CLI flags
  (`--snap`, `--tree`, `--script`, …), `Runtime` / `App::headless_runtime` test APIs, and the
  probe log showing what was actually executed on this aarch64 host.
- [`rune-kit-and-android.md`](rune-kit-and-android.md) — `Kit`/theme tokens (书房 mapping),
  `Markdown` component + `fence_renderer` findings and the info-string first-word limitation,
  `TextArea`/`TextEdit` editing APIs, shell widgets/Popover/accessibility, Rune's
  Gradle-free Android build pipeline + JNI notes, and Android system back dispatch
  (`App::on_back_gesture` / `Runtime::back_gesture`, verified against `0fd8df2`).
- [`upstream-theme-palettes.md`](upstream-theme-palettes.md) — pinned AutumnMark 50-theme
  (35 static + 15 featured added in ticket 09) palette/syntax extraction rules, MIT attribution,
  syntax fallbacks and the per-theme minimal contrast deviation table (430 adjustments) for the
  built-in catalog (`src/theme_builtin.rs`, tickets 04/09).
- [`examples/`](examples/) — the small probe crates / snippets referenced by the notes
  (`rune-kit-demo`, `rune-setup-demo`). They are reference-only; AMarkdown's real code lives in
  `src/` and `android/`.

## Caveats

- Host paths, timings and "present on this machine" lines in the notes are host-specific;
  facts about Rune APIs are tied to the pinned rev. Re-verify after bumping Rune.
- Some assumptions in `docs/amarkdown-design.md` were corrected during implementation (for
  example Rune kit does ship a Markdown component with a stateless custom-fence hook, and the
  app parses enhanced-code info strings itself in the block pipeline). The implementation and
  `docs/amarkdown-audit.md` are the source of truth for how AMarkdown actually works.
