# AMarkdown

An Android-first, single-file Markdown editor and viewer built with Rust + Rune. Notes live as
plain `.md` files in a folder you own; images are embedded as data URLs so one file travels whole.

## Status

Ticket 02 (library & document navigation): the app opens on the full-screen 「我的笔记」 library,
grouped by folder into white 书房 cards with a virtualized row list for large folders; tapping a
file opens its preview (Rune kit's built-in Markdown, 《书房》 light style) and back returns to the
library with the current file marked and scroll restored. Empty folders and unreadable
files/directories show clear non-blocking states. SAF bridge, editor/autosave, extension fences
(`tabs` / `fold` / enhanced code), slash palette, image embedding and system dark mode land in
later tickets.

## Layout

| Path | What it is |
| --- | --- |
| `src/main.rs` | Binary entry (`rune::run(app_spec())`); debug builds carry Rune's headless CLI. |
| `src/app.rs` | `State` (root, screen, library rows, document, image store) and `app_spec()`. |
| `src/library.rs` | Grouped library model + 「我的笔记」 screen: header/path pill, virtualized cards, empty/error states. |
| `src/view.rs` | Surface dispatch and the document preview screen: back/more top bar + scrollable paper card with `Markdown`. |
| `src/theme.rs` | 《书房》 palette → Rune kit `Kit` tokens and `MarkdownStyle`. |
| `src/files.rs` | `FileProvider` seam + `LocalDir` implementation (listing/metadata/read; headless stand-in for the Android SAF bridge). |
| `src/images.rs` | `data:image/...;base64,...` decoding + cache; everything else falls back to placeholders. |
| `src/strings.rs` | Central zh-CN copy (`zh-Hans-CN`). |
| `fixtures/preview.md` | Preview fixture: headings, paragraph, bold, list, quote, link, GFM table, Rust code, diff, Mermaid diagram, embedded PNG, missing and corrupt images. |
| `tests/headless_preview.rs` | Ticket 01 preview acceptance tests (element tree, state, accessibility, rendered PNG + tree JSON). |
| `tests/headless_library.rs` | Ticket 02 library acceptance tests (grouping, navigation, empty/error states, 3000-file virtualization, PNG + tree JSON). |

## Toolchain and build

`rust-toolchain.toml` pins Rust 1.99.1 (Rune's manifest needs Cargo ≥ 1.99). Rune and Rune kit are
pinned to `anomalyco/rune` rev `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`; `Cargo.lock` is committed.

```sh
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target   # /mnt/sdcard is noexec on this host
cargo build --offline
```

The library reads the local `fixtures/` directory; set `AMARKDOWN_ROOT` to point at another notes
root. By default the app starts on the library; set `AMARKDOWN_OPEN=preview.md` (a root-relative
path) to open a document directly in the preview on launch.

## Headless verification (the project's single test seam)

```sh
cargo test --offline
```

The integration tests launch the real app two ways:

- **In-process** via `App::new(app_spec()).headless_runtime((390, 844), Env::new(false, 2.0))`:
  asserts the element tree, text styles, Study token fills/borders, image picture vs placeholder
  boxes, accessibility names/landmarks, selectable preview text and pointer-drag selection.
- **Binary CLI** (`$CARGO_TARGET_DIR/debug/amarkdown`, no display or GPU needed):
  `--snap out.png --tree tree.json --size 390x1420 --scale 1` with `AMARKDOWN_OPEN=preview.md`
  renders the whole fixture page to a PNG and element-tree JSON; tests decode the PNG and assert
  exact palette fills, accent link pixels, coloured syntax tokens, diff line tints, illustration
  pixels, and that `AMARKDOWN_ROOT` loads a different local document (also checking bold renders
  heavier than regular text). Library tests use `--script` to click a card and go back for a
  snapshot of the current-file marker, and check a 3000-file folder stays under 600 elements.

Manual headless run:

```sh
BIN=$CARGO_TARGET_DIR/debug/amarkdown
$BIN --snap /tmp/amarkdown-library.png --tree /tmp/amarkdown-library-tree.json
AMARKDOWN_OPEN=preview.md $BIN --snap /tmp/amarkdown-preview.png --tree /tmp/amarkdown-tree.json --size 390x1420 --scale 1
```
