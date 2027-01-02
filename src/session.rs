//! Editing session: the open document together with its source buffer and autosave state.
//!
//! The session owns opening, editing, saving, debouncing, and retrying writes for a note. File
//! access goes through the narrow [`FileProvider`] seam only; the session never touches the UI
//! runtime (`Tx`) and instead takes the current clock and returns explicit outcomes/deadlines
//! for the app coordinator to apply.

use std::ops::Range;

use rune::TextEdit;

use crate::files::{FileError, FileProvider};
use crate::instant::{SourceChange, source_change};
use crate::library;
use crate::strings;

/// Autosave state shown next to the document name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Saved,
    Saving,
    Failed,
    Unsaved,
}

impl SaveStatus {
    /// The zh-CN status copy shown for this state.
    pub fn label(self) -> &'static str {
        match self {
            SaveStatus::Saved => strings::SAVED,
            SaveStatus::Saving => strings::SAVING,
            SaveStatus::Failed => strings::SAVE_FAILED,
            SaveStatus::Unsaved => strings::UNSAVED,
        }
    }
}

/// Autosave bookkeeping for the open document.
#[derive(Clone, Debug)]
struct Autosave {
    status: SaveStatus,
    /// Absolute app-clock time (seconds) when the debounced write is due.
    due: Option<f64>,
    /// Source known to match disk (loaded or successfully written).
    saved_source: String,
}

impl Autosave {
    /// Autosave state for a document just read from disk.
    fn saved(source: String) -> Self {
        Self {
            status: SaveStatus::Saved,
            due: None,
            saved_source: source,
        }
    }
}

impl Default for Autosave {
    fn default() -> Self {
        Self {
            status: SaveStatus::Saved,
            due: None,
            saved_source: String::new(),
        }
    }
}

/// Debounce before an edit is written back to disk (spec: ~600 ms).
pub const AUTOSAVE_DEBOUNCE: f64 = 0.6;

/// The currently open document: display name, root-relative path and Markdown source.
#[derive(Clone, Debug)]
pub struct Document {
    /// File name inside its folder (e.g. `周末露营清单.md`).
    pub name: String,
    /// `/`-separated path relative to the notes root.
    pub rel_path: String,
    /// Markdown source as read or edited for the open document.
    pub source: String,
}

/// Why [`EditingSession::open`] did not switch documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenFailure {
    /// Flushing the current draft failed; nothing was read and the previous document is kept.
    Flush(FileError),
    /// The requested file could not be read; the previous session state is kept.
    Read(FileError),
}

/// Result of applying an editor change or snippet insertion.
#[derive(Clone, Debug, PartialEq)]
pub struct EditOutcome {
    /// True when the open document's source changed.
    pub source_changed: bool,
    /// Debounce deadline to arm when a write is pending.
    pub due: Option<f64>,
    /// Minimal source changes for this edit (one per replacement range), when known.
    pub changes: Vec<SourceChange>,
}

/// Result of polling the session for a due debounced write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PollOutcome {
    /// True when state changed and a redraw/change is due.
    pub changed: bool,
    /// The write failure, when the due write failed.
    pub error: Option<FileError>,
}

/// The open document together with its source buffer and autosave state.
pub struct EditingSession {
    doc: Option<Document>,
    /// App-owned editing model bound to the source `TextArea`.
    editor: TextEdit,
    autosave: Autosave,
    /// Whether edits arm the debounced autosave; `State` applies the user setting.
    autosave_enabled: bool,
}

impl Default for EditingSession {
    fn default() -> Self {
        Self {
            doc: None,
            editor: TextEdit::default(),
            autosave: Autosave::default(),
            // Direct session tests keep legacy debounce behavior; State applies the app setting
            // (off by default) through `set_autosave_enabled`.
            autosave_enabled: true,
        }
    }
}

impl EditingSession {
    /// Opens `rel_path` in the preview after flushing any pending draft. A failed flush leaves
    /// the previous document and editor untouched and returns [`OpenFailure::Flush`] without
    /// reading the new file; a failed read keeps the previous session state and returns
    /// [`OpenFailure::Read`]. On success the editor is replaced, autosave resets to saved, and
    /// the document metadata is replaced.
    pub fn open(&mut self, files: &dyn FileProvider, rel_path: &str) -> Result<(), OpenFailure> {
        if let Err(error) = self.flush(files) {
            return Err(OpenFailure::Flush(error));
        }
        match files.read_text(rel_path) {
            Ok(source) => {
                self.editor.replace_text(source.clone());
                self.autosave = Autosave::saved(source.clone());
                self.doc = Some(Document {
                    name: library::file_name(rel_path).to_owned(),
                    rel_path: rel_path.to_owned(),
                    source,
                });
                Ok(())
            }
            Err(error) => Err(OpenFailure::Read(error)),
        }
    }

    /// Updates the open document's root-relative path and display name after its note or an
    /// ancestor folder was renamed. Source buffer and autosave state are untouched.
    pub fn relocate(&mut self, new_rel: &str) {
        if let Some(doc) = self.doc.as_mut() {
            doc.rel_path = new_rel.to_owned();
            doc.name = library::file_name(new_rel).to_owned();
        }
    }

    /// Closes the open document, clearing its source buffer, editor binding and autosave state.
    pub fn close(&mut self) {
        self.doc = None;
        self.editor = TextEdit::default();
        self.autosave = Autosave::default();
    }

    /// Mirrors the editor buffer's text into the open document after an edit and updates the
    /// debounce deadline. Rapid edits only push the deadline out; the latest source wins.
    pub fn edit_changed(&mut self, now: f64) -> EditOutcome {
        self.edit_changed_with_change(now, None)
    }

    fn edit_changed_with_change(
        &mut self,
        now: f64,
        known_change: Option<SourceChange>,
    ) -> EditOutcome {
        self.edit_changed_with_changes(now, known_change.map(|change| vec![change]))
    }

    fn edit_changed_with_changes(
        &mut self,
        now: f64,
        known_changes: Option<Vec<SourceChange>>,
    ) -> EditOutcome {
        let text = self.editor.text.clone();
        let autosave_enabled = self.autosave_enabled;
        let Some(doc) = self.doc.as_mut() else {
            return EditOutcome::unchanged();
        };
        if doc.source == text {
            return EditOutcome::unchanged();
        }
        let changes = known_changes.unwrap_or_else(|| {
            source_change(&doc.source, &text)
                .map(|change| vec![change])
                .unwrap_or_default()
        });
        doc.source = text;
        let due = if doc.source == self.autosave.saved_source {
            // Reverted to exactly what is on disk: nothing to write.
            self.autosave.status = SaveStatus::Saved;
            self.autosave.due = None;
            None
        } else if !autosave_enabled {
            self.autosave.status = SaveStatus::Unsaved;
            self.autosave.due = None;
            None
        } else {
            self.autosave.status = SaveStatus::Saving;
            let due = now + AUTOSAVE_DEBOUNCE;
            self.autosave.due = Some(due);
            Some(due)
        };
        EditOutcome {
            source_changed: true,
            due,
            changes,
        }
    }

    /// Inserts `snippet` at the current caret/selection (`TextEdit::insert` replaces any
    /// selection and moves the caret past the snippet), with an append-at-end fallback when the
    /// editor has no usable caret/edit state, then applies the edit through
    /// [`Self::edit_changed`]. Palette/focus effects belong to the app coordinator.
    pub fn insert_snippet(&mut self, snippet: &str, now: f64) -> EditOutcome {
        let Some(doc) = self.doc.as_ref() else {
            return EditOutcome::unchanged();
        };
        let source = doc.source.clone();
        let synced = self.editor.text == source;
        let len = self.editor.text.len();
        let caret_usable = synced
            && self.editor.anchor <= len
            && self.editor.focus <= len
            && self.editor.text.is_char_boundary(self.editor.anchor)
            && self.editor.text.is_char_boundary(self.editor.focus);
        if caret_usable {
            self.editor.insert(snippet);
        } else {
            let mut text = source;
            text.push_str(snippet);
            self.editor.replace_text(text);
        }
        self.edit_changed(now)
    }

    /// Writes the open document's current source to `files` now (serialized on the UI thread;
    /// the latest source always wins). Returns `Ok(changed)` when the file is saved or there was
    /// nothing to write, and `Err(error)` when the write failed (in-memory source is kept and
    /// status becomes 「保存失败」).
    pub fn flush(&mut self, files: &dyn FileProvider) -> Result<bool, FileError> {
        let Some(doc) = self.doc.as_ref() else {
            return Ok(false);
        };
        let snapshot = doc.source.clone();
        let rel_path = doc.rel_path.clone();
        let dirty = snapshot != self.autosave.saved_source;
        let had_work =
            dirty || self.autosave.due.is_some() || self.autosave.status != SaveStatus::Saved;
        if !had_work {
            return Ok(false);
        }
        self.autosave.due = None;
        if !dirty {
            self.autosave.status = SaveStatus::Saved;
            return Ok(true);
        }
        match files.write(&rel_path, snapshot.as_bytes()) {
            Ok(()) => {
                self.autosave.saved_source = snapshot;
                self.autosave.status = SaveStatus::Saved;
                Ok(true)
            }
            Err(error) => {
                // Keep the in-memory source and surface the failure so the user can retry.
                self.autosave.status = SaveStatus::Failed;
                Err(error)
            }
        }
    }

    /// Performs the debounced write once its deadline has passed. Returns whether a redraw is
    /// due and any write error for the app to sync folder authorization with.
    pub fn poll(&mut self, now: f64, files: &dyn FileProvider) -> PollOutcome {
        let Some(due) = self.autosave.due else {
            return PollOutcome {
                changed: false,
                error: None,
            };
        };
        if now + 1e-6 < due {
            return PollOutcome {
                changed: false,
                error: None,
            };
        }
        match self.flush(files) {
            Ok(changed) => PollOutcome {
                changed,
                error: None,
            },
            // A failed write still transitions the status to 保存失败, so a redraw is due.
            Err(error) => PollOutcome {
                changed: true,
                error: Some(error),
            },
        }
    }

    /// Retries a failed save on the next poll (woken immediately). Returns the deadline to wake
    /// at when a document exists and is dirty; otherwise does nothing and returns `None`.
    pub fn retry(&mut self, now: f64) -> Option<f64> {
        if self.doc.is_none() || !self.is_dirty() {
            return None;
        }
        self.autosave.status = SaveStatus::Saving;
        self.autosave.due = Some(now);
        Some(now)
    }

    /// Whether the open document has edits not yet written to disk.
    pub fn is_dirty(&self) -> bool {
        self.doc.as_ref().is_some_and(|doc| {
            doc.source != self.autosave.saved_source || self.autosave.due.is_some()
        })
    }

    /// Applies the user's autosave setting to this session. Disabling cancels any pending
    /// debounce and marks a dirty draft `Unsaved`; enabling arms a fresh debounce for a dirty
    /// draft and returns its deadline for the coordinator to wake at.
    pub fn set_autosave_enabled(&mut self, enabled: bool, now: f64) -> Option<f64> {
        if self.autosave_enabled == enabled {
            return None;
        }
        self.autosave_enabled = enabled;
        let dirty = self
            .doc
            .as_ref()
            .is_some_and(|doc| doc.source != self.autosave.saved_source);
        if !enabled {
            self.autosave.due = None;
            if dirty && self.autosave.status != SaveStatus::Failed {
                self.autosave.status = SaveStatus::Unsaved;
            } else if !dirty {
                self.autosave.status = SaveStatus::Saved;
            }
            None
        } else if dirty {
            self.autosave.status = SaveStatus::Saving;
            let due = now + AUTOSAVE_DEBOUNCE;
            self.autosave.due = Some(due);
            Some(due)
        } else {
            None
        }
    }

    /// Discards in-memory edits and restores the last source known to be on disk.
    pub fn discard_unsaved(&mut self) {
        let saved = self.autosave.saved_source.clone();
        if let Some(doc) = self.doc.as_mut() {
            doc.source = saved.clone();
        }
        self.editor.replace_text(saved);
        self.autosave.due = None;
        self.autosave.status = SaveStatus::Saved;
    }

    /// Absolute app-clock time (seconds) when the pending debounced write is due, if any.
    pub fn due(&self) -> Option<f64> {
        self.autosave.due
    }

    /// Autosave status of the open document.
    pub fn status(&self) -> SaveStatus {
        self.autosave.status
    }

    /// Source of the open document, or empty when none is open.
    pub fn source(&self) -> &str {
        self.doc
            .as_ref()
            .map(|doc| doc.source.as_str())
            .unwrap_or("")
    }

    /// The open document, if any.
    pub fn doc(&self) -> Option<&Document> {
        self.doc.as_ref()
    }

    /// Read-only view of the bound editor buffer.
    pub fn editor(&self) -> &TextEdit {
        &self.editor
    }

    /// Collapses the editor caret at source byte `offset`, floored to the nearest UTF-8 char
    /// boundary (and clamped to the source length), keeping the editor buffer synced with the
    /// open document. Used by outline heading jumps.
    pub fn set_caret(&mut self, offset: usize) {
        let Some(target) = self
            .doc
            .as_ref()
            .map(|doc| floor_char_boundary(&doc.source, offset))
        else {
            return;
        };
        self.sync_editor_with_source();
        self.editor.set_caret(target);
    }

    /// Undoes the latest shared editor history step, synchronizes the open document source and
    /// autosave debounce, and returns the edit outcome.
    pub fn undo(&mut self, now: f64) -> EditOutcome {
        self.editor.undo();
        self.edit_changed(now)
    }

    /// Redoes the latest undone shared editor history step and synchronizes source/autosave.
    pub fn redo(&mut self, now: f64) -> EditOutcome {
        self.editor.redo();
        self.edit_changed(now)
    }

    /// Sets the editor buffer's anchor/focus selection to source byte offsets, preserving
    /// direction. Ends are floored to UTF-8 char boundaries and clamped to the source length.
    /// Used when switching between instant preview and the Source editor.
    pub fn set_selection(&mut self, anchor: usize, focus: usize) {
        let Some(source) = self.doc.as_ref().map(|doc| doc.source.clone()) else {
            return;
        };
        let anchor = floor_char_boundary(&source, anchor);
        let focus = floor_char_boundary(&source, focus);
        self.sync_editor_with_source();
        self.editor.set_selection(anchor, focus);
    }

    /// Selects source byte `range` in the editor buffer without changing the document source or
    /// autosave state. Both ends are floored to UTF-8 char boundaries and clamped to the source
    /// length. Used to reveal the active find match.
    pub fn select_range(&mut self, range: Range<usize>) {
        let Some((start, end)) = self.doc.as_ref().map(|doc| {
            (
                floor_char_boundary(&doc.source, range.start),
                floor_char_boundary(&doc.source, range.end),
            )
        }) else {
            return;
        };
        self.sync_editor_with_source();
        self.editor.set_selection(start, end);
    }

    /// Replaces the editor buffer with the open document's source when out of sync.
    fn sync_editor_with_source(&mut self) {
        let Some(doc) = self.doc.as_ref() else {
            return;
        };
        if self.editor.text != doc.source {
            self.editor.replace_text(doc.source.clone());
        }
    }

    /// Applies a pure formatting edit through the editor buffer and autosave path while keeping
    /// the edit's resulting selection/caret (so toolbar wrapping leaves the inner text selected
    /// and block toggles keep their target selection). Invalid edit ranges are a no-op.
    pub fn apply_format_edit(&mut self, edit: &crate::format::FormatEdit, now: f64) -> EditOutcome {
        let Some(source) = self.doc.as_ref().map(|doc| doc.source.clone()) else {
            return EditOutcome::unchanged();
        };
        let Some((start, end)) = checked_range(&source, &edit.range) else {
            return EditOutcome::unchanged();
        };
        let next = splice(&source, start, end, &edit.replacement);
        let change = splice_change(&source, start, end, &edit.replacement);
        self.apply_editor_edit(
            start,
            end,
            &edit.replacement,
            &next,
            edit.selection.start..edit.selection.end,
            now,
            Some(change),
        )
    }

    /// Replaces `range` through the editor buffer and autosave path, collapsing the caret at the
    /// end of `replacement`. Invalid ranges are a no-op.
    pub fn replace_range(
        &mut self,
        range: Range<usize>,
        replacement: &str,
        now: f64,
    ) -> EditOutcome {
        let Some(source) = self.doc.as_ref().map(|doc| doc.source.clone()) else {
            return EditOutcome::unchanged();
        };
        let Some((start, end)) = checked_range(&source, &range) else {
            return EditOutcome::unchanged();
        };
        let next = splice(&source, start, end, replacement);
        let caret = start + replacement.len();
        let change = splice_change(&source, start, end, replacement);
        self.apply_editor_edit(
            start,
            end,
            replacement,
            &next,
            caret..caret,
            now,
            Some(change),
        )
    }

    /// Replaces `start..end` in the synchronized editor buffer (preserving undo history) and moves
    /// the selection to `selection`, floored to character boundaries in `next`.
    #[allow(clippy::too_many_arguments)]
    fn apply_editor_edit(
        &mut self,
        start: usize,
        end: usize,
        replacement: &str,
        next: &str,
        selection: Range<usize>,
        now: f64,
        change: Option<SourceChange>,
    ) -> EditOutcome {
        self.sync_editor_with_source();
        self.editor.set_selection(start, end);
        self.editor.insert(replacement);
        let sel_start = floor_char_boundary(next, selection.start);
        let sel_end = floor_char_boundary(next, selection.end);
        self.editor.set_selection(sel_start, sel_end);
        self.edit_changed_with_change(now, change)
    }

    /// Replaces sorted non-overlapping `edits` in one pass through the editor buffer, placing the
    /// caret at the end of the last replacement. Empty or invalid edits are a no-op.
    pub fn replace_ranges(&mut self, edits: &[(Range<usize>, String)], now: f64) -> EditOutcome {
        if edits.is_empty() {
            return EditOutcome::unchanged();
        }
        let Some(source) = self.doc.as_ref().map(|doc| doc.source.clone()) else {
            return EditOutcome::unchanged();
        };
        let mut next = String::with_capacity(source.len());
        let mut cursor = 0usize;
        let mut out_len = 0usize;
        let mut caret = 0usize;
        for (range, replacement) in edits {
            if !valid_batch_edit(&source, cursor, range) {
                return EditOutcome::unchanged();
            }
            let unchanged_chunk = &source[cursor..range.start];
            next.push_str(unchanged_chunk);
            out_len += unchanged_chunk.len();
            next.push_str(replacement);
            out_len += replacement.len();
            caret = out_len;
            cursor = range.end;
        }
        next.push_str(&source[cursor..]);
        let mut changes = Vec::with_capacity(edits.len());
        let mut cumulative_delta = 0isize;
        for (range, replacement) in edits {
            let Some(new_start) = shift_offset(range.start, cumulative_delta) else {
                return EditOutcome::unchanged();
            };
            let new_end = new_start + replacement.len();
            changes.push(SourceChange {
                old: range.clone(),
                new: new_start..new_end,
            });
            cumulative_delta += replacement.len() as isize - (range.end - range.start) as isize;
        }
        // Record the multi-range batch as one discrete undo step so replace-all participates in
        // the shared undo/redo history instead of discarding prior steps.
        self.editor.replace_text_recorded(next);
        self.editor.set_caret(caret);
        self.edit_changed_with_changes(now, Some(changes))
    }

    /// Mutable access to the bound editor buffer, only for the `TextArea` binding and its
    /// caret/edit hook; document mutations go through session methods.
    pub fn editor_mut(&mut self) -> &mut TextEdit {
        &mut self.editor
    }
}

impl EditOutcome {
    fn unchanged() -> Self {
        Self {
            source_changed: false,
            due: None,
            changes: Vec::new(),
        }
    }
}

fn shift_offset(offset: usize, delta: isize) -> Option<usize> {
    if delta >= 0 {
        offset.checked_add(delta as usize)
    } else {
        offset.checked_sub(delta.unsigned_abs())
    }
}

fn valid_batch_edit(source: &str, cursor: usize, range: &Range<usize>) -> bool {
    range.start >= cursor
        && range.end >= range.start
        && range.end <= source.len()
        && source.is_char_boundary(range.start)
        && source.is_char_boundary(range.end)
}

fn common_prefix_bytes(a: &[u8], b: &[u8]) -> usize {
    let mut count = 0usize;
    let max = a.len().min(b.len());
    while count < max && a[count] == b[count] {
        count += 1;
    }
    count
}

fn common_suffix_bytes(a: &[u8], b: &[u8]) -> usize {
    let mut count = 0usize;
    let max = a.len().min(b.len());
    while count < max && a[a.len() - 1 - count] == b[b.len() - 1 - count] {
        count += 1;
    }
    count
}

fn floor_dual_prefix(mut prefix: usize, old: &str, start: usize, replacement: &str) -> usize {
    while prefix > 0
        && (!old.is_char_boundary(start + prefix) || !replacement.is_char_boundary(prefix))
    {
        prefix -= 1;
    }
    prefix
}

fn floor_dual_suffix(mut suffix: usize, old: &str, end: usize, replacement: &str) -> usize {
    while suffix > 0
        && (!old.is_char_boundary(end - suffix)
            || !replacement.is_char_boundary(replacement.len() - suffix))
    {
        suffix -= 1;
    }
    suffix
}

/// Minimal `SourceChange` for replacing `start..end` in `old` with `replacement`.
fn splice_change(old: &str, start: usize, end: usize, replacement: &str) -> SourceChange {
    let old_slice = &old[start..end];
    let prefix = floor_dual_prefix(
        common_prefix_bytes(old_slice.as_bytes(), replacement.as_bytes()),
        old,
        start,
        replacement,
    );
    let old_rest = &old_slice[prefix..];
    let new_rest = &replacement[prefix..];
    let suffix = floor_dual_suffix(
        common_suffix_bytes(old_rest.as_bytes(), new_rest.as_bytes()),
        old,
        end,
        replacement,
    );
    SourceChange {
        old: start + prefix..end - suffix,
        new: start + prefix..start + prefix + replacement.len() - prefix - suffix,
    }
}

/// Validates that `range` is ordered, in bounds and on UTF-8 char boundaries.
fn checked_range(source: &str, range: &Range<usize>) -> Option<(usize, usize)> {
    let (start, end) = (range.start, range.end);
    (start <= end
        && end <= source.len()
        && source.is_char_boundary(start)
        && source.is_char_boundary(end))
    .then_some((start, end))
}

/// Builds the source text after replacing `start..end` with `replacement`.
fn splice(source: &str, start: usize, end: usize, replacement: &str) -> String {
    let mut next = String::with_capacity(source.len() - (end - start) + replacement.len());
    next.push_str(&source[..start]);
    next.push_str(replacement);
    next.push_str(&source[end..]);
    next
}

/// Largest UTF-8 char boundary at or below `offset`, clamped to `source.len()`.
fn floor_char_boundary(source: &str, offset: usize) -> usize {
    let mut index = offset.min(source.len());
    while index > 0 && !source.is_char_boundary(index) {
        index -= 1;
    }
    index
}
