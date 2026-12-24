//! Application state and `AppSpec` wiring for the real Rune app.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rune::{AppSpec, Key, KeyEvent, TextEdit, Tx};

use crate::files::{FileError, FileProvider, LocalDir};
use crate::image_picker::{ImagePickError, ImagePicker, PickOutcome};
use crate::images::ImageStore;
use crate::library::{self, Library, LibraryRow};
use crate::palette::SlashCommand;
use crate::root::{FolderError, FolderState, NotesRoot};
use crate::strings;
use crate::view;

/// Host-only environment variable that points the local directory provider at another notes root.
/// Ignored on Android, where the SAF tree is the only notes root.
pub const ROOT_ENV: &str = "AMARKDOWN_ROOT";
/// Host/headless-only environment variable naming a document to open on launch (skips the
/// library start for CLI snapshots/tests). Ignored on Android so production starts library-first.
pub const OPEN_ENV: &str = "AMARKDOWN_OPEN";
/// Default portrait phone viewport in points.
pub const WINDOW_SIZE: (f32, f32) = (390.0, 844.0);

/// Which of the app's main surfaces is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Library,
    Preview,
    Edit,
}

/// Autosave state shown next to the document name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Saved,
    Saving,
    Failed,
}

impl SaveStatus {
    /// The zh-CN status copy shown for this state.
    pub fn label(self) -> &'static str {
        match self {
            SaveStatus::Saved => strings::SAVED,
            SaveStatus::Saving => strings::SAVING,
            SaveStatus::Failed => strings::SAVE_FAILED,
        }
    }
}

/// Autosave bookkeeping for the open document.
#[derive(Clone, Debug)]
pub struct Autosave {
    pub status: SaveStatus,
    /// Absolute app-clock time (seconds) when the debounced write is due.
    pub due: Option<f64>,
    /// Source known to match disk (loaded or successfully written).
    pub saved_source: String,
}

impl Autosave {
    /// Autosave state for a document just read from disk.
    pub fn saved(source: String) -> Self {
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
    /// Markdown source as read from the provider.
    pub source: String,
}

/// A file that could not be opened from its library card.
#[derive(Clone, Debug)]
pub struct OpenError {
    /// Display file name shown in the banner.
    pub name: String,
    pub error: FileError,
}

/// A background image decode/re-encode job whose result is collected by the app poll.
struct ImageJob {
    result: std::sync::mpsc::Receiver<Result<Vec<u8>, crate::images::EmbedError>>,
    name: Option<String>,
}

/// Everything the current screen derives from: the notes root, the loaded library listing, the
/// open document and the app's UI-local caches.
pub struct State {
    /// The notes root provider (local directory on the host, SAF tree on Android) and its
    /// folder-authorization state.
    pub root: NotesRoot,
    /// Current surface; the app starts on the library.
    pub screen: Screen,
    /// The currently open document, kept while browsing the library so its card stays marked.
    pub doc: Option<Document>,
    /// Grouped listing of the notes root.
    pub library: Library,
    /// Flattened rows of [`State::library`] for the virtualized list.
    pub rows: Vec<LibraryRow>,
    /// Last scroll offset of the library list, restored when returning from the preview.
    pub library_scroll: f32,
    /// Non-blocking banner when opening a file card failed.
    pub open_error: Option<OpenError>,
    /// Decoded embedded images, keyed by their Markdown source string.
    pub images: ImageStore,
    /// Platform image picker seam (fixed local file on host/headless; system picker on Android).
    pub image_picker: Box<dyn ImagePicker>,
    /// True while an asynchronous platform picker is open and its result is polled.
    pub image_pick_pending: bool,
    /// Background decode/re-encode job for a picked or pasted image.
    image_job: Option<ImageJob>,
    /// Non-blocking image warning shown on the edit screen until the next successful embed.
    pub image_error: Option<&'static str>,
    /// Non-blocking error shown on the folder gate when picking/persisting the folder failed.
    pub folder_error: Option<FolderError>,
    /// App-owned editing model bound to the source `TextArea`.
    pub editor: TextEdit,
    /// Autosave status for the open document.
    pub autosave: Autosave,
    /// Selected tab index of each `tabs` block, keyed by its custom-block id. UI-only view
    /// state: switching tabs never edits the open document's `source`.
    pub active_tabs: HashMap<usize, usize>,
    /// Expanded/collapsed state of each `fold` block, keyed by its custom-block id; missing ids
    /// default to collapsed. UI-only view state: toggling never edits `source`.
    pub expanded_folds: HashMap<usize, bool>,
    /// Whether the slash command palette is showing over the edit screen.
    pub palette_open: bool,
    /// Custom-block kind sequence of the open document's source at the last edit/open; used to
    /// clear per-block UI state whenever editing changes the sequence of custom blocks.
    block_shape: Vec<crate::blocks::CustomKind>,
}

impl State {
    /// Builds state for a local notes root and loads the library listing. The app opens on the
    /// library.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::with_root(NotesRoot::local(LocalDir::new(root)))
    }

    /// Builds state around a platform notes root. The library loads only when the root is already
    /// authorized; otherwise the first view shows onboarding or the revoked prompt.
    pub fn with_root(root: NotesRoot) -> Self {
        let mut state = Self {
            root,
            screen: Screen::Library,
            doc: None,
            library: Library::default(),
            rows: Vec::new(),
            library_scroll: 0.0,
            open_error: None,
            images: ImageStore::default(),
            image_picker: default_image_picker(),
            image_pick_pending: false,
            image_job: None,
            image_error: None,
            folder_error: None,
            editor: TextEdit::default(),
            autosave: Autosave::default(),
            active_tabs: HashMap::new(),
            expanded_folds: HashMap::new(),
            palette_open: false,
            block_shape: Vec::new(),
        };
        if state.folder_state() == FolderState::Ready {
            state.reload_library();
        }
        state
    }

    /// Authorization state of the 「我的笔记」 folder.
    pub fn folder_state(&self) -> FolderState {
        self.root.state()
    }

    /// Asks the platform to open its folder picker (SAF folder picker on Android), surfacing a
    /// launch failure non-blockingly on the gate. On host/fake providers an immediate grant is
    /// picked up right away; on Android the real picker result arrives on lifecycle resume/focus.
    pub fn pick_folder(&mut self) -> bool {
        self.folder_error = None;
        let launched = self.root.pick_folder();
        if !launched {
            self.folder_error = Some(FolderError::PickerFailed);
        }
        let _ = self.sync_folder();
        launched
    }

    /// Re-checks folder authorization (explicit lifecycle/error sync, never a timer poll). When
    /// it changes, enters the library on a fresh grant or stops showing a stale listing when
    /// access was revoked. Also picks up one-shot platform picker failures. Returns true when a
    /// redraw is due.
    pub fn sync_folder(&mut self) -> bool {
        let changed = self.root.sync();
        let error = self.root.take_folder_error();
        if let Some(error) = error {
            self.folder_error = Some(error);
        }
        if changed {
            match self.folder_state() {
                FolderState::Ready => {
                    self.folder_error = None;
                    self.screen = Screen::Library;
                    self.reload_library();
                }
                FolderState::Unselected | FolderState::Revoked => {
                    self.open_error = None;
                    self.library = Library::default();
                    self.rows.clear();
                }
            }
        }
        changed || error.is_some()
    }

    /// Updates cached authorization after a list/read/write error without re-entering the library
    /// (used by operations that already know they failed, e.g. a revoked SAF permission).
    fn sync_folder_after_error(&mut self) {
        let changed = self.root.sync();
        if let Some(error) = self.root.take_folder_error() {
            self.folder_error = Some(error);
        }
        if changed && self.folder_state() != FolderState::Ready {
            self.open_error = None;
            self.library = Library::default();
            self.rows.clear();
        }
    }

    /// Re-reads the notes root listing (used at launch and by the error state's retry button).
    pub fn reload_library(&mut self) {
        self.library = Library::load(&self.root);
        self.rows = self.library.rows();
        self.open_error = None;
        if self.library.error.is_some()
            || self
                .library
                .folders
                .iter()
                .any(|folder| folder.error.is_some())
        {
            self.sync_folder_after_error();
        }
    }

    /// Opens a root-relative note in the preview. A missing or unreadable file keeps the library
    /// visible and records a non-blocking banner instead of panicking.
    pub fn open_note(&mut self, rel_path: &str) -> bool {
        // Flush any pending edits to the currently open document before switching files. A failed
        // write must block navigation so in-memory edits are never silently discarded.
        if self.flush_pending().is_err() {
            return false;
        }
        match FileProvider::read_text(&self.root, rel_path) {
            Ok(source) => {
                let shape = crate::blocks::custom_shape(&source);
                self.editor.replace_text(source.clone());
                self.autosave = Autosave::saved(source.clone());
                self.doc = Some(Document {
                    name: library::file_name(rel_path).to_owned(),
                    rel_path: rel_path.to_owned(),
                    source,
                });
                self.screen = Screen::Preview;
                self.open_error = None;
                self.image_error = None;
                self.image_pick_pending = false;
                self.image_job = None;
                self.active_tabs.clear();
                self.expanded_folds.clear();
                self.block_shape = shape;
                true
            }
            Err(error) => {
                self.sync_folder_after_error();
                if self.folder_state() == FolderState::Ready {
                    self.open_error = Some(OpenError {
                        name: library::file_name(rel_path).to_owned(),
                        error,
                    });
                }
                false
            }
        }
    }

    /// Returns from the document to the library, keeping the open document marked. Pending edits
    /// are flushed first; if that write fails the screen stays put with 「保存失败」 and the
    /// retry affordance, so leaving the document can never discard in-memory edits.
    pub fn back_to_library(&mut self) {
        if self.flush_pending().is_err() {
            return;
        }
        self.screen = Screen::Library;
        self.open_error = None;
        self.image_error = None;
        self.image_pick_pending = false;
    }

    /// Switches the open document from preview to the source editor.
    pub fn enter_edit(&mut self) {
        if self.doc.is_some() {
            self.screen = Screen::Edit;
        }
    }

    /// Switches the open document from the source editor back to the rendered preview.
    pub fn show_preview(&mut self) {
        if self.doc.is_some() {
            self.screen = Screen::Preview;
        }
    }

    /// Opens the slash command palette over the editor without touching `source`.
    pub fn open_palette(&mut self) {
        if self.screen == Screen::Edit && self.doc.is_some() {
            self.palette_open = true;
        }
    }

    /// Closes the slash command palette without touching `source`.
    pub fn close_palette(&mut self) {
        self.palette_open = false;
    }

    /// Inserts the standard fenced snippet for `command` at the editor caret (or appends it to
    /// the end of `source` when the editor has no usable caret/edit state), mirrors the result
    /// into the open document so the existing autosave path runs, closes the palette and returns
    /// focus to the editor with the caret at the end of the inserted snippet. The image command
    /// instead starts the platform picker flow (`request_image_embed`).
    pub fn insert_command(&mut self, command: SlashCommand, tx: &mut Tx) {
        if let Some(snippet) = command.snippet() {
            self.insert_snippet(snippet, tx);
        } else {
            self.request_image_embed(tx);
        }
    }

    /// Starts the platform image picker flow for the palette's 「嵌入图片」 command, clearing any
    /// previous image warning. Cancelling or failing never mutates `source` or autosave state.
    pub fn request_image_embed(&mut self, tx: &mut Tx) {
        self.image_error = None;
        let outcome = self.image_picker.pick();
        self.handle_pick_outcome(outcome, tx);
    }

    /// Applies one picker outcome: picked bytes go through the shared re-encode pipeline, while
    /// cancel/pending/failure only close the palette and return focus to the editor.
    pub fn handle_pick_outcome(&mut self, outcome: PickOutcome, tx: &mut Tx) {
        match outcome {
            PickOutcome::Picked(image) => {
                if self.screen != Screen::Edit || self.doc.is_none() {
                    self.image_pick_pending = false;
                    return;
                }
                self.embed_image_bytes(&image.bytes, image.name.as_deref(), tx);
            }
            PickOutcome::Pending => {
                self.image_pick_pending = true;
                self.palette_open = false;
                tx.focus("source-editor", false);
            }
            PickOutcome::Cancelled => {
                self.palette_open = false;
                tx.focus("source-editor", false);
            }
            PickOutcome::Failed(error) => {
                self.image_error = Some(match error {
                    ImagePickError::PickerUnavailable => strings::IMAGE_ERROR_PICKER,
                    ImagePickError::ReadFailed => strings::IMAGE_ERROR_READ,
                    ImagePickError::TooLarge => strings::IMAGE_ERROR_TOO_LARGE,
                });
                self.palette_open = false;
                tx.focus("source-editor", false);
            }
        }
    }

    /// Starts the unified image re-encode-to-cap pipeline off the UI thread. The worker owns the
    /// raw bytes and sends the JPEG/error result back; [`poll`] collects it and inserts
    /// `![alt](data:image/jpeg;base64,...)` at the caret through [`State::insert_snippet`] (or
    /// shows the non-blocking error banner). Failures leave the document untouched.
    pub fn embed_image_bytes(&mut self, bytes: &[u8], name: Option<&str>, tx: &mut Tx) {
        if self.screen != Screen::Edit || self.doc.is_none() {
            return;
        }
        let owned = bytes.to_vec();
        let (sender, receiver) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("amarkdown-image-encode".to_owned())
            .spawn(move || {
                let result = crate::images::encode_image_for_embed(&owned);
                let _ = sender.send(result);
            });
        if spawned.is_err() {
            // Thread creation failure: fall back to the same pipeline synchronously rather than
            // dropping the user's image.
            let result = crate::images::encode_image_for_embed(bytes);
            self.finish_image_job(result, name.map(str::to_owned), tx);
            return;
        }
        self.image_job = Some(ImageJob {
            result: receiver,
            name: name.map(str::to_owned),
        });
    }

    /// Applies a finished background image job: success inserts the markdown image at the caret,
    /// failure shows the distinct non-blocking error banner and refocuses the editor.
    fn finish_image_job(
        &mut self,
        result: Result<Vec<u8>, crate::images::EmbedError>,
        name: Option<String>,
        tx: &mut Tx,
    ) {
        if self.screen != Screen::Edit || self.doc.is_none() {
            return;
        }
        match result {
            Ok(jpeg) => {
                let alt = crate::images::sanitize_alt(name.as_deref());
                let data_url = crate::images::jpeg_data_url(&jpeg);
                let markdown = crate::images::markdown_image(&alt, &data_url);
                self.image_error = None;
                self.insert_snippet(&markdown, tx);
            }
            Err(error) => {
                self.image_error = Some(error.message());
                self.palette_open = false;
                tx.focus("source-editor", false);
            }
        }
    }

    /// Polls the background image job for a one-shot result. Returns true when state changed.
    fn poll_image_job(&mut self, tx: &mut Tx) -> bool {
        let Some(job) = self.image_job.as_ref() else {
            return false;
        };
        match job.result.try_recv() {
            Ok(result) => {
                let job = self.image_job.take().expect("checked above");
                self.finish_image_job(result, job.name, tx);
                true
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => false,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                let job = self.image_job.take().expect("checked above");
                self.finish_image_job(Err(crate::images::EmbedError::InvalidImage), job.name, tx);
                true
            }
        }
    }

    /// True while a picked/pasted image is still being decoded and re-encoded in the background.
    pub fn image_job_pending(&self) -> bool {
        self.image_job.is_some()
    }

    /// Editor paste hook: clipboard images go through the same pipeline as picked images; any
    /// other clipboard content returns `false` so the editor's normal text paste still runs.
    pub fn on_editor_paste(&mut self, content: &rune::ClipboardContent, tx: &mut Tx) -> bool {
        let Some(image) = content.image() else {
            return false;
        };
        let bytes = image.png().to_vec();
        self.image_error = None;
        self.embed_image_bytes(&bytes, None, tx);
        true
    }

    /// Inserts `snippet` at the current caret/selection (`TextEdit::insert` replaces any
    /// selection and moves the caret past the snippet), with an append-at-end fallback.
    pub fn insert_snippet(&mut self, snippet: &str, tx: &mut Tx) {
        let Some(doc) = self.doc.as_ref() else {
            return;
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
        self.on_editor_change(tx);
        self.palette_open = false;
        tx.focus("source-editor", false);
    }

    /// TextArea key-preview hook: a plain `/` typed outside an IME composition opens the slash
    /// palette and is consumed before the editor inserts it, so the slash never enters `source`
    /// and the caret stays where it was.
    pub fn on_editor_key_preview(&mut self, ev: &KeyEvent, _tx: &mut Tx) -> bool {
        let plain_slash = matches!(&ev.key, Key::Text(text) if text == "/")
            && !(ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo);
        if plain_slash
            && !self.editor.is_composing()
            && self.screen == Screen::Edit
            && self.doc.is_some()
        {
            self.palette_open = true;
            return true;
        }
        false
    }

    /// Mirrors the editor's text into the open document after a user edit and arms the debounced
    /// autosave. Rapid edits only push the deadline out; the latest source wins.
    pub fn on_editor_change(&mut self, tx: &mut Tx) {
        let text = self.editor.text.clone();
        let shape = crate::blocks::custom_shape(&text);
        let changed_source = {
            let Some(doc) = self.doc.as_mut() else {
                return;
            };
            if doc.source == text {
                return;
            }
            doc.source = text;
            if doc.source == self.autosave.saved_source {
                // Reverted to exactly what is on disk: nothing to write.
                self.autosave.status = SaveStatus::Saved;
                self.autosave.due = None;
            } else {
                self.autosave.status = SaveStatus::Saving;
                let due = tx.clock() + AUTOSAVE_DEBOUNCE;
                self.autosave.due = Some(due);
                tx.wake_at(due);
            }
            true
        };
        if changed_source && shape != self.block_shape {
            // Blocks were inserted, removed or reordered: old ordinals may now point at a
            // different block, so drop per-block UI state rather than migrate it.
            self.block_shape = shape;
            self.active_tabs.clear();
            self.expanded_folds.clear();
        }
    }

    /// Whether the open document has edits not yet written to disk.
    pub fn is_dirty(&self) -> bool {
        self.doc.as_ref().is_some_and(|doc| {
            doc.source != self.autosave.saved_source || self.autosave.due.is_some()
        })
    }

    /// Writes the open document's current source to the provider now (serialized on the UI
    /// thread; the latest source always wins). Returns `Ok(changed)` when the file is saved or
    /// there was nothing to write, and `Err(error)` when the write failed (in-memory source is
    /// kept and `status` becomes 「保存失败」).
    pub fn flush_pending(&mut self) -> Result<bool, FileError> {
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
        match FileProvider::write(&self.root, &rel_path, snapshot.as_bytes()) {
            Ok(()) => {
                self.autosave.saved_source = snapshot;
                self.autosave.status = SaveStatus::Saved;
                Ok(true)
            }
            Err(error) => {
                // Keep the in-memory source and surface the failure so the user can retry.
                self.autosave.status = SaveStatus::Failed;
                self.sync_folder_after_error();
                Err(error)
            }
        }
    }

    /// Poll hook: performs the debounced write once the deadline has passed.
    pub fn poll_autosave(&mut self, now: f64) -> bool {
        let Some(due) = self.autosave.due else {
            return false;
        };
        if now + 1e-6 < due {
            return false;
        }
        // A failed write still transitions the status to 保存失败, so a redraw is due either way.
        self.flush_pending().unwrap_or(true)
    }

    /// Retries a failed save on the next poll (woken immediately).
    pub fn retry_save(&mut self, tx: &mut Tx) {
        if self.doc.is_none() || !self.is_dirty() {
            return;
        }
        self.autosave.status = SaveStatus::Saving;
        let now = tx.clock();
        self.autosave.due = Some(now);
        tx.wake_at(now);
    }

    /// File name of the open document, if any.
    pub fn doc_name(&self) -> Option<&str> {
        self.doc.as_ref().map(|doc| doc.name.as_str())
    }

    /// Source of the open document, or empty when none is open.
    pub fn source(&self) -> &str {
        self.doc
            .as_ref()
            .map(|doc| doc.source.as_str())
            .unwrap_or("")
    }

    /// Selected tab index of the `tabs` block with custom-block id `id`; defaults to the first.
    pub fn active_tab(&self, id: usize) -> usize {
        self.active_tabs.get(&id).copied().unwrap_or(0)
    }

    /// Records the selected tab of a `tabs` block (pure view state; `source` is untouched).
    pub fn select_tab(&mut self, id: usize, tab: usize) {
        self.active_tabs.insert(id, tab);
    }

    /// Whether the `fold` block with custom-block id `id` is expanded; defaults to collapsed.
    pub fn fold_expanded(&self, id: usize) -> bool {
        self.expanded_folds.get(&id).copied().unwrap_or(false)
    }

    /// Toggles the expanded/collapsed UI state of a `fold` block (never edits `source`).
    pub fn toggle_fold(&mut self, id: usize) {
        let expanded = !self.fold_expanded(id);
        self.expanded_folds.insert(id, expanded);
    }

    /// `AMARKDOWN_ROOT` when set, otherwise the repository's `fixtures/` directory.
    pub fn default_root() -> PathBuf {
        if let Some(dir) = std::env::var_os(ROOT_ENV).filter(|dir| !dir.is_empty()) {
            return PathBuf::from(dir);
        }
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
    }
}

/// Host builds use the fixed-local-file fake; Android launches its system picker bridge.
#[cfg(target_os = "android")]
fn default_image_picker() -> Box<dyn ImagePicker> {
    Box::new(crate::android::image_picker())
}

/// Host builds use the fixed-local-file fake; Android launches its system picker bridge.
#[cfg(not(target_os = "android"))]
fn default_image_picker() -> Box<dyn ImagePicker> {
    Box::new(crate::image_picker::FileImagePicker::unset())
}

impl Default for State {
    fn default() -> Self {
        #[cfg(not(target_os = "android"))]
        let state = {
            let root = NotesRoot::local(LocalDir::new(Self::default_root()));
            let mut state = Self::with_root(root);
            // Host/headless-only launch override; Android always starts library-first.
            if let Some(open) = std::env::var_os(OPEN_ENV).filter(|path| !path.is_empty())
                && let Some(open) = open.to_str()
            {
                state.open_note(open);
            }
            state
        };
        #[cfg(target_os = "android")]
        let state = {
            let root = NotesRoot::new(crate::android::saf_provider());
            Self::with_root(root)
        };
        state
    }
}

/// Per-frame poll: performs the debounced autosave write when due and collects one-shot results
/// from asynchronous platform image pickers. Folder authorization is never timer-polled; it is
/// synced on lifecycle transitions and after permission/list/read/write errors instead.
pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let mut changed = s.poll_autosave(t);
    if s.image_pick_pending {
        tx.wake_after(Duration::from_millis(250));
        if let Some(outcome) = s.image_picker.take_result() {
            s.image_pick_pending = false;
            s.handle_pick_outcome(outcome, tx);
            changed = true;
        }
    }
    if s.image_job.is_some() {
        tx.wake_after(Duration::from_millis(50));
        changed |= s.poll_image_job(tx);
    }
    changed
}

/// The `AppSpec` used by both the windowed/headless binary and the headless test runtime.
pub fn app_spec() -> AppSpec<State> {
    let mut spec = AppSpec::new(strings::APP_TITLE, WINDOW_SIZE, State::default, view::view);
    spec.poll = Some(poll);
    spec
}

/// The app built from [`app_spec`], kept as an [`App`](rune::App) so lifecycle hooks can be
/// attached.
pub fn app() -> rune::App<State> {
    app_with_state(State::default())
}

/// [`app`] seeded with an explicit state (headless tests point [`State::root`] at a temp dir).
/// Going to the background, losing focus, or closing flushes pending edits immediately instead
/// of waiting for the debounce timer.
pub fn app_with_state(state: State) -> rune::App<State> {
    rune::App::new(app_spec())
        .with_state(state)
        .on_focus(|s: &mut State, focused, _tx| {
            if focused {
                // Returning from the system folder picker / another app is the only time folder
                // authorization is re-checked on Android (no high-frequency SAF polling).
                s.sync_folder();
            } else {
                let _ = s.flush_pending();
            }
        })
        .on_visibility(|s: &mut State, visible, _tx| {
            if visible {
                s.sync_folder();
            } else {
                let _ = s.flush_pending();
            }
        })
        .on_close(|s: &mut State, _tx| {
            let _ = s.flush_pending();
        })
}

/// Entry point used by Rune's Android host (`rune::android_main!`) and the desktop binary.
pub fn start() {
    app().run();
}
