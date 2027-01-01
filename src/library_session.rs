//! Library session: the notes-root authorization together with the loaded library tree, its
//! scroll, search and dialog/menu view state, and the file-management operations that refresh
//! and reconcile them.

use std::collections::HashSet;
use std::path::Path;

use rune::TextEdit;
use rune_kit::search::Fold;

use crate::files::{Entry, FileError, FileProvider};
use crate::library::{self, Library, LibraryRow, NameError, Note};
use crate::root::{FolderError, FolderState, NotesRoot, RootInfo};
use crate::strings;

/// A file that could not be opened from its library card.
#[derive(Clone, Debug)]
pub struct OpenError {
    /// Display file name shown in the banner.
    pub name: String,
    pub error: FileError,
}

/// Result of a library-session lifecycle command for the app coordinator to apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryOutcome {
    /// True when library view state changed and a redraw is due.
    pub changed: bool,
    /// True when the app should enter the library screen (fresh folder authorization).
    pub entered_library: bool,
    /// True when the active directory changed, so the open document belongs to another root.
    pub root_changed: bool,
    /// True when the folder authorization state changed (Ready/Unselected/Revoked transition).
    pub authorization_changed: bool,
}

/// Rename effect carried to the app coordinator so the open document can follow its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenameEffect {
    pub from: String,
    pub to: String,
}

/// Result of a library file-management command for the app coordinator to apply.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryEffect {
    /// A newly created note to open in the editor.
    pub created_note: Option<String>,
    /// A renamed note or folder (paths relative to the notes root).
    pub renamed: Option<RenameEffect>,
    /// A deleted note or folder path (folder deletion matches descendant documents).
    pub deleted: Option<String>,
    /// True when an operation failed with lost permission and the folder gate should re-sync.
    pub folder_sync: bool,
}

/// Which menu the library dialog currently shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MenuKind {
    /// Header 「新建」 menu targeting the notes root.
    NewHeader,
    /// Root group's row menu (create here only; root cannot be renamed or deleted).
    RowRoot,
    /// A folder row's menu.
    RowFolder(String),
    /// A note row's menu.
    RowNote(String),
}

/// Which text-input form the library dialog currently shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FormKind {
    CreateNote { dir: String },
    CreateFolder { dir: String },
    RenameNote { rel_path: String },
    RenameFolder { rel_dir: String },
}

impl FormKind {
    pub(crate) fn title(&self) -> &'static str {
        match self {
            FormKind::CreateNote { .. } => strings::TITLE_NEW_NOTE,
            FormKind::CreateFolder { .. } => strings::TITLE_NEW_FOLDER,
            FormKind::RenameNote { .. } => strings::TITLE_RENAME_NOTE,
            FormKind::RenameFolder { .. } => strings::TITLE_RENAME_FOLDER,
        }
    }

    pub(crate) fn confirm_label(&self) -> &'static str {
        match self {
            FormKind::CreateNote { .. } | FormKind::CreateFolder { .. } => strings::CREATE,
            FormKind::RenameNote { .. } | FormKind::RenameFolder { .. } => strings::SAVE,
        }
    }
}

/// Which destructive confirmation the library dialog currently shows (no input field).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ConfirmKind {
    DeleteNote { rel_path: String },
    DeleteFolder { rel_dir: String },
}

impl ConfirmKind {
    pub(crate) fn title(&self) -> &'static str {
        match self {
            ConfirmKind::DeleteNote { .. } => strings::TITLE_DELETE_NOTE,
            ConfirmKind::DeleteFolder { .. } => strings::TITLE_DELETE_FOLDER,
        }
    }

    pub(crate) fn body(&self) -> String {
        match self {
            ConfirmKind::DeleteNote { rel_path } => {
                strings::delete_note_body(library::file_name(rel_path))
            }
            ConfirmKind::DeleteFolder { rel_dir } => {
                strings::delete_folder_body(library::file_name(rel_dir))
            }
        }
    }

    pub(crate) fn confirm_label(&self) -> &'static str {
        strings::DELETE
    }
}

/// The library's single current dialog/menu overlay: a menu, a text-input form, or a destructive
/// confirmation without an input field.
pub(crate) enum LibraryDialog {
    Menu {
        kind: MenuKind,
        title: String,
        trigger: String,
    },
    Form {
        kind: FormKind,
        input: Box<TextEdit>,
        error: Option<String>,
        trigger: String,
    },
    Confirm {
        kind: ConfirmKind,
        error: Option<String>,
        trigger: String,
    },
}

/// A menu action selected by the user (captured by the view's option buttons).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuAction {
    NewNoteIn(String),
    NewFolderIn(String),
    RenameNote(String),
    RenameFolder(String),
    DeleteNote(String),
    DeleteFolder(String),
}

/// Focus-return trigger key of the header's primary 「新建」 button.
pub(crate) const NEW_BUTTON_KEY: &str = "library-new";

/// Focus-return trigger key of a note row's action button.
pub(crate) fn note_action_key(rel_path: &str) -> String {
    format!("file-action-{rel_path}")
}

/// Focus-return trigger key of a folder row's action button (empty path = root group).
pub(crate) fn folder_action_key(rel_dir: &str) -> String {
    if rel_dir.is_empty() {
        "root-group-action".to_owned()
    } else {
        format!("folder-action-{rel_dir}")
    }
}

fn name_error_text(err: NameError) -> String {
    match err {
        NameError::Empty => strings::NAME_EMPTY.to_owned(),
        NameError::Invalid => strings::NAME_INVALID.to_owned(),
    }
}

/// The notes-root authorization together with the loaded library tree, its scroll, search and
/// dialog/menu view state, and the operations that refresh and reconcile them.
pub struct LibrarySession {
    root: NotesRoot,
    listing: Library,
    rows: Vec<LibraryRow>,
    scroll: f32,
    open_error: Option<OpenError>,
    folder_error: Option<FolderError>,
    expanded: HashSet<String>,
    search_query: TextEdit,
    search_results: Vec<Note>,
    pub(crate) dialog: Option<LibraryDialog>,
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
            expanded: HashSet::new(),
            search_query: TextEdit::default(),
            search_results: Vec::new(),
            dialog: None,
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

    /// Persisted authorized directories and their active marker.
    pub fn roots(&self) -> &[RootInfo] {
        self.root.roots()
    }

    /// Selects a persisted directory as the active root, reloading the library listing for it.
    pub fn select_root(&mut self, id: &str) -> LibraryOutcome {
        let prev_active = self.root.active_root_id().map(str::to_owned);
        let prev_state = self.folder_state();
        if !self.root.select_root(id) {
            return LibraryOutcome {
                changed: false,
                entered_library: false,
                root_changed: false,
                authorization_changed: false,
            };
        }
        let active_changed = prev_active.as_deref() != self.root.active_root_id();
        let state = self.folder_state();
        if state == FolderState::Ready {
            self.folder_error = None;
            self.dialog = None;
            self.clear_search_query();
            self.load_listing();
        } else {
            self.reset_unauthorized();
        }
        LibraryOutcome {
            changed: true,
            entered_library: state == FolderState::Ready,
            root_changed: active_changed,
            authorization_changed: prev_state != state,
        }
    }

    /// Removes a persisted directory authorization without deleting its files. Removing the active
    /// root switches to another remaining root or returns to the folder gate when none remain;
    /// removing an inactive root leaves the current library/manager state intact.
    pub fn remove_root(&mut self, id: &str) -> LibraryOutcome {
        let prev_active = self.root.active_root_id().map(str::to_owned);
        let prev_state = self.folder_state();
        if !self.root.remove_root(id) {
            return LibraryOutcome {
                changed: false,
                entered_library: false,
                root_changed: false,
                authorization_changed: false,
            };
        }
        let removed_active = prev_active.as_deref() == Some(id);
        let active_changed = prev_active.as_deref() != self.root.active_root_id();
        let state = self.folder_state();
        if removed_active {
            if state == FolderState::Ready {
                self.folder_error = None;
                self.dialog = None;
                self.clear_search_query();
                self.load_listing();
            } else {
                self.reset_unauthorized();
            }
        }
        LibraryOutcome {
            changed: true,
            entered_library: removed_active && state == FolderState::Ready,
            root_changed: active_changed,
            authorization_changed: prev_state != state,
        }
    }

    /// One-shot folder-picker/permission error shown on the folder gate, if any.
    pub fn folder_error(&self) -> Option<FolderError> {
        self.folder_error
    }

    /// Non-blocking banner for a file card whose open failed, if any.
    pub fn open_error(&self) -> Option<&OpenError> {
        self.open_error.as_ref()
    }

    /// Grouped recursive listing of the notes root.
    pub fn listing(&self) -> &Library {
        &self.listing
    }

    /// Flattened tree rows for the virtualized list when search is inactive; empty while the
    /// search view renders its own flat results list.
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

    /// Bound search query buffer (read).
    pub fn search_edit(&self) -> &TextEdit {
        &self.search_query
    }

    /// Bound search query buffer (mutable, for the `TextInput` edit lens).
    pub fn search_mut(&mut self) -> &mut TextEdit {
        &mut self.search_query
    }

    /// Current search text as typed.
    pub fn search_query_text(&self) -> &str {
        &self.search_query.text
    }

    /// True when a non-whitespace search query is active.
    pub fn search_active(&self) -> bool {
        !self.search_query.text.trim().is_empty()
    }

    /// Flat, path-sorted notes matching the active search query.
    pub fn search_results(&self) -> &[Note] {
        &self.search_results
    }

    /// Whether a folder (relative path) is currently expanded.
    pub fn is_expanded(&self, rel_dir: &str) -> bool {
        self.expanded.contains(rel_dir)
    }

    /// Mutable bound form input buffer, when the dialog is a form.
    pub(crate) fn dialog_input_mut(&mut self) -> Option<&mut TextEdit> {
        match self.dialog.as_mut() {
            Some(LibraryDialog::Form { input, .. }) => Some(input),
            _ => None,
        }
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
            root_changed: sync.root_changed,
            authorization_changed: sync.authorization_changed,
        }
    }

    /// Re-checks folder authorization (explicit lifecycle/error sync, never a timer poll). When
    /// it changes, enters the library on a fresh grant or stops showing a stale listing when
    /// access was revoked. Also picks up one-shot platform picker failures and persisted-root
    /// revision changes (for example an async Android folder-picker result becoming active).
    pub fn sync_folder(&mut self) -> LibraryOutcome {
        let prev_state = self.folder_state();
        let prev_active = self.root.active_root_id().map(str::to_owned);
        let synced = self.root.sync();
        let state = self.folder_state();
        let active_changed = prev_active.as_deref() != self.root.active_root_id();
        let error = self.root.take_folder_error();
        if let Some(error) = error {
            self.folder_error = Some(error);
        }
        let entered_library = if synced {
            self.apply_synced_folder(prev_state, state, active_changed)
        } else {
            false
        };
        LibraryOutcome {
            changed: synced || error.is_some(),
            entered_library,
            root_changed: active_changed,
            authorization_changed: prev_state != state,
        }
    }

    fn apply_synced_folder(
        &mut self,
        prev_state: FolderState,
        state: FolderState,
        active_changed: bool,
    ) -> bool {
        match state {
            FolderState::Ready => {
                if prev_state != FolderState::Ready || active_changed {
                    self.folder_error = None;
                    self.dialog = None;
                    self.clear_search_query();
                    self.load_listing();
                    true
                } else {
                    false
                }
            }
            FolderState::Unselected | FolderState::Revoked => {
                self.reset_unauthorized();
                false
            }
        }
    }

    /// Re-reads the notes root listing (used at launch and by the error state's retry button).
    pub fn reload(&mut self) -> LibraryOutcome {
        self.load_listing();
        LibraryOutcome {
            changed: true,
            entered_library: false,
            root_changed: false,
            authorization_changed: false,
        }
    }

    /// Updates cached authorization after a list/read/write error without re-entering the
    /// library (used by operations that already know they failed, e.g. a revoked SAF
    /// permission).
    pub fn notice_failure(&mut self) -> LibraryOutcome {
        LibraryOutcome {
            changed: self.sync_after_error(),
            entered_library: false,
            root_changed: false,
            authorization_changed: false,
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
            root_changed: false,
            authorization_changed: false,
        }
    }

    // -----------------------------------------------------------------------------------------
    // Tree, search and file-management commands.
    // -----------------------------------------------------------------------------------------

    /// Expands or collapses a folder. Expanding loads an unloaded folder synchronously and
    /// caches the result; a load failure is shown inline with a retry action.
    pub fn toggle_folder(&mut self, rel_dir: &str) -> LibraryEffect {
        if rel_dir.is_empty() {
            return LibraryEffect::default();
        }
        let mut effect = LibraryEffect::default();
        if self.expanded.remove(rel_dir) {
            self.rebuild_rows();
            return effect;
        }
        self.expanded.insert(rel_dir.to_owned());
        effect.folder_sync = self.ensure_loaded_sync(rel_dir);
        self.rebuild_rows();
        effect
    }

    /// Retries loading a folder whose previous load failed, then rebuilds the flattened rows.
    pub fn retry_folder(&mut self, rel_dir: &str) -> LibraryEffect {
        let effect = LibraryEffect {
            folder_sync: Self::permission_lost(self.listing.retry_load(&self.root, rel_dir)),
            ..LibraryEffect::default()
        };
        self.rebuild_rows();
        effect
    }

    /// The search query text changed: filter live, recursively loading unloaded directories.
    pub fn search_changed(&mut self) -> LibraryEffect {
        LibraryEffect {
            folder_sync: self.run_search(),
            ..LibraryEffect::default()
        }
    }

    /// Clears the search query and restores the expanded tree.
    pub fn clear_search(&mut self) -> LibraryEffect {
        self.clear_search_query();
        self.rebuild_rows();
        LibraryEffect::default()
    }

    /// Opens the header 「新建」 menu.
    pub fn open_new_menu(&mut self) -> LibraryEffect {
        self.dialog = Some(LibraryDialog::Menu {
            kind: MenuKind::NewHeader,
            title: strings::NEW.to_owned(),
            trigger: NEW_BUTTON_KEY.to_owned(),
        });
        LibraryEffect::default()
    }

    /// Opens the create-note form directly for a folder (`""` for the root), used by the library
    /// empty-state primary action so users do not need a second menu tap.
    pub fn open_new_note_form(&mut self, dir: &str) -> LibraryEffect {
        let effect = LibraryEffect {
            folder_sync: self.ensure_loaded_sync(dir),
            ..LibraryEffect::default()
        };
        let name = self.default_note_name(dir);
        self.open_form(
            FormKind::CreateNote {
                dir: dir.to_owned(),
            },
            name,
            "library-empty-new".to_owned(),
        );
        effect
    }

    /// Opens a note row's action menu.
    pub fn open_note_menu(&mut self, rel_path: &str) -> LibraryEffect {
        let title = self
            .listing
            .note(rel_path)
            .map(|note| note.name.clone())
            .unwrap_or_else(|| library::file_name(rel_path).to_owned());
        self.dialog = Some(LibraryDialog::Menu {
            kind: MenuKind::RowNote(rel_path.to_owned()),
            title,
            trigger: note_action_key(rel_path),
        });
        LibraryEffect::default()
    }

    /// Opens a folder row's action menu (`""` for the virtual root group).
    pub fn open_folder_menu(&mut self, rel_dir: &str) -> LibraryEffect {
        let title = if rel_dir.is_empty() {
            strings::ROOT_GROUP.to_owned()
        } else {
            let name = self
                .listing
                .root
                .find(rel_dir)
                .map(|folder| folder.name.clone())
                .unwrap_or_else(|| library::file_name(rel_dir).to_owned());
            strings::folder_heading_label(&name, rel_dir)
        };
        let kind = if rel_dir.is_empty() {
            MenuKind::RowRoot
        } else {
            MenuKind::RowFolder(rel_dir.to_owned())
        };
        self.dialog = Some(LibraryDialog::Menu {
            kind,
            title,
            trigger: folder_action_key(rel_dir),
        });
        LibraryEffect::default()
    }

    /// Closes the current dialog/menu without making a change.
    pub fn cancel_dialog(&mut self) -> LibraryEffect {
        self.dialog = None;
        LibraryEffect::default()
    }

    /// Clears the inline validation error while editing a form field.
    pub fn dialog_input_changed(&mut self) -> LibraryEffect {
        if let Some(LibraryDialog::Form { error, .. }) = self.dialog.as_mut() {
            error.take();
        }
        LibraryEffect::default()
    }

    /// Turns a menu choice into its form or confirmation dialog.
    pub fn activate_menu(&mut self, action: MenuAction) -> LibraryEffect {
        let Some(LibraryDialog::Menu { trigger, .. }) = self.dialog.as_ref() else {
            return LibraryEffect::default();
        };
        let trigger = trigger.clone();
        let mut effect = LibraryEffect::default();
        match action {
            MenuAction::NewNoteIn(dir) => {
                effect.folder_sync = self.ensure_loaded_sync(&dir);
                let name = self.default_note_name(&dir);
                self.open_form(FormKind::CreateNote { dir }, name, trigger);
            }
            MenuAction::NewFolderIn(dir) => {
                effect.folder_sync = self.ensure_loaded_sync(&dir);
                let name = self.default_folder_name(&dir);
                self.open_form(FormKind::CreateFolder { dir }, name, trigger);
            }
            MenuAction::RenameNote(rel_path) => {
                let name = self
                    .listing
                    .note(&rel_path)
                    .map(|note| note.name.clone())
                    .unwrap_or_else(|| library::file_name(&rel_path).to_owned());
                self.open_form(FormKind::RenameNote { rel_path }, name, trigger);
            }
            MenuAction::RenameFolder(rel_dir) => {
                let name = self
                    .listing
                    .root
                    .find(&rel_dir)
                    .map(|folder| folder.name.clone())
                    .unwrap_or_else(|| library::file_name(&rel_dir).to_owned());
                self.open_form(FormKind::RenameFolder { rel_dir }, name, trigger);
            }
            MenuAction::DeleteNote(rel_path) => {
                self.open_confirm(ConfirmKind::DeleteNote { rel_path }, trigger);
            }
            MenuAction::DeleteFolder(rel_dir) => {
                self.open_confirm(ConfirmKind::DeleteFolder { rel_dir }, trigger);
            }
        }
        effect
    }

    /// Confirms the current form or delete-confirmation dialog.
    pub fn confirm_dialog(&mut self) -> LibraryEffect {
        // Re-check authorization before confirming a mutating dialog so revoked access enters
        // the folder gate without invoking the provider's rename/delete/create operation.
        if self.dialog.is_some() {
            let _ = self.root.sync();
            if self.folder_state() != FolderState::Ready {
                self.reset_unauthorized();
                return LibraryEffect {
                    folder_sync: true,
                    ..LibraryEffect::default()
                };
            }
        }
        match self.dialog.take() {
            Some(LibraryDialog::Form {
                kind,
                input,
                trigger,
                ..
            }) => self.confirm_form(kind, input, trigger),
            Some(LibraryDialog::Confirm { kind, trigger, .. }) => {
                self.confirm_delete(kind, trigger)
            }
            _ => LibraryEffect::default(),
        }
    }

    fn confirm_form(
        &mut self,
        kind: FormKind,
        input: Box<TextEdit>,
        trigger: String,
    ) -> LibraryEffect {
        let raw = input.text.clone();
        let mut input = Some(input);
        match kind.clone() {
            FormKind::CreateNote { dir } => {
                let name = match self.validate_form_name(&raw, &kind, &mut input, &trigger) {
                    Ok(name) => name,
                    Err(effect) => return effect,
                };
                let file_name = library::note_file_name(&name);
                let folder_sync = self.ensure_loaded_sync(&dir);
                if library::dir_has_note(&self.listing, &dir, &file_name, None) {
                    return self.fail_form(
                        kind,
                        input.take().expect("form input"),
                        trigger,
                        strings::FILE_EXISTS.to_owned(),
                        folder_sync,
                    );
                }
                let rel_path = library::join_rel(&dir, &file_name);
                match self.root.create_file(&rel_path, &[]) {
                    Ok(()) => {
                        self.expand_ancestors(&dir);
                        let sync = self.refresh_loaded_tree() || folder_sync;
                        LibraryEffect {
                            created_note: Some(rel_path),
                            folder_sync: sync,
                            ..LibraryEffect::default()
                        }
                    }
                    Err(error) => {
                        let message = Self::conflict_message(error, false);
                        self.fail_form(
                            kind,
                            input.take().expect("form input"),
                            trigger,
                            message,
                            Self::permission_lost(Some(error)),
                        )
                    }
                }
            }
            FormKind::CreateFolder { dir } => {
                let name = match self.validate_form_name(&raw, &kind, &mut input, &trigger) {
                    Ok(name) => name,
                    Err(effect) => return effect,
                };
                let folder_sync = self.ensure_loaded_sync(&dir);
                if library::dir_has_child_dir(&self.listing, &dir, &name, None) {
                    return self.fail_form(
                        kind,
                        input.take().expect("form input"),
                        trigger,
                        strings::FOLDER_EXISTS.to_owned(),
                        folder_sync,
                    );
                }
                let rel_dir = library::join_rel(&dir, &name);
                match self.root.create_dir(&rel_dir) {
                    Ok(()) => {
                        self.expand_ancestors(&rel_dir);
                        let sync = self.refresh_loaded_tree() || folder_sync;
                        LibraryEffect {
                            folder_sync: sync,
                            ..LibraryEffect::default()
                        }
                    }
                    Err(error) => {
                        let message = Self::conflict_message(error, true);
                        self.fail_form(
                            kind,
                            input.take().expect("form input"),
                            trigger,
                            message,
                            Self::permission_lost(Some(error)),
                        )
                    }
                }
            }
            FormKind::RenameNote { rel_path } => {
                let name = match self.validate_form_name(&raw, &kind, &mut input, &trigger) {
                    Ok(name) => name,
                    Err(effect) => return effect,
                };
                let file_name = library::note_file_name(&name);
                let dir = library::parent_dir(&rel_path).to_owned();
                let new_rel = library::join_rel(&dir, &file_name);
                if new_rel == rel_path {
                    return LibraryEffect::default();
                }
                if library::dir_has_note(&self.listing, &dir, &file_name, Some(&rel_path)) {
                    return self.fail_form(
                        kind,
                        input.take().expect("form input"),
                        trigger,
                        strings::FILE_EXISTS.to_owned(),
                        false,
                    );
                }
                match self.root.rename(&rel_path, &new_rel) {
                    Ok(()) => {
                        let sync = self.refresh_loaded_tree();
                        LibraryEffect {
                            renamed: Some(RenameEffect {
                                from: rel_path,
                                to: new_rel,
                            }),
                            folder_sync: sync,
                            ..LibraryEffect::default()
                        }
                    }
                    Err(error) => {
                        let message = Self::conflict_message(error, false);
                        self.fail_form(
                            kind,
                            input.take().expect("form input"),
                            trigger,
                            message,
                            Self::permission_lost(Some(error)),
                        )
                    }
                }
            }
            FormKind::RenameFolder { rel_dir } => {
                let name = match self.validate_form_name(&raw, &kind, &mut input, &trigger) {
                    Ok(name) => name,
                    Err(effect) => return effect,
                };
                let parent = library::parent_dir(&rel_dir).to_owned();
                let new_rel = library::join_rel(&parent, &name);
                if new_rel == rel_dir {
                    return LibraryEffect::default();
                }
                if library::dir_has_child_dir(&self.listing, &parent, &name, Some(&rel_dir)) {
                    return self.fail_form(
                        kind,
                        input.take().expect("form input"),
                        trigger,
                        strings::FOLDER_EXISTS.to_owned(),
                        false,
                    );
                }
                match self.root.rename(&rel_dir, &new_rel) {
                    Ok(()) => {
                        let mut rewritten = HashSet::new();
                        for path in &self.expanded {
                            if path == &rel_dir {
                                rewritten.insert(new_rel.clone());
                            } else if let Some(rest) = library::child_under(path, &rel_dir) {
                                rewritten.insert(library::join_rel(&new_rel, rest));
                            } else {
                                rewritten.insert(path.clone());
                            }
                        }
                        self.expanded = rewritten;
                        let sync = self.refresh_loaded_tree();
                        LibraryEffect {
                            renamed: Some(RenameEffect {
                                from: rel_dir,
                                to: new_rel,
                            }),
                            folder_sync: sync,
                            ..LibraryEffect::default()
                        }
                    }
                    Err(error) => {
                        let message = Self::conflict_message(error, true);
                        self.fail_form(
                            kind,
                            input.take().expect("form input"),
                            trigger,
                            message,
                            Self::permission_lost(Some(error)),
                        )
                    }
                }
            }
        }
    }

    fn confirm_delete(&mut self, kind: ConfirmKind, trigger: String) -> LibraryEffect {
        match kind.clone() {
            ConfirmKind::DeleteNote { rel_path } => match self.root.delete(&rel_path) {
                Ok(()) => {
                    let sync = self.refresh_loaded_tree();
                    LibraryEffect {
                        deleted: Some(rel_path),
                        folder_sync: sync,
                        ..LibraryEffect::default()
                    }
                }
                Err(error) => self.fail_confirm(
                    kind,
                    trigger,
                    strings::file_error_reason(error).to_owned(),
                    Self::permission_lost(Some(error)),
                ),
            },
            ConfirmKind::DeleteFolder { rel_dir } => match self.root.delete(&rel_dir) {
                Ok(()) => {
                    self.expanded
                        .retain(|path| !library::is_same_or_within(path, &rel_dir));
                    let sync = self.refresh_loaded_tree();
                    LibraryEffect {
                        deleted: Some(rel_dir),
                        folder_sync: sync,
                        ..LibraryEffect::default()
                    }
                }
                Err(error) => self.fail_confirm(
                    kind,
                    trigger,
                    strings::file_error_reason(error).to_owned(),
                    Self::permission_lost(Some(error)),
                ),
            },
        }
    }

    fn validate_form_name(
        &mut self,
        raw: &str,
        kind: &FormKind,
        input: &mut Option<Box<TextEdit>>,
        trigger: &str,
    ) -> Result<String, LibraryEffect> {
        match library::validate_name(raw) {
            Ok(name) => Ok(name),
            Err(error) => {
                let input = input.take().expect("form input");
                Err(self.fail_form(
                    kind.clone(),
                    input,
                    trigger.to_owned(),
                    name_error_text(error),
                    false,
                ))
            }
        }
    }

    fn open_form(&mut self, kind: FormKind, initial_name: String, trigger: String) {
        let mut edit = TextEdit::default();
        edit.replace_text(initial_name.clone());
        edit.set_caret(initial_name.len());
        self.dialog = Some(LibraryDialog::Form {
            kind,
            input: Box::new(edit),
            error: None,
            trigger,
        });
    }

    fn open_confirm(&mut self, kind: ConfirmKind, trigger: String) {
        self.dialog = Some(LibraryDialog::Confirm {
            kind,
            error: None,
            trigger,
        });
    }

    fn fail_form(
        &mut self,
        kind: FormKind,
        input: Box<TextEdit>,
        trigger: String,
        error: String,
        folder_sync: bool,
    ) -> LibraryEffect {
        self.dialog = Some(LibraryDialog::Form {
            kind,
            input,
            error: Some(error),
            trigger,
        });
        LibraryEffect {
            folder_sync,
            ..LibraryEffect::default()
        }
    }

    fn fail_confirm(
        &mut self,
        kind: ConfirmKind,
        trigger: String,
        error: String,
        folder_sync: bool,
    ) -> LibraryEffect {
        self.dialog = Some(LibraryDialog::Confirm {
            kind,
            error: Some(error),
            trigger,
        });
        LibraryEffect {
            folder_sync,
            ..LibraryEffect::default()
        }
    }

    fn permission_lost(error: Option<FileError>) -> bool {
        error == Some(FileError::PermissionLost)
    }

    fn ensure_loaded_sync(&mut self, dir: &str) -> bool {
        Self::permission_lost(self.listing.ensure_loaded(&self.root, dir))
    }

    fn conflict_message(error: FileError, folder: bool) -> String {
        match error {
            FileError::AlreadyExists if folder => strings::FOLDER_EXISTS.to_owned(),
            FileError::AlreadyExists => strings::FILE_EXISTS.to_owned(),
            other => strings::file_error_reason(other).to_owned(),
        }
    }

    fn default_note_name(&self, dir: &str) -> String {
        for ordinal in 1.. {
            let stem = strings::default_note_name(ordinal);
            let file_name = library::note_file_name(&stem);
            if !library::dir_has_note(&self.listing, dir, &file_name, None) {
                return stem;
            }
        }
        unreachable!("unbounded unique note names")
    }

    fn default_folder_name(&self, dir: &str) -> String {
        for ordinal in 1.. {
            let name = strings::default_folder_name(ordinal);
            if !library::dir_has_child_dir(&self.listing, dir, &name, None) {
                return name;
            }
        }
        unreachable!("unbounded unique folder names")
    }

    fn expand_ancestors(&mut self, rel_dir: &str) {
        if rel_dir.is_empty() {
            return;
        }
        let mut prefix = String::new();
        for segment in rel_dir.split('/') {
            if segment.is_empty() {
                continue;
            }
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(segment);
            self.expanded.insert(prefix.clone());
        }
    }

    /// Reloads the tree after a successful mutation, preserving expanded folders and re-running
    /// an active search. Returns true when lost permission warrants a folder-gate sync.
    fn refresh_loaded_tree(&mut self) -> bool {
        let expanded = self.expanded.clone();
        self.listing = Library::load(&self.root);
        let mut folder_sync = false;
        folder_sync |=
            Self::permission_lost(self.listing.ensure_expanded_loaded(&self.root, &expanded));
        self.expanded
            .retain(|path| self.listing.root.find(path).is_some());
        if self.run_search() {
            folder_sync = true;
        }
        folder_sync
    }

    fn run_search(&mut self) -> bool {
        let query = self.search_query.text.trim().to_owned();
        if query.is_empty() {
            self.search_results.clear();
            self.rebuild_rows();
            return false;
        }
        let folder_sync = Self::permission_lost(self.listing.ensure_all_loaded(&self.root));
        let fold = Fold::for_language(strings::LANG);
        let mut results = self.listing.search(fold, &query);
        results.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
        self.search_results = results;
        self.rebuild_rows();
        folder_sync
    }

    fn rebuild_rows(&mut self) {
        if self.search_active() {
            self.rows.clear();
        } else {
            self.rows = self.listing.rows(&self.expanded);
        }
    }

    fn clear_search_query(&mut self) {
        self.search_query.replace_text(String::new());
        self.search_query.set_caret(0);
        self.search_results.clear();
    }

    fn reset_unauthorized(&mut self) {
        self.open_error = None;
        self.listing = Library::default();
        self.rows.clear();
        self.expanded.clear();
        self.clear_search_query();
        self.dialog = None;
    }

    fn has_tree_errors(&self) -> bool {
        fn folder_has_error(folder: &library::Folder) -> bool {
            folder.error.is_some() || folder.children.iter().any(folder_has_error)
        }
        self.listing.error.is_some() || folder_has_error(&self.listing.root)
    }

    fn load_listing(&mut self) {
        self.listing = Library::load(&self.root);
        self.expanded = self
            .listing
            .root
            .children
            .iter()
            .map(|folder| folder.rel_dir.clone())
            .collect();
        self.dialog = None;
        self.open_error = None;
        let _ = self.run_search();
        if self.has_tree_errors() {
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
            self.reset_unauthorized();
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

    fn create_file(&self, name: &str, bytes: &[u8]) -> Result<(), FileError> {
        self.root.create_file(name, bytes)
    }

    fn create_dir(&self, name: &str) -> Result<(), FileError> {
        self.root.create_dir(name)
    }

    fn rename(&self, from: &str, to: &str) -> Result<(), FileError> {
        self.root.rename(from, to)
    }

    fn delete(&self, name: &str) -> Result<(), FileError> {
        self.root.delete(name)
    }

    fn read_text(&self, name: &str) -> Result<String, FileError> {
        self.root.read_text(name)
    }
}
