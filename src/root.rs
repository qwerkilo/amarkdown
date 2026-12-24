//! The notes-root seam: a [`FileProvider`] plus the folder-authorization state the library gate
//! reads. Host/headless builds use [`LocalDir`] (always authorized); Android uses the SAF provider
//! built on the Kotlin bridge; tests script authorization through [`RootBackend`].

use std::path::Path;

use crate::files::{Entry, FileError, FileProvider, LocalDir};

/// Authorization state of the 「我的笔记」 folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderState {
    /// No folder has been chosen yet: show first-run onboarding with the picker action.
    Unselected,
    /// A folder is authorized and reachable: show the library.
    Ready,
    /// A previously chosen folder lost its permission or is unreachable: prompt to reselect.
    Revoked,
}

/// Platform actions and file access behind [`NotesRoot`]. Implementations are platform-agnostic
/// behind this trait: [`LocalDir`] on the host and the SAF provider on Android.
pub trait RootBackend: FileProvider {
    /// Current folder authorization state.
    fn root_state(&self) -> FolderState;
    /// Asks the platform to open its folder picker. Returns whether the request was launched.
    fn pick_folder(&self) -> bool {
        false
    }
    /// Local directory backing this backend, for host providers only.
    fn local_path(&self) -> Option<&Path> {
        None
    }
    /// True when authorization can change outside the app (system picker, Settings), so the app
    /// poll should re-check it periodically.
    fn watches_access(&self) -> bool {
        false
    }
}

impl RootBackend for LocalDir {
    fn root_state(&self) -> FolderState {
        FolderState::Ready
    }

    fn local_path(&self) -> Option<&Path> {
        Some(self.root())
    }
}

/// The app's notes root: a platform backend plus the last observed authorization state.
pub struct NotesRoot {
    backend: Box<dyn RootBackend>,
    state: FolderState,
}

impl NotesRoot {
    /// Wraps a platform backend, recording its initial authorization state.
    pub fn new(backend: impl RootBackend + 'static) -> Self {
        let state = backend.root_state();
        Self {
            backend: Box::new(backend),
            state,
        }
    }

    /// A local-directory notes root (host default and headless tests).
    pub fn local(dir: LocalDir) -> Self {
        Self::new(dir)
    }

    /// Last observed authorization state of the notes folder.
    pub fn state(&self) -> FolderState {
        self.state
    }

    /// Local directory path for host providers; empty for platform providers.
    pub fn root(&self) -> &Path {
        self.backend.local_path().unwrap_or_else(|| Path::new(""))
    }

    /// Requests the platform folder picker.
    pub fn pick_folder(&mut self) -> bool {
        self.backend.pick_folder()
    }

    /// Whether authorization should be re-checked periodically.
    pub fn watches_access(&self) -> bool {
        self.backend.watches_access()
    }

    /// Re-reads authorization from the backend. Returns true when the state changed.
    pub fn sync(&mut self) -> bool {
        let next = self.backend.root_state();
        if next == self.state {
            return false;
        }
        self.state = next;
        true
    }
}

impl FileProvider for NotesRoot {
    fn list_dir(&self, dir: &str) -> Result<Vec<Entry>, FileError> {
        self.backend.list_dir(dir)
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, FileError> {
        self.backend.read(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.backend.write(name, bytes)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        self.backend.read_text(name)
    }
}
