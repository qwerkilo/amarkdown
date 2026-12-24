//! Application state and `AppSpec` wiring for the real Rune app.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rune::{AppSpec, Tx};

use crate::files::{FileError, FileProvider, LocalDir};
use crate::images::ImageStore;
use crate::library::{self, Library, LibraryRow};
use crate::root::{FolderState, NotesRoot};
use crate::strings;
use crate::view;

/// How often the poll re-checks platform folder authorization (picker result, Settings revoke).
const FOLDER_POLL_INTERVAL: f64 = 0.25;

/// The fixture document opened when the app starts at preview through [`OPEN_ENV`].
pub const DEFAULT_DOC: &str = "preview.md";
/// Host environment variable that points the local directory provider at another notes root.
pub const ROOT_ENV: &str = "AMARKDOWN_ROOT";
/// Host environment variable naming a document to open on launch (skips the library start).
pub const OPEN_ENV: &str = "AMARKDOWN_OPEN";
/// Default portrait phone viewport in points.
pub const WINDOW_SIZE: (f32, f32) = (390.0, 844.0);

/// Which of the app's main surfaces is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Library,
    Preview,
}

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
    /// Logical time of the last folder-authorization poll.
    last_folder_poll: f64,
    /// Selected tab index of each `tabs` block, keyed by its custom-block id. UI-only view
    /// state: switching tabs never edits the open document's `source`.
    pub active_tabs: HashMap<usize, usize>,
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
            last_folder_poll: f64::NEG_INFINITY,
            active_tabs: HashMap::new(),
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

    /// Asks the platform to open its folder picker (SAF folder picker on Android).
    pub fn pick_folder(&mut self) -> bool {
        self.root.pick_folder()
    }

    /// Re-checks folder authorization; when it changes, enters the library on a fresh grant or
    /// stops showing a stale listing when access was revoked. Returns true when a redraw is due.
    pub fn sync_folder(&mut self) -> bool {
        if !self.root.sync() {
            return false;
        }
        match self.folder_state() {
            FolderState::Ready => {
                self.screen = Screen::Library;
                self.reload_library();
            }
            FolderState::Unselected | FolderState::Revoked => {
                self.open_error = None;
                self.library = Library::default();
                self.rows.clear();
            }
        }
        true
    }

    /// Re-reads the notes root listing (used at launch and by the error state's retry button).
    pub fn reload_library(&mut self) {
        self.library = Library::load(&self.root);
        self.rows = self.library.rows();
        self.open_error = None;
    }

    /// Opens a root-relative note in the preview. A missing or unreadable file keeps the library
    /// visible and records a non-blocking banner instead of panicking.
    pub fn open_note(&mut self, rel_path: &str) -> bool {
        match FileProvider::read_text(&self.root, rel_path) {
            Ok(source) => {
                self.doc = Some(Document {
                    name: library::file_name(rel_path).to_owned(),
                    rel_path: rel_path.to_owned(),
                    source,
                });
                self.screen = Screen::Preview;
                self.open_error = None;
                self.active_tabs.clear();
                true
            }
            Err(error) => {
                self.open_error = Some(OpenError {
                    name: library::file_name(rel_path).to_owned(),
                    error,
                });
                false
            }
        }
    }

    /// Returns from the preview to the library, keeping the open document marked.
    pub fn back_to_library(&mut self) {
        self.screen = Screen::Library;
        self.open_error = None;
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

    /// `AMARKDOWN_ROOT` when set, otherwise the repository's `fixtures/` directory.
    pub fn default_root() -> PathBuf {
        if let Some(dir) = std::env::var_os(ROOT_ENV).filter(|dir| !dir.is_empty()) {
            return PathBuf::from(dir);
        }
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
    }
}

impl Default for State {
    fn default() -> Self {
        #[cfg(target_os = "android")]
        let root = NotesRoot::new(crate::android::saf_provider());
        #[cfg(not(target_os = "android"))]
        let root = NotesRoot::local(LocalDir::new(Self::default_root()));
        let mut state = Self::with_root(root);
        if let Some(open) = std::env::var_os(OPEN_ENV).filter(|path| !path.is_empty())
            && let Some(open) = open.to_str()
        {
            state.open_note(open);
        }
        state
    }
}

/// Per-frame poll: re-checks folder authorization on platforms where it can change outside the
/// app (the system SAF picker returns, or the user revokes access in Settings).
pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    if !s.root.watches_access() {
        return false;
    }
    tx.wake_after(Duration::from_millis(250));
    if t >= s.last_folder_poll && t - s.last_folder_poll < FOLDER_POLL_INTERVAL {
        return false;
    }
    s.last_folder_poll = t;
    s.sync_folder()
}

/// The `AppSpec` used by both the windowed/headless binary and the headless test runtime.
pub fn app_spec() -> AppSpec<State> {
    let mut spec = AppSpec::new(strings::APP_TITLE, WINDOW_SIZE, State::default, view::view);
    spec.poll = Some(poll);
    spec
}

/// Entry point used by Rune's Android host (`rune::android_main!`) and the desktop binary.
pub fn start() {
    rune::run(app_spec());
}
