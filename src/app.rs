//! Application state and `AppSpec` wiring for the real Rune app.

use std::path::{Path, PathBuf};

use rune::{AppSpec, Key, KeyEvent, Mods, Tx};

use crate::blocks::BlockView;
use crate::files::LocalDir;
use crate::find::{FindEffect, FindSession};
use crate::format::FormatAction;
use crate::image_picker::ImagePicker;
use crate::image_session::{ImageEffect, ImageSession};
use crate::images::ImageStore;
use crate::library_session::{LibraryEffect, LibraryOutcome, LibrarySession, MenuAction};
use crate::palette::SlashCommand;
use crate::root::NotesRoot;
use crate::settings::{self, AppSettings, AppearanceMode, FontSize, SettingsStore};
use crate::share::{DocumentNotice, DocumentNoticeKind, NOTICE_SECONDS, Sharer};
use crate::stats::DocumentStats;
use crate::strings;
use crate::view;

pub use crate::library_session::OpenError;
pub use crate::session::{
    AUTOSAVE_DEBOUNCE, Document, EditOutcome, EditingSession, OpenFailure, PollOutcome, SaveStatus,
};

/// Host-only environment variable that points the local directory provider at another notes root.
/// Ignored on Android, where the SAF tree is the only notes root.
pub const ROOT_ENV: &str = "AMARKDOWN_ROOT";
/// Host/headless-only environment variable naming a document to open on launch (skips the
/// library start for CLI snapshots/tests). Ignored on Android so production starts library-first.
pub const OPEN_ENV: &str = "AMARKDOWN_OPEN";
/// Default portrait phone viewport in points.
pub const WINDOW_SIZE: (f32, f32) = (390.0, 844.0);

/// Which of the app's main surfaces is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Library,
    Preview,
    Edit,
}

/// Everything the current screen derives from: the library session (notes root, loaded listing
/// and its view state), the open document and the app's UI-local caches.
pub struct State {
    /// The library session: notes-root authorization, loaded listing, scroll and error state.
    pub library: LibrarySession,
    /// Current surface; the app starts on the library.
    pub screen: Screen,
    /// The open document, its source buffer and autosave state, kept while browsing the library
    /// so its card stays marked.
    pub session: EditingSession,
    /// Block view: ordered blocks recognised in the open document's source plus per-block tab
    /// and fold view state.
    pub blocks: BlockView,
    /// Headings of the open document's source, recomputed whenever the source changes.
    pub outline: crate::outline::Outline,
    /// Whether the outline overlay sheet is showing over the preview/edit screen.
    pub outline_open: bool,
    /// Edit-screen find & replace session: query/replacement buffers, matches and panel state.
    pub find: FindSession,
    /// Word/character/paragraph statistics of the open document, recomputed on source changes.
    pub stats: DocumentStats,
    /// Decoded embedded images, keyed by their Markdown source string.
    pub images: ImageStore,
    /// Rune kit math renderer client: owns this window's wake callback for background LaTeX
    /// rasterization and tells the poll hook when rendered bitmaps are ready to draw.
    pub math: rune_kit::math::Client,
    /// In-progress image choice/preparation/embedding operation and its pending state/error.
    pub image_session: ImageSession,
    /// Whether the slash command palette is showing over the edit screen.
    pub palette_open: bool,
    /// Whether the preview is in chrome-free reading mode.
    pub reading_mode: bool,
    /// Current user settings (appearance, document font size, preview code wrapping).
    pub settings: AppSettings,
    /// Narrow persistence store for [`State::settings`].
    settings_store: Box<dyn SettingsStore>,
    /// Whether the 书房 settings dialog is showing over the library.
    pub settings_open: bool,
    /// Platform share-sheet seam.
    sharer: Box<dyn Sharer>,
    /// Whether the document share sheet is showing over preview/edit.
    pub share_sheet_open: bool,
    /// Transient non-blocking copy/share toast shown over document screens.
    pub document_notice: Option<DocumentNotice>,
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
        Self {
            library: LibrarySession::new(root),
            screen: Screen::Library,
            session: EditingSession::default(),
            blocks: BlockView::default(),
            outline: crate::outline::Outline::default(),
            outline_open: false,
            find: FindSession::default(),
            stats: DocumentStats::default(),
            images: ImageStore::default(),
            math: rune_kit::math::Client::default(),
            image_session: ImageSession::new(default_image_picker()),
            palette_open: false,
            reading_mode: false,
            settings,
            settings_store: store,
            settings_open: false,
            sharer,
            share_sheet_open: false,
            document_notice: None,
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

    /// Opens the 书房 settings dialog over the library header.
    pub fn open_settings(&mut self) {
        if self.screen == Screen::Library {
            self.settings_open = true;
        }
    }

    /// Closes the settings dialog (close button, scrim or Escape); focus returns to the gear.
    pub fn close_settings(&mut self) {
        self.settings_open = false;
    }

    /// Selects an appearance mode, applies it immediately and persists it (write failure keeps
    /// the in-memory choice and never blocks the UI).
    pub fn set_appearance_mode(&mut self, mode: AppearanceMode) {
        self.settings.appearance = mode;
        let _ = self
            .settings_store
            .set(settings::KEY_APPEARANCE, mode.as_str());
    }

    /// Selects the document font size, applies it immediately and persists it.
    pub fn set_font_size(&mut self, font_size: FontSize) {
        self.settings.font_size = font_size;
        let _ = self
            .settings_store
            .set(settings::KEY_FONT_SIZE, font_size.as_str());
    }

    /// Toggles preview code-block wrapping, applies it immediately and persists it.
    pub fn set_wrap_code(&mut self, wrap_code: bool) {
        self.settings.wrap_code = wrap_code;
        let _ = self
            .settings_store
            .set(settings::KEY_WRAP_CODE, self.settings.wrap_code_value());
    }

    /// Opens the document share sheet on preview/edit.
    pub fn open_share_sheet(&mut self) {
        if self.screen != Screen::Library && self.session.doc().is_some() {
            self.share_sheet_open = true;
        }
    }

    /// Closes the document share sheet (cancel, scrim, Escape or after an action).
    pub fn close_share_sheet(&mut self) {
        self.share_sheet_open = false;
    }

    /// Copies the current in-memory source (including unsaved edits) to the clipboard, closes
    /// the share sheet, and reports success/failure with a transient notice.
    pub fn copy_markdown(&mut self, tx: &mut Tx) {
        if !self.share_sheet_open || self.session.doc().is_none() {
            return;
        }
        let text = self.session.source().to_owned();
        tx.copy_then(text, |s: &mut State, result, tx| {
            s.share_sheet_open = false;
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
        if !self.share_sheet_open || self.session.doc().is_none() {
            return;
        }
        let Some(doc) = self.session.doc() else {
            return;
        };
        let subject = doc.name.clone();
        let markdown = self.session.source().to_owned();
        let result = self.sharer.share(&subject, &markdown);
        self.share_sheet_open = false;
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
        let until = now + NOTICE_SECONDS;
        self.document_notice = Some(DocumentNotice { kind, text, until });
        tx.wake_at(until);
    }

    fn clear_document_overlays(&mut self) {
        self.share_sheet_open = false;
        self.document_notice = None;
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

    fn apply_library_outcome(&mut self, outcome: LibraryOutcome) {
        if outcome.entered_library {
            self.clear_reading_mode();
            self.screen = Screen::Library;
        }
    }

    /// Applies a library file-management effect: reconciles lost folder permission, moves or
    /// clears the open document after renames/deletes, and opens newly created notes in Edit.
    fn apply_library_effect(&mut self, effect: LibraryEffect, tx: Option<&mut Tx>) {
        if effect.folder_sync {
            let _ = self.library.notice_failure();
        }
        if let Some(rename) = effect.renamed
            && let Some(doc) = self.session.doc()
        {
            let rel = doc.rel_path.clone();
            if rel == rename.from {
                self.session.relocate(&rename.to);
            } else if let Some(rest) = crate::library::child_under(&rel, &rename.from) {
                self.session
                    .relocate(&crate::library::join_rel(&rename.to, rest));
            }
        }
        if let Some(deleted) = effect.deleted
            && let Some(doc) = self.session.doc()
            && crate::library::is_same_or_within(&doc.rel_path, &deleted)
        {
            self.clear_current_document();
        }
        if let Some(rel) = effect.created_note
            && self.open_note(&rel)
        {
            self.enter_edit();
            if let Some(tx) = tx {
                tx.focus_when_shown("source-editor", false);
            }
        }
    }

    /// Discards the open document and every state slice derived from it (used after deleting
    /// the current note or an ancestor folder).
    fn clear_current_document(&mut self) {
        self.session.close();
        self.blocks = BlockView::default();
        self.outline = crate::outline::Outline::default();
        self.find.reset();
        self.stats = DocumentStats::default();
        self.images = ImageStore::default();
        self.image_session.reset();
        self.outline_open = false;
        self.palette_open = false;
        self.settings_open = false;
        self.clear_reading_mode();
        self.clear_document_overlays();
        if self.screen != Screen::Library {
            self.screen = Screen::Library;
        }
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
        // Flush any pending edits to the currently open document before switching files. A failed
        // write must block navigation so in-memory edits are never silently discarded.
        match self.session.open(&self.library, rel_path) {
            Ok(()) => {
                self.refresh_document_derived();
                self.outline_open = false;
                self.find.reset();
                self.image_session.reset();
                self.clear_reading_mode();
                self.settings_open = false;
                self.clear_document_overlays();
                self.screen = Screen::Preview;
                self.library.dismiss_open_error();
                true
            }
            Err(OpenFailure::Flush(_)) => {
                self.library.notice_failure();
                false
            }
            Err(OpenFailure::Read(error)) => {
                self.library.open_failed(rel_path, error);
                false
            }
        }
    }

    /// Returns from the document to the library, keeping the open document marked. Pending edits
    /// are flushed first; if that write fails the screen stays put with 「保存失败」 and the
    /// retry affordance, so leaving the document can never discard in-memory edits.
    pub fn back_to_library(&mut self) {
        if self.session.flush(&self.library).is_err() {
            self.library.notice_failure();
            return;
        }
        self.image_session.reset();
        self.outline_open = false;
        self.find.reset();
        self.clear_reading_mode();
        self.settings_open = false;
        self.clear_document_overlays();
        self.screen = Screen::Library;
        self.library.dismiss_open_error();
    }

    /// Switches the open document from preview to the source editor.
    pub fn enter_edit(&mut self) {
        if self.session.doc().is_some() {
            self.outline_open = false;
            self.clear_reading_mode();
            self.clear_document_overlays();
            let _ = self.find.close();
            self.screen = Screen::Edit;
        }
    }

    /// Switches the open document from the source editor back to the rendered preview.
    pub fn show_preview(&mut self) {
        if self.session.doc().is_some() {
            self.outline_open = false;
            self.clear_reading_mode();
            self.clear_document_overlays();
            let _ = self.find.close();
            self.screen = Screen::Preview;
        }
    }

    /// Enters chrome-free reading mode on the preview screen, closing any open outline overlay
    /// and clearing any transient notice so nothing lingers over the chrome-free view
    /// (source/caret are left untouched).
    pub fn enter_reading_mode(&mut self) {
        if self.screen == Screen::Preview && self.session.doc().is_some() {
            self.outline_open = false;
            self.document_notice = None;
            self.reading_mode = true;
        }
    }

    /// Leaves reading mode and restores the normal preview chrome.
    pub fn exit_reading_mode(&mut self) {
        self.clear_reading_mode();
    }

    /// Clears the chrome-free reading flag shared by every exit and navigation transition.
    fn clear_reading_mode(&mut self) {
        self.reading_mode = false;
    }

    /// Opens the outline overlay sheet for the open document.
    pub fn open_outline(&mut self) {
        if self.screen != Screen::Library && self.session.doc().is_some() {
            self.outline_open = true;
        }
    }

    /// Closes the outline overlay sheet.
    pub fn close_outline(&mut self) {
        self.outline_open = false;
    }

    /// Jumps to the outline heading at `index`: preview scrolls the heading into view; edit
    /// collapses the caret at the heading's source offset and focuses the source editor.
    pub fn jump_to_heading(&mut self, index: usize, tx: &mut Tx) {
        let Some(entry) = self.outline.entries().get(index) else {
            return;
        };
        let offset = entry.offset;
        match self.screen {
            Screen::Preview => {
                if let Some(key) = self.outline.anchor_key(index) {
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
        self.outline_open = false;
        self.jump_to_heading(index, tx);
    }

    /// Opens the edit-screen inline find/replace panel. A non-empty single-line editor
    /// selection prefills the query; otherwise the document's retained query is kept. The query
    /// input receives focus and the active match is selected in the editor.
    pub fn open_find(&mut self, tx: &mut Tx) {
        if self.screen != Screen::Edit || self.session.doc().is_none() {
            return;
        }
        let selected = self.session.editor().selected().to_owned();
        let effect = self
            .find
            .open(self.session.source(), Some(selected.as_str()));
        self.reveal_find_effect(effect);
        tx.focus_when_shown("find-query", false);
    }

    /// Recomputes matches after the query buffer changed and reveals the first match.
    pub fn on_find_query_change(&mut self, _tx: &mut Tx) {
        let effect = self.find.query_changed(self.session.source());
        self.reveal_find_effect(effect);
    }

    /// Toggles `Aa` case sensitivity, recomputes matches and reveals the new active match.
    pub fn toggle_find_case(&mut self) {
        let effect = self.find.toggle_case(self.session.source());
        self.reveal_find_effect(effect);
    }

    /// Advances to the next match (wrapping) and selects it in the editor.
    pub fn find_next(&mut self) {
        let effect = self.find.next_match();
        self.reveal_find_effect(effect);
    }

    /// Steps to the previous match (wrapping) and selects it in the editor.
    pub fn find_prev(&mut self) {
        let effect = self.find.prev_match();
        self.reveal_find_effect(effect);
    }

    /// Selects the active match in the source editor when a find command changed the view.
    fn reveal_find_effect(&mut self, effect: FindEffect) {
        if effect.changed {
            self.select_find_match();
        }
    }

    /// Closes the find panel and returns focus to the source editor. Query, replacement and case
    /// mode are retained for this document.
    pub fn close_find(&mut self, tx: &mut Tx) {
        if !self.find.panel_open() {
            return;
        }
        let _ = self.find.close();
        if self.screen == Screen::Edit {
            tx.focus("source-editor", false);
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
                self.find_prev();
            } else {
                self.find_next();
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
        if self.screen != Screen::Edit {
            return;
        }
        let now = tx.clock();
        let effect = self.find.replace_current(&mut self.session, now);
        self.apply_find_effect(effect, tx);
    }

    /// Replaces every match in one pass through the editing session (no-op with no matches).
    pub fn replace_find_all(&mut self, tx: &mut Tx) {
        if self.screen != Screen::Edit {
            return;
        }
        let now = tx.clock();
        let effect = self.find.replace_all(&mut self.session, now);
        self.apply_find_effect(effect, tx);
    }

    fn select_find_match(&mut self) {
        if let Some(range) = self.find.current_range() {
            self.session.select_range(range);
        }
    }

    fn apply_find_effect(&mut self, effect: FindEffect, tx: &mut Tx) {
        if effect.source_changed {
            self.refresh_document_derived();
        }
        if let Some(due) = effect.due {
            tx.wake_at(due);
        }
    }

    /// Recomputes every state slice derived from the open document's source: block view,
    /// document outline and statistics.
    fn refresh_document_derived(&mut self) {
        let source = self.session.source();
        self.blocks.sync(source);
        self.outline = crate::outline::Outline::from_source(source);
        self.stats = DocumentStats::from_source(source);
    }

    /// True when the edit screen has an open document that image insertion can target.
    fn can_embed(&self) -> bool {
        self.screen == Screen::Edit && self.session.doc().is_some()
    }

    /// Opens the slash command palette over the editor without touching `source`.
    pub fn open_palette(&mut self) {
        if self.can_embed() {
            self.palette_open = true;
        }
    }

    /// Closes the slash command palette without touching `source`.
    pub fn close_palette(&mut self) {
        self.palette_open = false;
    }

    /// Applies a formatting toolbar action to the source editor's current selection/caret through
    /// the editing session (keeping document source, undo history and autosave in sync), then
    /// returns focus to the editor. Does nothing outside the edit screen.
    pub fn apply_format(&mut self, action: FormatAction, tx: &mut Tx) {
        if self.screen != Screen::Edit || self.session.doc().is_none() {
            return;
        }
        let (selection_start, selection_end) = self.session.editor().range();
        let source = self.session.source().to_owned();
        let edit = crate::format::apply(&source, selection_start..selection_end, action);
        let outcome = self.session.apply_format_edit(&edit, tx.clock());
        self.apply_edit_outcome(outcome, tx);
        tx.focus("source-editor", false);
    }

    /// Inserts the standard fenced snippet for `command` at the editor caret (or appends it to
    /// the end of `source` when the editor has no usable caret/edit state), mirrors the result
    /// into the open document so the existing autosave path runs, closes the palette and returns
    /// focus to the editor with the caret at the end of the inserted snippet. The image command
    /// instead starts the image session's platform picker flow.
    pub fn insert_command(&mut self, command: SlashCommand, tx: &mut Tx) {
        if let Some(snippet) = command.snippet() {
            let outcome = self.session.insert_snippet(snippet, tx.clock());
            self.apply_edit_outcome(outcome, tx);
            self.palette_open = false;
            tx.focus("source-editor", false);
        } else if self.can_embed() {
            let effect = self.image_session.request_pick();
            self.apply_image_effect(effect, tx);
        }
    }

    /// Applies an image-session effect to app UI state. Insertion and palette/focus changes only
    /// happen while the edit screen can embed into the open document; returns the redraw flag.
    fn apply_image_effect(&mut self, effect: ImageEffect, tx: &mut Tx) -> bool {
        let ImageEffect {
            changed,
            close_palette_focus,
            insert_markdown,
        } = effect;
        if self.can_embed() {
            if let Some(markdown) = insert_markdown {
                let outcome = self.session.insert_snippet(&markdown, tx.clock());
                self.apply_edit_outcome(outcome, tx);
            }
            if close_palette_focus {
                self.palette_open = false;
                tx.focus("source-editor", false);
            }
        }
        changed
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
            self.palette_open = true;
            return true;
        }
        false
    }

    /// Mirrors the editor's text into the open document after a user edit and arms the debounced
    /// autosave. Rapid edits only push the deadline out; the latest source wins.
    pub fn on_editor_change(&mut self, tx: &mut Tx) {
        let outcome = self.session.edit_changed(tx.clock());
        self.apply_edit_outcome(outcome, tx);
    }

    /// Applies a session edit outcome to State-owned UI state: syncs the block view (which clears
    /// per-block UI state when the custom-block shape changed) and arms the debounce wake when a
    /// write is pending.
    fn apply_edit_outcome(&mut self, outcome: EditOutcome, tx: &mut Tx) {
        if outcome.source_changed {
            self.refresh_document_derived();
            let _ = self.find.source_changed(self.session.source());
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

/// Per-frame poll: performs the debounced autosave write when due, polls the Rune math client
/// (`Client::changed`, picking up background-render wake notifications) and collects one-shot
/// results from the image session (asynchronous platform pickers and encode jobs). Folder
/// authorization is never timer-polled; it is synced on lifecycle transitions and after
/// permission/list/read/write errors instead.
pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    let outcome = s.session.poll(t, &s.library);
    let mut changed = outcome.changed;
    changed |= s.math.changed();
    if outcome.error.is_some() {
        changed |= s.library.notice_failure().changed;
    }
    let effect = s.image_session.poll();
    changed |= s.apply_image_effect(effect, tx);
    if let Some(interval) = s.image_session.poll_interval() {
        tx.wake_after(interval);
    }
    if s.document_notice
        .as_ref()
        .is_some_and(|notice| t >= notice.until)
    {
        s.document_notice = None;
        changed = true;
    }
    changed
}

/// Unhandled-key hook: bare Escape leaves preview reading mode.
fn on_key(s: &mut State, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if s.screen == Screen::Preview
        && s.reading_mode
        && ev.key == Key::Escape
        && ev.mods == Mods::default()
    {
        s.exit_reading_mode();
        return true;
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
        .on_focus(|s: &mut State, focused, _tx| {
            if focused {
                // Returning from the system folder picker / another app is the only time folder
                // authorization is re-checked on Android (no high-frequency SAF polling).
                s.sync_folder();
            } else if s.session.flush(&s.library).is_err() {
                s.library.notice_failure();
            }
        })
        .on_visibility(|s: &mut State, visible, _tx| {
            if visible {
                s.sync_folder();
            } else if s.session.flush(&s.library).is_err() {
                s.library.notice_failure();
            }
        })
        .on_close(|s: &mut State, _tx| {
            if s.session.flush(&s.library).is_err() {
                s.library.notice_failure();
            }
        })
}

/// Entry point used by Rune's Android host (`rune::android_main!`) and the desktop binary.
pub fn start() {
    app().run();
}
