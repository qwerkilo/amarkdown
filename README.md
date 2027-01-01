# AMarkdown

[English](README.md) | [简体中文](README.zh-CN.md)

An Android-first, single-file Markdown editor and viewer built with Rust + Rune. Notes live as
plain `.md` files in a folder you own; images are embedded as data URLs so one file travels whole.

## Status

Tickets 01–15 plus the P1/P2/P3/P4 navigation, writing, file-management, settings and sharing milestones, the theme-selection/motion tickets 03–09, the ticket 10 block-level instant preview slice, the ticket 11 instant-preview structure/format/slash writing tools (resolved after two-axis review fixes), the ticket 12 core extension blocks (table/math/image/TOC, resolved after two-axis review fixes), the ticket 13 instant-preview find & replace (resolved after two-axis review fixes), the ticket 14 custom-block whole-source entry (resolved after two-axis review fixes; initial implementation merged at `8b5ce90`, review fixes on `fix/14-review` merged here) and the ticket 15 full theme × instant-preview integration closeout are implemented (tickets 01–15 are all resolved; ticket 15 verified the 208 theme golden baselines unchanged and added four cross-slice regression tests):

- **Library & navigation**: full-screen 「我的笔记」 library grouped by folder into 书房 cards,
  virtualized list for large folders, current-file accent border + check dot, scroll restoration,
  empty/unreadable states, non-blocking banners, and autosave status beside the path pill.
- **Multi-directory browsing**: persisted authorized roots (SAF tree URIs on Android, legacy
  `tree_uri` migration) with one active directory driving the whole library (tree/search/CRUD
  unchanged and isolated per root); the path pill (`设备 · 我的笔记`, same visible text/geometry)
  is an accessible button and the settings sheet adds a 「目录」 entry beside 「主题」, both opening
  a 书房 `StudySheet` directory manager listing roots with 「当前」 marker, 「切换」, 「移除」,
  「添加目录」 and the 「仅移除授权，不删除文件」 note. Adding/selecting a root makes it active
  (retaining others), picker cancel/error preserves state, switching reloads the listing and
  clears search/expanded/open-error/current-document state, removing an inactive root refreshes
  the open manager, removing the active root switches to a remaining root or returns to the gate
  (files never deleted), and a revoked active root keeps the gate's manager reachable via
  settings/路径胶囊 so another stored root can be selected or the revoked root removed. Host
  `LocalDir` stays a single non-removable root. Tests: `tests/headless_directories.rs` (8,
  including ticket-15 active-root instant-preview inline-edit isolation),
  `tests/saf_protocol.rs` multi-root/revision (+2), `tests/wire_protocol.rs` Kotlin/JNI method
  consistency (+1); real-device add/switch/remove, persistence, migration and revoked-root
  recovery remain **UNVERIFIED** (`docs/android-saf-manual-verification.md` §21).
- **Rune preview**: CommonMark + GFM tables, syntax-highlighted code, built-in diff/Mermaid
  fences, native Rune math (`math` feature: inline `$…$`/`\(…\)`, display `$$…$$`/`\[…\]`
  and `math`/`latex` fences, rendered off-thread with source fallback), selectable text,
  full-width 20pt-radius images with a themed hairline border, and missing/corrupt image
  fallbacks.
- **Upstream AutumnMark extension syntax**: content tabs delimited by `<!-- tabs -->` /
  `<!-- /tabs -->` with any-level ATX `| label` headings (escaped `\|` allowed), preamble
  Markdown, fenced-code/quote/list-safe heading scanning and nested-group degradation to
  Markdown; fold blocks `<!-- fold -->` (collapsed) / `<!-- fold open -->` (expanded) /
  `<!-- /fold -->` with ATX or standalone bold summaries and per-block state; enhanced code
  fences with `title="…"`, `{N-M,...}` line ranges (clamped/merged) and `max-lines=N|none`
  (clipped preview with 展开/收起 toggle). Old `tabs`/`fold` fences, unrecognised/malformed
  metadata and unclosed groups degrade to ordinary fenced code or Markdown.
- **Instant preview editor (tickets 10–11)**: the preview screen is the default
  block-level instant preview editor (`src/instant.rs`). Top-level standard Markdown blocks
  (heading, paragraph, list/task list, quote, fenced/indented code, plus table/math/image/
  thematic-break/HTML scanner handling and safe fallback for unknown content) stay rendered as
  clickable focused `article` blocks with no source markers; clicking one opens an inline source
  card in that block's place showing only that block's Markdown (`块 Markdown 源码`) with a live
  re-render, 完成, and selection/delete/copy/paste/IME composition/undo/redo backed by the shared
  `EditingSession` buffer, undo history, debounced autosave, failed-save draft retention/retry and
  navigation blocking. Inactive text remains selectable/copyable (drag selection does not open the
  editor; taps open the block), cross-block reference definitions resolve across per-block render
  context, and inactive blocks are memoized/retained without rebuild or clipping while another block
  is edited. Ticket 11 (resolved) adds active-block structure and writing tools: one Enter in a
  normal paragraph inserts a soft line break inside the same paragraph block, while a blank line
  (Enter twice / an empty line) splits a separate paragraph block; Enter on list/ordered/task
  lines continues the next marker (preserving `*`/`+`/`-` and ordered task markers, incrementing
  ordered numbers and resetting task checkboxes), and Enter on an empty item exits the list into a
  new paragraph context; inside fenced/indented code, math, HTML and other literal blocks Enter
  stays a plain newline and Backspace deletes one character; typing Markdown quick prefixes (`# `,
  `- `, `> `, fences) re-parses/re-renders into the new block kind live; Backspace after a full
  block prefix (including required trailing whitespace for list/task markers) removes the whole
  marker (preserving indentation), and CRLF documents keep CRLF on all structure insertions. The
  active card embeds the same 11-action selection format toolbar and a `/` trigger opening the same
  grouped scrollable 12-command slash palette (including 嵌入图片 through the existing picker seam;
  standard snippets apply to the active source selection/caret or create new blocks, while
  tabs/fold/enhanced-code commands create rendered custom blocks and close the inline editor even
  when trailing text follows, preserving that text; pending IME composition is committed before
  format/slash actions). Structure, format and slash edits share pure
  `format.rs`/`palette.rs` logic, a shared list-prefix grammar with `blocks.rs`, `strings.rs` copy
  and `EditingSession` undo/redo, autosave, failure draft retention, retry and navigation blocking;
  reading mode and idle preview hide all active tools. Non-active blocks stay rendered without source markers; custom tabs/fold/enhanced-code
  blocks keep their upstream interactive rendering (tab switching, fold expand/collapse, code
  max-lines expand/collapse, theme/font scaling) and are not inline editable (ticket 12 implements
  the core extension-block depth below; ticket 11 adds structure/format/slash tools; ticket 13 adds
  instant-preview find/replace). Ticket 13 (resolved after two-axis review fixes) puts a focusable
  「查找」 round button in the preview top bar between 「阅读」 and 「大纲」 and reuses the shared
  inline find/replace panel and `FindSession` (literal Unicode full-case-fold matching via
  `rune_kit::search::Fold` or `Aa` exact mode, current/total or 「无匹配」 status, previous/next,
  replace/replace-all, close/Esc, Enter/Shift+Enter wrap-around, selection prefill and retained
  document query). A match in a standard block (including table/math/image/`[TOC]`) scrolls that
  block into view, activates its inline editor and selects the match text; matches in custom
  tabs/fold/enhanced-code blocks close the standard inline editor and scroll to the custom block
  without stalling, while replacement still writes through the shared session and live re-renders
  fold/tabs blocks. Replace-current remaps the active block/selection using only the replaced
  match's edit delta (keeping the caret at the replacement end when that match is in the active
  block, and preserving an unrelated active block when the match is elsewhere); replace-all remaps
  the active block/selection through the full batch, re-parses matched blocks' kinds live
  (including cross-block replace-all) without jumping to the full-page source, and remaps a
  custom-block source anchor when no standard block is active (`EditingSession::replace_ranges`
  records the batch as one shared undoable step). Zero/empty queries leave the document and active
  block untouched; save failure keeps the draft, retries and navigation blocking; reading mode
  hides the entry and stays read-only; switching Source/preview/reading closes the panel while
  retaining query/replacement/case and returning to the library or switching notes resets it. The
  panel sits below the pinned preview top bar and above the preview scroll region, shrinking the
  content budget for 390×844 / 360×640, safe areas and software keyboards without clipping the
  active inline editor.
  Ticket 12 brings the core extension blocks into the same block
  model: GFM tables render inactive and open their Markdown table source inline for live re-render
  and write-back; inline and display math render through the existing async math client (failed
  renders keep source fallback, while unready math shows source through the math client's default
  behavior) and open their block source to edit TeX live;
  standalone image blocks render embedded single-file data-URL images or alt placeholders and open
  their Markdown image syntax, with the existing embed picker flow replacing an active image block
  and preserving sanitized filename/default alt behavior; and `[TOC]` is a standard editable block
  whose inactive form keeps the clickable nested heading list (links still jump) plus a visible
  编辑目录 entry and blank-area tap that open its inline `[TOC]` source editor, refresh from outline
  changes, keep the zero-height no-heading empty state operable, render a live TOC while active,
  and hide the edit entry in reading mode. Since ticket 14 each custom block also has a compact focusable visible 「源码」
  button with a distinct accessible name per block (`源码：{kind} {ordinal}`): clicking it opens
  the existing full-page Source editor with that custom block's exact source byte range selected
  and its caret/scroll revealed, never opening the standard inline block editor; returning to
  instant preview restores the same document, unsaved draft, active inline block (if any),
  scroll position and keyboard focus on the custom block's 源码 button (source edits remap ranges
  through the document diff; a pending IME/local edit committed before the click resolves the
  clicked block's post-commit bytes, and deleted/moved targets fall back deterministically to the
  nearest remaining custom source button or ordinary source-position restore). Reading mode hides
  all 源码 entry buttons while custom blocks stay rendered. The preview top bar is
  `返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享`; 源码 opens the existing full-page Source editor preserving the
  active block selection or block offset and scrolling the same block on return (clamped to the
  nearest block at either end); 阅读 remains read-only and hides all editing entry points/overlays.
  New notes open in instant preview with an empty inline block editor focused;
  appearance/theme switches keep the active block, focus, inline text and pending draft. The preview
  top bar is pinned above the scrolling content in the retained tree with explicit `tab_index`
  values so Tab order remains visual (avoiding a Rune retained-drop bug with five top-bar controls
  over custom blocks). Tests: `tests/headless_instant_writing.rs` (17; 15 ticket-11 plus 2
  test-quality follow-up tests for CRLF+BOM format/slash undo/redo and corrupt clipboard paste),
  `tests/headless_instant_preview.rs` (33: 29 including 10 ticket-14 custom-block source-entry
  tests, plus 4 test-quality follow-up tests for pending copy/share, revoke during pending autosave,
  and deleted-note cleanup; 4 of the ticket-14 cases plus 1 `tests/headless_code_blocks.rs` test
  and 2 `src/blocks.rs` range unit tests were added by the two-axis review fixes),
  `tests/headless_instant_core_blocks.rs` (11: 6 ticket-12 tests for table inline source/live
  re-render/write-back, inline and display math TeX editing plus failed-math source fallback,
  data-URL image/placeholder rendering with embed-flow replacement and alt/filename behavior,
  TOC nested jump/edit entry/blank tap/source edit/outline refresh/empty editable state/reading
  hidden entry, and active core-block editor geometry/a11y at 390×844 and 360×640 across all
  three font sizes; plus 5 review-fix regressions for active TOC trailing-newline mount/focus/live
  TOC, TOC source retargeting to lowercase/paragraph, clipboard image replacement with default
  alt, TOC failed-save draft/retry/navigation blocking, and long virtualized-document TOC/table
  editing),
  `tests/headless_instant_find.rs` (16: preview find open/input/Enter/Shift+Enter/Esc/selection
  prefill, Unicode folding and `Aa` exact matching across Chinese/accented/ß cases, core and
  custom block location/replacement, replace-current/replace-all live re-render with disk
  write-back and shared undo/redo, cross-block replace-all re-parsing block kinds live without
  full-page source, replace-current offset remapping only the replaced match across blocks and
  wrap-around, custom-block replace-all anchor remap into Source, IME/pending-edit settle before
  opening the panel, keyboard Tab order/activation and no-active-block Esc focus return,
  replace-current and custom-block failed-save draft/retry/navigation blocking, CRLF/BOM/whitespace
  byte fidelity, reading/mode-switch/back/note-switch reset rules, virtualized long-document
  cross-block scrolling, and 390×844/360×640 safe-area/keyboard geometry plus light/dark a11y),
  `tests/headless_code_blocks.rs` (17), `tests/headless_theme.rs` (20 including the all-52-theme
  plus custom-theme × three-font-size × two-viewport core-block geometry/a11y matrix and the
  52-preset find-panel geometry/token/a11y matrix),
  `tests/headless_theme_instant_integration.rs` (3 ticket-15 cross-slice regressions: pending
  inline IME into outline/stats/TOC jump, theme picker from active inline draft, and system back
  inline flush/failed-save navigation block),
  `src/instant.rs` unit tests (16) and `src/blocks.rs` unit
  tests (10; 8 from ticket 11 including the shared list-prefix grammar + 2 ticket-14 range tests);
  ticket 10 refreshed 104 baselines (`preview`/`blocks`: 4 Study root + 100 upstream each) and 104
  `library`/`edit-palette` stayed byte-identical; ticket 14 refreshes only the 52 `blocks.png`
  baselines (2 Study root + 50 upstream) for the new per-block 源码 buttons while the other 156 PNGs
  stay byte-identical; ticket 11 changed no default static scene so all 208 baselines remain
  byte-identical. Static test counts: ticket 14 initial 424, ticket 14 review branch 431, ticket 11
  initial branch 431, ticket 11 review-fix merged tree 444, merged tree with ticket 14 review
  fixes 451, first-run folder-gate theme entry fix 452, document-topbar direct theme entry fix 453, fixed-appearance theme-card selection fix 455, test-quality follow-up tickets 01–05 +13 to **468** (see audit §37–§40), Android system back routing +4 `headless_back_gesture` to **472**, and external file-manager open/edit +12 `headless_external_open` acceptance + 2 `wire_protocol` checks to 482, and external file-manager open/edit +12 `headless_external_open` acceptance + 2 `wire_protocol` checks to **496** (see audit §41–§42); ticket 12 core extension blocks added 6 `headless_instant_core_blocks` acceptance tests + 1 `headless_theme` all-52-theme/custom-theme/font-size matrix test (497→504), and its two-axis review fixes added 5 more `headless_instant_core_blocks` regression tests (504→509) with all 208 golden PNGs still byte-identical (audit §47); ticket 13 added 9 `headless_instant_find` acceptance tests (509→**518**) and refreshed only the 104 `preview`/`blocks` golden PNGs for the new preview 「查找」 button and top-bar action spacing (104 `library`/`edit-palette` PNGs byte-identical; audit §48); ticket 13's two-axis review fixes added 7 `headless_instant_find` regression tests plus 1 `headless_theme` 52-preset find-panel matrix test (518→**526**) while keeping all 208 golden PNGs byte-identical; ticket 15's final integration added 3 `headless_theme_instant_integration` + 1 `headless_directories` cross-slice regression tests (526→**530**) and verified all 208 golden PNGs remain byte-identical, with no production source changes (audit §49). Android touch/IME/performance/file-manager/multi-root/core-block/find-replace behavior remain UNVERIFIED (manual checklists §17/§18/§19/§20/§23/§24/§25).
- **Android file-manager open/edit**: `MainActivity` (singleTop) handles `ACTION_VIEW`/`ACTION_EDIT`
  intent filters for `text/markdown`, `text/x-markdown`, and `text/plain` constrained to
  `.md`/`.markdown` pathPatterns over `content`/`file` schemes; `ExternalFileBridge.kt` reads a
  bounded 32 MiB URI/display name on a background thread, best-effort persists granted URI
  permission, and exposes one-shot pending open + active-URI write-back/clear over JNI. Rust's
  `src/external.rs` `ExternalDocuments` seam routes external documents through the same
  `EditingSession` (instant/source edit, autosave debounce, draft retention/retry, find, outline,
  stats, reading), flushing any current draft first and showing non-blocking failure alerts without
  adding library rows/search or touching folder authorization; back flushes to the external URI,
  clears the active URI and returns to the library (or folder gate when no folder is authorized).
  Writes are provider-controlled best-effort non-atomic stream replacements; real-device behavior
  remains **UNVERIFIED** (manual checklist §20).
- **Editor & autosave**: instant-preview inline block editing (with active-block format toolbar and
  slash tools) ↔ full-page Source editor (preview top bar 「源码」; edit screen 「预览」 FAB),
  monospace `TextArea` (Enter inserts newline or continues lists in instant preview),
  ~600 ms debounced writes, background/focus/close flush, serialized latest-wins writes,
  non-truncating temp+fsync+rename local writer, 「保存失败」 + retry, and failed saves block
  navigation so in-memory edits are never discarded.
- **Reading & navigation (P1)**: document outline sheet opened from 「大纲」 in preview/edit top
  bars — top-level ATX + Setext headings (code/comments/quotes/lists/tabs/fold/link-reference
  definitions excluded), inline-cleaned plain text that preserves literal `_`/`*` and resolves
  reference/autolink syntax, stable content-derived heading anchors, level indentation, stats
  summary, empty 「没有标题」 state, scrim/close/Esc dismissal, preview scroll
  (`Markdown::block_keys`) and editor caret/focus jumps; table of contents blocks
  (`[TOC]`) render a genuinely nested list/listitem tree by heading level with clickable heading
  jumps (literal in edit source, skipped levels handled gracefully), and in instant preview are a
  standard editable block with a visible 编辑目录 entry/blank-area tap that opens the inline
  `[TOC]` source editor, refreshes from outline changes, stays operable in the no-heading
  zero-height empty state, and hides its edit entry in reading mode; Source-editor and
  instant-preview shared find session (literal non-overlapping Unicode full-case-fold matching
  via Rune kit `search::Fold`, `Aa` exact mode, current/total or 「无匹配」 status,
  Enter/Shift+Enter/next/prev wrap-around, selection prefill, replace current/all through the
  autosave path with draft-safe failures and shared undo, preview match activation/selection or
  custom-block scroll, preview panel reflow keeping the active inline editor inside its card and
  viewport above keyboards/safe areas, panel closed but state retained across Source/preview/
  reading switches, document-scoped state reset on note switch/return to library); document statistics (CJK-aware 字数,
  characters with/without whitespace, paragraphs) in the outline sheet and ` · N 字` in the
  preview meta row.
- **Writing tools (P2)**: an always-visible, horizontally scrollable 11-action selection format
  toolbar directly below the edit top bar (bold, italic, strikethrough, inline code, inline math,
  link, heading, quote, bullet/ordered/task lists) driven by pure UTF-8-safe wrap/toggle/block
  transforms in `src/format.rs` through the editing session (undo history, debounced autosave,
  draft-safe save failures, focus back in the editor, layout budget reflow at 390×844 and
  360×640 with the find panel open or closed; block prefixes inserted/removed after leading
  indentation preserving indentation and CRLF, blank lines skipped in mixed selections, and
  asterisk marker pairing follows CommonMark emphasis layers); the slash palette expanded to 12
  commands in two scrollable groups (上游块 four upstream commands + 标准 Markdown eight new
  Markdown templates: unordered/ordered/task lists, quote, table, divider, math block, Mermaid
  diagram; 248pt bubble scrolls above the FAB and software keyboard; group titles are accessible
  headings, the group divider is a separator, and right-hand hints show real Markdown/upstream
  tokens such as `- `, `1. `, `- [ ] `, `> `, `| --- |`, `---`, `$$`, `mermaid`); and preview
  **reading mode** from the new 「阅读」 top-bar button that hides the top bar, preview meta row and
  editing entry points (including the inline block editor; closing any open overlay and notice)
  while keeping document content, links, task checkboxes and images interactive, exits via the floating 「退出阅读」 button (click or focused
  Return) or Escape, and resets on opening a note, returning to the library or entering edit.
- **File management (P3)**: recursive 书房 folder tree with default-expanded top-level folders,
  on-demand nested folder loading with inline error/retry, direct `N 个文件` counts, empty-folder
  copy and 16pt depth indentation while staying virtualized for large nested trees; a real folder
  named `根目录` stays distinct from the virtual root group via path-qualified accessible names and
  independent keys; library search under the path row (`搜索笔记` / `清除搜索`) filtering note
  names or `/` relative paths live with Rune kit `search::Fold` Unicode case folding (Chinese
  exact), recursive loading of unloaded folders (per-directory errors never block siblings and
  recover on retry), path-sorted virtualized result cards with relative folder metadata,
  `N 个匹配` / `没有匹配的笔记` status, a hidden non-interactive search layer off the library,
  persistence across open/back and clearing on authorization changes; header primary `新建` button
  plus per-row `操作：{name}` menus opening `Dialog` menus/form dialogs for creating 0-byte notes
  (opens the default instant preview with an empty inline block editor focused since ticket 10),
  creating folders, renaming notes/folders and recursive delete with
  confirmation (button Return works) and inline validation/conflict/permission errors (`Straße` and
  `STRASSE` conflict through the shared Unicode fold, provider `AlreadyExists` remains
  authoritative; dialogs stay above the soft-keyboard inset); current open document follows rename
  of its note/ancestor folder and clears derived state (blocks/fold/tabs/outline/stats/find/image/
  reading) when deleted; `FileProvider` gains exclusive `create_file`/`create_dir`,
  atomic non-overwriting `rename` (`renameat2(RENAME_NOREPLACE)`) and recursive `delete` across
  `LocalDir`, `SafProvider` (new Kotlin `SafBridge` JNI methods + `already_exists` wire literal,
  fresh cache on foreground/list/error/mutation, provider auto-rename cleanup/restore) and
  `NotesRoot`, with `write` remaining replace-only (atomic temp + `renameat2(RENAME_EXCHANGE)` +
  dev/ino verification, never resurrecting a deleted target or clobbering an externally replaced
  one). Device SAF create/rename/delete flows are **unverified** (see
  `docs/android-saf-manual-verification.md`).
- **Settings & share (P4)**: a round 「设置」 gear in the library header and folder gates opens a scrollable 书房
  `Dialog` (persistent base layer across screens like the search field) with appearance radios
  (`跟随系统` / `浅色` / `深色`, default follow system, forced modes override live system changes on
  every surface including the dialog and notices), document font radios (`标准` / `大` / `特大` at
  1.0 / 1.15 / 1.30 applying to preview content and source editor text while UI chrome stays
  fixed; Markdown body/headings/tables/quotes/code, enhanced code blocks and their 展开/收起 toggle,
  tabs, folds, `[TOC]` and inline/display math scale) and a `code_block wrap` switch
  (`代码块自动换行`, default on; wraps built-in Markdown fences and enhanced code blocks, off
  scrolls only those code blocks horizontally inside their cards while tables, quotes and diff
  fences keep their constrained layout, editor source always wraps). Settings live behind a
  `SettingsStore` seam with per-field fallback on malformed/missing/blank values and non-blocking
  write failures; host default is `MemorySettings`, Android persists to private
  `amarkdown_settings` SharedPreferences via `SettingsBridge` (identity-checked
  `bind`/`unbind`). The settings panel also has a 「主题」 entry opening an independent 书房
  `StudySheet` theme selector grouped by light/dark categories: cards list all 52 built-in
  presets (18 light + 32 dark upstream plus the two 书房 defaults; custom presets after built-ins)
  and each shows the preset name, a 13-colour palette swatch strip and a check mark for the
  current slot selection; clicking a card writes that category's slot (defaults 书房浅色 /
  书房深色) and closes back to settings with focus return. If the chosen category differs from
  the currently effective appearance (for example fixed light and a dark card), the card
  switches the appearance mode to that category (fixed dark/light) and persists it so the theme
  applies immediately across every surface; choosing the already active category keeps the
  existing mode, including follow-system. The preview and edit
  top bars also expose a direct 「主题」 round button that opens the same grouped selector without
  the settings dialog; selecting a card or dismissing returns focus to that button. The theme selector
  also exposes custom-theme actions `从当前主题复制` (inherits the active theme's category and
  starts from its palette/syntax) and `新建空白` (choose light/dark); custom theme cards add
  edit/delete affordances while built-in cards expose none (copy only). The `主题编辑器`
  `StudySheet` edits the name, the 13 `StudyPalette` semantic colours and all 17 syntax colours
  with opaque `#rrggbb` / required-field / trimmed-name / no-control / ≤64-char / same-category
  unique-name validation (Unicode `Fold`, built-in names reserved), inline `role=alert` errors
  that never partially save, a `恢复默认` reset to the opening base, a fixed live sample card
  (heading, body, muted text, accent button, link, list, code block and border) that follows
  typed colours immediately, and live non-blocking text/border contrast warnings (saved/applied
  themes may still be low-contrast by choice). Saving adds/updates the versioned custom
  collection without changing slot selection unless the edited id is already selected; applying
  a custom card writes its category slot; renaming keeps the stable id; deleting confirms first
  and falls back the affected selected slot(s) to the matching 书房 preset. Persisted theme
  slots, the versioned custom-theme JSON collection and theme motion settings (Gentle default,
  three protections enabled and the optional large-file disable switch default off) live beside the
  existing settings with per-field fallback to 书房 light/dark, an empty custom collection and
  default motion; unknown/wrong-category/missing/removed upstream or custom slots fall back to
  the matching 书房 preset; failed theme writes keep the in-memory collection/slot and show a
  non-blocking 《设置写入失败，主题已在当前会话中生效。》 alert.
  Preview (`返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享`) and edit
  (`返回 / 查找 / 大纲 / 主题 / 分享`) top bars open a `分享文档` sheet naming the file with
  `复制 Markdown` (real clipboard via Rune `Tx::copy_then`, latest in-memory source including
  unsaved edits, 2s `已复制 Markdown` / `无法复制 Markdown` bottom-anchored non-blocking toasts)
  and `分享 Markdown` through a `Sharer` seam (host unavailable default, Android `ACTION_SEND`
  chooser via `ShareBridge`, 2s `无法打开系统分享` alert on failure). Toasts sit in the bottom
  safe-area/keyboard clearance band, clear of the card/editor and bottom-right action buttons, do
  not reserve layout height, auto-dismiss after 2s via poll/wake, and are cleared/hidden in
  preview reading mode; copy/share never mutate source, disk, scroll or autosave state.
- **Slash palette**: typing `/` in the Source editor or an active instant-preview block (or tapping
  the round `/` button) opens the scrollable 12-command 书房 bubble in 「上游块」/「标准 Markdown」
  groups; inserts standard templates at the caret or active block selection, closes and refocuses
  the editor, while 「嵌入图片」 still starts the image picker and writes into the active block
  source (or the Source editor caret).
- **Image embedding**: gallery picker / clipboard paste, re-encode to JPEG ≤ 2,000,000 bytes,
  embedded as a single-file `![alt](data:image/jpeg;base64,…)`; distinct error copy for picker
  launch vs read failure vs oversize input vs corrupt image. Image work runs off the UI thread.
- **Android shell & SAF bridge**: thin Kotlin `MainActivity` / `SafBridge` / `ImageBridge` /
  `SettingsBridge` / `ShareBridge` over JNI (documented in `docs/android-wire-protocol.md`);
  persisted multi-root list/active tree URI (`roots_json`/`active_root_uri`/`roots_revision`,
  legacy `tree_uri` migration, display-name resolution with readable fallback), `rootsJson`/
  `rootsRevision`/`selectRoot`/`removeRoot` JNI methods, optional SAF columns tolerated, bounded
  reads, cached doc-id resolutions, best-effort non-truncating SAF write, exclusive create
  file/folder, same-parent non-overwriting rename and recursive delete (cache/reachability
  refreshed on changes, root switches and errors), folder errors surfaced on the gate,
  lifecycle-driven authorization sync (no timer poll), background picker byte read,
  single-document theme-file open/save
  (`ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT`, 64 KiB cap, no storage permissions; request
  codes `0x5242`/`0x5243`), private SharedPreferences settings persistence and system
  share chooser launch. **Real-device flows remain unverified in this environment** — see
  `docs/android-saf-manual-verification.md`.
- **Theme, language, offline**: the theme preset model (`ThemeCategory` / `ThemePreset`,
  `ThemeSyntaxPalette`, `CustomTheme` collection) resolves one per-frame `StudyTheme` from the
  active light/dark theme slot, effective appearance and document font size; every surface reads
  that same theme. The built-in catalog now ships **52 category-scoped presets**: the two 书房
  presets (浅色 / 深色, still the defaults for follow-system / forced light / forced dark) plus
  all 50 upstream themes (18 light + 32 dark: the 35 original static themes plus the 15 featured
  themes added under the user-approved 2026-12-28 scope; exact upstream IDs and display names
  such as GitBook Teal / 松风明月 / 暮紫日记 / 海棠花笺 / Cadmium Dark / Synthwave '84 / 晓月写轮,
  names centralized in `src/strings.rs`). `src/theme_builtin.rs` fixes each preset's 13 semantic
  `StudyPalette` and 17 `ThemeSyntaxPalette` colours from the pinned AutumnMark commit
  `ec9524d7129e63b2e72bd43de3f031aa2a4ce85e`; the deterministic mapping, MIT attribution and
  every minimal contrast deviation are recorded in
  `docs/research/upstream-theme-palettes.md` (50×30 upstream colours; 430 total recorded token
  adjustments = 388 for the original 35 + 42 for the 15 new featured themes). 书房 stays first in
  each category, custom themes follow built-ins, and all 52 built-in IDs (50 upstream + 2 书房 IDs)
  are reserved against custom IDs and theme files. Missing, malformed, unknown, removed or
  wrong-category slot/custom data falls back to the matching 书房 preset. All 52 presets are
  audited for palette/syntax contrast, palette-only element tokens, a11y and surfaces (library,
  preview/blocks/math/code/custom blocks, source editor, settings, theme selector, slash palette,
  share/outline sheets, notices, reading) at 390×844 and 360×640 picker geometry; appearance
  defaults to the system light/dark 书房 palette and can be forced light or dark in Settings;
  document font size (`标准` / `大` / `特大`) scales preview content and source editor text while
  UI chrome stays fixed, and preview code-block wrapping is configurable; all 52 presets × 4
  screens ship **208 theme golden PNGs** (`tests/snapshots/theme/`): the 8 default 书房 baselines
  stay byte-identical, the 140 prior upstream baselines remain at their paths (of which 2
  `violet-diary` rendered surfaces are intentionally updated for its new featured motion), and
  60 new upstream baselines (15 new featured themes × 4) live under
  `upstream/<category>/<preset-id>/<scene>.png`; rendered-tree/PNG audits cover 6,136 text /
  3,432 border regions (Study subset 236 / 132; ticket 12 historical 6,136 / 3,328 / 236 / 128;
  ticket 10 historical 5,980 / 3,172 / 230 / 122; ticket 09 historical 6,084 / 3,068 / 234 / 118)
  and verify rendered preset pixels
  (host/headless `AMARKDOWN_THEME_PRESET` selects a built-in preset for the snapshot harness
  only). Custom themes
  can be created/copied/edited/deleted in the theme selector/editor and imported/exported as
  versioned single-theme JSON files (`schema: "amarkdown-theme"`, `version: 1`, id, name,
  category, 13 semantic + 17 syntax opaque `#rrggbb` colours) through the single injected
  `ThemeFileIo` seam (host/headless fake in tests; Android SAF document pickers above): strict
  whole-file validation (unknown/missing/duplicate fields, types, schema/version, category,
  id/name shape, every colour, 64 KiB raw cap, invalid UTF-8) rejects with readable alerts and no
  partial changes; same-name same-category imports (Unicode case-fold, built-in names included)
  get deterministic `副本`/`副本 N` names and colliding ids allocate the next free `custom:N`
  without overwriting, imported themes join their category without changing the slot; export
  uses the current saved colours and a sanitized/unique/default `.json` suggested filename;
  success/failure notices are named `status`/`alert` rows cleared on selector/settings/screen
  lifecycle. Theme motion (`src/theme_motion.rs`, tickets 08/09) wires all **17 featured built-in
  themes** (`pine-ink`, `begonia-letter`, `airmail`, `sakura-breeze`, `moonlit-sakura`,
  `planetary-atlas`, `konoha-dawn`, `konoha-scroll`, `violet-diary`, `night-orbit`,
  `grand-theatre`, `celestial-planet`, `spiral-galaxy`, `akatsuki-night`, `spiral-night`,
  `zodiac-cosmos`, `akatsuki-moon`): rendered document surfaces (preview/blocks/reading, future
  instant preview) show one of 17 self-authored static SVG ornaments under
  `assets/theme-motion/` (16 new in ticket 09 are 1,519–2,275 bytes each plus the existing
  `title-branch.svg` at 1,228 bytes; 260×64 viewBox, 29,916 bytes total; project-original assets with no third-party attribution/licence
  or network dependency, upstream SVG not copied) plus, when the active plan allows, bounded
  30 fps Rune loops for Gentle title decoration or Full document-edge particles (2 haze + orbit +
  7 title petals; Full adds 24 edge particles + 4 edge haze) in palette-derived colours. The
  Settings sheet adds a motion section with Gentle/Full/Off radios and four default-on switches
  (respect system reduced motion, pause while typing 1.5 s after last input, pause when
  unfocused/background, disable for large files ≥64 KiB or ≥30,000 Unicode chars). Motion is
  renderer-driven with no app per-frame layout work and never mounts on library, source editor,
  settings, theme selector/thumbnails, reading chrome, study/non-featured/custom themes or
  other non-rendered surfaces; all 17 featured themes share the same generic loop runtime and
  per-theme ornament/palette (upstream CSS mask/clip-path/offset-path/SVG dash/canvas effects are
  approximated or omitted, recorded per theme in `docs/research/theme-motion-prototype.md` and
  audit §30). Missing/invalid per-field settings fall back to Gentle with all protections on;
  keys persist through the existing `SettingsBridge`. zh-CN copy centralized in
  `src/strings.rs`, accessibility labels/roles audited, no new network
  permissions/dependencies/calls, empty/long/multi-block/malformed fixtures covered.
- **Test quality & QA gates**: six-category test completion and layered gates (`docs/qa-process.md`):
  SAF listing filters invalid entry names (`src/saf.rs` + `tests/saf_protocol.rs`), `LocalDir`
  confines symlinks to its canonical root (`src/files.rs` + `tests/files_provider.rs`), Kotlin
  literals/caps are checked against Rust (`tests/wire_protocol.rs`), pure-logic boundaries are
  covered by module unit matrices, and headless acceptance covers permission revocation during
  pending autosave, `TooLarge` banners and UTF-8 BOM/mixed line-ending autosave fidelity. Optional
  quality commands: `scripts/coverage.sh` (24 core modules = 23 executable ≥80% lines + `wire.rs` N/A; `wire.rs` has no executable
  lines; ticket-06 measured expansion recorded in audit §38), `scripts/crap-gate.sh` + `quality/crap-baseline.json` and `scripts/mutants.sh` + manual
  mutation workflow. `scripts/check.sh` now also runs the Android target type-check. GitHub
  Actions workflows are **not executed locally**; real-device Android items remain **UNVERIFIED**.

## Layout

| Path | What it is |
| --- | --- |
| `src/main.rs` | Binary entry (`rune::run(app_spec())`); debug builds carry Rune's headless CLI. |
| `src/lib.rs` | Library exports and `rune::android_main!`. |
| `src/app.rs` | `State`: orchestrates `state.surface` and `state.instant` with the library/editing/find/image/theme-editor sessions, app settings/sharer seams and Rune math client; high-level navigation (open/back/edit/preview/reading/outline entries), block-level instant preview activation/commit/undo/redo and mode-switch selection/scroll restoration plus custom-block 源码 entry exact-range selection and return-state restoration, shared Source/instant-preview find/replace (preview match block/custom-block reveal, replacement batch remapping of active block/selection), and selection formatting, image-session effects, library-session outcome/effect application (relocating or clearing the open document, opening created notes in the default instant preview with an empty active block, returning to the library gate when authorization is not ready), custom theme draft open/save/delete/fallback + non-blocking write-failure notice, theme JSON import/export + pending platform result polling + status/alert notices, launchers, lifecycle/poll hooks, `app_spec()`/`app_with_state()`. Re-exports `Screen` from `surface`. |
| `src/surface.rs` | `AppSurface` (`Screen`, mutually exclusive outline/share/settings/palette/theme-selector overlays, the theme selector sheet above settings or directly from preview/edit, reading mode, `DocumentNotice`/`DocumentNoticeKind`/`NOTICE_SECONDS`, theme selector/editor transient notices and pending theme-file operation): narrow read API plus silent no-op screen-gated transitions (`show_library`/`open_document`/`enter_edit`/`show_preview`/`enter_reading`/`exit_reading`/`open_*`/`close_*`), notice deadline and `poll_notice`. |
| `src/sheet.rs` | `StudySheet` 书房 dialog layer shared by the outline, share, settings, theme selector/editor/delete confirmation and library forms (fit/fixed/max height clamped to available space, scrim, safe-area and keyboard padding, dismissal/focus return) and `app_root` composition mounting the persistent search field + settings gear base layers under every screen root. |
| `src/outline.rs` | `Outline` / `OutlineEntry`: top-level ATX/Setext heading extraction, inline-cleaned display text (literal `_`/`*`, links/references/autolinks), source offsets and stable content-derived preview anchor keys. |
| `src/find.rs` | `FindSession`: query/replacement `TextEdit` buffers, literal Unicode full-case-fold matching (`rune_kit::search::Fold`) or `Aa` exact matching, current/total match state, and find/replace commands returning `FindEffect`. |
| `src/format.rs` | `FormatAction` (11 toolbar actions) and pure `apply(source, selection, action) -> FormatEdit` UTF-8-safe wrap/toggle/link/block transformations plus toolbar-only line icons. |
| `src/icons.rs` | Shared line icons used by both the selection format toolbar and the slash palette. |
| `src/frame.rs` | `ScreenFrame` (window size, safe-area insets, keyboard-adjusted bottom inset, usable width/height) plus named fixed 书房 chrome metrics shared by screen builders and height budgets: top bars, FAB/notice slots and clearance, editor bars/hint/find-palette reserve, library header/search/gear placement. |
| `src/stats.rs` | `DocumentStats`: pure CJK-aware word, character (with/without whitespace) and paragraph statistics. |
| `src/library_session.rs` | `LibrarySession`: notes-root authorization, recursive tree with expansion/lazy-load cache, flattened rows, scroll/search/dialog state and error banners; pick/sync/reload/reconcile commands returning `LibraryOutcome`, tree/search/dialog commands returning `LibraryEffect` (created note, rename/delete effects), and `FileProvider` forwarding to the root. |
| `src/session.rs` | `EditingSession`: the open document, source buffer and autosave state; open/edit/debounce/flush/retry over the `FileProvider` seam only, shared `undo`/`redo`/`set_selection`, a discrete `replace_text_recorded` undo step for `replace_ranges` batches, and narrow `relocate` / `close` methods for library rename/delete and mode-switch positioning. |
| `src/image_session.rs` | `ImageSession`: image picker seam, background encode job with latest-wins replacement, pending state, zh-CN error copy and `ImageEffect` for app wiring. |
| `src/library.rs` | Recursive library tree model (`Library`, `Folder`, `Note`, `LibraryRow`), pure name/search helpers, shared header/state panels, virtualized tree/search lists, row menus, form/delete, settings dialog (「主题」 entry + Gentle/Full/Off motion radios and four protection switches), grouped light/dark theme selector with copy/new-blank, import and custom edit/export/delete affordances, fixed success/error notice row, theme editor sheet (live sample card, contrast warnings, inline validation, reset/save) and delete confirmation built on `StudySheet`, folder gate. |
| `src/view.rs` | Surface dispatch and default instant-preview screen: clickable `article` standard blocks, inline block editor card (source `TextArea` + live re-render + 完成) with shared undo/redo key routing, pinned top bar (`返回 / 源码 / 阅读 / 查找 / 大纲 / 主题 / 分享`) with explicit Tab order and direct theme selector entry, shared inline find/replace panel below the top bar/above the scrolling document with match-driven block activation/selection and custom-block scroll targets, meta row (category pill + path/size/字 count + autosave status), paper card, reading mode read-only whole-chunk rendering/chrome/exit FAB, tabs/fold/code blocks with per-block focusable 源码 entry buttons in instant preview (hidden in reading; preamble, scaled max-lines toggle, code-only wrap scroll frame off-mode), nested list/listitem `[TOC]` tree as a standard editable block with a visible 编辑目录 entry/blank tap and active live TOC re-render (reading hides the edit entry), shared outline/TOC row metrics and heading block keys, outline and share sheets built on `StudySheet`, bottom-anchored document notice toast, image frame hook. |
| `src/editor.rs` | Edit screen: top bar (返回/查找/大纲/主题/分享) with direct theme selector entry, horizontally scrollable 11-action format toolbar, shared inline find & replace panel (also mounted by instant preview) that reflows the source card/editor inside the window, shared panel buttons, source card/`TextArea`, scrollable slash popover, image error banner, `app_root` layer composition with share sheet and bottom toast hooks. |
| `src/blocks.rs` | `BlockView` (parsed blocks + exact `Block.range` source byte ranges + per-block tab/fold/code-expand view state, source-shape sync); fence-aware comment-delimited tabs/fold parsers (preamble, nesting/fallback), enhanced-code parser with range/max-lines metadata, top-level Markdown heading/TOC scanner and stateless `BlockKind::Toc` (whose source range excludes the line newline so it feeds the standard editable block model); new `instant_*` forwarding helpers let the instant-preview scanner reuse line classification without changing the parser. |
| `src/instant.rs` | Block-level instant preview state and scanner: `EditableBlock`/`InstantBlockKind`/`ActiveBlock`/`InstantPreview`/`RestoredPosition`, exact top-level standard Markdown block byte-range scanning (headings, paragraphs, lists/task lists, blockquotes, fenced/indented code, tables, math, images, standalone `[TOC]` as `InstantBlockKind::Toc`, rules, HTML comments, safe fallbacks), active-block inline `TextEdit` field model that commits minimal replacements into `EditingSession` (active image blocks can be replaced wholesale by the embed flow), shared undo/redo resync helpers and mode-switch offset clamping, plus custom-block source-entry return state that maps the custom block range and any previously active inline block/selection through Source edits back to preview scroll/focus targets. |
| `src/palette.rs` | Twelve slash commands in two groups (上游块 four + 标准 Markdown eight) with one metadata table per command, icons and vertically scrollable bubble view. |
| `src/settings.rs` | Settings model (`AppSettings`, `AppearanceMode`, `FontSize`, code wrapping, light/dark theme slots, custom-theme collection, `ThemeMotionSettings`/`ThemeMotionIntensity` keys and motion thresholds `MOTION_LARGE_FILE_BYTES=65,536` / `MOTION_LARGE_FILE_CHARS=30,000` / `MOTION_TYPING_PAUSE_SECONDS=1.5`), per-field parse/serialize fallback, `SettingsStore` seam with `MemorySettings`, and wire result mapping. |
| `src/share.rs` | Platform sharing seam (`Sharer`/`ShareError`, host `UnavailableSharer`) and wire result mapping. |
| `src/theme.rs` | `ThemeCategory`, `ThemePreset`/`ThemeSyntaxPalette`, `CustomTheme` + versioned custom-theme JSON collection, `ThemeOrnament` (17 featured ornament variants) / `ThemeFeaturedMotion`, fixed 52-preset order (书房 first per category, 50 upstream after = 18 light + 32 dark), slot resolution, `StudyPalette`/`study_kit`, opaque `#rrggbb` parsing/formatting, shared custom-theme name shape/Unicode-Fold uniqueness (`validate_custom_theme_name`), unique `副本` copy naming and custom id allocation, and `StudyTheme` (resolved palette, surface/editor Rune kit tokens, font-size-scaled editor/markdown tokens, `MarkdownStyle` and syntax theme built once per frame and consumed by every screen). |
| `src/theme_builtin.rs` | Fixed data table for the 50 upstream presets (35 original + 15 featured themes added in ticket 09; 17 carry `ornament: Some(ThemeOrnament)` motion descriptors; exact upstream IDs/categories, 13 semantic + 17 syntax `#rrggbb` colours, display names from `src/strings.rs`) derived from pinned AutumnMark snapshots; parsing/adjustment provenance lives in `docs/research/upstream-theme-palettes.md`. |
| `src/theme_editor.rs` | `ThemeEditorSession`/`ThemeEditorDraft`: blank/copy/edit name, 13 semantic + 17 syntax `TextEdit` buffers, category switch, base reset, validation errors, effective palette/syntax for the live sample card, and threshold-based text/border `ContrastWarnings` consumed by `library.rs`. |
| `src/theme_file.rs` | Versioned single-theme JSON file schema (`theme_file_to_json`/`parse_theme_file_bytes`, strict whole-file validation/errors, 64 KiB cap, duplicate/missing/unknown/type/colour/category/id/name checks), deterministic import preparation (unique `副本` name + free-ID allocation), sanitized/default/unique suggested export filename, injectable `ThemeFileIo` seam + host `UnavailableThemeFileIo`, SAF wire status mapping. |
| `src/theme_motion.rs` | Native lightweight theme motion runtime: pure plan (`Static`/`Frozen`/`Active` from intensity, four protections, surface, focus/visibility, cached large-file gate), `ThemeMotionRuntime` lifecycle/typing-deadline (1.5 s keyed wake resets on new input) and document byte/char cache, self-authored ornament SVG cache (`ImageCache`/`Pixels`), and renderer-driven preview decoration (static ornament + bounded 30 fps Rune `LoopSpec` petals/haze/orbit with `El::time_scale` freeze on the motion subtree only). |
| `assets/theme-motion/` | 17 self-authored decorative SVG ornaments (1,228 bytes `title-branch.svg` + 16 new ticket-09 files, 29,916 bytes total; 260×64 viewBox) used by the 17 featured built-in themes; provenance/sizes recorded in `docs/research/theme-motion-prototype.md` and `docs/amarkdown-audit.md` §30, no external network/licence dependency. |
| `src/files.rs` | `FileProvider` seam (list/read/replace-only write, exclusive `create_file`/`create_dir`, non-overwriting `rename`, recursive `delete`) + atomic `LocalDir` implementation (missing-target write refusal, host test-only `set_writable`). |
| `src/root.rs` | `NotesRoot`, folder authorization state and platform backend seam (`RootBackend`). |
| `src/saf.rs` | `SafBridge` protocol provider (`SafProvider`/`SafTransport`) with wire status/error mapping including `AlreadyExists` and create/rename/delete operations. |
| `src/android.rs` | Android-only JNI transport for `SafBridge` (tree + theme file open/save)/`ImageBridge`/`SettingsBridge`/`ShareBridge` (compiled only on Android). |
| `src/image_picker.rs` | Image picker seam, `PickOutcome`/`ImagePickError`, host `FileImagePicker`. |
| `src/images.rs` | Data-URL decoding cache and the re-encode-to-2 MB JPEG pipeline. |
| `src/wire.rs` | Shared Rust wire status/error constants mirrored by Kotlin `Wire.kt`. |
| `src/strings.rs` | Central zh-CN copy, shared error→reason mapping and metadata formatters. |
| `res/` | Android resources: adaptive launcher icon (`mipmap-anydpi-v26`, `drawable/ic_launcher_foreground.png`, `mipmap-xxxhdpi` legacy PNG, `values/colors.xml`). |
| `android/src/dev/amarkdown/` | Thin Kotlin shell: `MainActivity.kt`, `SafBridge.kt`, `ImageBridge.kt`, `SettingsBridge.kt` (SharedPreferences settings), `ShareBridge.kt` (system share chooser), `Wire.kt`. |
| `fixtures/` | Document-type corpus: preview, comment-delimited tabs, fold/fold-open, enhanced code (ranges, max-lines), malformed fallbacks, empty, multiple blocks, embedded/missing images. |
| `tests/headless_*.rs` | Acceptance suites driven through the single headless Rune app seam (plus intentional audit/unit checks), including P1 `headless_outline.rs`, `headless_find.rs`, `headless_stats.rs`, P2 `headless_format.rs`, `headless_reading.rs` (plus expanded `headless_palette.rs`), instant preview `headless_instant_preview.rs` (33 tests: 29 ticket-10/11/14 cases plus 4 test-quality follow-up tests `active_block_pending_text_and_ime_copy_share_latest_source_and_keep_editing`, `permission_revoked_during_instant_pending_autosave_preserves_draft_and_recovers`, `deleting_current_note_after_inline_edit_opens_clean_instant_preview`, `deleting_current_note_after_custom_source_entry_clears_return_and_selection`) and `headless_instant_writing.rs` (17 tests: ticket-11 active-block structure/11-action format toolbar/12-command slash incl. image/custom blocks, undo/redo, failure drafts, pending IME, literal code guards, empty-list exit, CRLF, clipboard paste/image error, a11y/focus/keyboard, 390×844/360×640 + keyboard-inset geometry, long document, plus test-quality follow-up `crlf_bom_multi_line_format_and_slash_undo_redo_preserve_exact_bytes` and `corrupt_clipboard_image_paste_in_active_preview_block_shows_error_and_changes_nothing`), ticket-12 core blocks `headless_instant_core_blocks.rs` (11 tests: 6 ticket-12 tests for table/math/image/TOC inline source + live re-render + write-back, failed-math source fallback, image embed replacement/alt, TOC nested jumps/edit entry/empty state/refresh/reading hidden entry, active core-block geometry/a11y at both viewports and three font sizes, plus 5 review-fix regressions for TOC trailing-newline mount/focus, TOC non-marker retargeting, clipboard default-alt replacement, TOC failed-save draft/retry/navigation blocking, and long virtualized-document TOC/table editing), ticket-13 find/replace `headless_instant_find.rs` (16 tests: preview find panel/keyboard/selection prefill, Unicode folding and `Aa` exact mode across Chinese/accented/ß cases, core and custom block location/replacement with fold/tabs live re-render, replace-current/replace-all live re-render + disk write-back + shared undo/redo and selection mapping, cross-block replace-all re-parsing block kinds live without full-page source, replace-current offset remapping only the replaced match across blocks/wrap-around, custom-block replace-all anchor remap into Source, pending IME/local-edit settle before opening the panel, keyboard Tab order/activation and no-active-block Esc focus return, replace-current/custom-block failed-save draft/retry/navigation blocking, CRLF/BOM/whitespace byte fidelity, reading/mode-switch/back/note-switch reset rules, virtualized long-document cross-block scrolling, and 390×844/360×640 safe-area/keyboard geometry + light/dark a11y), P3 `headless_library_tree.rs`, `headless_library_search.rs`, `headless_library_actions.rs` (24 tests, including `stale_note_rename_and_delete_show_inline_not_found_without_side_effects` and revoked-confirm `revoking_permission_while_rename_dialog_open_confirms_into_gate_without_provider_call` / `revoking_permission_while_delete_confirm_open_confirms_into_gate_without_provider_call`), P4 `headless_settings.rs`, `headless_document_actions.rs`, theme model/slot/picker `headless_theme_picker.rs` (14 tests: full 52-card catalog, gate theme switching including `first_run_gate_fixed_light_selecting_dark_theme_switches_appearance_and_persists_across_restart`, `revoked_gate_fixed_dark_selecting_light_theme_switches_appearance_and_persists_across_restart`, and `partial_settings_write_failure_slot_succeeds_appearance_fails_keeps_memory_and_restart_is_predictable`), custom theme editor `headless_theme_editor.rs` (10 tests: blank/copy, live preview/reset, validation/no partial save, contrast warnings, edit/rename, delete/fallback, persistence/write failure, geometry/keyboard/focus), theme JSON import/export `headless_theme_files.rs` (7 tests: round-trip/notices/slots, pending results `pending_theme_file_results_are_polled_without_losing_in_memory_state`, same-name copies, invalid/cancel/read-failure rejection, import write failure, current-colour export/filenames/failures, keyboard/focus/small-viewport geometry), theme motion `headless_theme_motion.rs` (13 tests: settings UI/keyboard/a11y/geometry incl. 300/240pt keyboard insets, fallback/persistence, all four protections, reduced-motion re-enable returns static, typing freeze/resume/deadline and document-switch clear, focus/background, large-file thresholds, all 17 featured themes decode/run on blocks preview/reading across three font sizes and both viewports with ornament bounds, all 33 non-featured + Study + custom themes static at both viewports, all 17 featured themes share Gentle/Full/Off and typing/focus/visibility/reduced/large protections, plus detailed pine-ink/surface-static cases and test-quality follow-up `inline_edit_across_motion_thresholds_and_undo_updates_protection`), and `headless_theme.rs` (20 tests: all-52 preset token/contrast/a11y/surface matrix, the ticket-12 core-block matrix across all 52 built-ins, 2 custom themes, all three font sizes and both viewports, and the ticket-13 52-preset find-panel geometry/token/a11y matrix at both viewports; 208 theme golden PNGs: 8 书房 + 200 upstream = 50 × 4), `headless_theme_instant_integration.rs` (3 tests: ticket-15 cross-slice regressions for pending inline IME into outline/stats/heading jump, theme picker from active inline draft, and system back inline flush/failed-save navigation block), and `headless_directories.rs` (8 tests: multi-root add/switch/remove/revoked recovery/persistence/gate-library-manager flows plus ticket-15 active-root instant-preview inline-edit isolation). |
| `tests/common/mod.rs` | Shared headless test harness (temp roots, launchers, deterministic pumping, element/PNG/CLI helpers, scriptable `TestBackend`, `FakeSharer` and `FakeThemeFileIo` seams). |
| `tests/saf_protocol.rs` | Host protocol tests for `SafProvider` against a fake transport (including P3 create/rename/delete protocol and error mapping, plus ticket-07 theme-file wire launch/status mapping; listed in `docs/amarkdown-audit.md`). |
| `tests/theme_file_protocol.rs` | Supplementary ticket-07 protocol tests for the versioned single-theme JSON schema round-trip, exhaustive missing/unknown/duplicate/type/colour/name/id/category/schema/version validation, 64 KiB/UTF-8/JSON errors, copy-name/ID-collision preparation and sanitized/default/unique export filenames (listed in `docs/amarkdown-audit.md`). |
| `tests/theme_motion_protocol.rs` | Supplementary ticket-08/09 protocol tests for 64 KiB/30,000-char large-file boundaries (incl. multi-byte UTF-8), cached document counts, typing-pause deadline reset/pending/expiry/protection-off and `clear_document` state transitions, plan matrix (surface/static gates/freeze priorities), frozen 17-theme featured descriptor isolation (all 52 presets checked; 33 non-featured + Study/custom static), and all 17 embedded ornament assets' ~0.5–2.5 KiB size/UTF-8/`<svg` prefix/shared viewBox/unique bytes (listed in `docs/amarkdown-audit.md`). Settings defaults/parse/fallback live in `tests/settings_protocol.rs` and the headless suites; runtime loop behavior is verified in `tests/headless_theme_motion.rs`. |
| `tests/files_provider.rs` | Supplementary `LocalDir`/shared path/name/provider tests (edge errors, canonical-root symlink containment, Unicode fold names, concurrent rename no-overwrite; listed in `docs/amarkdown-audit.md`). |
| `tests/wire_protocol.rs` | Supplementary source-consistency test: Rust wire literals/caps vs Kotlin `Wire.kt`/`SafBridge.kt`/`ImageBridge.kt`, plus SAF request-code uniqueness/outside-Rune-range and theme-file cap checks (listed in `docs/amarkdown-audit.md`). |
| `tests/session_protocol.rs` | Supplementary protocol tests for `EditingSession` char-boundary clamping, replace-range validation, format-edit range validation and `close` cleanup (listed in `docs/amarkdown-audit.md`). |
| `tests/settings_protocol.rs` | Supplementary protocol tests for settings parse/serialize/defaults/fallback (appearance, font, wrapping, theme slots/categories, versioned custom-theme collection, theme motion settings), the 52-preset built-in catalog order/names/ID reservation, `StudyTheme::resolve` slot/category/font resolution, shared custom-theme name/colour validation, unique copy names, custom collection write/fallback rules, shared `MemorySettings`, and settings/share wire-result mappings matching the Kotlin bridge literals (listed in `docs/amarkdown-audit.md`). |
| `tests/offline_audit.rs`, `tests/zh_cn_strings_audit.rs` | Offline/no-telemetry and zh-CN copy/centralization audits. |
| `tests/snapshots/theme/` | 208 theme golden PNG baselines (8 light/dark 书房 root files + 200 upstream per-preset folders under `upstream/<category>/<preset-id>/<scene>.png`; 18,116,278 bytes total, 42,317–137,720 bytes each, 208 unique SHA-256; ticket 13 intentionally refreshed 104 `preview`/`blocks` PNGs and kept 104 `library`/`edit-palette` byte-identical; ticket 13 review fixes and ticket 15 final integration changed no PNGs; audit 6,136 text / 3,432 border regions, Study subset 236/132) + snapshot README. |
| `docs/amarkdown-design.md` | Product design, Q1–Q20 locked decisions, theme-selection/custom-editor/theme-file milestones (tickets 03–07), terms. |
| `docs/amarkdown-audit.md` | Edge/a11y/copy/offline audit; post-review changes and known limitations. |
| `docs/android-wire-protocol.md` | Rust ↔ Kotlin JNI wire contract (status/error literals, one-shot rules). |
| `docs/android-saf-manual-verification.md` | Real-device manual checklist (all device items **unverified** here). |
| `docs/android-build.md` | Android APK prerequisites, build outline and **NP Manager signing** (`np_sign_apk`). |
| `docs/qa-process.md` | Six-category test matrix, layered gates (local/CI/quality/mutation/device), Given-When-Then scenarios, secret-scan decision and release checklist. |
| `docs/research/upstream-theme-palettes.md` | Upstream 50-theme palette/syntax mapping rules, MIT attribution, syntax fallbacks and per-theme minimal contrast deviation table (430 adjustments: 388 ticket 04 + 42 ticket 09). |
| `docs/test-quality-design.md` | Settled test-quality/QA gate decisions (coverage/CRAP/mutation thresholds, no secret scanning/Cucumber). |
| `docs/research/` | Verified Rune framework notes (headless setup, kit/Markdown/TextArea/Android APIs) + probe examples. |
| `quality/crap-baseline.json` | Committed full-row CRAP baseline (1,312 entries after ticket 15's full-LCOV refresh from 1,011; 35 CC ≥10 legacy functions tracked as debt, 93 CRAP >10; ticket-07 closeout refreshed only 5 stale/regressed entries—4 minimal stale-drift exceptions from pre-branch main commits `d495da2`/`5dcc89f`/`ebe2317`, see audit §39–§40; ticket 15 refreshed with complete coverage and verified 0 touched production functions, see audit §49) for `scripts/crap-gate.sh`. |
| `scripts/check.sh` | One-shot local verification: fmt + Python script/doc consistency checks (`scripts/test_apk_build.py`, `scripts/check-docs.py`) + clippy + offline tests + Android target type-check + Kotlin shell type-check; per-worktree target dir; prints per-suite and stage timings. `--fast` skips heavy `headless_theme*.rs` suites (including 208-PNG goldens). Missing Android target/Kotlin prerequisites print `[skip]` unless `STRICT=1`/`KOTLIN_CHECK_STRICT=1`; `SKIP_ANDROID_CHECK=1`/`SKIP_KOTLIN_CHECK=1` skip explicitly. |
| `scripts/test_apk_build.py` | Unit tests for `scripts/apk-build.py` host helpers (NDK/box64 wrapper selection, linker path, ZIP `.so` layout tuple order, device path mapping); run by `scripts/check.sh`. |
| `scripts/check-docs.py` | Mechanical doc consistency check (sequential unique `## N.` audit and `### N.` manual sections, valid `§N` references, current test-count sync across audit/README/QA/snapshot docs, and actual `#[test]` count under `src/` + `tests/` matching the documented count); run by `scripts/check.sh`. |
| `scripts/coverage.sh` | Optional line-coverage gate via `cargo-llvm-cov` + LLVM 23 tools: 24 core modules = 23 executable ≥80% + `wire.rs` N/A (`wire.rs` explicitly allowed as N/A constants-only; other missing modules fail); expanded from 14 modules by the ticket-06 measurement in audit §38; writes `lcov.info` + readable `coverage-report.md`; skips loudly if tools missing unless `STRICT=1`/`CI=1`; `--lcov-only` generates LCOV without threshold/report; `--fast` skips only `theme_snapshot_baselines_match_png_and_tree` while still enforcing thresholds (expect heavy instrumented tests; keep coverage to explicit quality runs/CI). |
| `scripts/crap-gate.sh` | Optional CRAP gate: changed functions ≤10 vs base (`--fail-changed`) and baseline regression check (`--fail-regression`); `--update-baseline` refreshes `quality/crap-baseline.json`; a base resolving to HEAD skips the changed-function gate locally (baseline regression still runs, no OK claim) and fails under `STRICT=1`/`CI=1`; missing tool/baseline skips locally unless strict. |
| `scripts/mutants.sh` | Optional `cargo-mutants` (27.1.0) report for five pure-logic modules; supports `--file`, `--shard M/N`, `--output-dir`, `--report`; JSON summary records commit, killed/total and survived list; ≥80% killed is report-only and non-blocking; skips loudly if tool missing unless `STRICT=1`/`CI=1`. |
| `scripts/kotlin-check.sh` | Kotlin shell type-check against Rune Android host sources via `kotlinc` or Gradle's embedded compiler (skips loudly if prerequisites are missing). |
| `scripts/clean-targets.sh` | Read-only target/worktree report by default; `--yes`/`--all` remove stale `/tmp/opencode/amarkdown-target-*` directories and prune worktrees. |
| `scripts/quality-doctor.sh` | Read-only quality-gate readiness report: checks `cargo-llvm-cov 0.9.4`, `cargo-crap 0.13.0`, LLVM 23 tools, `python3`/`git`, baseline JSON; probes the local `/tmp/opencode/quality-probe` layout and prints copy-paste `PATH`/`LLVM_TOOLS_DIR` exports; `cargo-mutants` is optional warning-only. |
| `scripts/android-doctor.sh` | Read-only Android build/device/NP-signing readiness report. |
| `.github/workflows/ci.yml` | CI `test` job (fmt, clippy, `cargo test --locked`, strict Kotlin check, Android target check) and blocking `quality` job (prebuilt coverage/CRAP tools, online fetch via `CI=1`, coverage + CRAP gates against PR/push base, report artifacts) on pinned Rust 1.99.1 (workflow unrun locally). |
| `.github/workflows/mutation.yml` | Manual `workflow_dispatch` + optional Sunday schedule mutation workflow using prebuilt cargo-mutants; uploads report artifacts, non-blocking PR (workflow unrun locally). |

### Architecture notes

`AppSurface` (`src/surface.rs`) owns the active main screen, the four mutually exclusive
modal/popover overlays, reading mode and the document notice; every command is a silent no-op on
an illegal screen or while reading, and screen/reading/library transitions clear transient
overlays and notices. `State` keeps only high-level orchestration and the session seams around it
(`EditingSession`, `BlockView`, `FindSession`, `ImageSession`, `LibrarySession`, `Tx`), views and
tests address `state.surface.*` directly, and `State::show_document_notice` still wakes the poll
deadline through `Tx::wake_at` while `poll` merges `surface.poll_notice(t)`.

`StudySheet` (`src/sheet.rs`) owns the 书房 sheet geometry and dismissal/focus wiring for the
outline, share, settings and library dialogs; every sheet gets the same width formula, scrim,
safe-area/keyboard padding and height clamp, with content authored by its domain view.
`sheet::app_root` mounts the persistent search field and settings gear base layers under each
screen root plus that screen's overlay layers (palette popover, sheets).

`ScreenFrame` (`src/frame.rs`) resolves the window size, safe-area insets and keyboard-adjusted
bottom inset once per frame for preview, editor, library, folder gate, sheets and persistent
layers. The fixed 书房 chrome metrics live in the same module so each builder and its height
budget read the same values instead of parallel literals (top bars, format bar, hint/rule,
source-card border, find-panel/palette reserve, FAB/notice clearance and library header/search/
gear placement).

`PreviewModel` (`src/instant.rs`) caches preview slots, reference definitions and editable block
ranges per source revision; instant preview uses Rune's `virtual_rows` above 256 slots (visible
blocks plus overscan, stable row keys for outline/mode-switch scroll targets), while
`Outline::block_keys_in` binary-searches heading offsets. Android APK builds default to the
optimized stripped release profile (`--profile dev` keeps the debug cdylib).

## Toolchain and build

`rust-toolchain.toml` pins Rust 1.99.1 (Rune's manifest needs Cargo ≥ 1.99). Rune and Rune kit are
pinned to `anomalyco/rune` rev `0fd8df2c22868b647138cae634ff9f9911ac6344`; `Cargo.lock` is committed. The official Rune workflow/API checklist is [`anomalyco/rune/skills/rune/SKILL.md`](https://github.com/anomalyco/rune/blob/dev/skills/rune/SKILL.md).

```sh
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target   # /mnt/sdcard is noexec on this host
CARGO_BUILD_JOBS=5 cargo build --offline
```

Host/headless builds read `fixtures/` by default. Host-only env overrides (never production
Android behavior):

- `AMARKDOWN_ROOT=<dir>` points the local directory provider at another notes root.
- `AMARKDOWN_OPEN=<root-relative path>` opens a document directly in preview on launch (CLI
  snapshots/tests). It is ignored on Android so production always starts library-first.
- `AMARKDOWN_THEME_PRESET=<preset-id>` selects one built-in theme preset in its category's theme
  slot at launch through the public `State::set_theme_slot` API (CLI snapshot harness); ignored
  on Android so production defaults stay 书房.

`LocalDir::set_writable(false/true)` is a test-support hook used only by headless tests to
simulate a read-only target (tests run as root so chmod alone cannot exercise failure).

## Local debug APK

```sh
bash scripts/build-apk-debug.sh
# signed output: /sdcard/Download/amarkdown-debug.apk (versionName 0.1.1+<short sha>)
```

On this host the script runs the working local pipeline: **release-profile Rust cdylib**
(`opt-level = 3`, fat LTO, `codegen-units = 1`, stripped symbols; 16 KiB ELF alignment, box64
link retry), Kotlin + D8 **including Kotlin stdlib**, aapt2 resources, 16 KiB-aligned ZIP,
NP Manager `np_sign_apk`, and hard verification (DEX contains `Intrinsics`/`MainActivity`,
`resources.arsc` 4-byte aligned, `.so` stored 16 KiB aligned, V2/V3 signature). `--profile dev`
builds the previous debug cdylib for comparison; `--no-sign` builds only the unsigned APK;
`--keep-build` keeps `/tmp/opencode/apkbuild-debug`. See
[`docs/android-build.md`](docs/android-build.md) for prerequisites, logs and device checklists.

## Verification

The one-shot local check is:

```sh
bash scripts/check.sh        # full: includes the ~5-minute 208-PNG golden snapshot test
bash scripts/check.sh --fast # inner loop: skips heavy headless_theme*.rs suites (incl. 208-PNG goldens)
bash scripts/check.sh --jobs 4 # run test shards in parallel via scripts/test-shards.sh
bash scripts/test-shards.sh --list # list theme/snapshot shards
```

It derives a per-worktree target dir under `/tmp/opencode` (so parallel worktrees never clobber
each other), runs the commands below, checks script/doc consistency and the Android target, and
calls `bash scripts/kotlin-check.sh` unless `SKIP_KOTLIN_CHECK=1`:

```sh
export CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target
CARGO_BUILD_JOBS=5 cargo test --offline
cargo fmt --check
python3 scripts/test_apk_build.py   # APK build helper unit tests (no APK build)
python3 scripts/check-docs.py      # numbering, §refs, docs count == actual #[test] count
cargo clippy --offline --all-targets -- -D warnings
cargo check --target aarch64-linux-android --offline
bash scripts/kotlin-check.sh   # Kotlin shell vs Rune host sources; skips loudly if toolchain missing
```

`scripts/check.sh` prints `[skip] android-check: …` if the `aarch64-linux-android` Rust target is
not installed (set `STRICT=1` or `ANDROID_CHECK_STRICT=1` to fail instead; `SKIP_ANDROID_CHECK=1`
skips it explicitly). `scripts/kotlin-check.sh` prefers `kotlinc` and otherwise uses Gradle's embedded
`kotlin-compiler-embeddable-2.0.21.jar` with the Android platform jar and the pinned Rune Android
host Kotlin sources. Missing prerequisites print `[skip] kotlin-check: …` (exit 0); set
`KOTLIN_CHECK_STRICT=1` to fail instead. Stale per-worktree target directories (these can grow to
tens of GB) are reported by `bash scripts/clean-targets.sh`; `--yes` removes all but the active
target (`CARGO_TARGET_DIR`) and prunes vanished worktrees, while `--all` removes every
`/tmp/opencode/amarkdown-target-*` directory including the current one.

Optional quality gates (not part of the fast `scripts/check.sh` path; see `docs/qa-process.md`):

```sh
bash scripts/quality-doctor.sh    # read-only readiness report + local PATH/LLVM_TOOLS_DIR hints
bash scripts/coverage.sh          # 26 core modules = 25 executable >=80% lines + wire.rs N/A; writes coverage-report.md; skips without tools unless STRICT=1/CI=1
bash scripts/coverage.sh --fast   # same thresholds, skips the heavy 208-PNG golden test for faster local feedback
bash scripts/crap-gate.sh --lcov <lcov.info> --base <merge-base>   # changed functions <=10 + baseline regression
bash scripts/bench-document-index.sh [report.md]  # debug+release 288,780-byte / 2,000-block DocumentIndex refresh median/p95/RSS
bash scripts/mutants.sh --file src/find.rs --shard 1/2 --output-dir /tmp/opencode/mutants
```

`quality-doctor.sh` checks the pinned quality tools and, when they exist only under
`/tmp/opencode/quality-probe` (`AMARKDOWN_QUALITY_PROBE` overrides the probe root), prints the
`export PATH=...` / `export LLVM_TOOLS_DIR=...` lines to run first; missing required tools fail,
while missing `cargo-mutants` is a warning because mutation is report-only. `coverage.sh` accepts
`LLVM_COV`/`LLVM_PROFDATA` overrides (or `LLVM_TOOLS_DIR`) for matching LLVM 23
tools and `--lcov-only` to skip the threshold; CI mode (`CI=1`) allows dependency fetch on a fresh
runner, `android.rs` is excluded from the host gate, and only `wire.rs` is allowed to have no
executable-line records; `app`, `surface`, `library_session`, `theme`, `theme_builtin`,
`theme_editor`, `image_session`, `image_picker`, `root`, and `share` joined the gate after the
ticket-06 fresh measurement (audit §38). `crap-gate.sh` supports
`--update-baseline` to refresh `quality/crap-baseline.json`; local runs on `main` should pass the branch
merge-base so changed-function checking is not vacuous (CI resolves PR base SHA / push-before commit).
If base resolves to HEAD, local runs skip only the changed-function gate (baseline regression still
runs with an explicit `[skip]`/`PASS baseline only` line), while `STRICT=1`/`CI=1` fail instead of
claiming a vacuous pass. `mutants.sh` writes a JSON summary (commit, counts, survived list) via
`--report` and treats ≥80% killed as a report-only, non-blocking metric. Missing tools skip loudly
locally (`STRICT=1`/`CI=1` fail). The current authoritative test/audit count is **573 tests,
208 theme golden PNGs (ticket 13 intentionally refreshed the 104 `preview`/`blocks` baselines for the new preview 「查找」 top-bar button and action spacing while the 104 `library`/`edit-palette` baselines stayed byte-identical; ticket 13's review fixes added 8 tests without changing any golden PNG, ticket 12 and prior follow-ups kept all 208 byte-identical, and ticket 15's final integration added 4 cross-slice regression tests (526→530) with all 208 golden PNGs still byte-identical and no production source changes), 6,136 text / 3,432 border regions** (see `docs/amarkdown-audit.md`
§23–§42, ticket 12 §47, ticket 13 §48 and ticket 15 §49, the ticket-07 closeout in §39, review-fix record in §40, external-file-open §41 and
multi-directory §42). The ticket-07 full closeout run
(`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-tq-07 CARGO_BUILD_JOBS=4 bash scripts/check.sh`)
passed **all 468 tests** at the time (historical snapshot; 0 failed / 0 ignored, including the
208-PNG byte-identical golden snapshot test), `fmt`, clippy `-D warnings`, Android target check and
Kotlin shell check (then 6 app + 23 Rune host sources → 135 classes);
`scripts/coverage.sh` passed all 24 core modules (23 executable ≥80% + `wire.rs` N/A) over 468
tests, and `scripts/crap-gate.sh --lcov /tmp/opencode/amarkdown-target-tq-07/coverage/lcov.info
--base 81b5070` passed after refreshing only 5 stale/regressed baseline entries (4 minimal
stale-drift exceptions documented in audit §39–§40; temporary target artifacts were cleaned after recording results, logs remain in `/tmp/opencode/tq-07-*.log`);
The external-file-open branch full closeout (`RUST_TEST_THREADS=2 CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-external
CARGO_BUILD_JOBS=4 bash scripts/check.sh`, log `/tmp/opencode/external-check-full2.log`) passed
**all 486 tests** (44 result lines, 0 failed / 0 ignored, including the 208-PNG byte-identical golden
snapshot test), `fmt`, clippy `-D warnings`, Android target check and Kotlin shell check (7 app + 23
Rune host sources → 145 classes); `git diff e6599ef -- 'tests/snapshots/theme/**/*.png'` is empty
(no golden PNG refreshed; audit §41). Default-thread attempts on this shared host hit wall-clock
variance in the pre-existing `headless_edge_cases::long_document_renders_within_budget_with_bounded_tree_and_scrolls`
budget (base `e6599ef` also failed at 15.32 s under load), so the final full run used
`RUST_TEST_THREADS=2`; coverage/CRAP gates were not rerun (touched-function complexity measured
≤10 in audit §41);
the multi-directory full closeout (`CARGO_TARGET_DIR=/tmp/opencode/amarkdown-target-multidir
CARGO_BUILD_JOBS=4 bash scripts/check.sh`, log `/tmp/opencode/multidir-full-check2.log`) passed
**all 482 tests** (44 result lines, 0 failed / 0 ignored, including the 208-PNG byte-identical
golden snapshot test), `fmt`, clippy `-D warnings`, Android target check and Kotlin shell check
(6 app + 23 Rune host sources → 137 classes); `git diff e6599ef -- 'tests/snapshots/theme/**/*.png'`
is empty (no golden PNG refreshed; audit §42); coverage/CRAP were not completed for multi-directory
(optional; audit §42);
historical snapshots: ticket 14 initial had 424 tests / 6,136 / 3,172 and refreshed 52 `blocks.png`
baselines with 156 unchanged; ticket 14's two-axis review fixes added 4 `headless_instant_preview`
+ 1 `headless_code_blocks` + 2 `src/blocks.rs` unit tests (431 on the review branch) with no visual
change; ticket 11 initially landed 431 branch tests / 5,980 / 3,172 / 208 unchanged, then two-axis
review fixes added 7 tests (5 `headless_instant_writing` integration + 1 `src/instant.rs` + 1
`src/blocks.rs` unit test; ticket 11 review-fix merged tree 444 = 424 + 13 + 7) with no visual
change; merged tree with ticket 14 review fixes is 451 = 444 + 7; the first-run folder-gate theme entry fix added 1 headless_theme_picker test (452), the document-topbar theme entry fix added another (453), and the fixed-appearance theme-card selection fix added 1 headless_theme_picker test + 1 settings_protocol test (455); the test-quality follow-up tickets 01–05 added 13 tests (ticket 01 +3, ticket 02 +3, ticket 03 +3, ticket 04 +3, ticket 05 +1) to **468** with all 208 golden PNGs byte-identical (audit §37–§40), and ticket 06 expanded `scripts/coverage.sh` to 24 core modules = 23 executable + `wire.rs` N/A (audit §38); Android system back routing later added 4 `headless_back_gesture` tests to **472** (`e6599ef`) and the external-file-open branch added 12 `headless_external_open` acceptance tests + 2 `wire_protocol` tests to **486** with all 208 golden PNGs still byte-identical (audit §41); on 2026-12-30 the Rune pin was upgraded
from `fe9b5cf` to `0fd8df2` (official Rune skill adopted) and all 208 golden PNGs were intentionally
refreshed for Rune's unhinted bundled Inter rasterization and default 8-bit TPDF dithering while
keeping 6,136 text / 3,172 border regions (208 PNGs total 18,019,026 bytes; see audit §34 and snapshot
README); the document-topbar theme entry fix then refreshed 156 PNGs (52 preview + 52 edit-palette +
52 blocks; 52 library unchanged) for 6,136 text / 3,328 border regions and 18,084,095 total bytes
(see audit §35 and snapshot README); ticket 10 had 418 tests / 5,980 / 3,172
with 104+104 baselines refreshed (all 52 `preview.png` + 52 `blocks.png`:
4 Study root + 100 upstream) and unchanged (all 52 `library.png` + 52 `edit-palette.png`: 4 Study
root + 100 upstream); ticket 09 had 387 tests / 6,084 / 3,068. Of the 208 golden PNGs, ticket 14
intentionally refreshed only 52 `blocks.png` baselines (2 Study root + 50 upstream, for the new
per-custom-block 源码 buttons); the other 156 baselines (all 52 `preview.png` + 52 `library.png`
+ 52 `edit-palette.png`: 2 Study root + 50 upstream per scene) stayed byte-identical to ticket 10.
Ticket 11 added 13 tests (10 `headless_instant_writing` acceptance + 3 `src/instant.rs` unit tests)
and its review fixes added 7 more (`headless_instant_writing` 10→15, `src/instant.rs` 15→16,
`src/blocks.rs` 7→8) while changing no default static scene, so all 208 golden PNGs remained
byte-identical. Ticket 12 added 6 `tests/headless_instant_core_blocks.rs` acceptance tests and 1
all-52-theme/custom-theme/three-font-size core-block matrix test in `tests/headless_theme.rs`
(497→504); its two-axis review fixes added 5 `headless_instant_core_blocks` regression tests
(504→**509**) with all 208 golden PNGs still byte-identical (audit §47). Ticket 13 added 9
`tests/headless_instant_find.rs` acceptance tests (509→**518**) and intentionally refreshed only
the 104 `preview`/`blocks` golden PNGs (52 presets × 2 scenes) for the new preview 「查找」
top-bar button and tighter action spacing; the other 104 `library`/`edit-palette` PNGs stayed
byte-identical (audit §48). Ticket 13's two-axis review fixes added 7 `headless_instant_find`
regression tests and 1 `headless_theme` 52-preset find-panel matrix test (518→**526**) with all
208 golden PNGs still byte-identical (audit §48). Ticket 09's prior changes (2 暮紫日记 `preview.png`/`blocks.png` refreshed for its
new featured ornament/motion layer and 60 new baselines for the 15 new featured themes) are recorded
in `tests/snapshots/theme/README.md`. Ticket 15 completed the final integration review with no
visual changes: all 208 golden PNGs remain byte-identical to the ticket-13 review-fix baseline,
6,136 text / 3,432 border regions are unchanged, static tests were 526→**530** (+3
`headless_theme_instant_integration` + 1 `headless_directories`), and final validation is
recorded in audit §49. Final ticket-15 gates (2026-12-31, logs `/tmp/opencode/t15-*.log`):
full `bash scripts/check.sh` log `/tmp/opencode/t15-full-check.log` **RC=0** with **530 passed /
0 failed / 0 ignored across 48 suites** (including the byte-identical 208-PNG golden snapshot),
fmt, clippy `-D warnings`, Android target check and Kotlin check (7 app + 23 Rune host sources →
147 classes); `scripts/quality-doctor.sh` 7 ok / 1 warn (`cargo-mutants` absent) / 0 fail; full
`scripts/coverage.sh` (not `--fast`) **RC=0** for 24 core modules = 23 executable ≥80% lines +
`wire.rs` N/A (530 tests, 47 suites; `lcov.info` 777,107 bytes, `coverage-report.md` in
`/tmp/opencode/amarkdown-target-t15/coverage/`); `scripts/crap-gate.sh --lcov ... --base 4cf6d61`
first showed `No scored function was touched against 4cf6d61.` and an existing-baseline drift
failure (18 regressed / 19 improved / 311 new / 964 unchanged / 10 removed), then after a full-LCOV
`--update-baseline` (1,011→1,312 entries; CC ≥10 debt 39→35, CRAP >10 95→93; no branch src
changes, so no new/changed function was masked) re-ran **RC=0** with 0 regressed / 1,312 unchanged
and `OK: changed functions <= 10 and no baseline regression`; `scripts/mutants.sh` skipped because
`cargo-mutants` is unavailable (real mutation score **UNVERIFIED**); Android device items remain
**UNVERIFIED** (manual checklist §25).

The integration suite launches the real app through the headless Rune seam:

- **In-process** via `app_with_state(state).headless_runtime((390, 844), Env::new(dark, 2.0))`:
  asserts element trees, text styles, Study token fills/borders, image frames, accessibility
  roles/names, input flows, autosave bytes and snapshots.
- **Binary CLI** (`$CARGO_TARGET_DIR/debug/amarkdown`, no display/GPU needed):
  `--snap out.png --tree tree.json --size 390x1420 --scale 1 --theme light|dark [--script s.json]`.
  Theme baselines compare PNG bytes and audit contrast/colour tokens; see
  `tests/snapshots/theme/README.md` for regeneration.
- **Protocol/audit suites**: `tests/saf_protocol.rs` exercises the Rust SAF protocol against a
  fake transport (including create/rename/delete, `AlreadyExists` mapping, path validation,
  invalid listing-entry name filtering, multi-root JSON/revision-driven sync and select/remove
  mapping); `tests/headless_directories.rs` (8) covers multi-directory manager flows (including ticket-15 active-root instant-preview inline-edit isolation) through the
  single headless app seam; `tests/files_provider.rs` and the `src/files.rs` unit tests
  cover `LocalDir` edge errors, canonical-root symlink containment (including dangling symlinks),
  shared path/name validation and deterministic external rename/write races; `tests/wire_protocol.rs`
  checks Rust wire literals/caps against Kotlin (including the ExternalFileBridge statuses, manifest intent filters/launchMode, JNI method-name
  contract, conservative external open/write result mapping, Kotlin/JNI multi-root methods and
  migration keys); `tests/headless_external_open.rs` (12 tests: external preview/name/content, instant and
  source autosave write-back, save-failure draft/retry, back flush failure, dirty library/external
  flush-before-switch, latest rapid/pending open, failure alerts/invalid UTF-8, unauthorized folder
  gate, outline/stats/reading/find parity and both-viewport a11y/geometry); `tests/headless_directories.rs` (8 tests: multi-root add/switch/remove, revoked recovery, persistence/revision sync, gate/library/manager flows and ticket-15 active-root instant-preview inline-edit isolation); `tests/headless_instant_preview.rs` (33 tests: default instant preview, clickable standard blocks, inline live editing, clipboard/IME, shared undo/redo and mode switching, autosave failure/retry/navigation blocking, appearance/theme switch, small viewport/keyboard/long-document geometry, reading mode/custom degradation, both-theme a11y, new empty note, unwrapped code-block tap vs horizontal swipe, plus ticket-14 custom-block interactive rendering/源码 buttons/exact source range selection/source scroll/long-doc return/active-block draft preservation/failed-save draft blocking/keyboard focus return/both-theme a11y/390×844+360×640+font-size geometry, review-fix pending-IME click mapping/deleted-or-moved block fallback/active-block deleted fallback/keyboard inset+safe-area caret geometry, and test-quality follow-up `active_block_pending_text_and_ime_copy_share_latest_source_and_keep_editing`, `permission_revoked_during_instant_pending_autosave_preserves_draft_and_recovers`, `deleting_current_note_after_inline_edit_opens_clean_instant_preview`, `deleting_current_note_after_custom_source_entry_clears_return_and_selection`) and `tests/headless_instant_writing.rs` (17 tests: ticket 11 structure/format/slash tools plus review regressions for literal blocks, empty-list exit, CRLF, pending IME, custom-block trailing text, image failure/paste and hidden tools, plus test-quality follow-up `crlf_bom_multi_line_format_and_slash_undo_redo_preserve_exact_bytes` and `corrupt_clipboard_image_paste_in_active_preview_block_shows_error_and_changes_nothing`); ticket 12 adds `tests/headless_instant_core_blocks.rs` (11 tests: 6 base tests for table/math/images/TOC inline source editing, live re-render, write-back, failed-math source fallback, image embed replacement, TOC nested jumps/edit entry/empty state/refresh, and active core editors at both viewports/font sizes; plus 5 two-axis review regressions for active TOC trailing-newline mount/focus/live TOC, TOC non-marker retarget, clipboard default-alt replacement, TOC failed-save draft/retry/navigation blocking, and long virtualized-document TOC/table editing) and one core-block 52-theme/custom-theme/three-font-size/geometry/a11y matrix test in `tests/headless_theme.rs` (audit §47); ticket 13 adds `tests/headless_instant_find.rs` (16 tests: preview find entry/shared panel/keyboard/selection prefill, Unicode folding + `Aa` exact matching for Chinese/accented/ß, core-block and custom-block match location + replacement, replace-current/replace-all live re-render/disk write-back/shared undo/redo, cross-block replace-all re-parsing block kinds live without full-page source, replace-current offset remapping only the replaced match across blocks and wrap-around, custom-block replace-all anchor remap into Source, IME/pending-edit settle before opening the panel, keyboard Tab order/activation and no-active-block Esc focus return, replace-current and custom-block failed-save draft/retry/navigation blocking, CRLF/BOM/whitespace byte fidelity, reading/mode-switch/back/note-switch reset rules, virtualized long-document cross-block scrolling, and 390×844/360×640 safe-area/keyboard geometry plus light/dark a11y; audit §48); `tests/offline_audit.rs` (including scripts/workflows
  no-secret-scanning + gate wiring checks) and `tests/zh_cn_strings_audit.rs` (including scripts/workflows
  no-CJK-copy scan) scan sources, manifest, direct dependencies (`libc` is already locked as a transitive
  Rune dependency and used only for the `renameat2` syscall wrapper) and lockfile. These are documented
  supplementary checks alongside the single headless feature seam (see `docs/amarkdown-audit.md`);
  `tests/settings_protocol.rs` mirrors the Android SettingsBridge/ShareBridge literals (device
  SharedPreferences persistence and the system share chooser remain unverified). Pure-logic unit
  matrices live in `src/{find,stats,settings,saf,images,blocks,instant}.rs`.

Manual headless run:

```sh
BIN=$CARGO_TARGET_DIR/debug/amarkdown
$BIN --snap /tmp/amarkdown-library.png --tree /tmp/amarkdown-library-tree.json
AMARKDOWN_OPEN=preview.md $BIN --snap /tmp/amarkdown-preview.png --tree /tmp/amarkdown-tree.json --size 390x1420 --scale 1
```

## Android build and manual verification

The Kotlin shell in `android/src/dev/amarkdown/` is compiled by Rune's Android host
(`rune::android_main!`). Building an APK needs Rune's Android toolchain, Android SDK
build-tools ≥ 35.0.0, NDK and JDK 17+ as listed in
`docs/android-build.md`; run `bash scripts/android-doctor.sh` for a readiness report.
**APK signing uses NP Manager** (`np_sign_apk` MCP tool; endpoint `http://127.0.0.1:8787/mcp`),
not a repo keystore — steps are in `docs/android-build.md`.
In this environment no Android device, `rune` CLI,
APK or build-tools 35 is available, so all device checklist items are marked **UNVERIFIED**;
local checks cover Rust compile/type-check, Kotlin type-check with Gradle's embedded
`kotlin-compiler-embeddable-2.0.21.jar` against `android-34/android.jar`, and headless tests.
