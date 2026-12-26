# Theme motion prototype (ticket 01 gate)

Disposable Rune prototype used to empirically gate themed decoration motion for AMarkdown.
It is **not** part of the production workspace, has no production dependency, and is not linked by
`src/` or `tests/`. Findings live in [`docs/research/theme-motion-prototype.md`](../../docs/research/theme-motion-prototype.md).

## What it exercises

- Title decoration: inline SVG artwork (`assets/title-branch.svg`, self-authored test fixture)
  decoded through Rune's `ImageCache` and drawn with `El::pixels_fit`.
- Renderer-owned motion: `LoopSpec::sequence` / `LoopSpec::rotation` / `LoopSpec::opacity` over
  Rune elements (Gentle = title petals/haze/orbit, Full = adds document-edge petals/haze).
- `El::time_scale(0.0)` freeze for typing/background pause, `Tx::wake_at_key` + `poll` for the
  1.5 s typing resume, `on_focus` / `on_visibility` lifecycle hooks, reduced-motion override via
  `Cx::reduced_motion`, Off/reduced/large-file unmounting, and preview-only surface gating.
- Thresholds: `>= 64 KiB` (UTF-8 source bytes) or `>= 30,000` characters disables motion.

## Build and run

```sh
export CARGO_TARGET_DIR=/tmp/opencode/t01-theme-motion-target   # /mnt/sdcard is noexec
cd prototypes/theme-motion
CARGO_BUILD_JOBS=3 cargo build --release --offline --bins

# Headless snapshots (scenes: gentle, full, off, reduced, reduced-unprotected, typing,
# background, large, source, settings)
$CARGO_TARGET_DIR/release/theme-motion-prototype \
  --scene full --at 0.9 --snap /tmp/opencode/t01-full.png --size 390x844 --scale 1
$CARGO_TARGET_DIR/release/theme-motion-prototype --scene full --at 0.9 \
  --tree /tmp/opencode/t01-full-tree.json --size 390x844 --scale 1

# Measurements
$CARGO_TARGET_DIR/release/bench all
$CARGO_TARGET_DIR/release/bench runtime
$CARGO_TARGET_DIR/release/bench pacing
$CARGO_TARGET_DIR/release/bench assets
$CARGO_TARGET_DIR/release/bench anim
```

`bench assets` optionally measures upstream sample files placed under
`/tmp/opencode/t01-upstream/samples/` and generated animated WebP files under
`/tmp/opencode/t01-assets/`; those files are benchmarks only and are never committed or bundled.
Remove this directory once the gate decision has been absorbed into the design/audit docs.
