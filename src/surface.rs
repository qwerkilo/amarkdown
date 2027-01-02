//! App surface: the active main screen together with the modal/transient overlays and document
//! notice shown above it. Commands are silent no-ops on illegal screens or while reading.

use crate::theme_editor::ThemeEditorSession;

/// Seconds a document action notice stays visible before auto-dismissing.
pub const NOTICE_SECONDS: f64 = 2.0;

/// Which of the app's main surfaces is showing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Library,
    Preview,
    Edit,
}

/// Accessibility role/live-region flavour of a document action notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentNoticeKind {
    /// Non-blocking success status (copy succeeded).
    Status,
    /// Non-blocking failure alert (copy/share failed).
    Alert,
}

impl DocumentNoticeKind {
    /// ARIA role spoken by the notice.
    pub fn role(self) -> &'static str {
        match self {
            DocumentNoticeKind::Status => "status",
            DocumentNoticeKind::Alert => "alert",
        }
    }
}

/// A transient non-blocking bottom toast shown over the document screens until `until` (app clock).
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentNotice {
    /// Status or alert semantics.
    pub kind: DocumentNoticeKind,
    /// Copy from `strings.rs`.
    pub text: &'static str,
    /// App-clock deadline in seconds.
    pub until: f64,
}

/// A transient theme-selector/editor notice: success status or readable failure alert.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThemeNotice {
    pub(crate) kind: DocumentNoticeKind,
    pub(crate) message: String,
}

/// In-flight asynchronous platform theme-file operation (Android SAF picker/save result polled
/// from the app poll hook); closing the selector/settings clears it so stale results are ignored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ThemeFilePending {
    Open,
    Save { theme_name: String },
}

/// The active main screen plus the overlays, reading mode and document notice shown above it.
#[derive(Debug, Default)]
pub struct AppSurface {
    screen: Screen,
    reading_mode: bool,
    outline_open: bool,
    palette_open: bool,
    settings_open: bool,
    directory_manager_open: bool,
    theme_selector_open: bool,
    share_sheet_open: bool,
    unsaved_prompt: bool,
    document_notice: Option<DocumentNotice>,
    theme_editor: ThemeEditorSession,
    theme_notice: Option<ThemeNotice>,
    theme_file_pending: Option<ThemeFilePending>,
}

impl AppSurface {
    /// Active main screen.
    pub fn screen(&self) -> Screen {
        self.screen
    }

    /// Whether the preview is in chrome-free reading mode.
    pub fn is_reading(&self) -> bool {
        self.reading_mode
    }

    /// Whether the outline overlay sheet is showing.
    pub fn outline_open(&self) -> bool {
        self.outline_open
    }

    /// Whether the slash command palette is showing over the edit screen.
    pub fn palette_open(&self) -> bool {
        self.palette_open
    }

    /// Whether the 书房 settings dialog is showing over the library.
    pub fn settings_open(&self) -> bool {
        self.settings_open
    }

    /// Whether the 书房 directory manager sheet is showing over the library or folder gate.
    pub fn directory_manager_open(&self) -> bool {
        self.directory_manager_open
    }

    /// Whether the theme selector sheet is showing above the settings dialog.
    pub fn theme_selector_open(&self) -> bool {
        self.theme_selector_open
    }

    /// Whether the document share sheet is showing over preview/edit.
    pub fn share_sheet_open(&self) -> bool {
        self.share_sheet_open
    }

    /// Whether the unsaved-changes exit prompt is showing over a document screen.
    pub fn unsaved_prompt_open(&self) -> bool {
        self.unsaved_prompt
    }

    /// Opens the unsaved-changes exit prompt on a document screen, closing other overlays.
    pub fn open_unsaved_prompt(&mut self) {
        if matches!(self.screen, Screen::Preview | Screen::Edit) {
            self.close_all_overlays();
            self.unsaved_prompt = true;
        }
    }

    /// Closes the unsaved-changes exit prompt (cancel).
    pub fn close_unsaved_prompt(&mut self) {
        self.unsaved_prompt = false;
    }

    /// Transient copy/share toast currently showing, if any.
    pub fn notice(&self) -> Option<&DocumentNotice> {
        self.document_notice.as_ref()
    }

    /// Custom-theme editor draft / delete-confirmation state shown above the theme selector.
    pub(crate) fn theme_editor(&self) -> &ThemeEditorSession {
        &self.theme_editor
    }

    /// Mutable custom-theme editor state (only reachable while the selector is open).
    pub(crate) fn theme_editor_mut(&mut self) -> &mut ThemeEditorSession {
        &mut self.theme_editor
    }

    /// Non-blocking theme-selector/editor notice (success status or write/import/export alert).
    pub(crate) fn theme_notice(&self) -> Option<&ThemeNotice> {
        self.theme_notice.as_ref()
    }

    /// Sets a readable theme notice with status/alert semantics.
    pub(crate) fn set_theme_notice(
        &mut self,
        kind: DocumentNoticeKind,
        message: impl Into<String>,
    ) {
        self.theme_notice = Some(ThemeNotice {
            kind,
            message: message.into(),
        });
    }

    /// Clears any theme-selector/editor notice.
    pub(crate) fn clear_theme_notice(&mut self) {
        self.theme_notice = None;
    }

    /// In-flight asynchronous theme-file operation, if any.
    pub(crate) fn theme_file_pending(&self) -> Option<&ThemeFilePending> {
        self.theme_file_pending.as_ref()
    }

    /// Records or clears the in-flight asynchronous theme-file operation.
    pub(crate) fn set_theme_file_pending(&mut self, pending: Option<ThemeFilePending>) {
        self.theme_file_pending = pending;
    }

    fn clear_theme_transients(&mut self) {
        self.theme_editor.clear();
        self.theme_notice = None;
        self.theme_file_pending = None;
    }

    fn close_all_overlays(&mut self) {
        self.outline_open = false;
        self.palette_open = false;
        self.settings_open = false;
        self.directory_manager_open = false;
        self.theme_selector_open = false;
        self.share_sheet_open = false;
        self.unsaved_prompt = false;
        self.clear_theme_transients();
    }

    fn clear_for_screen_change(&mut self) {
        self.close_all_overlays();
        self.reading_mode = false;
        self.document_notice = None;
    }

    /// Returns to the library from any state, clearing every overlay, reading mode and notice.
    pub fn show_library(&mut self) {
        self.screen = Screen::Library;
        self.clear_for_screen_change();
    }

    /// Shows the open document in preview, clearing every overlay, reading mode and notice.
    pub fn open_document(&mut self) {
        self.screen = Screen::Preview;
        self.clear_for_screen_change();
    }

    /// Switches a document screen to edit, clearing overlays, reading mode and notice. No-op from
    /// the library.
    pub fn enter_edit(&mut self) {
        if matches!(self.screen, Screen::Preview | Screen::Edit) {
            self.screen = Screen::Edit;
            self.clear_for_screen_change();
        }
    }

    /// Switches a document screen to preview, clearing overlays, reading mode and notice. No-op
    /// from the library.
    pub fn show_preview(&mut self) {
        if matches!(self.screen, Screen::Preview | Screen::Edit) {
            self.screen = Screen::Preview;
            self.clear_for_screen_change();
        }
    }

    /// Enters chrome-free reading mode from preview, closing all overlays and clearing the notice.
    pub fn enter_reading(&mut self) {
        if self.screen == Screen::Preview {
            self.close_all_overlays();
            self.document_notice = None;
            self.reading_mode = true;
        }
    }

    /// Leaves reading mode, clearing only the reading flag.
    pub fn exit_reading(&mut self) {
        self.reading_mode = false;
    }

    /// Opens the outline sheet on an uncluttered document screen, closing other overlays.
    pub fn open_outline(&mut self) {
        if matches!(self.screen, Screen::Preview | Screen::Edit) && !self.reading_mode {
            self.open_exclusive(Overlay::Outline);
        }
    }

    /// Closes the outline sheet.
    pub fn close_outline(&mut self) {
        self.outline_open = false;
    }

    /// Opens the share sheet on an uncluttered document screen, closing other overlays.
    pub fn open_share_sheet(&mut self) {
        if matches!(self.screen, Screen::Preview | Screen::Edit) && !self.reading_mode {
            self.open_exclusive(Overlay::ShareSheet);
        }
    }

    /// Closes the share sheet.
    pub fn close_share_sheet(&mut self) {
        self.share_sheet_open = false;
    }

    /// Opens the settings dialog on the library while not reading, closing other overlays.
    pub fn open_settings(&mut self) {
        if self.screen == Screen::Library && !self.reading_mode {
            self.open_exclusive(Overlay::Settings);
        }
    }

    /// Closes the settings dialog and any theme selector sheet opened above it, discarding any
    /// in-progress theme editor/delete confirmation state and theme write notice.
    pub fn close_settings(&mut self) {
        self.settings_open = false;
        self.theme_selector_open = false;
        self.clear_theme_transients();
    }

    /// Opens the directory manager sheet on the library or folder gate, closing other overlays.
    pub fn open_directory_manager(&mut self) {
        if self.screen == Screen::Library && !self.reading_mode {
            self.open_exclusive(Overlay::DirectoryManager);
        }
    }

    /// Closes the directory manager sheet.
    pub fn close_directory_manager(&mut self) {
        self.directory_manager_open = false;
    }

    /// Opens the theme selector sheet: above the open settings dialog on the library, or
    /// directly from an uncluttered preview/edit top bar.
    pub fn open_theme_selector(&mut self) {
        if self.reading_mode {
            return;
        }
        if self.screen == Screen::Library && self.settings_open {
            self.clear_theme_transients();
            self.theme_selector_open = true;
        } else if matches!(self.screen, Screen::Preview | Screen::Edit) {
            self.open_exclusive(Overlay::ThemeSelector);
        }
    }

    /// Closes the theme selector sheet back to the settings dialog, discarding any in-progress
    /// theme editor/delete confirmation state and theme write notice.
    pub fn close_theme_selector(&mut self) {
        self.theme_selector_open = false;
        self.clear_theme_transients();
    }

    /// Opens the slash palette on the uncluttered edit screen, closing other overlays.
    pub fn open_palette(&mut self) {
        if self.screen == Screen::Edit && !self.reading_mode {
            self.open_exclusive(Overlay::Palette);
        }
    }

    /// Opens the slash palette over an active inline block in instant preview, closing other
    /// overlays. Reading mode and idle preview keep it closed.
    pub(crate) fn open_preview_palette(&mut self) {
        if self.screen == Screen::Preview && !self.reading_mode {
            self.open_exclusive(Overlay::Palette);
        }
    }

    /// Closes the slash palette.
    pub fn close_palette(&mut self) {
        self.palette_open = false;
    }

    /// Shows a document notice until `now + NOTICE_SECONDS` and returns that deadline.
    pub fn show_notice(&mut self, kind: DocumentNoticeKind, text: &'static str, now: f64) -> f64 {
        let until = now + NOTICE_SECONDS;
        self.document_notice = Some(DocumentNotice { kind, text, until });
        until
    }

    /// Clears an expired notice, returning whether the surface changed.
    pub fn poll_notice(&mut self, now: f64) -> bool {
        if self
            .document_notice
            .as_ref()
            .is_some_and(|notice| now >= notice.until)
        {
            self.document_notice = None;
            true
        } else {
            false
        }
    }

    fn open_exclusive(&mut self, overlay: Overlay) {
        self.close_all_overlays();
        overlay.open(self);
    }
}

#[derive(Clone, Copy)]
enum Overlay {
    Outline,
    Palette,
    Settings,
    DirectoryManager,
    ThemeSelector,
    ShareSheet,
}

impl Overlay {
    fn open(self, surface: &mut AppSurface) {
        match self {
            Overlay::Outline => surface.outline_open = true,
            Overlay::Palette => surface.palette_open = true,
            Overlay::Settings => surface.settings_open = true,
            Overlay::DirectoryManager => surface.directory_manager_open = true,
            Overlay::ThemeSelector => surface.theme_selector_open = true,
            Overlay::ShareSheet => surface.share_sheet_open = true,
        }
    }
}
