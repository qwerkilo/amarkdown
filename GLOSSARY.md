# AMarkdown

A single-file Markdown editor and viewer for Android: notes are plain files in a folder the user owns, and images travel inside the note.

## Language

**Editing session**:
The open document together with its source buffer and autosave state; the unit that owns opening, editing, saving, debouncing, and retrying writes for a note.
_Avoid_: editor state, document controller, session manager, autosave helper.
