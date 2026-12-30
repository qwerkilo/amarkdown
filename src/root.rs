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

/// One persisted authorized notes directory shown in the directory manager.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootInfo {
    /// Stable platform identifier (SAF tree URI on Android; host path on LocalDir).
    pub id: String,
    /// User-visible directory name.
    pub name: String,
    /// Whether this is the directory currently backing the library.
    pub active: bool,
    /// Whether the directory manager may remove this entry (host LocalDir is fixed single-root).
    pub removable: bool,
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
    /// Persisted authorized directories (including the active marker) for the directory manager.
    fn roots(&self) -> Vec<RootInfo> {
        Vec::new()
    }
    /// Revision/signature of the persisted directory list and active selection.
    fn roots_revision(&self) -> u64 {
        0
    }
    /// Selects a persisted directory as the active root. Returns whether the backend accepted it.
    fn select_root(&mut self, _id: &str) -> bool {
        false
    }
    /// Removes a persisted directory authorization (never deletes its files). Returns whether the
    /// entry was removed.
    fn remove_root(&mut self, _id: &str) -> bool {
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

    fn roots(&self) -> Vec<RootInfo> {
        vec![RootInfo {
            id: self.root().to_string_lossy().into_owned(),
            name: crate::strings::DEFAULT_ROOT_NAME.to_owned(),
            active: true,
            removable: false,
        }]
    }
}

/// The app's notes root: a platform backend plus the last observed authorization state and
/// persisted-directory snapshot.
pub struct NotesRoot {
    backend: Box<dyn RootBackend>,
    state: FolderState,
    roots: Vec<RootInfo>,
    revision: u64,
}

impl NotesRoot {
    /// Wraps a platform backend, recording its initial authorization state and roots snapshot.
    pub fn new(backend: impl RootBackend + 'static) -> Self {
        let state = backend.root_state();
        let roots = backend.roots();
        let revision = backend.roots_revision();
        Self {
            backend: Box::new(backend),
            state,
            roots,
            revision,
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

    /// Persisted authorized directories and their active marker.
    pub fn roots(&self) -> &[RootInfo] {
        &self.roots
    }

    /// Identifier of the active directory, when one is selected.
    pub fn active_root_id(&self) -> Option<&str> {
        self.roots
            .iter()
            .find(|root| root.active)
            .map(|root| root.id.as_str())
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

    /// Selects a persisted directory as the active root and refreshes the cached snapshot.
    pub fn select_root(&mut self, id: &str) -> bool {
        if !self.backend.select_root(id) {
            return false;
        }
        self.refresh_after_root_change();
        true
    }

    /// Removes a persisted directory authorization (never deletes files) and refreshes the cache.
    pub fn remove_root(&mut self, id: &str) -> bool {
        if !self.backend.remove_root(id) {
            return false;
        }
        self.refresh_after_root_change();
        true
    }

    /// Re-reads authorization and the persisted directory snapshot from the backend. Returns
    /// true when the folder state, directory list, active selection or revision changed.
    pub fn sync(&mut self) -> bool {
        let next = self.backend.root_state();
        let next_roots = self.backend.roots();
        let next_revision = self.backend.roots_revision();
        self.record_snapshot(next, next_roots, next_revision)
    }

    fn record_snapshot(&mut self, state: FolderState, roots: Vec<RootInfo>, revision: u64) -> bool {
        let state_changed = state != self.state;
        let roots_changed = roots != self.roots || revision != self.revision;
        self.state = state;
        self.roots = roots;
        self.revision = revision;
        state_changed || roots_changed
    }

    fn refresh_after_root_change(&mut self) {
        self.state = self.backend.root_state();
        self.roots = self.backend.roots();
        self.revision = self.backend.roots_revision();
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
