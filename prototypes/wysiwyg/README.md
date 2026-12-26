# WYSIWYG prototype (ticket 02 gate, disposable)

Standalone Rune app used to run the ticket-02 WYSIWYG feasibility gate honestly and empirically.
It does **not** touch production `src/`, `tests/`, `Cargo.toml` or `Cargo.lock`; it is not a test
seam or production dependency. The full findings are in
[`docs/research/wysiwyg-prototype.md`](../../docs/research/wysiwyg-prototype.md).

## What it contains

- **`Inline` mode — `TextArea` + `El::conceal` + `El::spans` + rich `Block`s.** Keeps raw Markdown
  in one `TextEdit`/`TextArea`; hides inline/heading/list/quote/fence markers, styles bold/italic/
  code and heading/list/quote/code block subsets, reveals markers for the active element, and
  wires edits to a copy of the app's shared-source autosave semantics.
- **`Preview` mode — Rune kit `Markdown` read-only.** Shows the rendered document (headings, task
  checkboxes, quotes, syntax-highlighted code, tables, image alt fallback, TOC literal) and right-
  clicking any rendered text runs `tx.text_at_in` to display the returned `TextHit` (rendered byte
  offset, no Markdown source offset API).
- **`Fallback` mode — locked block-level instant editing.** Every top-level block stays rendered
  by `Markdown`; clicking a block opens a labelled inline `TextArea` holding that block's Markdown
  source with a live re-rendered preview beneath it; other blocks stay rendered and there is no
  jump to full-page source.
- **Shared probe session** (`ProtoSession`): one source buffer, 600 ms debounce, latest-wins save,
  failed-write draft retention and retry.
- Four token palettes: `light`, `dark`, `extreme` (black/white/yellow high contrast), and
  `partial` (deliberately low-contrast partial-token dark palette).

## Build and run

Rust 1.99.1 (repo `rust-toolchain.toml`), pinned Rune `fe9b5cf`. `/mnt/sdcard` is `noexec`; keep
the target dir under `/tmp/opencode`:

```sh
cd prototypes/wysiwyg
export CARGO_TARGET_DIR=/tmp/opencode/t02-wysiwyg-target
cargo build --offline
BIN="$CARGO_TARGET_DIR/debug/amarkdown-wysiwyg-prototype"
"$BIN" --list-scenes
"$BIN" --scene inline-light --snap evidence/inline-light.png --size 390x844 --scale 1 --at 1.5
"$BIN" --scene preview-light --snap evidence/preview-light.png --size 390x844 --scale 1 --at 1.5
"$BIN" --scene fallback-light --snap evidence/fallback-light.png --size 390x844 --scale 1 --at 1.5
cargo test --offline -- --nocapture
```

Scenes: `inline-{light,dark,extreme,partial}`, `inline-active`, `preview-{light,dark,extreme,partial}`,
`fallback-{light,dark,extreme,partial}`. `preview-hit.png` was captured with the headless script
`{"type":"secondary-click","x":60,"y":140}` to exercise the `TextHit` diagnostic. Compact
`360x640` geometry is asserted in `compact_viewport_geometry_and_a11y_for_all_modes` and was also
checked with `--size 360x640`.

The crate's own `Cargo.lock`/`target/` are ignored and not committed. Building offline uses the
already-fetched Rune checkout/registry cache on this host.

## Evidence

`evidence/` contains 390×844 scale-1 headless PNGs rendered from the prototype:

- `inline-light.png`, `inline-dark.png`, `inline-extreme.png`, `inline-partial.png` — conceal
  attempt showing hidden headings/list/quote/code markers, while table/task/math/image/TOC source
  remains raw (visible unsupported blocks).
- `inline-active.png` — caret inside `**雾**` reveals that element's markers while other markers
  stay hidden.
- `preview-light.png`, `preview-dark.png`, `preview-extreme.png`, `preview-partial.png` — rendered
  Markdown across palettes (code block/quote/table/task/checkbox/math source/image alt/TOC literal).
- `preview-hit.png` — `TextHit` diagnostic after right-clicking rendered text.
- `fallback-light.png`, `fallback-dark.png`, `fallback-extreme.png`, `fallback-partial.png` —
  block-level fallback with block 2 open in an inline source editor + live preview and every
  other block still rendered.

## Deliberate prototype limits (not production code)

The parser in `src/main.rs` only recognises the subset needed to prove the TextArea conceal
approach; it is not a Markdown parser. Math worker rendering is not captured in the CLI
snapshots; the production app's math client/rendering is unchanged. The prototype uses
throwaway dependencies on the pinned Rune revision and has no permanent tests in production.
