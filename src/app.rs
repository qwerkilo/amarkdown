//! Application state and `AppSpec` wiring for the real Rune app.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rune::AppSpec;

use crate::files::{FileError, FileProvider, LocalDir};
use crate::images::ImageStore;
use crate::library::{self, Library, LibraryRow};
use crate::strings;
use crate::view;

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
    /// Local directory the library reads from (the host stand-in for the SAF tree).
    pub root: LocalDir,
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
    /// Selected tab index of each `tabs` block, keyed by its custom-block id. UI-only view
    /// state: switching tabs never edits the open document's `source`.
    pub active_tabs: HashMap<usize, usize>,
    /// Expanded/collapsed state of each `fold` block, keyed by its custom-block id; missing ids
    /// default to collapsed. UI-only view state: toggling never edits `source`.
    pub expanded_folds: HashMap<usize, bool>,
}

impl State {
    /// Builds state for a notes root and loads the library listing. The app opens on the library.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        let mut state = Self {
            root: LocalDir::new(root),
            screen: Screen::Library,
            doc: None,
            library: Library::default(),
            rows: Vec::new(),
            library_scroll: 0.0,
            open_error: None,
            images: ImageStore::default(),
            active_tabs: HashMap::new(),
            expanded_folds: HashMap::new(),
        };
        state.reload_library();
        state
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
                self.expanded_folds.clear();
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

impl Default for State {
    fn default() -> Self {
        let mut state = Self::new(Self::default_root());
        if let Some(open) = std::env::var_os(OPEN_ENV).filter(|path| !path.is_empty())
            && let Some(open) = open.to_str()
        {
            state.open_note(open);
        }
        state
    }
}

/// The `AppSpec` used by both the windowed/headless binary and the headless test runtime.
pub fn app_spec() -> AppSpec<State> {
    AppSpec::new(strings::APP_TITLE, WINDOW_SIZE, State::default, view::view)
}
