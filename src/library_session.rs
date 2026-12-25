//! Library session: the notes-root authorization together with the loaded library listing, its
//! scroll and error view state, and the operations that refresh and reconcile them.

use std::path::Path;

use crate::files::{Entry, FileError, FileProvider};
use crate::library::{self, Library, LibraryRow};
use crate::root::{FolderError, FolderState, NotesRoot};

/// A file that could not be opened from its library card.
#[derive(Clone, Debug)]
pub struct OpenError {
    /// Display file name shown in the banner.
    pub name: String,
    pub error: FileError,
}

/// Result of a library-session command for the app coordinator to apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryOutcome {
    /// True when library view state changed and a redraw is due.
    pub changed: bool,
    /// True when the app should enter the library screen (fresh folder authorization).
    pub entered_library: bool,
}

/// The notes-root authorization together with the loaded library listing, its scroll and error
/// view state, and the operations that refresh and reconcile them.
pub struct LibrarySession {
    root: NotesRoot,
    listing: Library,
    rows: Vec<LibraryRow>,
    scroll: f32,
    open_error: Option<OpenError>,
    folder_error: Option<FolderError>,
}

impl LibrarySession {
    /// Builds a session around a platform notes root. The listing loads only when the root is
    /// already authorized; otherwise the first view shows onboarding or the revoked prompt.
    pub fn new(root: NotesRoot) -> Self {
        let mut session = Self {
            root,
            listing: Library::default(),
            rows: Vec::new(),
            scroll: 0.0,
            open_error: None,
            folder_error: None,
        };
        if session.root.state() == FolderState::Ready {
            let _ = session.reload();
        }
        session
    }

    /// Authorization state of the 「我的笔记」 folder.
    pub fn folder_state(&self) -> FolderState {
        self.root.state()
    }

    /// One-shot folder-picker/permission error shown on the folder gate, if any.
    pub fn folder_error(&self) -> Option<FolderError> {
        self.folder_error
    }

    /// Non-blocking banner for a file card whose open failed, if any.
    pub fn open_error(&self) -> Option<&OpenError> {
        self.open_error.as_ref()
    }

    /// Grouped listing of the notes root.
    pub fn listing(&self) -> &Library {
        &self.listing
    }

    /// Flattened rows of the listing for the virtualized list.
    pub fn rows(&self) -> &[LibraryRow] {
        &self.rows
    }

    /// Last scroll offset of the library list, restored when returning from a document.
    pub fn scroll(&self) -> f32 {
        self.scroll
    }

    /// Local directory path for host providers; empty for platform providers. Host/test seam:
    /// application code addresses documents through [`FileProvider`] relative paths.
    pub fn local_root(&self) -> &Path {
        self.root.root()
    }

    /// Records the library list's live scroll offset.
    pub fn set_scroll(&mut self, offset: f32) {
        self.scroll = offset;
    }

    /// Dismisses the open-failure banner.
    pub fn dismiss_open_error(&mut self) {
        self.open_error = None;
    }

    /// Asks the platform to open its folder picker (SAF folder picker on Android), surfacing a
    /// launch failure non-blockingly on the gate, then syncs folder authorization.
    pub fn pick_folder(&mut self) -> LibraryOutcome {
        let mut changed = self.folder_error.take().is_some();
        let launched = self.root.pick_folder();
        if !launched {
            self.folder_error = Some(FolderError::PickerFailed);
            changed = true;
        }
        let sync = self.sync_folder();
        LibraryOutcome {
            changed: changed || sync.changed,
            entered_library: sync.entered_library,
        }
    }

    /// Re-checks folder authorization (explicit lifecycle/error sync, never a timer poll). When
    /// it changes, enters the library on a fresh grant or stops showing a stale listing when
    /// access was revoked. Also picks up one-shot platform picker failures.
    pub fn sync_folder(&mut self) -> LibraryOutcome {
        let root_changed = self.root.sync();
        let error = self.root.take_folder_error();
        if let Some(error) = error {
            self.folder_error = Some(error);
        }
        let mut entered_library = false;
        if root_changed {
            match self.folder_state() {
                FolderState::Ready => {
                    self.folder_error = None;
                    entered_library = true;
                    self.load_listing();
                }
                FolderState::Unselected | FolderState::Revoked => {
                    self.open_error = None;
                    self.listing = Library::default();
                    self.rows.clear();
                }
            }
        }
        LibraryOutcome {
            changed: root_changed || error.is_some(),
            entered_library,
        }
    }

    /// Re-reads the notes root listing (used at launch and by the error state's retry button).
    pub fn reload(&mut self) -> LibraryOutcome {
        self.load_listing();
        LibraryOutcome {
            changed: true,
            entered_library: false,
        }
    }

    /// Updates cached authorization after a list/read/write error without re-entering the
    /// library (used by operations that already know they failed, e.g. a revoked SAF
    /// permission).
    pub fn notice_failure(&mut self) -> LibraryOutcome {
        LibraryOutcome {
            changed: self.sync_after_error(),
            entered_library: false,
        }
    }

    /// Records a file-open failure after reconciling folder authorization. The non-blocking
    /// banner is only set while the notes folder remains authorized; otherwise the folder gate
    /// stays in front and the stale listing is dropped if access changed.
    pub fn open_failed(&mut self, rel_path: &str, error: FileError) -> LibraryOutcome {
        let mut changed = self.sync_after_error();
        if self.folder_state() == FolderState::Ready {
            self.open_error = Some(OpenError {
                name: library::file_name(rel_path).to_owned(),
                error,
            });
            changed = true;
        }
        LibraryOutcome {
            changed,
            entered_library: false,
        }
    }

    fn load_listing(&mut self) {
        self.listing = Library::load(&self.root);
        self.rows = self.listing.rows();
        self.open_error = None;
        if self.listing.error.is_some()
            || self
                .listing
                .folders
                .iter()
                .any(|folder| folder.error.is_some())
        {
            self.sync_after_error();
        }
    }

    fn sync_after_error(&mut self) -> bool {
        let root_changed = self.root.sync();
        let error = self.root.take_folder_error();
        if let Some(error) = error {
            self.folder_error = Some(error);
        }
        if root_changed && self.folder_state() != FolderState::Ready {
            self.open_error = None;
            self.listing = Library::default();
            self.rows.clear();
        }
        root_changed || error.is_some()
    }
}

impl FileProvider for LibrarySession {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        self.root.list_dir(dir)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        self.root.read(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.root.write(name, bytes)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        self.root.read_text(name)
    }
}
