# AMarkdown

A single-file Markdown editor and viewer for Android: notes are plain files in a folder the user owns, and images travel inside the note.

## Language

**Editing session**:
The open document together with its source buffer and autosave state; the unit that owns opening, editing, saving, debouncing, and retrying writes for a note.
_Avoid_: editor state, document controller, session manager, autosave helper.

**External document**:
A Markdown file opened from the Android file manager via `ACTION_VIEW`/`ACTION_EDIT` (`content://` or `file://`) through the bounded one-shot pending-open seam; it is edited through the same `EditingSession` and autosave/retry rules while all write-back routes to its active external URI, never to the library root. External documents are independent sessions: they never enter the library tree/rows/search or change folder authorization, and leaving them flushes then clears the active URI and returns to the library or folder gate.
_Avoid_: external note, library file, shared file, file-manager session.

**External file seam**:
The narrow `ExternalDocuments` platform seam (`src/external.rs`; host `UnsupportedExternalDocuments`, scripted test fake, Android JNI `ExternalFileBridge`) exposing pending open status/name/bytes, accept/discard, active-URI write-back and clear, adapted into a `FileProvider` for session flush/poll.
_Avoid_: file-manager controller, external storage permission, SAF tree.

**Block view**:
The ordered blocks recognised in an open document's source together with their per-block view state (selected tab, expanded fold, expanded clipped code block).
_Avoid_: parsed blocks, block state, block controller.

**Document outline**:
The ordered top-level Markdown headings of the open document, each with its level, display text, and source position.
_Avoid_: TOC, heading list, outline cache.

**Table of contents block**:
A standalone top-level Markdown paragraph whose trimmed text is `[TOC]` (case-sensitive); in preview it renders as the document outline's clickable nested heading list, while the edit source keeps the literal marker and other contexts keep ordinary text. In instant preview it is a standard editable block: the clickable nested list stays intact for heading jumps, a visible 编辑目录 entry and blank-area tap open its inline `[TOC]` source editor (active state re-renders the live TOC), heading/source changes refresh it, the zero-height no-heading empty state remains operable/editable, and reading mode hides the edit entry.
_Avoid_: auto TOC, generated index, TOC widget.

**Core extension block**:
A standard top-level instant-preview block kind beyond basic text — GFM table, inline/display math, standalone image, and `[TOC]` — that keeps its rendered inactive appearance, opens its own Markdown/TeX source inline on tap, live re-renders edits through the shared `EditingSession`, and writes back with the normal autosave/draft rules; math keeps source fallback when rendering fails (unready math shows source through the math client's default behavior, not separately asserted) and an active image block can be replaced wholesale by the existing embed flow preserving sanitized filename/default alt behavior.
_Avoid_: rich block, embedded widget, custom block (reserved for tabs/fold/enhanced code with Source entry buttons).

**Find session**:
The shared in-progress find and replace state for the open document in both the Source editor and instant preview: query and replacement buffers, case-sensitivity mode, literal matches with the current match index, and panel visibility; it survives Source/preview/reading switching and resets when opening another note or returning to the library. In instant preview, revealing a match activates/selects the containing standard block inline editor or scrolls to a custom block, while replacement writes only through the shared `EditingSession`.
_Avoid_: search box, find controller, replace state.

**Document statistics**:
Pure counts derived from the open document's source: CJK-aware word count, characters with and without whitespace, and blank-line separated paragraphs, shown in the outline sheet summary and preview metadata.
_Avoid_: word counter, stats cache, analysis pane.

**Document index**:
The single owner of derived document state for the open document: block view, preview projection, document outline, find session, document statistics, and theme-motion gate, together with incremental/full refresh bookkeeping. Callers query and command it through one interface rather than reaching into those sub-models.
_Avoid_: derived state cache, index service, document model.

**Reading mode**:
A chrome-free preview of the open document that hides navigation, metadata, and editing affordances until dismissed; entering it also closes any open outline overlay, and it never edits the document.
_Avoid_: distraction-free mode, immersive view, focus mode.

**App surface**:
The active main screen together with the modal/transient overlays and document notice shown above it. Overlay commands are legal only on their screen (outline and share on a document preview/edit, settings on the library, palette on edit, reading mode on preview); opening one dismisses the others, and changing screens or entering/leaving the library clears all overlays, reading mode and any notice.
_Avoid_: screen manager, navigation controller, overlay state.

**Study sheet**:
A 书房 paper dialog layer shown above a scrim for the outline, share sheet, settings, or library forms; it owns its width and height sizing, safe-area and keyboard padding, dismissal, and focus-return wiring.
_Avoid_: dialog helper, modal service, sheet manager.

**Screen frame**:
The resolved window size, safe-area insets, and keyboard-adjusted bottom inset for one rendered frame, from which screens and sheets compute their usable area.
_Avoid_: viewport helper, layout context, safe-area wrapper.

**Image session**:
The in-progress operation of choosing, preparing, and embedding an image into the open note, including its pending state and any error.
_Avoid_: image controller, image picker state, embed helper.

**Appearance mode**:
The user's choice of how AMarkdown resolves light or dark: follow the system appearance (default), or force light or dark across every surface, including the settings panel itself and transient notices.
_Avoid_: manual theme toggle, dark switch, skin.

**Document font size**:
The user's scale for document content: standard, large, or extra-large (1.0, 1.15, 1.30), applied to preview content and source editor text while UI chrome stays fixed.
_Avoid_: zoom level, app font scale, global text scale.

**Code block wrapping**:
Whether preview code blocks (built-in Markdown fences and enhanced code blocks) wrap long lines instead of scrolling horizontally inside their card; on by default, persisted with the other settings; the source editor always wraps.
_Avoid_: code soft wrap toggle, line break mode.

**Settings store**:
The narrow key/value persistence seam (`SettingsStore`) holding appearance mode, document font size, code block wrapping, theme selections, custom themes, and theme motion settings; malformed or missing individual values fall back to their defaults, and write failures are reported without blocking in-memory changes.
_Avoid_: preferences database, config file, settings manager.

**Share sheet**:
The preview/edit `Dialog` for the open document offering copy Markdown, system share Markdown, and cancel, with the current file name; copy uses the real clipboard on the latest in-memory source and both actions report transient status/alert notices.
_Avoid_: export dialog, share menu, clipboard panel.

**Study theme**:
The resolved appearance tokens (palette, Rune Kit, editor Kit, Markdown style, and syntax theme) for the active theme preset, effective appearance and document font size, shared by the library, preview, editor, settings panel, share sheet and slash palette.
_Avoid_: theme bundle, theme state, theme manager.

**Library session**:
The notes root authorization together with the loaded library folder tree, its flattened rows, scroll, search, dialog/menu and error view state, and the commands that refresh and reconcile them (including file operations that return effects for the app coordinator).
_Avoid_: library controller, library manager, folder state.

**Authorized root**:
One persisted directory authorization (a SAF tree URI on Android, with a resolved display name and revision) that can be listed, selected as active, or removed without deleting its files; the host `LocalDir` exposes one fixed non-removable root.
_Avoid_: folder preset, mount, bookmark, recent folder.

**Directory manager**:
The 书房 StudySheet opened from the library path pill or settings 「目录」 entry that lists authorized roots with the active marker, switch/remove actions, add-directory picker action and the non-destructive removal note; it is available on the authorized library and on the folder gate when stored roots exist, and is an exclusive AppSurface overlay.
_Avoid_: folder switcher, drive manager, file picker service.

**Library folder tree**:
The recursive tree of folders and Markdown notes under the notes root, with per-folder expansion, loaded and error state; top-level folders load eagerly and deeper folders load on demand, while the virtual `根目录` group for root-level notes stays distinct from any real folder with that name.
_Avoid_: file tree view, folder cache, nested listing.

**Library search**:
The live filter over note filenames or `/` root-relative paths using Unicode case folding (Chinese exact), recursively loading unloaded folders without letting a per-folder error block siblings; an empty query restores the expanded tree and its prior expansion state, and the mounted search layer is hidden and non-interactive off the library screen.
_Avoid_: global search, search index, find controller.

**Theme preset**:
A named light- or dark-category color scheme (one of the 50 upstream themes — 18 light + 32 dark, including the 17 featured themes — the brand 书房 light/dark, or a custom theme) supplying StudyPalette colors and syntax colors for one theme slot.
_Avoid_: skin, color scheme, theme bundle, CSS theme.

**Theme slot**:
The light or dark selection position that holds one matching-category theme preset; follow-system uses both slots, forced light/dark uses its matching slot, and custom themes belong only to their chosen category. Choosing a picker card from the other category switches the appearance mode to that category (fixed light or fixed dark) so it takes effect immediately; choosing the currently active category keeps the existing mode, including follow-system.
_Avoid_: theme variant, mode pair, light/dark switch.

**Custom theme**:
A locally stored user-created or imported theme preset edited by its 13 StudyPalette semantic colors plus syntax highlight colors, exportable/importable as versioned JSON with no network dependency.
_Avoid_: user skin, downloaded theme, online theme, CSS theme.

**Theme editor**:
The settings sheet for creating or editing a custom theme with live sample preview and contrast warnings.
_Avoid_: theme workshop, CSS editor, theme builder.

**Theme motion**:
Optional decorative animation bundled with a built-in featured upstream theme preset, governed by Gentle/Full/Off intensity and four protection switches; custom themes are static palettes only.
_Avoid_: theme animation, particles mode, background effects.

**Featured theme**:
One of the frozen 17 built-in upstream theme presets with a `ThemeFeaturedMotion` descriptor and small self-authored ornament asset, eligible for native lightweight motion: `pine-ink`, `begonia-letter`, `airmail`, `sakura-breeze`, `moonlit-sakura`, `planetary-atlas`, `konoha-dawn`, `konoha-scroll`, `violet-diary`, `night-orbit`, `grand-theatre`, `celestial-planet`, `spiral-galaxy`, `akatsuki-night`, `spiral-night`, `zodiac-cosmos`, `akatsuki-moon`. The other 33 upstream themes, Study and custom themes stay static.
_Avoid_: animated theme, motion pack, premium theme.

**Theme motion runtime**:
The renderer-driven motion layer (`src/theme_motion.rs`) that mounts one of 17 self-authored featured ornament SVGs on rendered document surfaces and, when the computed plan allows, bounded 30 fps Rune loops in palette-derived colours for Gentle title decoration or Full document-edge particles. All 17 featured themes share the same generic loop runtime; it caches document byte/character counts, freezes only the motion subtree while typing for 1.5 s after the last input, on focus loss/invisibility, keeps reduced-motion/large-file gates static, and performs no per-frame app layout work.
_Avoid_: animation manager, effects engine, live wallpaper.

**Theme file**:
The versioned single-theme `.json` document (`schema` `amarkdown-theme`, `version` 1, id, name, category, 13 semantic colours and 17 syntax colours, all opaque `#rrggbb`) used for local export/import; strict whole-file validation rejects any error without partial changes, same-name same-category imports get numbered 副本 names, and imported themes never change the active slot automatically.
_Avoid_: theme bundle, settings export, CSS theme file.

**Theme file IO**:
The single injectable `ThemeFileIo` platform seam that opens theme JSON bytes or saves exported bytes under a suggested sanitized filename (host/headless test fake; Android SAF `ACTION_OPEN_DOCUMENT`/`ACTION_CREATE_DOCUMENT` with no storage permissions), reporting cancellation, size, read and write failures without changing existing themes.
_Avoid_: file picker service, theme downloader, import manager.

**Instant preview editor**:
The default document editing surface that renders each Markdown block in place: tapping a rounded standard Markdown block (including core extension blocks: tables, inline/display math, standalone images and `[TOC]`) opens an inline source editor for that block with live re-render while other blocks stay rendered (memoized/retained, selectable/copyable text; drag selection does not open the editor), cross-block reference definitions resolve across per-block render context, and tabs/fold/enhanced code blocks keep their rendered interaction plus a per-block 源码 source-entry button instead of nested inline editing; `[TOC]` additionally exposes an explicit 编辑目录 entry/blank tap alongside its clickable heading list. Inside the active block, Enter/Backspace and Markdown quick prefixes (`# `, `- `, `> `, fences) reparse into block splits, list continuation and prefix/kind changes, and the embedded 11-action format toolbar / 12-command slash palette act on the active block's source selection or caret; all edits share the open document's editing session, undo history and autosave.
_Avoid_: WYSIWYG, live preview, realtime preview, rich-text editor.

**Active block**:
The single top-level standard Markdown block currently open in the instant preview editor's inline source editor: its Markdown source replaces its rendered form in place with a live re-render while every other block stays rendered without source markers. This includes tables (Markdown table source), inline/display math (TeX source; failed renders keep source fallback while unready math follows the math client's default source display), standalone images (Markdown image source; the embed picker replaces an active image block wholesale) and `[TOC]` (opens via 编辑目录/blank tap and live-renders the TOC while active). Smart Enter splits paragraphs or continues/marks list/task items, smart Backspace removes a leading block prefix, and edits that split or merge blocks retarget the active editor to the caret block; if an edit turns the active range into a custom block, the inline editor closes cleanly, while clearing its text or leaving trailing blank lines keeps the editor open to refill/start the next paragraph.
_Avoid_: selected block, focused block, edit target.

**Inline block editor**:
The transient Rune `TextArea`/`TextEdit` field model mounted inside the active block card (labeled 「块 Markdown 源码」) whose edits commit as minimal range replacements into the shared `EditingSession` source and undo history; it is a view, not a second document buffer. Transitions to Source/Reading/完成/library finish any pending IME composition and commit before leaving, and shared undo/redo remaps the active block and selection through the source diff. Embedded format-toolbar and slash-palette actions operate on its local selection/caret using the same pure transforms/templates as the Source editor and commit through the same path.
_Avoid_: mini editor, block editor buffer, local editor.

**Inline writing tools**:
The 11-action selection format toolbar (inside the active block card) and 12-command slash palette (typed `/` or the round `/` trigger shown only while a block is active) reused in instant preview; they act on the active block's source selection or caret, reuse `src/format.rs`, `src/palette.rs`, `src/strings.rs` and the shared image-picker seam, live re-render the block, and enter `EditingSession` undo/autosave/failure-draft/navigation-blocking semantics.
_Avoid_: rich-text toolbar, block plugin palette, mini editor commands.

**Source editor**:
The whole-document raw Markdown editing surface retained behind the topbar 源码 switch and used as the custom blocks' whole-block edit entry; it shares EditingSession autosave and the existing writing tools.
_Avoid_: code mode, raw mode, markdown editor, text editor.

**Custom block source entry**:
The focusable visible 源码 button on each rendered tabs/fold/enhanced-code custom block in instant preview, with a distinct accessible name per block; clicking commits any pending inline edit/IME, selects that block's current exact source byte range in the full-page Source editor, reveals its caret, and returning restores the same document, draft, active inline block and custom-block scroll/focus position (source edits remap ranges through the diff; deleted/moved custom targets deterministically fall back to the nearest remaining custom source button or ordinary source-position restore, and a deleted active standard block reopens the nearest editable standard block). It never opens the standard inline block editor, and reading mode hides it.
_Avoid_: custom editor, nested block editor, tabs/fold editor, block source mode.

**Headless app seam**:
The single primary acceptance-test entry point that launches the real Rune application without a display, drives scripted input, and asserts observable roles, accessibility names, visible text, geometry, focus, keyboard, written file bytes, and rendered PNGs; supplementary pure-logic and protocol tests are not a second feature-acceptance seam.
_Avoid_: UI test harness, fake app seam, integration driver.

**CRAP baseline**:
The committed snapshot of function complexity/coverage scores used to reject regressions in existing functions, while the blocking CRAP ≤10 rule applies only to changed and new functions.
_Avoid_: legacy debt file, complexity whitelist, ignore list.

**Report-only mutation testing**:
Mutation testing over five pure-logic modules whose killed percentage is recorded for visibility without blocking changes.
_Avoid_: mutation gate, mandatory mutant run, coverage substitute.
