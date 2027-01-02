//! Application state and `AppSpec` wiring for the real Rune app.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rune::{AppSpec, BackGestureEvent, Ime, Key, KeyEvent, Mods, TextEdit, Tx, WakeKey};

use crate::document_index::DocumentIndex;
use crate::external::{
    ExternalDocuments, ExternalFileProvider, ExternalOpenState, PendingOpenProvider,
};
use crate::files::{FileError, LocalDir};
use crate::find::FindEffect;
use crate::format::FormatAction;
use crate::image_picker::ImagePicker;
use crate::image_session::{ImageEffect, ImageSession};
use crate::images::ImageStore;
use crate::instant::{self, InstantBlockKind, InstantPreview};
use crate::library_session::{
    LibraryEffect, LibraryOutcome, LibrarySession, MenuAction, RenameEffect,
};
use crate::palette::SlashCommand;
use crate::root::{FolderState, NotesRoot};
use crate::settings::{AppSettings, AppearanceMode, FontSize, SettingsStore, ThemeMotionIntensity};
use crate::share::Sharer;
use crate::strings;
use crate::surface::{AppSurface, DocumentNoticeKind, ThemeFilePending};
use crate::theme_file::{
    ThemeFileIo, ThemeFileIoError, ThemeFileOpenOutcome, ThemeFileSaveOutcome,
    parse_theme_file_bytes, prepare_imported_theme, suggested_theme_filename, theme_file_to_json,
};
use crate::theme_motion::ThemeMotionAssets;
use crate::view;

pub use crate::library_session::OpenError;
pub use crate::session::{
    AUTOSAVE_DEBOUNCE, Document, EditOutcome, EditingSession, OpenFailure, PollOutcome, SaveStatus,
};
pub use crate::surface::Screen;

/// Host-only environment variable that points the local directory provider at another notes root.
/// Ignored on Android, where the SAF tree is the only notes root.
pub const ROOT_ENV: &str = "AMARKDOWN_ROOT";
/// Host/headless-only environment variable naming a document to open on launch (skips the
/// library start for CLI snapshots/tests). Ignored on Android so production starts library-first.
pub const OPEN_ENV: &str = "AMARKDOWN_OPEN";
/// Host/headless-only environment variable naming a built-in theme preset ID to select in its
/// category's theme slot at launch (for golden snapshot harnesses). Ignored on Android.
pub const THEME_PRESET_ENV: &str = "AMARKDOWN_THEME_PRESET";
/// Default portrait phone viewport in points.
pub const WINDOW_SIZE: (f32, f32) = (390.0, 844.0);
/// Replaceable keyed wake that ends the pause-while-typing interval 1.5 s after the last input.
const THEME_MOTION_TYPING_WAKE: WakeKey = WakeKey::new(0x7468_656d_6501);

/// Everything the current screen derives from: the app surface, library session (notes root,
/// loaded listing and its view state), the open document and the app's UI-local caches.
pub struct State {
    /// Active main screen with its overlays, reading mode and document notice.
    pub surface: AppSurface,
    /// The library session: notes-root authorization, loaded listing, scroll and error state.
    pub library: LibrarySession,
    /// The open document, its source buffer and autosave state, kept while browsing the library
    /// so its card stays marked.
    pub session: EditingSession,
    /// Single owner of every source-derived document slice: block view, preview model, outline,
    /// statistics, theme-motion gate runtime and find session.
    pub index: DocumentIndex,
    /// Block-level instant preview editing state: active inline block and mode-switch anchor.
    pub instant: InstantPreview,
    /// Decoded embedded images, keyed by their Markdown source string.
    pub images: ImageStore,
    /// Rune kit math renderer client: owns this window's wake callback for background LaTeX
    /// rasterization and tells the poll hook when rendered bitmaps are ready to draw.
    pub math: rune_kit::math::Client,
    /// In-progress image choice/preparation/embedding operation and its pending state/error.
    pub image_session: ImageSession,
    /// Current user settings (appearance, document font size, preview code wrapping).
    pub settings: AppSettings,
    /// Set when the declining key hook recorded motion input so the next poll commits a redraw.
    theme_motion_input_pending: bool,
    /// Lazily decoded featured-theme ornament assets.
    pub(crate) theme_motion_assets: ThemeMotionAssets,
    /// Narrow persistence store for [`State::settings`].
    settings_store: Box<dyn SettingsStore>,
    /// Platform share-sheet seam.
    sharer: Box<dyn Sharer>,
    /// Platform theme-file open/save seam (SAF document picker on Android, fake in tests).
    theme_file_io: Box<dyn ThemeFileIo>,
    /// Platform external file-manager open/write-back seam (Android `ExternalFileBridge`, fake in
    /// tests, no-op on the host).
    external_documents: Box<dyn ExternalDocuments>,
    /// True while the open document belongs to the external file-manager URI instead of the
    /// authorized library folder.
    external_active: bool,
}

impl State {
    /// Builds state for a local notes root and loads the library listing. The app opens on the
    /// library.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self::with_root(NotesRoot::local(LocalDir::new(root)))
    }

    /// Builds state around a platform notes root. The library session loads the listing only when
    /// the root is already authorized; otherwise the first view shows onboarding or the revoked
    /// prompt.
    pub fn with_root(root: NotesRoot) -> Self {
        Self::with_settings_and_sharer(root, default_settings_store(), default_sharer())
    }

    /// Builds state around `root` with an injected settings store, loading stored preferences
    /// before the first frame (constructor injection for host/tests).
    pub fn with_settings(root: NotesRoot, store: impl SettingsStore + 'static) -> Self {
        Self::with_settings_and_sharer(root, Box::new(store), default_sharer())
    }

    fn with_settings_and_sharer(
        root: NotesRoot,
        store: Box<dyn SettingsStore>,
        sharer: Box<dyn Sharer>,
    ) -> Self {
        let settings = AppSettings::load(store.as_ref());
        let mut session = EditingSession::default();
        session.set_autosave_enabled(settings.autosave, 0.0);
        Self {
            surface: AppSurface::default(),
            library: LibrarySession::new(root),
            session,
            index: DocumentIndex::default(),
            instant: InstantPreview::default(),
            images: ImageStore::default(),
            math: rune_kit::math::Client::default(),
            image_session: ImageSession::new(default_image_picker()),
            settings,
            theme_motion_input_pending: false,
            theme_motion_assets: ThemeMotionAssets::default(),
            settings_store: store,
            sharer,
            theme_file_io: default_theme_file_io(),
            external_documents: default_external_documents(),
            external_active: false,
        }
    }

    /// Replaces the default platform image picker seam (constructor injection for tests).
    pub fn with_image_picker(mut self, picker: Box<dyn ImagePicker>) -> Self {
        self.image_session = ImageSession::new(picker);
        self
    }

    /// Replaces the default platform share-sheet seam (constructor injection for tests).
    pub fn with_sharer<S: Sharer + 'static>(mut self, sharer: S) -> Self {
        self.sharer = Box::new(sharer);
        self
    }

    /// Replaces the default platform theme-file seam (constructor injection for tests).
    pub fn with_theme_file_io(mut self, io: impl ThemeFileIo + 'static) -> Self {
        self.theme_file_io = Box::new(io);
        self
    }

    /// Replaces the default platform external-file seam (constructor injection for tests).
    pub fn with_external_documents(mut self, documents: impl ExternalDocuments + 'static) -> Self {
        self.external_documents = Box::new(documents);
        self
    }

    /// True while the open document is an external file-manager document rather than a library
    /// note; the folder gate stays out of the way while such a document is shown.
    pub(crate) fn has_external_document(&self) -> bool {
        self.external_active
    }

    /// Selects an appearance mode, applies it immediately and persists it (write failure keeps
    /// the in-memory choice and never blocks the UI).
    pub fn set_appearance_mode(&mut self, mode: AppearanceMode) {
        let store = self.settings_store.as_ref();
        self.settings.set_appearance_mode(mode, store);
    }

    /// Selects the document font size, applies it immediately and persists it.
    pub fn set_font_size(&mut self, font_size: FontSize) {
        let store = self.settings_store.as_ref();
        self.settings.set_font_size(font_size, store);
    }

    /// Toggles preview code-block wrapping, applies it immediately and persists it.
    pub fn set_wrap_code(&mut self, wrap_code: bool) {
        let store = self.settings_store.as_ref();
        self.settings.set_wrap_code(wrap_code, store);
    }

    /// Enables or disables debounced autosave, applies it to the current session immediately and
    /// persists it. Disabling cancels a pending debounce and leaves a dirty draft unsaved.
    pub fn set_autosave(&mut self, on: bool, tx: &mut Tx) {
        let store = self.settings_store.as_ref();
        self.settings.set_autosave(on, store);
        if let Some(due) = self.session.set_autosave_enabled(on, tx.clock()) {
            tx.wake_at(due);
        }
    }

    /// Selects the theme motion intensity, applies it immediately and persists it.
    pub fn set_theme_motion_intensity(&mut self, intensity: ThemeMotionIntensity) {
        let store = self.settings_store.as_ref();
        self.settings.set_theme_motion_intensity(intensity, store);
    }

    /// Enables or disables the reduced-motion protection, applies it immediately and persists it.
    pub fn set_theme_motion_respect_reduced_motion(&mut self, on: bool) {
        let store = self.settings_store.as_ref();
        self.settings
            .set_theme_motion_respect_reduced_motion(on, store);
    }

    /// Enables or disables the pause-while-typing protection, applies it immediately and
    /// persists it.
    pub fn set_theme_motion_pause_typing(&mut self, on: bool) {
        {
            let store = self.settings_store.as_ref();
            self.settings.set_theme_motion_pause_typing(on, store);
        }
        if !on {
            self.index.clear_theme_motion_typing_pause();
        }
    }

    /// Enables or disables the pause-in-background protection, applies it immediately and
    /// persists it.
    pub fn set_theme_motion_pause_background(&mut self, on: bool) {
        let store = self.settings_store.as_ref();
        self.settings.set_theme_motion_pause_background(on, store);
    }

    /// Enables or disables the large-file protection, applies it immediately and persists it.
    pub fn set_theme_motion_disable_large_files(&mut self, on: bool) {
        let store = self.settings_store.as_ref();
        self.settings
            .set_theme_motion_disable_large_files(on, store);
    }

    /// Records user input for the pause-while-typing protection and arms the replaceable
    /// 1.5 s resume wake. Returns whether a pause deadline was armed.
    fn note_theme_motion_input(&mut self, tx: &mut Tx) -> bool {
        let now = tx.clock();
        let protection = self.settings.theme_motion.pause_while_typing;
        if let Some(due) = self.index.note_theme_motion_input(now, protection) {
            tx.wake_at_key(THEME_MOTION_TYPING_WAKE, due);
            true
        } else {
            false
        }
    }

    /// Selects a light/dark slot theme preset and persists it (used by host/CLI launch overrides;
    /// store failures keep the in-memory choice and surface a non-blocking notice).
    pub fn set_theme_slot(&mut self, category: crate::theme::ThemeCategory, preset_id: &str) {
        let store = self.settings_store.as_ref();
        let result = self
            .settings
            .set_theme_slot_checked(category, preset_id, store);
        self.record_theme_write(result);
    }

    /// Selects a theme card from the picker. If the chosen category differs from the currently
    /// effective category, switches the appearance mode to that category so the theme takes
    /// effect immediately; store failures keep in-memory changes and show the non-blocking notice.
    pub fn select_theme_card(
        &mut self,
        category: crate::theme::ThemeCategory,
        preset_id: &str,
        current_dark: bool,
    ) {
        let store = self.settings_store.as_ref();
        let result = self
            .settings
            .select_theme_card(category, preset_id, current_dark, store);
        self.record_theme_write(result);
    }

    fn record_theme_write(&mut self, result: Result<(), crate::settings::SettingsError>) {
        match result {
            Ok(()) => self.surface.clear_theme_notice(),
            Err(_) => self
                .surface
                .set_theme_notice(DocumentNoticeKind::Alert, strings::THEME_WRITE_FAILED),
        }
    }

    pub(crate) fn theme_notice(&self) -> Option<&crate::surface::ThemeNotice> {
        self.surface.theme_notice()
    }

    pub(crate) fn theme_editor_draft(&self) -> Option<&crate::theme_editor::ThemeEditorDraft> {
        self.surface.theme_editor().draft()
    }

    pub(crate) fn theme_editor_delete_confirm(&self) -> Option<&str> {
        self.surface.theme_editor().delete_confirm()
    }

    pub(crate) fn open_theme_editor_blank(&mut self, category: crate::theme::ThemeCategory) {
        if !self.surface.theme_selector_open() {
            return;
        }
        self.surface.clear_theme_notice();
        self.surface.set_theme_file_pending(None);
        let draft = crate::theme_editor::ThemeEditorDraft::new_blank(
            category,
            &self.settings.custom_themes,
            "theme-new-blank".to_owned(),
        );
        self.surface.theme_editor_mut().open(draft);
    }

    pub(crate) fn open_theme_editor_copy(&mut self, source: &crate::theme::ThemePreset) {
        if !self.surface.theme_selector_open() {
            return;
        }
        self.surface.clear_theme_notice();
        self.surface.set_theme_file_pending(None);
        let draft = crate::theme_editor::ThemeEditorDraft::copy(
            source,
            &self.settings.custom_themes,
            "theme-copy-current".to_owned(),
        );
        self.surface.theme_editor_mut().open(draft);
    }

    pub(crate) fn open_theme_editor_edit(&mut self, id: &str) {
        if !self.surface.theme_selector_open() || crate::theme::builtin_preset(id).is_some() {
            return;
        }
        let Some(theme) = self
            .settings
            .custom_themes
            .iter()
            .find(|theme| theme.id == id)
            .cloned()
        else {
            return;
        };
        let trigger = format!("theme-edit-{id}");
        self.surface.clear_theme_notice();
        self.surface.set_theme_file_pending(None);
        let draft = crate::theme_editor::ThemeEditorDraft::edit(&theme, trigger);
        self.surface.theme_editor_mut().open(draft);
    }

    pub(crate) fn close_theme_editor(&mut self) {
        self.surface.theme_editor_mut().close_editor();
    }

    pub(crate) fn select_theme_editor_blank_category(
        &mut self,
        category: crate::theme::ThemeCategory,
    ) {
        let existing = &self.settings.custom_themes;
        if let Some(draft) = self.surface.theme_editor_mut().draft_mut() {
            draft.set_blank_category(category, existing);
        }
    }

    pub(crate) fn reset_theme_editor_colors(&mut self) {
        if let Some(draft) = self.surface.theme_editor_mut().draft_mut() {
            draft.reset_colors();
        }
    }

    pub(crate) fn theme_editor_name_mut(&mut self) -> &mut TextEdit {
        self.surface
            .theme_editor_mut()
            .draft_mut()
            .expect("theme editor is open")
            .name_mut()
    }

    pub(crate) fn theme_editor_palette_mut(&mut self, index: usize) -> &mut TextEdit {
        self.surface
            .theme_editor_mut()
            .draft_mut()
            .expect("theme editor is open")
            .palette_mut(index)
    }

    pub(crate) fn theme_editor_syntax_mut(&mut self, index: usize) -> &mut TextEdit {
        self.surface
            .theme_editor_mut()
            .draft_mut()
            .expect("theme editor is open")
            .syntax_mut(index)
    }

    pub(crate) fn save_theme_editor(&mut self) {
        let built = {
            let Some(draft) = self.surface.theme_editor().draft() else {
                return;
            };
            draft.build_theme(&self.settings.custom_themes)
        };
        match built {
            Some(theme) => {
                let store = self.settings_store.as_ref();
                let result = self.settings.upsert_custom_theme(theme, store);
                self.record_theme_write(result);
                self.surface.theme_editor_mut().close_editor();
            }
            None => {
                if let Some(draft) = self.surface.theme_editor_mut().draft_mut() {
                    draft.show_errors = true;
                }
            }
        }
    }

    pub(crate) fn open_theme_delete_confirm(&mut self, id: &str) {
        if !self.surface.theme_selector_open()
            || !self
                .settings
                .custom_themes
                .iter()
                .any(|theme| theme.id == id)
        {
            return;
        }
        self.surface.clear_theme_notice();
        self.surface.set_theme_file_pending(None);
        self.surface
            .theme_editor_mut()
            .open_delete_confirm(id.to_owned());
    }

    pub(crate) fn cancel_theme_delete(&mut self) {
        self.surface.theme_editor_mut().cancel_delete();
    }

    pub(crate) fn confirm_theme_delete(&mut self) {
        let Some(id) = self.surface.theme_editor_mut().take_delete_confirm() else {
            return;
        };
        let store = self.settings_store.as_ref();
        let result = self.settings.delete_custom_theme(&id, store);
        self.record_theme_write(result);
    }

    /// Starts importing a theme JSON file through the platform seam while the selector is open.
    pub(crate) fn import_theme_file(&mut self) {
        if !self.surface.theme_selector_open() || self.surface.theme_file_pending().is_some() {
            return;
        }
        self.surface.clear_theme_notice();
        // Discard any result from a previous operation cancelled by closing the selector so it
        // cannot be mistaken for this new request's platform outcome.
        let _ = self.theme_file_io.take_open_result();
        let outcome = self.theme_file_io.open();
        self.handle_theme_open_outcome(outcome);
    }

    /// Starts exporting the current saved custom theme through the platform seam.
    pub(crate) fn export_theme_file(&mut self, id: &str) {
        if !self.surface.theme_selector_open() || self.surface.theme_file_pending().is_some() {
            return;
        }
        let Some(theme) = self
            .settings
            .custom_themes
            .iter()
            .find(|theme| theme.id == id)
            .cloned()
        else {
            return;
        };
        self.surface.clear_theme_notice();
        let json = theme_file_to_json(&theme);
        let suggested = suggested_theme_filename(&theme, &self.settings.custom_themes);
        let _ = self.theme_file_io.take_save_result();
        let outcome = self.theme_file_io.save(&suggested, json.as_bytes());
        self.handle_theme_save_outcome(outcome, &theme.name);
    }

    fn handle_theme_open_outcome(&mut self, outcome: ThemeFileOpenOutcome) {
        match outcome {
            ThemeFileOpenOutcome::Cancelled => {}
            ThemeFileOpenOutcome::Failed(error) => {
                let message = match error {
                    ThemeFileIoError::Unavailable => strings::THEME_IMPORT_PICKER_UNAVAILABLE,
                    ThemeFileIoError::TooLarge => strings::THEME_FILE_TOO_LARGE,
                    _ => strings::THEME_IMPORT_READ_FAILED,
                };
                self.surface
                    .set_theme_notice(DocumentNoticeKind::Alert, message);
            }
            ThemeFileOpenOutcome::Opened(bytes) => self.apply_theme_import(&bytes),
            ThemeFileOpenOutcome::Pending => self
                .surface
                .set_theme_file_pending(Some(ThemeFilePending::Open)),
        }
    }

    fn apply_theme_import(&mut self, bytes: &[u8]) {
        match parse_theme_file_bytes(bytes) {
            Err(error) => self
                .surface
                .set_theme_notice(DocumentNoticeKind::Alert, error.message()),
            Ok(parsed) => {
                let prepared = prepare_imported_theme(parsed, &self.settings.custom_themes);
                let imported_name = prepared.name.clone();
                let store = self.settings_store.as_ref();
                let result = self.settings.upsert_custom_theme(prepared, store);
                match result {
                    Ok(()) => self.surface.set_theme_notice(
                        DocumentNoticeKind::Status,
                        strings::theme_imported(&imported_name),
                    ),
                    Err(_) => self
                        .surface
                        .set_theme_notice(DocumentNoticeKind::Alert, strings::THEME_WRITE_FAILED),
                }
            }
        }
    }

    fn handle_theme_save_outcome(&mut self, outcome: ThemeFileSaveOutcome, theme_name: &str) {
        match outcome {
            ThemeFileSaveOutcome::Saved => self.surface.set_theme_notice(
                DocumentNoticeKind::Status,
                strings::theme_exported(theme_name),
            ),
            ThemeFileSaveOutcome::Cancelled => {}
            ThemeFileSaveOutcome::Failed(error) => {
                let message = match error {
                    ThemeFileIoError::Unavailable => strings::THEME_EXPORT_PICKER_UNAVAILABLE,
                    ThemeFileIoError::WriteFailed | ThemeFileIoError::TooLarge => {
                        strings::THEME_EXPORT_WRITE_FAILED
                    }
                    _ => strings::THEME_EXPORT_FAILED,
                };
                self.surface
                    .set_theme_notice(DocumentNoticeKind::Alert, message);
            }
            ThemeFileSaveOutcome::Pending => {
                self.surface
                    .set_theme_file_pending(Some(ThemeFilePending::Save {
                        theme_name: theme_name.to_owned(),
                    }));
            }
        }
    }

    fn poll_theme_file(&mut self, tx: &mut Tx) -> bool {
        let Some(pending) = self.surface.theme_file_pending().cloned() else {
            return false;
        };
        match pending {
            ThemeFilePending::Open => {
                if let Some(outcome) = self.theme_file_io.take_open_result() {
                    self.surface.set_theme_file_pending(None);
                    if self.surface.theme_selector_open() {
                        self.handle_theme_open_outcome(outcome);
                        return true;
                    }
                    false
                } else {
                    tx.wake_after(Duration::from_millis(100));
                    false
                }
            }
            ThemeFilePending::Save { theme_name } => {
                if let Some(outcome) = self.theme_file_io.take_save_result() {
                    self.surface.set_theme_file_pending(None);
                    if self.surface.theme_selector_open() {
                        self.handle_theme_save_outcome(outcome, &theme_name);
                        return true;
                    }
                    false
                } else {
                    tx.wake_after(Duration::from_millis(100));
                    false
                }
            }
        }
    }

    /// Explicitly saves the open document through its active provider, flushing any pending
    /// inline/IME edit first. Reports a transient confirmation or failure notice; a failed write
    /// keeps the in-memory draft and the existing retry affordance.
    pub fn save_document(&mut self, tx: &mut Tx) -> bool {
        if self.session.doc().is_none() {
            return false;
        }
        self.commit_block_editor_state(tx);
        match self.active_provider_flush() {
            Ok(_) => {
                let now = tx.clock();
                self.show_document_notice(
                    DocumentNoticeKind::Status,
                    strings::SAVED_MANUAL,
                    now,
                    tx,
                );
                true
            }
            Err(_) => {
                if !self.external_active {
                    let _ = self.apply_library_failure();
                }
                let now = tx.clock();
                self.show_document_notice(DocumentNoticeKind::Alert, strings::SAVE_FAILED, now, tx);
                false
            }
        }
    }

    /// Copies the current in-memory source (including unsaved edits) to the clipboard, closes
    /// the share sheet, and reports success/failure with a transient notice.
    pub fn copy_markdown(&mut self, tx: &mut Tx) {
        if !self.surface.share_sheet_open() || self.session.doc().is_none() {
            return;
        }
        let text = self.session.source().to_owned();
        tx.copy_then(text, |s: &mut State, result, tx| {
            s.surface.close_share_sheet();
            let now = tx.clock();
            match result {
                Ok(()) => s.show_document_notice(
                    DocumentNoticeKind::Status,
                    strings::COPIED_MARKDOWN,
                    now,
                    tx,
                ),
                Err(_) => s.show_document_notice(
                    DocumentNoticeKind::Alert,
                    strings::COPY_FAILED_MARKDOWN,
                    now,
                    tx,
                ),
            }
        });
    }

    /// Hands the file name and current in-memory Markdown source to the platform share seam,
    /// closes the share sheet, and shows a non-blocking alert if sharing failed.
    pub fn share_markdown(&mut self, tx: &mut Tx) {
        if !self.surface.share_sheet_open() || self.session.doc().is_none() {
            return;
        }
        let Some(doc) = self.session.doc() else {
            return;
        };
        let subject = doc.name.clone();
        let markdown = self.session.source().to_owned();
        let result = self.sharer.share(&subject, &markdown);
        self.surface.close_share_sheet();
        if result.is_err() {
            let now = tx.clock();
            self.show_document_notice(DocumentNoticeKind::Alert, strings::SHARE_FAILED, now, tx);
        }
    }

    fn show_document_notice(
        &mut self,
        kind: DocumentNoticeKind,
        text: &'static str,
        now: f64,
        tx: &mut Tx,
    ) {
        let until = self.surface.show_notice(kind, text, now);
        tx.wake_at(until);
    }

    /// Asks the platform to open its folder picker (SAF folder picker on Android), surfacing a
    /// launch failure non-blockingly on the gate. On host/fake providers an immediate grant is
    /// picked up right away; on Android the real picker result arrives on lifecycle resume/focus.
    pub fn pick_folder(&mut self) {
        let outcome = self.library.pick_folder();
        self.apply_library_outcome(outcome);
    }

    /// Re-checks folder authorization (explicit lifecycle/error sync, never a timer poll). When
    /// it changes, enters the library on a fresh grant or stops showing a stale listing when
    /// access was revoked. Also picks up one-shot platform picker failures.
    pub fn sync_folder(&mut self) {
        let outcome = self.library.sync_folder();
        self.apply_library_outcome(outcome);
    }

    /// Opens the directory manager when the library or folder gate has authorized roots to show.
    pub fn open_directory_manager(&mut self) {
        if self.library.folder_state() != FolderState::Ready && self.library.roots().is_empty() {
            return;
        }
        self.surface.open_directory_manager();
    }

    /// Closes the directory manager sheet.
    pub fn close_directory_manager(&mut self) {
        self.surface.close_directory_manager();
    }

    /// Switches the active notes directory from the manager, reloading the library for it.
    pub fn select_directory_root(&mut self, id: &str) {
        let outcome = self.library.select_root(id);
        self.apply_library_outcome(outcome);
    }

    /// Removes a stored directory authorization (never deletes files) from the manager.
    pub fn remove_directory_root(&mut self, id: &str) {
        let outcome = self.library.remove_root(id);
        self.apply_library_outcome(outcome);
    }

    /// Applies a library lifecycle outcome; changing the active root clears the open document and
    /// returns to the library, while entering the library or losing folder authorization clears
    /// overlays, reading mode and notice. Returns whether the surface changed.
    fn apply_library_outcome(&mut self, outcome: LibraryOutcome) -> bool {
        // An external document is independent from the library folder authorization: lifecycle
        // syncs update library state in the background, but must not replace the external
        // document screen with the folder gate.
        if self.external_active {
            return false;
        }
        if outcome.root_changed {
            self.clear_current_document();
            return true;
        }
        self.apply_surface_authorization(outcome)
    }

    fn apply_surface_authorization(&mut self, outcome: LibraryOutcome) -> bool {
        if outcome.entered_library
            || outcome.authorization_changed
            || self.library.folder_state() != FolderState::Ready
        {
            self.surface.show_library();
            self.instant.reset();
            true
        } else {
            false
        }
    }

    /// Applies a library failure: reconciles folder authorization and clears the surface when the
    /// folder is no longer ready. Returns whether a redraw is due.
    fn apply_library_failure(&mut self) -> bool {
        let outcome = self.library.notice_failure();
        let changed = outcome.changed;
        changed || self.apply_library_outcome(outcome)
    }

    /// Applies a library file-management effect: reconciles lost folder permission, moves or
    /// clears the open document after renames/deletes, and opens newly created notes on the
    /// instant preview surface with the empty block editor ready for input.
    fn apply_library_effect(&mut self, effect: LibraryEffect, tx: Option<&mut Tx>) {
        if effect.folder_sync {
            let _ = self.apply_library_failure();
        }
        self.apply_library_rename(effect.renamed);
        self.apply_library_deleted(effect.deleted);
        self.open_created_note(effect.created_note, tx);
    }

    fn apply_library_rename(&mut self, renamed: Option<RenameEffect>) {
        let Some(rename) = renamed else {
            return;
        };
        let Some(doc) = self.session.doc() else {
            return;
        };
        let rel = doc.rel_path.clone();
        if rel == rename.from {
            self.session.relocate(&rename.to);
        } else if let Some(rest) = crate::library::child_under(&rel, &rename.from) {
            self.session
                .relocate(&crate::library::join_rel(&rename.to, rest));
        }
    }

    fn apply_library_deleted(&mut self, deleted: Option<String>) {
        let Some(deleted) = deleted else {
            return;
        };
        let Some(doc) = self.session.doc() else {
            return;
        };
        if crate::library::is_same_or_within(&doc.rel_path, &deleted) {
            self.clear_current_document();
        }
    }

    fn open_created_note(&mut self, created: Option<String>, tx: Option<&mut Tx>) {
        let Some(rel) = created else {
            return;
        };
        if !self.open_note(&rel) || !self.session.source().is_empty() {
            return;
        }
        self.activate_instant_block(0..0, InstantBlockKind::Paragraph);
        if let Some(tx) = tx {
            tx.focus_when_shown("block-editor", false);
        }
    }

    /// Discards the open document and every state slice derived from it (used after deleting
    /// the current note, an ancestor folder, or leaving an external document).
    fn clear_current_document(&mut self) {
        if self.external_active {
            self.external_documents.clear_active();
            self.external_active = false;
        }
        self.session.close();
        self.index.reset();
        self.instant.reset();
        self.images = ImageStore::default();
        self.image_session.reset();
        self.surface.show_library();
    }

    /// Expands/collapses a library folder (loading it on demand).
    pub fn toggle_library_folder(&mut self, rel_dir: &str) {
        let effect = self.library.toggle_folder(rel_dir);
        self.apply_library_effect(effect, None);
    }

    /// Retries a failed folder load.
    pub fn retry_library_folder(&mut self, rel_dir: &str) {
        let effect = self.library.retry_folder(rel_dir);
        self.apply_library_effect(effect, None);
    }

    /// Recomputes live search results as the query buffer changes.
    pub fn on_library_search_change(&mut self) {
        let effect = self.library.search_changed();
        self.apply_library_effect(effect, None);
    }

    /// Clears the library search query and restores the tree, refocusing the search field.
    pub fn clear_library_search(&mut self, tx: &mut Tx) {
        let effect = self.library.clear_search();
        self.apply_library_effect(effect, None);
        tx.focus("library-search", false);
    }

    /// Opens the header 「新建」 menu.
    pub fn open_library_new_menu(&mut self) {
        let effect = self.library.open_new_menu();
        self.apply_library_effect(effect, None);
    }

    /// Opens the create-note form directly from the library empty state.
    pub fn open_library_new_note(&mut self) {
        let effect = self.library.open_new_note_form("");
        self.apply_library_effect(effect, None);
    }

    /// Opens a note row's action menu.
    pub fn open_library_note_menu(&mut self, rel_path: &str) {
        let effect = self.library.open_note_menu(rel_path);
        self.apply_library_effect(effect, None);
    }

    /// Opens a folder row's action menu (`""` for the root group).
    pub fn open_library_folder_menu(&mut self, rel_dir: &str) {
        let effect = self.library.open_folder_menu(rel_dir);
        self.apply_library_effect(effect, None);
    }

    /// Closes the current library menu/dialog without changes.
    pub fn cancel_library_dialog(&mut self) {
        let effect = self.library.cancel_dialog();
        self.apply_library_effect(effect, None);
    }

    /// Clears a form's inline validation error while the user edits the name.
    pub fn on_library_dialog_input_change(&mut self) {
        let effect = self.library.dialog_input_changed();
        self.apply_library_effect(effect, None);
    }

    /// Turns a menu option into its form or confirmation dialog.
    pub fn activate_library_menu(&mut self, action: MenuAction) {
        let effect = self.library.activate_menu(action);
        self.apply_library_effect(effect, None);
    }

    /// Confirms the active form/delete dialog (Enter in a form or the primary button).
    pub fn confirm_library_dialog(&mut self, tx: &mut Tx) {
        let effect = self.library.confirm_dialog();
        self.apply_library_effect(effect, Some(tx));
    }

    /// Enter in a form input confirms it; Escape falls through to the dialog's close handler.
    pub fn on_library_dialog_form_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        let plain_enter = ev.key == Key::Enter
            && !ev.mods.cmd
            && !ev.mods.ctrl
            && !ev.mods.alt
            && !ev.mods.logo
            && !ev.mods.shift;
        if plain_enter {
            self.confirm_library_dialog(tx);
            return true;
        }
        false
    }

    /// Retries loading the notes root from the library error state.
    pub fn reload_library(&mut self) {
        let outcome = self.library.reload();
        self.apply_library_outcome(outcome);
    }

    /// Opens a root-relative note in the preview. A missing or unreadable file keeps the library
    /// visible and records a non-blocking banner instead of panicking.
    pub fn open_note(&mut self, rel_path: &str) -> bool {
        // External documents are independent sessions: a library note can only be opened after
        // backing out (which flushes, clears the external active URI and closes that session).
        if self.external_active {
            return false;
        }
        // Flush any pending edits to the currently open document before switching files. A failed
        // write must block navigation so in-memory edits are never silently discarded.
        match self.session.open(&self.library, rel_path) {
            Ok(()) => {
                self.refresh_document_derived();
                self.instant.reset();
                self.index.clear_theme_motion_typing_pause();
                self.index.reset_find();
                self.image_session.reset();
                self.surface.open_document();
                self.library.dismiss_open_error();
                true
            }
            Err(OpenFailure::Flush(_)) => {
                let _ = self.apply_library_failure();
                false
            }
            Err(OpenFailure::Read(error)) => {
                let outcome = self.library.open_failed(rel_path, error);
                self.apply_library_outcome(outcome);
                false
            }
        }
    }

    /// Returns from the document to the library, keeping the open library document marked.
    /// Pending inline/composition edits and session edits are flushed first through the active
    /// provider; if that write fails the screen stays put with 「保存失败」 and the retry
    /// affordance, so leaving the document can never discard in-memory edits. Leaving an external
    /// document clears its active URI and closes its independent session instead.
    pub fn back_to_library(&mut self, tx: &mut Tx) {
        self.commit_block_editor_state(tx);
        if !self.settings.autosave && self.session.doc().is_some() && self.session.is_dirty() {
            self.surface.open_unsaved_prompt();
            return;
        }
        self.leave_document(tx, true);
    }

    /// Leaves the document for the library (or clears an external document), optionally flushing
    /// first. Shared by normal back, prompt-save and prompt-discard paths.
    fn leave_document(&mut self, _tx: &mut Tx, flush: bool) {
        if flush && self.active_provider_flush().is_err() {
            if !self.external_active {
                let _ = self.apply_library_failure();
            }
            return;
        }
        if self.external_active {
            self.clear_current_document();
            self.library.dismiss_open_error();
            return;
        }
        self.image_session.reset();
        self.index.reset_find();
        self.instant.reset();
        self.surface.show_library();
        self.library.dismiss_open_error();
    }

    /// Unsaved prompt 「保存」: save the dirty draft, then leave on success; on failure stay on the
    /// document with the existing save-failure/retry state.
    pub fn save_unsaved_and_leave(&mut self, tx: &mut Tx) {
        self.surface.close_unsaved_prompt();
        if self.save_document(tx) {
            self.leave_document(tx, false);
        }
    }

    /// Unsaved prompt 「不保存」: restore the on-disk source and leave without writing.
    pub fn discard_unsaved_and_leave(&mut self, tx: &mut Tx) {
        self.surface.close_unsaved_prompt();
        self.session.discard_unsaved();
        self.leave_document(tx, false);
    }

    /// Flushes the open document through whichever provider owns it: the library root for a
    /// library note, or the external active URI for an external file-manager document.
    fn active_provider_flush(&mut self) -> Result<bool, FileError> {
        if self.external_active {
            let provider = ExternalFileProvider {
                docs: self.external_documents.as_ref(),
            };
            self.session.flush(&provider)
        } else {
            self.session.flush(&self.library)
        }
    }

    /// Polls the open document's debounced autosave through its active provider.
    fn poll_active_session(&mut self, now: f64) -> PollOutcome {
        if self.external_active {
            let provider = ExternalFileProvider {
                docs: self.external_documents.as_ref(),
            };
            self.session.poll(now, &provider)
        } else {
            self.session.poll(now, &self.library)
        }
    }

    /// Lifecycle flush: a library write failure re-syncs folder authorization and shows the gate;
    /// an external write failure keeps the external document visible with 「保存失败」 + retry.
    fn flush_on_lifecycle(&mut self) {
        if !self.settings.autosave {
            return;
        }
        if self.active_provider_flush().is_ok() || self.external_active {
            return;
        }
        let _ = self.apply_library_failure();
    }

    /// Polls the platform external-document seam (one-shot pending open result). Pending reads wake
    /// the poll loop; failures show a non-blocking alert; a picked document flushes the current
    /// active provider first, then opens through the shared [`EditingSession`].
    fn poll_external_open(&mut self, tx: &mut Tx) -> bool {
        match self.external_documents.open_state() {
            ExternalOpenState::None => false,
            ExternalOpenState::Pending => {
                tx.wake_after(Duration::from_millis(100));
                false
            }
            ExternalOpenState::ReadError => {
                self.notice_external_failure(strings::EXTERNAL_OPEN_READ_FAILED, tx);
                true
            }
            ExternalOpenState::TooLarge => {
                self.notice_external_failure(strings::EXTERNAL_OPEN_TOO_LARGE, tx);
                true
            }
            ExternalOpenState::Unsupported => {
                self.notice_external_failure(strings::EXTERNAL_OPEN_UNSUPPORTED, tx);
                true
            }
            ExternalOpenState::Picked => self.open_pending_external(tx),
        }
    }

    fn open_pending_external(&mut self, tx: &mut Tx) -> bool {
        let name = self.external_documents.pending_name();
        let Some(bytes) = self.external_documents.take_pending_bytes() else {
            self.external_documents.discard_pending();
            self.notice_external_failure(strings::EXTERNAL_OPEN_READ_FAILED, tx);
            return true;
        };
        let Ok(source) = String::from_utf8(bytes) else {
            self.external_documents.discard_pending();
            self.notice_external_failure(strings::EXTERNAL_OPEN_READ_FAILED, tx);
            return true;
        };
        if self.active_provider_flush().is_err() {
            self.external_documents.discard_pending();
            // The previous document keeps its draft and 「保存失败」 + retry UI.
            return true;
        }
        let display_name = name
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| strings::EXTERNAL_FALLBACK_NAME.to_owned());
        let opened = {
            let provider = PendingOpenProvider {
                docs: self.external_documents.as_ref(),
                name: &display_name,
                source: &source,
            };
            self.session.open(&provider, &display_name)
        };
        if opened.is_err() {
            self.external_documents.discard_pending();
            self.notice_external_failure(strings::EXTERNAL_OPEN_FAILED, tx);
            return true;
        }
        if !self.external_documents.accept_pending() {
            self.external_documents.discard_pending();
            self.clear_current_document();
            self.notice_external_failure(strings::EXTERNAL_OPEN_FAILED, tx);
            return true;
        }
        self.external_active = true;
        self.refresh_document_derived();
        self.instant.reset();
        self.index.clear_theme_motion_typing_pause();
        self.index.reset_find();
        self.image_session.reset();
        self.surface.open_document();
        true
    }

    fn notice_external_failure(&mut self, message: &'static str, tx: &mut Tx) {
        let now = tx.clock();
        self.show_document_notice(DocumentNoticeKind::Alert, message, now, tx);
    }

    /// Opens `range` as the active inline block in instant preview, showing only that block's
    /// Markdown source while keeping the shared editing session untouched until an edit lands.
    pub fn activate_instant_block(
        &mut self,
        range: std::ops::Range<usize>,
        kind: InstantBlockKind,
    ) {
        let source = self.session.source();
        self.instant.open(source, range, kind, None);
    }

    /// Activates the editable standard block at `ordinal`, resolving its current range/kind from
    /// the live source (memoized inactive blocks never capture stale byte ranges) after
    /// committing any pending edit/composition in the previously active block.
    pub fn activate_instant_block_by_ordinal(&mut self, tx: &mut Tx, ordinal: usize) {
        self.commit_block_editor_state(tx);
        let source = self.session.source().to_owned();
        let target = self
            .index
            .editable_blocks()
            .get(ordinal)
            .map(|block| (block.range.clone(), block.kind));
        if let Some((range, kind)) = target {
            self.instant.open(&source, range, kind, None);
        } else {
            self.instant.close();
        }
    }

    /// Finishes any pending IME composition in the active inline field and commits its local text
    /// into the shared [`EditingSession`]. Mode/surface transitions call this from their own
    /// methods so no caller can drop a deferred edit; the active block itself stays open.
    pub fn commit_block_editor_state(&mut self, tx: &mut Tx) {
        if self.instant.active().is_none() {
            return;
        }
        self.instant.finish_composition();
        self.on_block_editor_change(tx);
    }

    /// Commits the active inline block editor's local text into the shared [`EditingSession`]
    /// and applies the resulting live re-render / autosave outcome.
    pub fn on_block_editor_change(&mut self, tx: &mut Tx) {
        self.commit_instant_local_edit(tx);
    }

    /// Commits the active inline editor's local text through the shared session, applies the
    /// live re-render/autosave outcome and reconciles the active block after structural changes
    /// (splits, merges, prefix changes, custom-block conversion). Returns whether an edit landed.
    pub fn commit_instant_local_edit(&mut self, tx: &mut Tx) -> bool {
        let now = tx.clock();
        let Some(outcome) = self.instant.commit_edit(&mut self.session, now) else {
            return false;
        };
        let source_changed = outcome.source_changed;
        self.apply_edit_outcome(outcome, tx);
        if source_changed {
            let source = self.session.source().to_owned();
            if self
                .instant
                .reconcile_active(&source, self.index.editable_blocks())
            {
                tx.focus_when_shown("block-editor", false);
            }
        }
        true
    }

    /// Routes inline block editor undo/redo shortcuts through the shared [`EditingSession`]
    /// history instead of the transient field model's local history, then reconciles the active
    /// block from the updated source (including edits in earlier blocks from the shared history).
    pub fn on_block_editor_key_preview(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if let Some(redo) = block_editor_history_command(ev) {
            return self.on_block_editor_history(redo, tx);
        }
        if self.surface.screen() != Screen::Preview || self.instant.active().is_none() {
            return false;
        }
        if self.try_preview_slash_key(ev) {
            return true;
        }
        self.try_preview_structure_key(ev, tx)
    }

    fn try_preview_slash_key(&mut self, ev: &KeyEvent) -> bool {
        if !is_plain_slash_key(ev) || self.instant.editor().is_composing() {
            return false;
        }
        self.surface.open_preview_palette();
        true
    }

    fn try_preview_structure_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if ev.mods != Mods::default() || self.instant.editor().is_composing() {
            return false;
        }
        let handled = match ev.key {
            Key::Enter => self.instant.smart_enter(),
            Key::Backspace => self.instant.smart_backspace(),
            _ => false,
        };
        if handled {
            self.commit_instant_local_edit(tx);
        }
        handled
    }

    fn on_block_editor_history(&mut self, redo: bool, tx: &mut Tx) -> bool {
        let Some(old_active) = self.instant.active().cloned() else {
            return false;
        };
        let Some(old_selection) = self.instant.selection_in_source() else {
            return false;
        };
        let old_source = self.session.source().to_owned();
        let outcome = if redo {
            self.session.redo(tx.clock())
        } else {
            self.session.undo(tx.clock())
        };
        if outcome.source_changed {
            self.apply_edit_outcome(outcome, tx);
        }
        let source = self.session.source().to_owned();
        let change = instant::source_change(&old_source, &source);
        self.instant.resync_after_source_change(
            &source,
            self.index.editable_blocks(),
            change.as_ref(),
            &old_active,
            old_selection,
        );
        if self.instant.active().is_some() {
            tx.focus_when_shown("block-editor", false);
        }
        true
    }

    /// Closes the active inline block editor (committing any pending local edit/composition first)
    /// and returns keyboard focus to the restored rendered article when it still exists.
    pub fn close_instant_block(&mut self, tx: &mut Tx) {
        self.commit_block_editor_state(tx);
        let ordinal = self.instant.active().and_then(|active| {
            let blocks = self.index.editable_blocks();
            blocks
                .iter()
                .position(|block| block.range == active.range)
                .or_else(|| {
                    blocks.iter().position(|block| {
                        block.range.start >= active.range.start
                            && block.range.end <= active.range.end
                    })
                })
        });
        self.instant.close();
        if let Some(ordinal) = ordinal {
            tx.focus_when_shown(instant::rendered_block_key(ordinal), false);
        }
    }

    /// Enters chrome-free read-only reading mode from instant preview, committing any pending
    /// inline edit/composition then closing the transient inline editor while keeping the shared
    /// source, undo history and autosave draft.
    pub fn enter_reading(&mut self, tx: &mut Tx) {
        if self.surface.screen() == Screen::Preview && !self.surface.is_reading() {
            self.commit_block_editor_state(tx);
            self.instant.close();
            self.instant.clear_custom_source_return();
            let _ = self.index.close_find();
            self.surface.enter_reading();
        }
    }

    /// Switches the open document from instant preview to the full-page Source editor, carrying
    /// the active block's selection (or remembered block offset) into the shared editor buffer.
    pub fn enter_edit(&mut self, tx: &mut Tx) {
        if self.session.doc().is_some() {
            self.commit_block_editor_state(tx);
            self.instant.clear_custom_source_return();
            self.carry_instant_selection();
            let _ = self.index.close_find();
            self.surface.enter_edit();
        }
    }

    /// Opens the full-page Source editor from a custom block's 源码 button: selects and reveals the
    /// custom block's exact source range while remembering the custom target and any active inline
    /// block so returning to instant preview restores them (and the shared draft/autosave state).
    pub fn enter_custom_block_source(
        &mut self,
        tx: &mut Tx,
        id: usize,
        kind: instant::CustomSourceKind,
    ) {
        if self.session.doc().is_none() {
            return;
        }
        // A pending local edit/IME composition can commit in the click's blur/focus transition
        // before this callback or in `commit_block_editor_state` below, shifting the clicked
        // custom block when the active standard block lies before it. Resolve the clicked block's
        // exact post-commit range from the current parsed blocks by stable id + kind; if the block
        // no longer exists, leave preview unchanged instead of selecting stale bytes.
        self.commit_block_editor_state(tx);
        let Some(range) = instant::source_entry_range(self.index.blocks(), id, kind) else {
            return;
        };
        let source = self.session.source().to_owned();
        self.instant
            .begin_custom_source_return(&source, range.clone());
        let _ = self.index.close_find();
        // Select the whole custom block with focus at its start so reveal-caret-on-focus scrolls
        // the block start into view; typing replaces only this block's source range.
        self.session.set_selection(range.end, range.start);
        self.instant.set_anchor(Some(range.start));
        self.surface.enter_edit();
        tx.focus_when_shown("source-editor", false);
    }

    fn carry_instant_selection(&mut self) {
        if let Some((anchor, focus)) = self.instant.selection_in_source() {
            self.session.set_selection(anchor, focus);
            self.instant.set_anchor(Some(anchor.min(focus)));
        } else if let Some(anchor) = self.instant.anchor() {
            let clamped = instant::floor_char_boundary(self.session.source(), anchor);
            self.session.set_selection(clamped, clamped);
        }
    }

    /// Switches the open document from the Source editor back to instant preview, preserving the
    /// active block/selection or source block offset and returning the scroll target element key.
    pub fn show_preview(&mut self) {
        if self.session.doc().is_some() {
            let _ = self.index.close_find();
            self.surface.show_preview();
            let _ = self.restore_instant_position();
        }
    }

    /// Source-editor 「预览」 action: returns to instant preview and scrolls the same block into
    /// view (active block editor when one was active, else the rendered block at the caret).
    pub fn show_preview_action(&mut self, tx: &mut Tx) {
        if self.session.doc().is_some() {
            let _ = self.index.close_find();
            self.surface.show_preview();
            if let Some(target) = self.restore_instant_position() {
                tx.scroll_into_view(target.scroll_key);
                if let Some(focus_key) = target.focus_key {
                    tx.focus_when_shown(focus_key, false);
                }
            }
        }
    }

    /// Reconciles instant-preview editing state with the current shared source and selection
    /// after a source <-> preview mode switch. Returns the scroll/focus target for preview.
    fn restore_instant_position(&mut self) -> Option<instant::RestoredPosition> {
        let source = self.session.source().to_owned();
        if self.instant.has_custom_source_return()
            && let Some(target) = self
                .instant
                .finish_custom_source_return(&source, self.index.blocks())
        {
            return Some(target);
        }
        let (anchor, focus) = {
            let editor = self.session.editor();
            (
                instant::floor_char_boundary(&source, editor.anchor),
                instant::floor_char_boundary(&source, editor.focus),
            )
        };
        let blocks = self.index.editable_blocks().to_vec();
        let had_active = self.instant.active().is_some();
        let selection_start = anchor.min(focus);
        let Some(target) =
            instant::block_at_offset(&blocks, selection_start, source.len()).cloned()
        else {
            self.instant.reset();
            return None;
        };
        let target_index = blocks
            .iter()
            .position(|block| block.range == target.range)
            .unwrap_or(0);
        if had_active {
            let local_anchor = instant::local_selection_offset(&target, anchor);
            let local_focus = instant::local_selection_offset(&target, focus);
            self.instant.open(
                &source,
                target.range.clone(),
                target.kind,
                Some((local_anchor, local_focus)),
            );
            self.instant
                .set_anchor(Some(target.range.start + local_anchor.min(local_focus)));
            Some(instant::RestoredPosition {
                scroll_key: instant::ACTIVE_BLOCK_KEY.to_owned(),
                focus_key: Some("block-editor".to_owned()),
            })
        } else {
            self.instant.reset();
            self.instant
                .set_anchor(Some(selection_start.min(source.len())));
            Some(instant::RestoredPosition {
                scroll_key: instant::rendered_block_key(target_index),
                focus_key: None,
            })
        }
    }

    /// Jumps to the outline heading at `index`: preview scrolls the heading into view; edit
    /// collapses the caret at the heading's source offset and focuses the source editor.
    pub fn jump_to_heading(&mut self, index: usize, tx: &mut Tx) {
        let Some(entry) = self.index.outline_entry(index) else {
            return;
        };
        let offset = entry.offset;
        match self.surface.screen() {
            Screen::Preview => {
                let active = self.instant.active_range();
                let virtual_key = (self.index.preview_is_virtualized()
                    && !self.surface.is_reading())
                .then(|| {
                    self.index
                        .preview_row_key_for_offset(offset, active.as_ref())
                })
                .flatten();
                if let Some(key) = virtual_key {
                    tx.scroll_into_view(key.to_owned());
                } else if let Some(key) = self.index.outline_anchor_key(index) {
                    tx.scroll_into_view(key.to_owned());
                }
            }
            Screen::Edit => {
                self.session.set_caret(offset);
                tx.focus("source-editor", false);
            }
            Screen::Library => {}
        }
    }

    /// Closes the outline sheet and jumps to heading `index`.
    pub fn activate_outline_entry(&mut self, index: usize, tx: &mut Tx) {
        self.surface.close_outline();
        self.jump_to_heading(index, tx);
    }

    /// Whether the active screen can show the find/replace panel over an open document.
    fn find_editable_screen(&self) -> bool {
        self.session.doc().is_some()
            && match self.surface.screen() {
                Screen::Edit => true,
                Screen::Preview => !self.surface.is_reading(),
                Screen::Library => false,
            }
    }

    /// Commits pending instant-preview inline edits before a find command reads or mutates the
    /// shared source, so matches never use stale source offsets and no local edit can be lost.
    fn settle_preview_find_edit(&mut self, tx: &mut Tx) {
        if self.surface.screen() == Screen::Preview && self.instant.active().is_some() {
            self.commit_block_editor_state(tx);
        }
    }

    /// Opens the inline find/replace panel on the Source editor or instant preview. A non-empty
    /// single-line editor selection prefills the query; otherwise the document's retained query
    /// is kept. The query input receives focus and the active match is revealed (selected in the
    /// source editor, or activating/selecting the containing preview block or custom block).
    pub fn open_find(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        self.settle_preview_find_edit(tx);
        let selected = match self.surface.screen() {
            Screen::Edit => self.session.editor().selected().to_owned(),
            Screen::Preview => self.instant.editor().selected().to_owned(),
            Screen::Library => String::new(),
        };
        let effect = self
            .index
            .open_find(self.session.source(), Some(selected.as_str()));
        self.reveal_find_effect(effect, tx);
        tx.focus_when_shown("find-query", false);
    }

    /// Recomputes matches after the query buffer changed and reveals the first match.
    pub fn on_find_query_change(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        self.settle_preview_find_edit(tx);
        let effect = self.index.query_find(self.session.source());
        self.reveal_find_effect(effect, tx);
    }

    /// Toggles `Aa` case sensitivity, recomputes matches and reveals the new active match.
    pub fn toggle_find_case(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        self.settle_preview_find_edit(tx);
        let effect = self.index.toggle_find_case(self.session.source());
        self.reveal_find_effect(effect, tx);
    }

    /// Advances to the next match (wrapping) and reveals it in the active editing surface.
    pub fn find_next(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        self.settle_preview_find_edit(tx);
        let effect = self.index.find_next_match();
        self.reveal_find_effect(effect, tx);
    }

    /// Steps to the previous match (wrapping) and reveals it in the active editing surface.
    pub fn find_prev(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        self.settle_preview_find_edit(tx);
        let effect = self.index.find_prev_match();
        self.reveal_find_effect(effect, tx);
    }

    /// Reveals the active match when a find command changed the view: selects it in the Source
    /// editor, or activates/selects its preview block (standard inline block or custom-block
    /// scroll target). Zero-match queries never touch the active block or document.
    fn reveal_find_effect(&mut self, effect: FindEffect, tx: &mut Tx) {
        if !effect.changed {
            return;
        }
        match self.surface.screen() {
            Screen::Edit => self.select_find_match(),
            Screen::Preview if !self.surface.is_reading() => self.reveal_find_match_preview(tx),
            _ => {}
        }
    }

    fn preview_block_for_range(
        &self,
        range: &std::ops::Range<usize>,
    ) -> Option<instant::EditableBlock> {
        let editable = self.index.editable_blocks();
        editable
            .iter()
            .find(|block| block.range.start <= range.start && range.end <= block.range.end)
            .or_else(|| {
                editable
                    .iter()
                    .find(|block| block.range.start < range.end && range.start < block.range.end)
            })
            .cloned()
    }

    fn preview_custom_slot_key_for_offset(&self, offset: usize) -> Option<String> {
        self.index
            .preview_custom_slot_key_for_offset(offset)
            .map(str::to_owned)
    }

    fn scroll_preview_block_into_view(&self, tx: &mut Tx, offset: usize) {
        let active = self.instant.active_range();
        let key = self
            .index
            .preview_row_key_for_offset(offset, active.as_ref())
            .map(str::to_owned)
            .unwrap_or_else(|| instant::ACTIVE_BLOCK_KEY.to_owned());
        tx.scroll_into_view(key);
    }

    fn open_preview_block_selection(
        &mut self,
        source: &str,
        block: &instant::EditableBlock,
        range: std::ops::Range<usize>,
    ) {
        let local_start = instant::local_selection_offset(block, range.start);
        let local_end = instant::local_selection_offset(block, range.end);
        self.instant.open(
            source,
            block.range.clone(),
            block.kind,
            Some((local_start, local_end)),
        );
        self.instant
            .set_anchor(Some(block.range.start + local_start.min(local_end)));
    }

    fn open_nearest_preview_block(
        &mut self,
        source: &str,
        target_offset: usize,
        selection: Option<(usize, usize)>,
    ) {
        let blocks = self.index.editable_blocks().to_vec();
        let Some(block) = instant::block_at_offset(&blocks, target_offset, source.len()).cloned()
        else {
            self.instant.reset();
            return;
        };
        let (anchor, focus) = selection.unwrap_or((target_offset, target_offset));
        self.open_preview_block_selection(source, &block, anchor..focus);
    }

    fn reveal_find_match_preview(&mut self, tx: &mut Tx) {
        let Some(range) = self.index.find_current_range() else {
            return;
        };
        let source = self.session.source().to_owned();
        if let Some(block) = self.preview_block_for_range(&range) {
            self.open_preview_block_selection(&source, &block, range);
            self.scroll_preview_block_into_view(tx, block.range.start);
            return;
        }
        // Matches in custom blocks (tabs/fold/enhanced code) cannot open an inline standard
        // editor: close any standard active block and scroll the custom block into view while
        // keeping the find panel focused and replacement available.
        if let Some(key) = self.preview_custom_slot_key_for_offset(range.start) {
            self.instant.close();
            self.instant.set_anchor(Some(range.start.min(source.len())));
            tx.scroll_into_view(key);
            return;
        }
        // Fallback for matches in inter-block whitespace: open the nearest standard block with
        // the clamped match offset so the panel never stalls.
        if let Some(block) =
            instant::block_at_offset(self.index.editable_blocks(), range.start, source.len())
                .cloned()
        {
            self.open_preview_block_selection(&source, &block, range);
            self.scroll_preview_block_into_view(tx, block.range.start);
        }
    }

    /// Selects the active match in the source editor when a find command changed the view.
    fn select_find_match(&mut self) {
        if let Some(range) = self.index.find_current_range() {
            self.session.select_range(range);
        }
    }

    /// Closes the find panel and returns focus to the active editing surface: the Source editor,
    /// the active inline preview block, or the preview 查找 button when no block is active. Query,
    /// replacement and case mode are retained for this document.
    pub fn close_find(&mut self, tx: &mut Tx) {
        if !self.index.find_panel_open() {
            return;
        }
        let _ = self.index.close_find();
        match self.surface.screen() {
            Screen::Edit => tx.focus("source-editor", false),
            Screen::Preview if !self.surface.is_reading() => {
                if self.instant.active().is_some() {
                    tx.focus_when_shown("block-editor", false);
                } else {
                    tx.focus_when_shown("preview-find", false);
                }
            }
            _ => {}
        }
    }

    /// Query input key routing: Enter = next, Shift+Enter = previous, Esc = close + focus editor.
    pub fn on_find_query_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if ev.key == Key::Escape && ev.mods == Mods::default() {
            self.close_find(tx);
            return true;
        }
        if ev.key == Key::Enter && !ev.mods.cmd && !ev.mods.ctrl && !ev.mods.alt && !ev.mods.logo {
            if ev.mods.shift {
                self.find_prev(tx);
            } else {
                self.find_next(tx);
            }
            return true;
        }
        false
    }

    /// Find panel key routing: bare Escape closes the panel from any focused control inside it.
    pub fn on_find_panel_key(&mut self, ev: &KeyEvent, tx: &mut Tx) -> bool {
        if ev.key == Key::Escape && ev.mods == Mods::default() {
            self.close_find(tx);
            return true;
        }
        false
    }

    /// Replaces the active match through the editing session, preserving autosave/draft rules.
    pub fn replace_find_current(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        if self.surface.screen() == Screen::Preview {
            self.replace_find_in_preview(false, tx);
            return;
        }
        let now = tx.clock();
        let effect = self.index.replace_find_current(&mut self.session, now);
        self.apply_find_effect(effect, tx);
    }

    /// Replaces every match in one pass through the editing session (no-op with no matches).
    pub fn replace_find_all(&mut self, tx: &mut Tx) {
        if !self.find_editable_screen() {
            return;
        }
        if self.surface.screen() == Screen::Preview {
            self.replace_find_in_preview(true, tx);
            return;
        }
        let now = tx.clock();
        let effect = self.index.replace_find_all(&mut self.session, now);
        self.apply_find_effect(effect, tx);
    }

    /// Preview find replacement: commits pending local edits, writes through the shared
    /// [`EditingSession`], refreshes derived state, and remaps the active inline block/selection
    /// through the replacement edits so the block structure follows normal parse semantics.
    fn replace_find_in_preview(&mut self, all: bool, tx: &mut Tx) {
        self.settle_preview_find_edit(tx);
        let old_active = self.instant.active().cloned();
        let old_selection = self.instant.selection_in_source();
        let old_anchor = self.instant.anchor();
        let old_matches = self.index.find_matches().to_vec();
        let current_range = self.index.find_current_range();
        let replacement_len = self.index.find_replacement_len();
        let now = tx.clock();
        let effect = if all {
            self.index.replace_find_all(&mut self.session, now)
        } else {
            self.index.replace_find_current(&mut self.session, now)
        };
        if !effect.changed {
            return;
        }
        if effect.source_changed {
            let new_source = self.session.source().to_owned();
            self.note_theme_motion_input(tx);
            // Replace-current edits only the active match, never the whole old match list.
            let current_only = current_range.clone().map(|range| [range]);
            let replaced: &[std::ops::Range<usize>] = if all {
                &old_matches
            } else {
                current_only
                    .as_ref()
                    .map_or(&[], |ranges| ranges.as_slice())
            };
            let replace = PreviewReplace {
                source: &new_source,
                matches: replaced,
                current: current_range.as_ref(),
                replacement_len,
                all,
            };
            if let Some(active) = old_active.as_ref() {
                self.resync_preview_after_replace(&replace, active, old_selection);
            } else if let Some(anchor) = old_anchor {
                let mapped = map_after_batch_edits(anchor, replaced, replacement_len);
                self.instant
                    .set_anchor(Some(instant::floor_char_boundary(&new_source, mapped)));
            }
        }
        if let Some(due) = effect.due {
            tx.wake_at(due);
        }
    }

    fn resync_preview_after_replace(
        &mut self,
        replace: &PreviewReplace<'_>,
        active: &instant::ActiveBlock,
        old_selection: Option<(usize, usize)>,
    ) {
        let inside_active = replace.current.is_some_and(|range| {
            range.start >= active.range.start && range.end <= active.range.end
        });
        if !replace.all
            && inside_active
            && let Some(range) = replace.current
        {
            let caret = range.start + replace.replacement_len;
            self.open_nearest_preview_block(replace.source, caret, None);
            return;
        }
        let map_offset =
            |offset: usize| map_after_batch_edits(offset, replace.matches, replace.replacement_len);
        let active_start = map_offset(active.range.start);
        let selection = old_selection
            .map(|(anchor, focus)| (map_offset(anchor), map_offset(focus)))
            .unwrap_or_else(|| (active_start, map_offset(active.range.end)));
        self.open_nearest_preview_block(replace.source, active_start, Some(selection));
    }

    fn apply_find_effect(&mut self, effect: FindEffect, tx: &mut Tx) {
        if effect.source_changed {
            self.note_theme_motion_input(tx);
        }
        if let Some(due) = effect.due {
            tx.wake_at(due);
        }
    }

    /// Recomputes every state slice derived from the open document's source through the single
    /// `DocumentIndex` owner.
    fn refresh_document_derived(&mut self) {
        let source = self.session.source();
        let _ = self.index.refresh(source);
    }

    fn refresh_document_derived_with_changes(
        &mut self,
        changes: Vec<crate::instant::SourceChange>,
    ) {
        let source = self.session.source();
        let _ = self.index.refresh_with_changes(source, changes);
    }

    /// True when an open document surface can accept an embedded image (full-page Source editor
    /// or non-reading instant preview).
    fn can_embed(&self) -> bool {
        self.embed_allowed()
    }

    fn embed_allowed(&self) -> bool {
        self.session.doc().is_some()
            && match self.surface.screen() {
                Screen::Edit => true,
                Screen::Preview => !self.surface.is_reading(),
                Screen::Library => false,
            }
    }

    /// Applies a formatting toolbar action to the source editor's current selection/caret through
    /// the editing session, or to the active inline block's source selection/caret in instant
    /// preview (keeping document source, undo history and autosave in sync), then returns focus
    /// to the editor. Does nothing outside an editable document surface.
    pub fn apply_format(&mut self, action: FormatAction, tx: &mut Tx) {
        self.apply_format_action(action, tx);
    }

    fn apply_format_action(&mut self, action: FormatAction, tx: &mut Tx) {
        if self.session.doc().is_none() {
            return;
        }
        match self.surface.screen() {
            Screen::Edit => {
                let (selection_start, selection_end) = self.session.editor().range();
                let source = self.session.source().to_owned();
                let edit = crate::format::apply(&source, selection_start..selection_end, action);
                let outcome = self.session.apply_format_edit(&edit, tx.clock());
                self.apply_edit_outcome(outcome, tx);
                tx.focus("source-editor", false);
            }
            Screen::Preview if !self.surface.is_reading() && self.instant.active().is_some() => {
                self.commit_block_editor_state(tx);
                if self.instant.active().is_some() && self.instant.apply_format_local(action) {
                    self.commit_instant_local_edit(tx);
                }
                if self.instant.active().is_some() {
                    tx.focus_when_shown("block-editor", false);
                }
            }
            _ => {}
        }
    }

    /// Inserts the standard fenced snippet for `command` at the active editor caret, mirrors the
    /// result into the open document so the existing autosave path runs, closes the palette and
    /// returns focus to the editor with the caret at the end of the snippet. In instant preview
    /// the snippet targets the active inline block's selection/caret (creating new blocks through
    /// the shared parse/re-render); when no inline block is active it appends a new block at the
    /// end of the open document. The image command starts the image session's picker flow.
    pub fn insert_command(&mut self, command: SlashCommand, tx: &mut Tx) {
        self.insert_slash_command(command, tx);
    }

    fn insert_slash_command(&mut self, command: SlashCommand, tx: &mut Tx) {
        if let Some(snippet) = command.snippet() {
            if self.surface.screen() == Screen::Preview {
                if self.surface.is_reading() || self.session.doc().is_none() {
                    return;
                }
                self.insert_snippet_on_preview(snippet, tx);
                self.surface.close_palette();
                if self.instant.active().is_some() {
                    tx.focus_when_shown("block-editor", false);
                }
                return;
            }
            let outcome = self.session.insert_snippet(snippet, tx.clock());
            self.apply_edit_outcome(outcome, tx);
            self.surface.close_palette();
            tx.focus("source-editor", false);
        } else if self.can_embed() {
            let effect = self.image_session.request_pick();
            self.apply_image_effect(effect, tx);
        }
    }

    /// Inserts `snippet` into the active inline block's local selection/caret and commits it, or
    /// appends it at the end of the document as a new block when no inline block is active.
    /// Pending IME composition is committed first so the snippet applies to the resulting source.
    fn insert_snippet_on_preview(&mut self, snippet: &str, tx: &mut Tx) {
        if self.instant.active().is_some() {
            self.commit_block_editor_state(tx);
        }
        if self.instant.active().is_some() && self.instant.insert_local(snippet) {
            self.commit_instant_local_edit(tx);
        } else {
            let end = self.session.source().len();
            let outcome = self.session.replace_range(end..end, snippet, tx.clock());
            self.apply_edit_outcome(outcome, tx);
        }
    }

    /// Applies an image-session effect to app UI state. Insertion and palette/focus changes only
    /// happen while an editable document surface can embed; returns the redraw flag.
    fn apply_image_effect(&mut self, effect: ImageEffect, tx: &mut Tx) -> bool {
        let ImageEffect {
            changed,
            close_palette_focus,
            insert_markdown,
        } = effect;
        if self.can_embed() {
            if let Some(markdown) = insert_markdown {
                self.insert_image_markdown(&markdown, tx);
            }
            if close_palette_focus {
                self.finish_image_flow(tx);
            }
        }
        changed
    }

    fn insert_image_markdown(&mut self, markdown: &str, tx: &mut Tx) {
        if self.surface.screen() == Screen::Edit {
            let outcome = self.session.insert_snippet(markdown, tx.clock());
            self.apply_edit_outcome(outcome, tx);
        } else if self.surface.screen() == Screen::Preview {
            if self
                .instant
                .active()
                .is_some_and(|active| active.kind == InstantBlockKind::Image)
            {
                self.commit_block_editor_state(tx);
                if self.instant.replace_all_local(markdown) {
                    self.commit_instant_local_edit(tx);
                }
            } else {
                self.insert_snippet_on_preview(markdown, tx);
            }
        }
    }

    fn finish_image_flow(&mut self, tx: &mut Tx) {
        self.surface.close_palette();
        if self.surface.screen() == Screen::Edit {
            tx.focus("source-editor", false);
        } else if self.surface.screen() == Screen::Preview && self.instant.active().is_some() {
            tx.focus_when_shown("block-editor", false);
        }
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
            self.surface.open_palette();
            return true;
        }
        false
    }

    /// Opens the slash palette from the instant-preview active block's `/` button/typing.
    pub fn open_preview_slash_palette(&mut self) {
        if self.surface.screen() == Screen::Preview
            && !self.surface.is_reading()
            && self.instant.active().is_some()
        {
            self.surface.open_preview_palette();
        }
    }

    /// Mirrors the editor's text into the open document after a user edit and arms the debounced
    /// autosave. Rapid edits only push the deadline out; the latest source wins.
    pub fn on_editor_change(&mut self, tx: &mut Tx) {
        let outcome = self.session.edit_changed(tx.clock());
        self.apply_edit_outcome(outcome, tx);
    }

    /// Applies a session edit outcome to State-owned UI state: syncs the block view (which clears
    /// per-block UI state when the custom-block shape changed), pauses theme motion on input and
    /// arms the debounce wake when a write is pending.
    fn apply_edit_outcome(&mut self, outcome: EditOutcome, tx: &mut Tx) {
        self.note_theme_motion_input(tx);
        if outcome.source_changed {
            self.refresh_document_derived_with_changes(outcome.changes);
            let source = self.session.source();
            let _ = self.index.refresh_find(source);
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

/// Host/headless default settings store; Android uses SharedPreferences over `SettingsBridge`.
#[cfg(target_os = "android")]
fn default_settings_store() -> Box<dyn SettingsStore> {
    Box::new(crate::android::settings_store())
}

/// Host/headless default settings store; Android uses SharedPreferences over `SettingsBridge`.
#[cfg(not(target_os = "android"))]
fn default_settings_store() -> Box<dyn SettingsStore> {
    Box::new(crate::settings::MemorySettings::new())
}

/// Host/headless default sharer (no system share sheet); Android uses `ShareBridge`.
#[cfg(target_os = "android")]
fn default_sharer() -> Box<dyn Sharer> {
    Box::new(crate::android::sharer())
}

/// Host/headless default sharer (no system share sheet); Android uses `ShareBridge`.
#[cfg(not(target_os = "android"))]
fn default_sharer() -> Box<dyn Sharer> {
    Box::new(crate::share::UnavailableSharer)
}

/// Host/headless default theme-file seam (no picker); tests inject a fake.
#[cfg(target_os = "android")]
fn default_theme_file_io() -> Box<dyn ThemeFileIo> {
    Box::new(crate::android::theme_file_io())
}

/// Host/headless default theme-file seam (no picker); tests inject a fake.
#[cfg(not(target_os = "android"))]
fn default_theme_file_io() -> Box<dyn ThemeFileIo> {
    Box::new(crate::theme_file::UnavailableThemeFileIo)
}

/// Android uses the external file-manager bridge; host/headless builds have no pending external
/// documents unless tests inject a fake.
#[cfg(target_os = "android")]
fn default_external_documents() -> Box<dyn ExternalDocuments> {
    Box::new(crate::android::external_documents())
}

/// Android uses the external file-manager bridge; host/headless builds have no pending external
/// documents unless tests inject a fake.
#[cfg(not(target_os = "android"))]
fn default_external_documents() -> Box<dyn ExternalDocuments> {
    Box::new(crate::external::UnsupportedExternalDocuments)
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
            if let Some(preset) = std::env::var_os(THEME_PRESET_ENV)
                .and_then(|value| value.into_string().ok())
                .and_then(|id| crate::theme::builtin_preset(&id))
            {
                state.set_theme_slot(preset.category, &preset.id);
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

/// Per-frame poll: performs the debounced autosave write when due through the document's active
/// provider, polls the external file-manager seam, polls the Rune math client (`Client::changed`,
/// picking up background-render wake notifications) and collects one-shot results from the image
/// session (asynchronous platform pickers and encode jobs). Folder authorization is never
/// timer-polled; it is synced on lifecycle transitions and after permission/list/read/write errors
/// instead.
pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let mut changed = s.poll_external_open(tx);
    let outcome = s.poll_active_session(t);
    changed |= outcome.changed;
    changed |= std::mem::take(&mut s.theme_motion_input_pending);
    changed |= s.math.changed();
    if outcome.error.is_some() && !s.external_active {
        changed |= s.apply_library_failure();
    }
    let effect = s.image_session.poll();
    changed |= s.apply_image_effect(effect, tx);
    if let Some(interval) = s.image_session.poll_interval() {
        tx.wake_after(interval);
    }
    changed |= s.poll_theme_file(tx);
    changed |= s.surface.poll_notice(t);
    let pause_typing = s.settings.theme_motion.pause_while_typing;
    changed |= s
        .index
        .poll_theme_motion_typing(t, pause_typing, tx, THEME_MOTION_TYPING_WAKE);
    changed
}

/// Unhandled-key hook: bare Escape leaves preview reading mode; text keys reset the motion
/// typing pause even when no text control currently owns focus (for example the rendered preview
/// surface outside an active inline block). Input keys are recorded but never consumed, so
/// focused handlers, shortcuts and platform fall-through keep working.
fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.surface.screen() == Screen::Preview
        && s.surface.is_reading()
        && ev.key == Key::Escape
        && ev.mods == Mods::default()
    {
        s.surface.exit_reading();
        return true;
    }
    if matches!(
        ev.key,
        Key::Text(_) | Key::Backspace | Key::Enter | Key::Delete
    ) {
        let recorded = s.note_theme_motion_input(tx);
        s.theme_motion_input_pending |= recorded;
    }
    false
}

/// The `AppSpec` used by both the windowed/headless binary and the headless test runtime.
pub fn app_spec() -> AppSpec<State> {
    let mut spec = AppSpec::new(strings::APP_TITLE, WINDOW_SIZE, State::default, view::view);
    spec.setup = Some(|s, waker| s.math.set_waker(waker));
    spec.poll = Some(poll);
    spec.on_key = Some(on_key);
    spec
}

/// The app built from [`app_spec`], kept as an [`App`](rune::App) so lifecycle hooks can be
/// attached.
pub fn app() -> rune::App<State> {
    app_with_state(State::default())
}

/// [`app`] seeded with an explicit state (headless tests point the library session at a temp
/// dir). Going to the background, losing focus, or closing flushes pending edits immediately
/// instead of waiting for the debounce timer.
pub fn app_with_state(state: State) -> rune::App<State> {
    rune::App::new(app_spec())
        .with_state(state)
        .on_focus(|s: &mut State, focused, tx| {
            s.index.set_theme_motion_focused(focused);
            if focused {
                // Returning from the system folder picker / another app is the only time folder
                // authorization is re-checked on Android (no high-frequency SAF polling); also
                // pick up a pending external file-manager open result.
                s.sync_folder();
                let _ = s.poll_external_open(tx);
            } else {
                s.flush_on_lifecycle();
            }
        })
        .on_visibility(|s: &mut State, visible, tx| {
            s.index.set_theme_motion_visible(visible);
            if visible {
                s.sync_folder();
                let _ = s.poll_external_open(tx);
            } else {
                s.flush_on_lifecycle();
            }
        })
        .on_ime(|s: &mut State, _ime: &Ime, tx: &mut Tx| {
            s.note_theme_motion_input(tx);
            false
        })
        .on_close(|s: &mut State, _tx| {
            s.flush_on_lifecycle();
        })
        .on_back_gesture(on_back_gesture)
}

/// System back gesture on Android: behave like the in-app back button on document screens
/// (preview/edit -> library), while overlays/reading mode fall through to Rune's Escape
/// dismissal and the library itself declines so the system can exit the app.
fn on_back_gesture(s: &mut State, event: BackGestureEvent, tx: &mut Tx) -> bool {
    match event {
        BackGestureEvent::Started { .. }
        | BackGestureEvent::Progressed { .. }
        | BackGestureEvent::Cancelled => system_back_available(s),
        BackGestureEvent::Committed => system_back_committed(s, tx),
    }
}

/// Whether a system back gesture on the current surface has an in-app target (a document screen
/// or an open surface overlay). The bare library lets Android handle Back itself.
fn system_back_available(s: &State) -> bool {
    matches!(s.surface.screen(), Screen::Preview | Screen::Edit)
        || s.surface.unsaved_prompt_open()
        || s.surface.settings_open()
        || s.surface.directory_manager_open()
        || s.surface.theme_selector_open()
        || s.surface.outline_open()
        || s.surface.share_sheet_open()
        || s.surface.palette_open()
        || s.surface.is_reading()
}

/// System back first dismisses reading mode or the topmost overlay; otherwise a document screen
/// behaves like its in-app back button (flush draft, then return to the library).
fn system_back_committed(s: &mut State, tx: &mut Tx) -> bool {
    if s.surface.unsaved_prompt_open() {
        s.surface.close_unsaved_prompt();
        return true;
    }
    if s.surface.is_reading() {
        s.surface.exit_reading();
        return true;
    }
    if s.surface.theme_selector_open() {
        s.surface.close_theme_selector();
        return true;
    }
    if s.surface.directory_manager_open() {
        s.surface.close_directory_manager();
        return true;
    }
    if s.surface.settings_open() {
        s.surface.close_settings();
        return true;
    }
    if s.surface.outline_open() {
        s.surface.close_outline();
        return true;
    }
    if s.surface.share_sheet_open() {
        s.surface.close_share_sheet();
        return true;
    }
    if s.surface.palette_open() {
        s.surface.close_palette();
        return true;
    }
    if !matches!(s.surface.screen(), Screen::Preview | Screen::Edit) {
        return false;
    }
    s.back_to_library(tx);
    tx.scroll_to_instant_f64("library-scroll", 0.0, s.library.scroll() as f64);
    true
}

/// Entry point used by Rune's Android host (`rune::android_main!`) and the desktop binary.
pub fn start() {
    app().run();
}

/// Replacement details needed to remap the active preview block after a find replace batch.
/// `matches` holds exactly the replaced ranges: all old matches for replace-all, or only the
/// current match for replace-current.
struct PreviewReplace<'a> {
    source: &'a str,
    matches: &'a [std::ops::Range<usize>],
    current: Option<&'a std::ops::Range<usize>>,
    replacement_len: usize,
    all: bool,
}

/// Maps a byte offset in the source before a batch of non-overlapping ascending literal
/// replacements (all of `replacement_len` bytes) to the corresponding offset after them. Offsets
/// inside a replaced match clamp into the replacement; an offset at a match end lands at the end
/// of that replacement.
fn map_after_batch_edits(
    offset: usize,
    matches: &[std::ops::Range<usize>],
    replacement_len: usize,
) -> usize {
    let mut delta: isize = 0;
    for range in matches {
        if offset < range.start {
            break;
        }
        let new_start = (range.start as isize + delta).max(0) as usize;
        if offset < range.end {
            return new_start + (offset - range.start).min(replacement_len);
        }
        if offset == range.end {
            return new_start + replacement_len;
        }
        delta += replacement_len as isize - (range.end - range.start) as isize;
    }
    (offset as isize + delta).max(0) as usize
}

/// Shared undo/redo chord mapping for the active inline block editor (`Some(redo)`).
fn is_plain_slash_key(ev: &KeyEvent) -> bool {
    let has_command_mod = ev.mods.cmd || ev.mods.ctrl || ev.mods.alt || ev.mods.logo;
    matches!(&ev.key, Key::Text(text) if text == "/") && !has_command_mod
}

fn block_editor_history_command(ev: &KeyEvent) -> Option<bool> {
    if !(ev.mods.cmd && !ev.mods.alt) {
        return None;
    }
    match &ev.key {
        Key::Command('z') | Key::Command('Z') => Some(ev.mods.shift),
        Key::Command('y') | Key::Command('Y') if !ev.mods.shift => Some(true),
        _ => None,
    }
}
