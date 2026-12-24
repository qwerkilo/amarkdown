//! Application state and `AppSpec` wiring for the real Rune app.

use std::path::{Path, PathBuf};

use rune::{AppSpec, Key, KeyEvent, Tx};

use crate::blocks::BlockView;
use crate::files::{FileError, LocalDir};
use crate::image_picker::ImagePicker;
use crate::image_session::{ImageEffect, ImageSession};
use crate::images::ImageStore;
use crate::library::{self, Library, LibraryRow};
use crate::palette::SlashCommand;
use crate::root::{FolderError, FolderState, NotesRoot};
use crate::strings;
use crate::view;

pub use crate::session::{
    AUTOSAVE_DEBOUNCE, Document, EditOutcome, EditingSession, OpenFailure, PollOutcome, SaveStatus,
};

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

/// A file that could not be opened from its library card.
#[derive(Clone, Debug)]
pub struct OpenError {
    /// Display file name shown in the banner.
    pub name: String,
    pub error: FileError,
}

/// Everything the current screen derives from: the notes root, the loaded library listing, the
/// open document and the app's UI-local caches.
pub struct State {
    /// The notes root provider (local directory on the host, SAF tree on Android) and its
    /// folder-authorization state.
    pub root: NotesRoot,
    /// Current surface; the app starts on the library.
    pub screen: Screen,
    /// The open document, its source buffer and autosave state, kept while browsing the library
    /// so its card stays marked.
    pub session: EditingSession,
    /// Block view: ordered blocks recognised in the open document's source plus per-block tab
    /// and fold view state.
    pub blocks: BlockView,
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
    /// In-progress image choice/preparation/embedding operation and its pending state/error.
    pub image_session: ImageSession,
    /// Non-blocking error shown on the folder gate when picking/persisting the folder failed.
    pub folder_error: Option<FolderError>,
    /// Whether the slash command palette is showing over the edit screen.
    pub palette_open: bool,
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
            session: EditingSession::default(),
            blocks: BlockView::default(),
            library: Library::default(),
            rows: Vec::new(),
            library_scroll: 0.0,
            open_error: None,
            images: ImageStore::default(),
            image_session: ImageSession::new(default_image_picker()),
            folder_error: None,
            palette_open: false,
        };
        if state.folder_state() == FolderState::Ready {
            state.reload_library();
        }
        state
    }

    /// Replaces the default platform image picker seam (constructor injection for tests).
    pub fn with_image_picker(mut self, picker: Box<dyn ImagePicker>) -> Self {
        self.image_session = ImageSession::new(picker);
        self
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
        match self.session.open(&self.root, rel_path) {
            Ok(()) => {
                self.blocks.sync(self.session.source());
                self.image_session.reset();
                self.screen = Screen::Preview;
                self.open_error = None;
                true
            }
            Err(OpenFailure::Flush(_)) => {
                self.sync_folder_after_error();
                false
            }
            Err(OpenFailure::Read(error)) => {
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
        if self.session.flush(&self.root).is_err() {
            self.sync_folder_after_error();
            return;
        }
        self.image_session.reset();
        self.screen = Screen::Library;
        self.open_error = None;
    }

    /// Switches the open document from preview to the source editor.
    pub fn enter_edit(&mut self) {
        if self.session.doc().is_some() {
            self.screen = Screen::Edit;
        }
    }

    /// Switches the open document from the source editor back to the rendered preview.
    pub fn show_preview(&mut self) {
        if self.session.doc().is_some() {
            self.screen = Screen::Preview;
        }
    }

    /// True when the edit screen has an open document that image insertion can target.
    fn can_embed(&self) -> bool {
        self.screen == Screen::Edit && self.session.doc().is_some()
    }

    /// Opens the slash command palette over the editor without touching `source`.
    pub fn open_palette(&mut self) {
        if self.can_embed() {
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
    /// instead starts the image session's platform picker flow.
    pub fn insert_command(&mut self, command: SlashCommand, tx: &mut Tx) {
        if let Some(snippet) = command.snippet() {
            let outcome = self.session.insert_snippet(snippet, tx.clock());
            self.apply_edit_outcome(outcome, tx);
            self.palette_open = false;
            tx.focus("source-editor", false);
        } else if self.can_embed() {
            let effect = self.image_session.request_pick();
            self.apply_image_effect(effect, tx);
        }
    }

    /// Applies an image-session effect to app UI state. Insertion and palette/focus changes only
    /// happen while the edit screen can embed into the open document; returns the redraw flag.
    fn apply_image_effect(&mut self, effect: ImageEffect, tx: &mut Tx) -> bool {
        let ImageEffect {
            changed,
            close_palette_focus,
            insert_markdown,
        } = effect;
        if self.can_embed() {
            if let Some(markdown) = insert_markdown {
                let outcome = self.session.insert_snippet(&markdown, tx.clock());
                self.apply_edit_outcome(outcome, tx);
            }
            if close_palette_focus {
                self.palette_open = false;
                tx.focus("source-editor", false);
            }
        }
        changed
    }

    /// Editor paste hook: clipboard images go through the same pipeline as picked images; any
    /// other clipboard content returns `false` so the editor's normal text paste still runs.
    /// Image content returns `true` even if the current state cannot embed.
    pub fn on_editor_paste(&mut self, content: &rune::ClipboardContent, tx: &mut Tx) -> bool {
        let Some(image) = content.image() else {
            return false;
        };
        if self.can_embed() {
            let effect = self.image_session.embed_bytes(image.png(), None);
            self.apply_image_effect(effect, tx);
        }
        true
    }

    /// TextArea key-preview hook: a plain `/` typed outside an IME composition opens the slash
    /// palette and is consumed before the editor inserts it, so the slash never enters `source`
    /// and the caret stays where it was.
    pub fn on_editor_key_preview(&mut self, ev: &KeyEvent, _tx: &mut Tx) -> bool {
        let plain_slash = matches!(&ev.key, Key::Text(text) if text == "/")
            && !(ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo);
        if plain_slash && !self.session.editor().is_composing() && self.can_embed() {
            self.palette_open = true;
            return true;
        }
        false
    }

    /// Mirrors the editor's text into the open document after a user edit and arms the debounced
    /// autosave. Rapid edits only push the deadline out; the latest source wins.
    pub fn on_editor_change(&mut self, tx: &mut Tx) {
        let outcome = self.session.edit_changed(tx.clock());
        self.apply_edit_outcome(outcome, tx);
    }

    /// Applies a session edit outcome to State-owned UI state: syncs the block view (which clears
    /// per-block UI state when the custom-block shape changed) and arms the debounce wake when a
    /// write is pending.
    fn apply_edit_outcome(&mut self, outcome: EditOutcome, tx: &mut Tx) {
        if outcome.source_changed {
            self.blocks.sync(self.session.source());
        }
        if let Some(due) = outcome.due {
            tx.wake_at(due);
        }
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
/// from the image session (asynchronous platform pickers and encode jobs). Folder authorization
/// is never timer-polled; it is synced on lifecycle transitions and after permission/list/read/
/// write errors instead.
pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let outcome = s.session.poll(t, &s.root);
    if outcome.error.is_some() {
        s.sync_folder_after_error();
    }
    let mut changed = outcome.changed;
    let effect = s.image_session.poll();
    changed |= s.apply_image_effect(effect, tx);
    if let Some(interval) = s.image_session.poll_interval() {
        tx.wake_after(interval);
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
            } else if s.session.flush(&s.root).is_err() {
                s.sync_folder_after_error();
            }
        })
        .on_visibility(|s: &mut State, visible, _tx| {
            if visible {
                s.sync_folder();
            } else if s.session.flush(&s.root).is_err() {
                s.sync_folder_after_error();
            }
        })
        .on_close(|s: &mut State, _tx| {
            if s.session.flush(&s.root).is_err() {
                s.sync_folder_after_error();
            }
        })
}

/// Entry point used by Rune's Android host (`rune::android_main!`) and the desktop binary.
pub fn start() {
    app().run();
}
