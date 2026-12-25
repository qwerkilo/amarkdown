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

/// A folder-picker / permission failure surfaced non-blockingly on the folder gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderError {
    /// The system folder picker could not be launched.
    PickerFailed,
    /// The system refused the persistable read/write folder permission.
    PermissionDenied,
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
    /// One-shot platform folder-picker failure reported after a picker result or launch.
    fn take_folder_error(&self) -> Option<FolderError> {
        None
    }
    /// Local directory backing this backend. Host-only test seam (`""` on Android); production
    /// code never depends on it.
    fn local_path(&self) -> Option<&Path> {
        None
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

    /// Local directory path for host providers; empty for platform providers. Test-only seam:
    /// application code addresses documents through [`FileProvider`] relative paths.
    pub fn root(&self) -> &Path {
        self.backend.local_path().unwrap_or_else(|| Path::new(""))
    }

    /// Requests the platform folder picker.
    pub fn pick_folder(&mut self) -> bool {
        self.backend.pick_folder()
    }

    /// Takes a one-shot folder-picker failure reported by the platform backend.
    pub fn take_folder_error(&self) -> Option<FolderError> {
        self.backend.take_folder_error()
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

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.backend.create_file(name, bytes)
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        self.backend.create_dir(name)
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        self.backend.rename(from, to)
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        self.backend.delete(name)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        self.backend.read_text(name)
    }
}
