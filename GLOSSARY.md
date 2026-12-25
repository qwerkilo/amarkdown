# AMarkdown

A single-file Markdown editor and viewer for Android: notes are plain files in a folder the user owns, and images travel inside the note.

## Language

**Editing session**:
The open document together with its source buffer and autosave state; the unit that owns opening, editing, saving, debouncing, and retrying writes for a note.
_Avoid_: editor state, document controller, session manager, autosave helper.

**Block view**:
The ordered blocks recognised in an open document's source together with their per-block view state (selected tab, expanded fold, expanded clipped code block).
_Avoid_: parsed blocks, block state, block controller.

**Document outline**:
The ordered top-level Markdown headings of the open document, each with its level, display text, and source position.
_Avoid_: TOC, heading list, outline cache.

**Table of contents block**:
A standalone top-level Markdown paragraph whose trimmed text is `[TOC]` (case-sensitive); in preview it renders as the document outline's clickable nested list, while the edit source keeps the literal marker and other contexts keep ordinary text.
_Avoid_: auto TOC, generated index, TOC widget.

**Find session**:
The edit screen's in-progress find and replace state for the open document: query and replacement buffers, case-sensitivity mode, literal matches with the current match index, and panel visibility; it survives preview/edit switching and resets when opening another note or returning to the library.
_Avoid_: search box, find controller, replace state.

**Document statistics**:
Pure counts derived from the open document's source: CJK-aware word count, characters with and without whitespace, and blank-line separated paragraphs, shown in the outline sheet summary and preview metadata.
_Avoid_: word counter, stats cache, analysis pane.

**Reading mode**:
A chrome-free preview of the open document that hides navigation, metadata, and editing affordances until dismissed; entering it also closes any open outline overlay, and it never edits the document.
_Avoid_: distraction-free mode, immersive view, focus mode.

**Image session**:
The in-progress operation of choosing, preparing, and embedding an image into the open note, including its pending state and any error.
_Avoid_: image controller, image picker state, embed helper.

**Study theme**:
The resolved 书房 appearance tokens for one system appearance, shared by the library, preview, editor, and slash palette.
_Avoid_: theme bundle, theme state, theme manager.

**Library session**:
The notes root authorization together with the loaded library folder tree, its flattened rows, scroll, search, dialog/menu and error view state, and the commands that refresh and reconcile them (including file operations that return effects for the app coordinator).
_Avoid_: library controller, library manager, folder state.

**Library folder tree**:
The recursive tree of folders and Markdown notes under the notes root, with per-folder expansion, loaded and error state; top-level folders load eagerly and deeper folders load on demand, while the virtual `根目录` group for root-level notes stays distinct from any real folder with that name.
_Avoid_: file tree view, folder cache, nested listing.

**Library search**:
The live filter over note filenames or `/` root-relative paths using Unicode case folding (Chinese exact), recursively loading unloaded folders without letting a per-folder error block siblings; an empty query restores the expanded tree and its prior expansion state, and the mounted search layer is hidden and non-interactive off the library screen.
_Avoid_: global search, search index, find controller.
