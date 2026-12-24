//! Application state and `AppSpec` wiring for the real Rune app.

use std::path::{Path, PathBuf};

use rune::AppSpec;

use crate::files::LocalDir;
use crate::images::ImageStore;
use crate::strings;
use crate::view;

/// The fixture document opened when the app starts.
pub const DEFAULT_DOC: &str = "preview.md";
/// Host environment variable that points the local directory provider at another notes root.
pub const ROOT_ENV: &str = "AMARKDOWN_ROOT";
/// Default portrait phone viewport in points.
pub const WINDOW_SIZE: (f32, f32) = (390.0, 844.0);

/// Everything the current screen derives from: the document read from the local directory and
/// the app's UI-local caches.
pub struct State {
    /// Local directory the document came from (the host stand-in for the SAF tree).
    pub root: LocalDir,
    /// File name inside the root.
    pub doc_name: String,
    /// Markdown source as read from disk.
    pub source: String,
    /// Decoded embedded images, keyed by their Markdown source string.
    pub images: ImageStore,
}

impl State {
    /// Opens `doc_name` from `root` with the local directory provider. A missing or unreadable
    /// document yields an empty source rather than a panic.
    pub fn open(root: impl Into<PathBuf>, doc_name: &str) -> Self {
        let root = LocalDir::new(root);
        let source = root.read_text(doc_name).unwrap_or_default();
        Self {
            root,
            doc_name: doc_name.to_owned(),
            source,
            images: ImageStore::default(),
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

impl Default for State {
    fn default() -> Self {
        Self::open(Self::default_root(), DEFAULT_DOC)
    }
}

/// The `AppSpec` used by both the windowed/headless binary and the headless test runtime.
pub fn app_spec() -> AppSpec<State> {
    AppSpec::new(strings::APP_TITLE, WINDOW_SIZE, State::default, view::view)
}
