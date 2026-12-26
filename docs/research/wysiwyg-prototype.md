# WYSIWYG prototype gate (ticket 02) — findings

**Date:** 2026-12-26
**Rune rev:** `anomalyco/rune` @ `fe9b5cfd5409a32d66958d3ecad4645197ae2c75` (pinned in `Cargo.toml` / `Cargo.lock`)
**Prototype:** [`prototypes/wysiwyg/`](../../prototypes/wysiwyg/) (disposable; no production `src/`, `tests/`, `Cargo.toml` or `Cargo.lock` changes)
**Verdict:** **FAIL for full inline WYSIWYG product-equivalence.** Use the locked fallback (block-level instant preview editing) and re-confirm scope with the user before implementation.

## 1. Verdict

The gate asked whether Rune can implement the full product-equivalence scope of ticket 02 in one
pass: hidden inline Markdown markers, intra-block and cross-block caret positioning, selection/
delete/copy/paste, IME composition, undo/redo, editing-session autosave integration, all core
blocks (paragraph, heading, list/todo, quote, code block, table, math, image placeholder, TOC),
accessibility, long-document performance, and light/dark plus extreme/partial theme palettes.

Empirical result: **FAIL**. Rune has useful primitives that cover a *text-only* subset
(`TextArea`/`TextEdit` + `El::conceal` + `El::spans` + rich `Block`s supports hidden markers,
IME, undo/redo, selection, autosave wiring and a11y for text runs), but it cannot deliver the
locked product architecture without replacing/reimplementing the Markdown renderer and block
layout:

1. Rune kit's `Markdown` component is **render-only**. It has no editing mode, no inline
   edit/hit hook, and no source-byte ↔ rendered-byte mapping. Its `on_inline_text` hook sees
   *rendered* inline text (markers already stripped) and can only add spans/highlights/inline
   boxes. `highlights`/`find` are one-way source→paint mappings. `text_at_in` returns an offset in
   the rendered text element, not in Markdown source.
2. Rune's closest rich editing surface is a single `TextArea`/`TextEdit`. It can store raw
   Markdown and conceal/style markers, but its rich model is limited (`Paragraph`, `Bullet`,
   `Numbered`, `Quote`, `Code`, `Heading`, `Rule`; mark set Bold/Italic/Underline/Strike/Code/
   Link/Pill/Color). It has **no** tables, task-list checkboxes, block images/image fallback,
   math, TOC, tabs/fold/enhanced code blocks, or Markdown import/export (HTML only).
3. Dynamic marker reveal conflicts with conceal's caret-skipping invariant. Removing conceal for
   the active element lets keyboard navigation land inside hidden marker bytes (observed
   `[0, 3, 4, 5, 7]` on `a**b**c`), and copy copies the full model including hidden markers
   (`a**b**c`). Marker-aware caret/selection/deletion semantics do not exist in Rune.
4. A fully custom editor on `App::on_ime` + `El::ime_cursor` is technically possible as a
   low-level Rune app, but Rune provides only IME events/cursor placement there. The app would have
   to rebuild Markdown parsing/rendering, inline and block layout, caret/selection geometry,
   hit-testing, clipboard, undo, and accessibility — directly violating the locked decision that
   standard Markdown stays rendered by Rune's `Markdown` component and the parser is not rewritten.

The **fallback prototype compiled and passed**: clicking a rendered block opens an inline block
`TextArea` with live re-rendered preview beneath it, while other blocks stay rendered and source/
autosave stay shared. Recommendation: proceed with the locked **block-level instant editing**
fallback, record the scope change, and re-confirm with the user.

## 2. What was actually compiled/run vs source reading

### Actually compiled and executed

- Toolchain: Rust/cargo 1.99.1, `CARGO_TARGET_DIR=/tmp/opencode/t02-wysiwyg-target`.
- `cargo build --offline` in `prototypes/wysiwyg`: success (`rune` + `rune-kit` pinned git deps
  resolved from local cargo cache; no network fetch needed).
- `cargo test --offline -- --nocapture`: **8 passed, 0 failed** (~2–3 s debug):
  1. `parse_marks_conceal_and_reveal`
  2. `inline_conceal_hides_markers_and_caret_reveals_them`
  3. `inline_caret_skips_concealed_markers_and_selection_copy_delete_undo`
  4. `inline_ime_autosave_failure_retry_and_theme_palette`
  5. `preview_hit_testing_returns_only_rendered_offsets`
  6. `fallback_click_opens_inline_block_editor_and_keeps_other_blocks_rendered`
  7. `compact_viewport_geometry_and_a11y_for_all_modes`
  8. `long_document_performance_notes`
- Headless CLI (`--snap`, `--tree`, `--script`, `--scene`, `--size 390x844` and `360x640`,
  `--scale 1`) generated the 14 PNGs under `prototypes/wysiwyg/evidence/` and tree dumps used
  for inspection (not committed).
- Observed test/CLI facts:
  - Conceal mode hides `**` markers from both element `.text` and the accessibility JSON
    (`清晨的雾还没散` present, `**` absent). Setting the caret inside the bold run reveals
    `**雾**`; screenshot `inline-active.png` shows this while other markers stay hidden.
  - Static `TextEdit::with_concealed([1..3, 4..6])` on `a**b**c` moves caret `[0, 3, 6, 7, 7]`
    (never inside concealed ranges). The prototype's dynamic reveal produced `[0, 3, 4, 5, 7]`
    because markers of the active element are unhidden while the caret is in/next to it.
  - Cmd+A/Cmd+C on the conceal field put `a**b**c` on the clipboard (full model, hidden markers
    included). Delete removed the selection, undo restored `a**b**c`, redo removed it again;
    pasting `粘贴` updated source and armed autosave.
  - IME `Preedit("日本")` set `is_composing()` true and did not mutate source; `finish_composition`
    produced source `**bold**日本 end`, status `保存中…`, due = now + 600 ms. After 0.75 s saved
    (`writes == 1`, disk updated); a forced write failure kept source `**bold**日本! end` with
    status `保存失败（草稿保留）` and old disk; retry wrote latest source; undo/redo restored source.
  - Theme chip clicks changed canvas fill for light/dark/extreme/partial (Rune interpolates fill
    changes over ~0.4 s; test waits 0.7 s). All four palettes render in all three modes; 14 PNGs
    captured.
  - Preview: `rt.text_at_in("markdown-root", x, y, true)` returned
    `path=.../preview-markdown/b0 key=Some("b0") offset=3` on `**粗体** 文字` (rendered text
    `粗体 文字`; right-click screenshot diagnostic shows the same). An `on_inline_text` hook
    received `"粗体 文字"` with no `**` markers.
  - Preview Markdown exposes heading/list/listitem/blockquote/table/row/cell/columnheader/
    checkbox/code/image/group roles; Fallback adds labelled `textbox` (`块 Markdown 源码`) and
    button `编辑块 N`; inline mode exposes labelled `textbox` (`即时预览文本编辑（conceal 尝试）`)
    and mode/theme `button`s. 360×640 geometry test passes for all modes.
  - Fallback: clicking `block-1` opened `block-editor`, focused it, kept `block-markdown-0` and
    `block-markdown-2` rendered, had no `source-editor` key, typing `新增` updated live preview +
    shared source + debounced save; `完成` returned to all-rendered blocks.
  - Long doc (360 blocks / 16,081 bytes), **debug/unoptimized** build on this aarch64 Linux host:

    | Path | First frame | One edit/keystroke rebuild |
    | --- | ---: | ---: |
    | Preview Markdown (`.windowed(true)`) | 580.3 ms | 27.1 ms |
    | Inline TextArea + conceal | 690.1 ms | 36.0 ms |
    | Fallback blocks (prototype rebuilds all blocks) | 1.01 s | 186.6 ms |
    | Pure conceal parse + range calc | — | 1.86 ms |

    These are host debug numbers, not Android device numbers. Fallback rebuilds every block in the
    prototype view; production can memoize inactive blocks, making active-block edits much
    cheaper. Preview `.windowed(true)` avoids mounting off-screen blocks; `TextArea` has no
    corresponding block virtualization.

### Source reading only (not executed)

- Rune source at `/root/.cargo/git/checkouts/rune-c9b805e9ed8a3730/fe9b5cf` (same pinned rev):
  `crates/rune-kit-core/src/markdown/*`, `crates/rune-edit/src/*`, `crates/rune-el/src/el/text/*`,
  `crates/rune-runtime/src/runtime/elements/*`, `crates/rune-runtime/src/runtime/input/app_ime.rs`,
  `crates/rune-el/src/el/layout/pointer.rs`, etc. Exact paths/lines in §4.
- Existing AMarkdown implementation (`src/view.rs`, `src/editor.rs`, `src/session.rs`,
  `src/blocks.rs`, `src/app.rs`) read to align the prototype with the shared session, Markdown
  chunk pipeline, `BlockView` custom blocks, `[TOC]`, math client and theme mapping. Production
  files were not modified.
- Android real-device behavior (IME/keyboard/touch, math worker timing, perf) was not run; those
  remain UNVERIFIED. Math worker rendering did not complete in virtual-time CLI snapshots; math
  appears as source/fallback in prototype PNGs. Existing production math rendering is untouched.

## 3. Prototype contents and evidence

Prototype files:

- `prototypes/wysiwyg/Cargo.toml` — pinned Rune git deps (`rune`, `rune-kit` with
  `syntax,markdown,mermaid,math`), isolated `[workspace]`.
- `prototypes/wysiwyg/src/main.rs` — three-mode app:
  - `Inline`: raw Markdown in one `TextEdit`/`TextArea` with `.spans`, `.conceal`, `.rich_style`,
    parsed subset of Markdown markers/blocks, active-element reveal, 600 ms autosave copy.
  - `Preview`: Rune kit `Markdown` (`.selectable(true)`, `.windowed(true)`, images missing alt
    fallback) with right-click `tx.text_at_in` `TextHit` diagnostic.
  - `Fallback`: `block_ranges` splits source into top-level blocks; each block rendered with
    `Markdown`; clicking a block opens `TextArea` (`块 Markdown 源码`) with live `Markdown`
    preview; edits replace that block's source range and flow to shared `ProtoSession`.
  - Palettes: Study light/dark, extreme black/white/yellow high-contrast, partial low-contrast
    dark; mapped through `Kit`/`MarkdownStyle` like the app.
- `prototypes/wysiwyg/src/proto_tests.rs` — the 8 headless tests above.
- `prototypes/wysiwyg/README.md` — build/run instructions and scene list.
- `prototypes/wysiwyg/evidence/*.png` — 390×844 scale-1 screenshots:
  - `inline-{light,dark,extreme,partial}.png`: hidden headings/list/quote/code markers; raw
    `- [ ]`/`- [x]` task markers, table pipes, `$…$`/`$$…$$` math, `![山景](missing.png)` image,
    and `[TOC]` remain visible source (explicit unsupported blocks).
  - `inline-active.png`: caret in `**雾**` shows only that element's markers.
  - `preview-{light,dark,extreme,partial}.png`: rendered Markdown (heading, bold,
    checkbox/list, quote bar, syntax-highlighted code panel, table, image alt fallback, `[TOC]`
    literal, math source because worker not captured); palettes show code/quote/table/paper tokens.
  - `preview-hit.png`: right-click diagnostic
    `TextHit: path=.../preview-markdown/b0 key=Some("b0") offset=3 (rendered bytes, no source offset API)`.
  - `fallback-{light,dark,extreme,partial}.png`: block-level fallback with block 2 open in inline
    source editor + live preview and all other blocks still rendered.

## 4. Rune API findings (source references)

Paths below are relative to the pinned Rune checkout
`/root/.cargo/git/checkouts/rune-c9b805e9ed8a3730/fe9b5cf`.

### 4.1 Markdown component is render-only with no source map

- `crates/rune-kit-core/src/markdown/builder.rs:30-97` — `Markdown::new(src)` builds a source
  string into render state; builder fields include `highlights`, `block_keys`, `on_task`,
  `selectable`, `copy_source`, `windowed`, `renderers`, `inline_text` — no `TextEdit`, `on_edit`,
  text-field binding, or editable surface.
- `grep -rn 'TextEdit|on_edit|text_input|editable' crates/rune-kit-core/src/markdown` finds only
  cache `bail_on_edit` flags (`markdown/cache/extend.rs`), no editing API.
- `builder.rs:117` / `markdown::find` (`markdown/find.rs:70`) — `highlights`/`find` map **source
  byte ranges → paint/highlight**; one-way only, no rendered→source inverse.
- `builder.rs:137-152` — `block_keys` maps `(source byte offset, key)` for **top-level block
  start lines** only; no intra-block/inline mapping.
- `builder.rs:161-182` — `on_task` passes `(block_key, marker_offset, checked)` for a task
  checkbox toggle only; not general editing.
- `builder.rs:218` — `.windowed(true)` virtualizes >32 top-level blocks inside a vertical scroll
  viewport (useful for preview performance, not editing).
- `builder.rs:222-237` — `.selectable(true)` allows text selection/copy as drawn across blocks;
  `.copy_source(true)` copies whole top-level blocks' Markdown source. Selection is not editable
  and partial inline selections still copy text as drawn.
- `crates/rune-kit-core/src/markdown/inline_text.rs:35-50` — `InlineTextCtx` passed to
  `on_inline_text` exposes kind, font, color, style, `text` (rendered text), spans, links, images,
  list depth, quote/streaming/selectable flags — **no source byte offsets/range mapping**.
- `inline_text.rs:299-303,305-402` — `InlineDecorations` contains only styled `Span`s, paint-only
  `TextHighlight`s, and `InlineBoxItem`s (`At`/`Replace` replacing displayed text with an inline
  box). It cannot make text editable or remap source offsets.
- `inline_text.rs:474-482,603-635` — `on_inline_text` closure receives `&str` of resolved/rendered
  inline text (`resolved.text`), not raw Markdown; our test captured `粗体 文字` for source
  `**粗体** 文字`.
- `crates/rune-runtime/src/runtime/api/elements.rs:300-320` — `Runtime::text_offset_at` hit-tests a
  point to a UTF-8 offset in the mounted text/text field; for static Markdown text that is the
  rendered text element's offset (verified `offset=3`), not Markdown source.
- `elements.rs:322-329` / `crates/rune-el/src/runtime/elements/text_hit.rs:8-32` — `text_at_in`
  returns `TextHit { path, key, rect, local, offset }`; doc comment says "rooted at within ... text
  elements and text fields"; no source mapping field or callback.
- Existing app uses this read-only path: `src/view.rs:391-431` (`render_blocks`), `src/view.rs:624-702`
  (`markdown_chunk` builds `Markdown::new(...).selectable(true).block_keys(...)`).

### 4.2 `TextEdit`/`TextArea`: rich text field, not Markdown source model

- `crates/rune-edit/src/lib.rs:97-120` — `TextEdit { text, anchor, focus, composition, focused,
  marks, blocks, soft_breaks, concealed, replacements, history, ... }` is the app-owned model;
  `TextEdit::range/set_caret/set_selection/insert` at `lib.rs:729-775`; `replace_text` at
  `document.rs:366`.
- `crates/rune-edit/src/model.rs:13-30` — `Mark` enum: Bold, Italic, Underline, Strike, Code,
  Link(String), Pill(String), Color(String). No Markdown syntax markers, inline math, inline
  image, etc.
- `crates/rune-edit/src/model.rs:136-143` — `RichStyle { code_fg, code_bg, code_block_bg, link,
  quote_bar, marker }` (theme surface only).
- `crates/rune-text-types/src/block.rs:3-26` — `Block`: Paragraph, Bullet(0..3), Numbered(0..3),
  Quote, Code, Heading(1..6), Rule. `heading_size` at `block.rs:106-118` uses fixed multipliers
  (1.5/1.3/1.15/1.05/1.0/0.92) rather than the app's theme heading sizes (30/20/17… in
  `src/theme.rs:248-280`). No Table, TaskList, Math, Image, TOC, Tabs, Fold, enhanced Code.
- `crates/rune-edit/src/document.rs:303-325` — `marks()`, `blocks()`, `set_blocks()`; import/export
  is HTML-only: `from_html` (`document.rs:133`), `to_html` (`document.rs:202`). Search for
  Markdown import/export in `rune-edit` finds none. Using raw Markdown in `TextEdit.text` requires
  an app-written parser to derive marks/blocks + source ranges (the prototype parser is minimal and
  deliberately not a Markdown parser).
- `crates/rune-kit-core/src/controls/text_input/area.rs:65-89` — `TextArea::new(&TextEdit)`
  snapshots `InputSpec`; `area.rs:153-174` — `.return_inserts_newline(true)` reserves Return for
  IME commit while composing (headless IME test verified preedit/commit; real Android IME still
  device-unverified).
- `crates/rune-runtime/src/runtime/input/app_ime.rs:1-3` — IME events for "an editor the app draws
  itself (`App::on_ime` while an `El::ime_cursor` caret has the input method and no text field has
  focus)"; `crates/rune-host/src/app/hooks.rs:138` registers `on_ime`; `El::ime_cursor` is
  `crates/rune-el/src/el/layout/pointer.rs:111-115`. This is only an IME transport/cursor marker:
  no layout, hit-testing, source map, selection, undo or a11y engine is supplied for such a
  custom-drawn editor.
- `crates/rune-kit-core/src/controls/text_input/mod.rs:327-357` — rich `TextArea` forwarders:
  `.spans`, `.decorations`, `.replace_range`, `.replace_ranges`, `.conceal`, `.rich_style`,
  `.line_fills`, caret/selection/style options. `.on_input_copy` at `mod.rs:481-484` can override
  clipboard copy (could strip markers for copy, but selection/cut/delete still operate on the
  model).
- `crates/rune-edit/src/display.rs:97-269` — `rich_display_specs` builds display spans/blocks from
  marks, blocks and conceal map; confirms TextArea styling is limited to the rich model above.

### 4.3 `El::conceal`: what works and what breaks

- `crates/rune-el/src/el/text/spans.rs:43-64` — `El::conceal(ranges)` hides UTF-8 byte ranges on
  `text`/`rich`/`text_input` without removing authored text. Doc explicitly states for
  `text_input`: caret motion and pointer hit-testing step over hidden ranges, accessibility exposes
  only visible text with mapped selection offsets, and **copy, cut, find, and undo operate on the
  full `TextEdit::text`**.
- `crates/rune-edit/src/display_map/edit.rs:207-241` — `concealed()`, `set_concealed()`,
  `with_concealed()`, `clear_concealed()`; `display_map/edit.rs:491-501` — `model_index_start/
  nearest`.
- Unit tests in `crates/rune-edit/src/display_map/tests.rs`:
  - `:119-139` — static concealed markers are skipped in one step `[0,3,6,7,7]`.
  - `:142-159` — caret at boundaries and typing at line end; programmatic caret inside a concealed
    range snaps out.
  - `:184-201` — Backspace/Delete at concealed boundaries delete the whole concealed byte range
    atomically and undo restores it (semantics are "delete hidden syntax as a unit", not rich-text
    semantic editing).
  - `:204-215` — copy/selection preserve the full model incl. hidden markers (`a**bold**c`).
  - `:218-230` — IME preedit shifts concealed ranges/spans correctly.
  - `:233-258` — hidden newlines/lines omit hidden blocks for folded code.
- Prototype empirically confirms the doc/test contract: static conceal steps over markers, but
  the WYSIWYG requirement to **reveal markers for the active element** requires un-concealing them,
  after which arrow navigation lands inside the marker bytes (`[0, 3, 4, 5, 7]` observed). There is
  no built-in marker-aware caret/selection/delete model for active-element reveal.
- Headless TextArea `El::conceal` path maps through `crates/rune-el/src/el/text/pills.rs:407-441`
  and `crates/rune-edit/src/display.rs`; it is why text-only conceal works at all.

### 4.4 IME, undo, selection, clipboard, accessibility summary

| Capability | Rune support (pinned rev) | Prototype result / limit |
| --- | --- | --- |
| Hidden markers | `El::conceal` on `TextArea` (`spans.rs:65`, `display_map/edit.rs:220`) | Works for text runs; active reveal breaks conceal caret skipping; no Markdown-component equivalent |
| Caret mapping / hit-test | `Runtime::text_offset_at` / `text_at_in` (`elements.rs:300-329`, `TextHit` `text_hit.rs:8-32`); field hit→model via `Hit::from_display` (`selection/field_lines.rs:590-596,678-692`) | Works on TextArea model; on `Markdown` only rendered-text offset, no source offset/mapping |
| IME composition | `TextEdit::ime`/`Ime` (`ime.rs:1-30`, `input.rs:503`), `is_composing`/`finish_composition` (`ime.rs:385,430`), preedit maps (`display_map/tests.rs:218`) | Verified headless Preedit/commit on conceal field; Android IME device-unverified |
| Undo/redo | `TextEdit` history `undo`/`redo` (`history/edit.rs:443,455`), `undo_group` (`:416`), history preserves blocks/marks/spans (`tests.rs:784`) | Verified keyboard undo/redo on conceal source; no document-level structural Markdown history outside TextEdit |
| Selection/copy/paste/delete | `TextArea` standard field selection; `.on_input_copy` (`text_input/mod.rs:481-484`); conceal copy is full model (`spans.rs:52-54`, `display_map/tests.rs:204-215`) | Verified copy returns hidden-marker Markdown; paste+delete+undo work; rendered-text-copy requires custom mapping/override |
| Accessibility | `El::role/label/focusable`, TextArea labelled textbox, conceal exposes visible text with mapped offsets (`spans.rs:52-53`) | Verified a11y tree hides `**` while hidden, labelled textbox/buttons, preview Markdown roles; Markdown component has no per-inline editable a11y state/source selection |
| Built-in editor widget | `TextArea`/`TextInput`, rich blocks/marks; no contenteditable arbitrary El | Only single rich field; `App::on_ime` custom editor lacks layout/selection/undo/a11y engine |

## 5. Core block feasibility matrix

| Core block | Inline conceal `TextArea` attempt | Existing Rune `Markdown` preview | Verdict |
| --- | --- | --- | --- |
| Paragraph | Yes for text/emphasis/code spans; source markers hidden/revealed; IME/undo/autosave work | Rendered read-only; no edit/source map | Text-only feasible; not atop rendered Markdown |
| Heading | Partial: `Block::Heading` + hidden `# ` prefix; fixed heading sizes, no theme margins/font parity | Rendered heading role/size from `MarkdownStyle` | Not product-equivalent (theme typography differs; no Markdown-component editing) |
| List / todo | `Bullet`/`Numbered` levels 0–3; task-list markers not modeled (raw `- [ ]` stays visible) | Rendered list + checkbox role; read-only without toggle callback | Partial for bullets, **no task checkboxes** |
| Quote | Basic `Block::Quote` line bar; no nested/multi-paragraph quote layout parity | Rendered blockquote role/frame | Partial; not equivalent |
| Code block | `Block::Code` mono + background; fences hidden; no syntax highlighting unless app computes spans; enhanced metadata/line ranges/clip/title unsupported | Rendered highlighter, wrap/scroll controls, enhanced code pipeline in app `blocks.rs` | Basic only; **no syntax/enhanced/diff/Mermaid parity** |
| Table | **Unsupported**; raw pipes remain visible in `inline` screenshots | Rendered GFM table with row/cell roles; read-only | **Blocker** |
| Math | **Unsupported**; raw `$…$`/`$$…$$` remain; no source map to typeset output | Production renders via `rune_kit::math::Client`/Markdown; no inline edit API | **Blocker** |
| Image placeholder | **Unsupported** as block image; `Mark::Pill` is only an inline chip, not data-URL image/zoom/fallback | Rendered/missing-image fallback via app image hooks; read-only | **Blocker** |
| TOC (`[TOC]`) | **Unsupported**; raw `[TOC]` text in field | Standalone app `BlockKind::Toc` renders outline list (`src/blocks.rs:55-60`, `src/view.rs:420`), not plain Markdown component | **Blocker** for inline; app-level block fallback |
| Tabs / fold / enhanced code | Custom blocks parsed by `src/blocks.rs` (`BlockKind::Tabs/Fold/Code`); not representable in TextEdit rich blocks | Rendered via app `view.rs` custom block elements + fence hooks | Per spec whole-block source entry, not inline WYSIWYG |
| Cross-block caret/selection | Single `TextArea` spans text lines only; cannot enter/leave table/image/math/custom block widgets outside it | Markdown `selectable` only copies text; no caret/edit | **Blocker** |

## 6. Exact blockers

1. **No source↔rendered mapping or editing API on the standard Markdown renderer.** Product
   architecture requires standard Markdown rendered by Rune kit `Markdown`; that component only
   paints, and `text_at_in`/`on_inline_text`/`highlights`/`block_keys` do not expose an inverse
   render→source map or per-inline editing surface.
2. **Rich field model cannot represent required blocks.** `TextEdit`/`TextArea` rich
   `Block`/`Mark` sets exclude tables, task checkboxes, block images, math, TOC and custom
   fences; HTML-only import/export and no Markdown round-trip parser.
3. **Hidden-marker editing semantics are not sufficient.** Static conceal skips markers and copies
   the full model incl. markers; active-element reveal makes markers traversable/editable and
   breaks caret invariants (`[0,3,4,5,7]`); deleting at hidden boundaries deletes whole syntax
   ranges; no marker-aware selection/typing/IME boundary model exists.
4. **A custom-drawn editor via `App::on_ime`/`El::ime_cursor` is not a framework solution.** It
   provides only IME events/cursor placement; all Markdown parsing/rendering/layout/hit-test/
   selection/undo/clipboard/a11y would be custom work and clashes with the locked no-parser-rewrite
   and Rune-rendered-Markdown decisions.
5. **Theme/a11y/perf parity cannot be reached on these surfaces.** TextArea rich styling covers a
   small token subset (no table/math/image/task/checkbox/code-syntax parity), and full-document
   text re-layout per keystroke has no block virtualization or memoization equivalent.

## 7. Recommended next step (locked fallback + re-confirmation)

Per design Q12 A / spec fallback, **do not proceed to a full inline WYSIWYG implementation plan**.
Instead:

1. Update the shared spec/design decision record to FAIL this gate and adopt **block-level instant
   preview editing**:
   - Preview remains the default document surface.
   - Each rendered block stays rendered in place; tapping a block opens an **inline block source
     editor** for that block with live re-render (as prototyped in `Fallback` mode), never jumping
     to full-page source; tabs/fold/enhanced code/custom blocks keep the whole-block 「源码」 entry
     to Source editor at the block source range and return.
   - All edits flow through the single `EditingSession` source buffer and its debounce/failure/
     retry/navigation-block semantics (prototype verifies shared source + draft retention/retry).
   - Source editor and reading mode remain as specified; block caret/scroll restoration replaces
     full inline cross-block caret mapping.
2. **Re-confirm the reduced scope with the user** before creating the formal instant-preview
   implementation ticket(s), as required by the ticket.
3. Keep this prototype disposable; do not add its code or dependencies to production.

The fallback is feasible with existing primitives: `BlockView`/`view.rs` already split custom
blocks and render Markdown chunks, `TextArea` + `TextEdit` handle block source/IME/undo, and the
prototype demonstrated click→inline editor→live re-render→autosave with other blocks staying
rendered. The main implementation work is production-quality block splitting/ranges, session
source/undo synchronization across block editors, and headless acceptance tests.

## 8. Suggested paragraph for shared design/audit docs

> 即时预览编辑的前置完整行内 WYSIWYG 原型 gate 结论为 **FAIL**（2026-12-26，独立原型位于
> `prototypes/wysiwyg/`，报告见 `docs/research/wysiwyg-prototype.md`）。实测证明 Rune kit 的
> `Markdown` 仅支持只读渲染，没有行内编辑或渲染文本↔源码偏移映射；`TextArea` + `El::conceal`
> 能实现纯文本级的隐藏标记、IME、撤销/重做、选区与自动保存联动，但其富文本块模型缺少表格、
> 任务复选框、块图片、数学、TOC 与自定义块，且动态显示活动标记会破坏隐藏标记的光标步进语义
> （原型测试记录 `[0,3,4,5,7]` 与复制携带隐藏标记）。因此按锁定退路改为**块级即时编辑**：
> 预览页块保持渲染，点击块打开该块内联源码编辑器并实时重渲染、其他块保持渲染且不跳整页源码，
> 仍共用 `EditingSession` 自动保存/失败保留草稿语义；该范围调整需与用户重新确认后再创建正式
> 实现工单。原型为可丢弃产物，未改动生产 `src/`/`tests/`/依赖。

## 9. Caveats / UNVERIFIED

- Performance figures above are **debug/unoptimized** on this aarch64 Linux host (though Rune
  uses CPU paint; not an Android device). Fallback prototype re-renders every block each frame;
  production should memoize inactive blocks. Treat numbers as relative prototype evidence only.
- Math background rendering was not captured in headless virtual-time snapshots; prototype math
  stays source fallback. Android real IME/font/touch behavior, SAF, and device performance remain
  UNVERIFIED per spec.
- Prototype uses only 4 palettes (light/dark/extreme/partial-low-contrast), not the full 37-theme
  catalog or 148 golden PNG baseline; partial palette intentionally tests low-contrast custom-theme
  behavior without enforcing contrast audits.
- Prototype parser handles a small Markdown subset to probe TextArea conceal; it is disposable,
  has no production tests/dependencies, and is not a reusable parsing layer.
